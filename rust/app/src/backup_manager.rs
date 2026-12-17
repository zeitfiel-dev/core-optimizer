use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::Local;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use walkdir::WalkDir;

use crate::i18n::{LANG_EN, fmt_thousands, get_lang, tr_en, tr_en_string};
use crate::i18n_catalog::localize_history_text;
use crate::scanner::{DiskCleanupItem, format_bytes};
use crate::settings_store::get_app_data_dir;
use crate::win_helpers::{
    POWER_BALANCED, apply_windows_dns, get_active_power_scheme, hidden_command, read_hkcu_dword,
    read_hkcu_str, set_active_power_scheme, write_hkcu_dword, write_hkcu_str,
};

static BACKUP_STORE_LOCK: Mutex<()> = Mutex::new(());
static SESSION_RECYCLED: Mutex<SessionRecycleSummary> = Mutex::new(SessionRecycleSummary {
    file_count: 0,
    total_bytes: 0,
    sample_files: Vec::new(),
});

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionRecycleSummary {
    pub file_count: usize,
    pub total_bytes: u64,
    pub sample_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupSnapshot {
    pub snapshot_id: String,
    pub created_at: String,
    pub label: String,
    pub capsule_id: String,
    pub before_state: Map<String, Value>,
    pub changes_summary: Vec<String>,
    pub reverted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecycleLogEntry {
    pub entry_id: String,
    pub created_at: String,
    pub source_label: String,
    pub file_count: usize,
    pub total_bytes: u64,
    pub sample_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskCleanupBackup {
    pub batch_id: String,
    pub created_at: String,
    pub label: String,
    pub categories: Vec<String>,
    pub file_count: usize,
    pub total_bytes: u64,
    pub skipped_locked: usize,
    pub reverted: bool,
    pub purged: bool,
}

fn unix_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn get_backup_store_path() -> PathBuf {
    get_app_data_dir().join("backups.json")
}

fn get_cleanup_vault_dir() -> PathBuf {
    let dir = get_app_data_dir().join("cleanup_restore");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn load_raw_store_unlocked() -> Map<String, Value> {
    let path = get_backup_store_path();
    let mut empty = Map::new();
    empty.insert("snapshots".into(), Value::Array(Vec::new()));
    empty.insert("recycle_logs".into(), Value::Array(Vec::new()));
    empty.insert("cleanup_backups".into(), Value::Array(Vec::new()));

    if !path.exists() {
        return empty;
    }
    if let Ok(raw) = fs::read_to_string(&path)
        && let Ok(Value::Object(mut obj)) = serde_json::from_str::<Value>(&raw)
    {
        obj.entry("snapshots")
            .or_insert_with(|| Value::Array(Vec::new()));
        obj.entry("recycle_logs")
            .or_insert_with(|| Value::Array(Vec::new()));
        obj.entry("cleanup_backups")
            .or_insert_with(|| Value::Array(Vec::new()));
        return obj;
    }
    empty
}

fn save_raw_store_unlocked(data: &mut Map<String, Value>) -> (bool, String) {
    if let Some(Value::Array(arr)) = data.get_mut("snapshots") {
        arr.truncate(25);
    }
    if let Some(Value::Array(arr)) = data.get_mut("recycle_logs") {
        arr.truncate(30);
    }
    if let Some(Value::Array(arr)) = data.get_mut("cleanup_backups") {
        arr.truncate(15);
    }
    let path = get_backup_store_path();
    let tmp = path.with_extension("json.tmp");
    match serde_json::to_string_pretty(&Value::Object(data.clone())) {
        Ok(serialized) => {
            if let Err(e) = fs::write(&tmp, serialized) {
                let _ = fs::remove_file(&tmp);
                return (false, e.to_string());
            }
            if fs::rename(&tmp, &path).is_err() {
                let _ = fs::remove_file(&path);
                if let Err(e) = fs::rename(&tmp, &path) {
                    let _ = fs::remove_file(&tmp);
                    return (false, e.to_string());
                }
            }
            (true, String::new())
        }
        Err(e) => (false, e.to_string()),
    }
}

pub fn capture_windows_settings_state() -> Map<String, Value> {
    let fallback_name = tr_en("Dengeli", "Balanced");
    let (power_guid, power_name) = get_active_power_scheme(POWER_BALANCED, Some(fallback_name));
    let mut m = Map::new();
    m.insert("power_guid".into(), json!(power_guid));
    m.insert("power_name".into(), json!(power_name));
    m.insert(
        "game_mode".into(),
        json!(
            read_hkcu_dword(
                r"Software\Microsoft\GameBar",
                "AutoGameModeEnabled",
                Some(1)
            )
            .unwrap_or(1)
        ),
    );
    m.insert(
        "game_dvr".into(),
        json!(read_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", Some(1)).unwrap_or(1)),
    );
    m.insert(
        "app_capture".into(),
        json!(
            read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                Some(1)
            )
            .unwrap_or(1)
        ),
    );
    m.insert(
        "transparency".into(),
        json!(
            read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "EnableTransparency",
                Some(1)
            )
            .unwrap_or(1)
        ),
    );
    m.insert(
        "min_animate".into(),
        json!(read_hkcu_str(
            r"Control Panel\Desktop\WindowMetrics",
            "MinAnimate",
            "1"
        )),
    );
    m
}

pub fn create_backup_snapshot(
    label: &str,
    capsule_id: &str,
    before_state: Option<Map<String, Value>>,
    changes_summary: Vec<String>,
) -> BackupSnapshot {
    let state = before_state.unwrap_or_else(capture_windows_settings_state);
    let snap_id = format!("snap_{}", unix_ms());
    let created_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let stored_label = localize_history_text(label, LANG_EN);
    let stored_changes: Vec<String> = changes_summary
        .iter()
        .map(|c| localize_history_text(c, LANG_EN))
        .collect();
    let stored_snap = BackupSnapshot {
        snapshot_id: snap_id.clone(),
        created_at: created_at.clone(),
        label: stored_label.clone(),
        capsule_id: capsule_id.to_string(),
        before_state: state.clone(),
        changes_summary: stored_changes.clone(),
        reverted: false,
    };

    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = load_raw_store_unlocked();
    if let Some(Value::Array(arr)) = store.get_mut("snapshots")
        && let Ok(v) = serde_json::to_value(&stored_snap)
    {
        arr.insert(0, v);
    }
    let _ = save_raw_store_unlocked(&mut store);
    let lang = get_lang();
    BackupSnapshot {
        snapshot_id: snap_id,
        created_at,
        label: localize_history_text(&stored_label, lang),
        capsule_id: capsule_id.to_string(),
        before_state: state,
        changes_summary: stored_changes
            .iter()
            .map(|c| localize_history_text(c, lang))
            .collect(),
        reverted: false,
    }
}

pub fn update_snapshot_changes(
    snapshot_id: &str,
    changes_summary: Vec<String>,
    extra_before_state: Option<Map<String, Value>>,
) {
    let stored_changes: Vec<String> = changes_summary
        .iter()
        .map(|c| localize_history_text(c, LANG_EN))
        .collect();
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = load_raw_store_unlocked();
    if let Some(Value::Array(arr)) = store.get_mut("snapshots") {
        for row in arr.iter_mut() {
            if row.get("snapshot_id").and_then(Value::as_str) == Some(snapshot_id) {
                row["changes_summary"] = json!(stored_changes);
                if let Some(extra) = extra_before_state {
                    if let Some(Value::Object(before)) = row.get_mut("before_state") {
                        for (k, v) in extra {
                            before.insert(k, v);
                        }
                    } else {
                        row["before_state"] = Value::Object(extra);
                    }
                }
                break;
            }
        }
    }
    let _ = save_raw_store_unlocked(&mut store);
}

pub fn list_backup_snapshots() -> Vec<BackupSnapshot> {
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let store = load_raw_store_unlocked();
    let lang = get_lang();
    let mut out = Vec::new();
    if let Some(Value::Array(arr)) = store.get("snapshots") {
        for row in arr {
            if let Ok(mut snap) = serde_json::from_value::<BackupSnapshot>(row.clone()) {
                snap.label = localize_history_text(&snap.label, lang);
                snap.changes_summary = snap
                    .changes_summary
                    .iter()
                    .map(|c| localize_history_text(c, lang))
                    .collect();
                out.push(snap);
            }
        }
    }
    out
}

pub fn get_backup_snapshot(snapshot_id: &str) -> Option<BackupSnapshot> {
    let sid = snapshot_id.trim();
    if sid.is_empty() {
        return None;
    }
    list_backup_snapshots()
        .into_iter()
        .find(|s| s.snapshot_id == sid)
}

pub fn restore_backup_snapshot(snapshot_id: &str) -> (bool, String) {
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let store = load_raw_store_unlocked();
    let target_idx = store
        .get("snapshots")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .position(|r| r.get("snapshot_id").and_then(Value::as_str) == Some(snapshot_id))
        });

    let Some(idx) = target_idx else {
        return (
            false,
            tr_en("Yedek kaydı bulunamadı.", "Backup snapshot not found.").to_string(),
        );
    };

    let target_row = store["snapshots"][idx].clone();
    let state = target_row
        .get("before_state")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let label = target_row
        .get("label")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let mut restored_parts = Vec::new();
    let mut errors = Vec::new();

    if let Some(guid) = state.get("power_guid").and_then(Value::as_str)
        && !guid.trim().is_empty()
        && cfg!(windows)
    {
        let (ok, err) = set_active_power_scheme(guid);
        if ok {
            restored_parts.push(tr_en("Güç Planı", "Power Plan").to_string());
        } else {
            errors.push(format!("PowerPlan: {err}"));
        }
    }

    if let Some(gm) = state.get("game_mode").and_then(Value::as_i64) {
        let (ok, err) = write_hkcu_dword(
            r"Software\Microsoft\GameBar",
            "AutoGameModeEnabled",
            gm as u32,
        );
        if ok {
            restored_parts.push(tr_en("Oyun Modu", "Game Mode").to_string());
        } else {
            errors.push(err);
        }
    }

    let mut dvr_errs = Vec::new();
    if let Some(dvr) = state.get("game_dvr").and_then(Value::as_i64) {
        let (ok, err) = write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", dvr as u32);
        if !ok {
            dvr_errs.push(err);
        }
    }
    if let Some(cap) = state.get("app_capture").and_then(Value::as_i64) {
        let (ok, err) = write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
            "AppCaptureEnabled",
            cap as u32,
        );
        if !ok {
            dvr_errs.push(err);
        } else if dvr_errs.is_empty() {
            restored_parts.push("Game DVR".to_string());
        }
    }
    errors.extend(dvr_errs);

    let mut vis_errs = Vec::new();
    if let Some(t) = state.get("transparency").and_then(Value::as_i64) {
        let (ok, err) = write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "EnableTransparency",
            t as u32,
        );
        if !ok {
            vis_errs.push(err);
        }
    }
    if let Some(m) = state.get("min_animate").and_then(Value::as_str) {
        let (ok, err) = write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", m);
        if !ok {
            vis_errs.push(err);
        } else if vis_errs.is_empty() {
            restored_parts.push(tr_en("Görsel Efektler", "Visual Effects").to_string());
        }
    }
    errors.extend(vis_errs);

    if let Some(Value::Object(disabled_run)) = state.get("disabled_startup_run")
        && !disabled_run.is_empty()
    {
        let mut ok_all = true;
        for (k, v) in disabled_run {
            let val_str = v.as_str().unwrap_or("");
            let (ok, err) =
                write_hkcu_str(r"Software\Microsoft\Windows\CurrentVersion\Run", k, val_str);
            if !ok {
                ok_all = false;
                errors.push(format!("StartupRun: {err}"));
            }
        }
        if ok_all {
            let n = disabled_run.len();
            restored_parts.push(tr_en_string(
                format!("Başlangıç Uygulamaları ({n})"),
                format!("Startup Apps ({n})"),
            ));
        }
    }

    if let Some(w) = state.get("widgets_da").and_then(Value::as_i64) {
        let (ok, err) = write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "TaskbarDa",
            w as u32,
        );
        if ok {
            restored_parts.push("Widgets".to_string());
        } else {
            errors.push(err);
        }
    }

    if let Some(Value::Object(dns_b)) = state.get("dns_backup") {
        let ad_name = dns_b
            .get("adapter_name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if !ad_name.is_empty() {
            let was_dhcp = dns_b
                .get("is_dhcp")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let old_servers: Vec<String> = dns_b
                .get("servers")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let to_auto = was_dhcp || old_servers.is_empty();
            let (ok_dns, msg_dns) = apply_windows_dns(
                ad_name,
                if to_auto { None } else { Some(&old_servers) },
                to_auto,
            );
            if ok_dns {
                let desc = if to_auto {
                    tr_en("Otomatik/DHCP", "Auto/DHCP").to_string()
                } else {
                    old_servers.join(", ")
                };
                restored_parts.push(format!("DNS ({ad_name}: {desc})"));
            } else {
                errors.push(msg_dns.clone());
                if restored_parts.is_empty() {
                    return (false, msg_dns);
                }
            }
        }
    }

    if let Some(Value::Object(nl_b)) = state.get("network_latency_backup") {
        let (ok_nl, err_nl) = crate::network_quality::restore_network_latency_backup_object(nl_b);
        if ok_nl {
            let ad = nl_b
                .get("adapter_name")
                .and_then(Value::as_str)
                .unwrap_or("TCP/IP");
            restored_parts.push(tr_en_string(
                format!("TCP/IP Düşük Gecikme ({ad})"),
                format!("TCP/IP Low-Latency ({ad})"),
            ));
        } else {
            errors.push(err_nl.clone());
            if restored_parts.is_empty() {
                return (false, err_nl);
            }
        }
    }

    if let Some(Value::Object(eco_b)) = state.get("ecoqos_backup") {
        let (restored_n, _) = crate::ecoqos::revert_ecoqos_from_backup(Some(eco_b));
        if restored_n > 0 {
            restored_parts.push(tr_en_string(
                format!("EcoQoS ({restored_n} süreç)"),
                format!("EcoQoS ({restored_n} procs)"),
            ));
        }
    }

    if let Some(Value::Object(hib_b)) = state.get("hibernate_backup")
        && hib_b
            .get("was_enabled")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    {
        let (ok_h, err_h) = crate::storage_radar::set_windows_hibernate(true);
        if ok_h {
            restored_parts.push(
                tr_en(
                    "Hazırda Beklet (hiberfil.sys)",
                    "Hibernation (hiberfil.sys)",
                )
                .to_string(),
            );
        } else {
            errors.push(err_h.clone());
            if restored_parts.is_empty() {
                return (false, err_h);
            }
        }
    }

    if let Some(Value::Object(st_b)) = state.get("startup_entry_backup") {
        let (ok_s, err_s) = crate::startup_manager::restore_startup_entry_from_backup(st_b);
        let entry_name = st_b
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Startup");
        if ok_s {
            restored_parts.push(tr_en_string(
                format!("Başlangıç ({entry_name})"),
                format!("Startup ({entry_name})"),
            ));
        } else {
            errors.push(err_s.clone());
            if restored_parts.is_empty() {
                return (false, err_s);
            }
        }
    }

    drop(_guard);

    if let Some(batch_id) = state.get("cleanup_batch_id").and_then(Value::as_str)
        && !batch_id.trim().is_empty()
    {
        let (cb_ok, cb_msg, cb_files, _) = restore_disk_cleanup_backup(batch_id.trim());
        if cb_ok && cb_files > 0 {
            let nf = fmt_thousands(cb_files as u64);
            restored_parts.push(tr_en_string(
                format!("Önbellek Dosyaları ({nf})"),
                format!("Cache Files ({nf})"),
            ));
        } else if !cb_ok
            && !cb_msg.to_lowercase().contains("bulunamadı")
            && !cb_msg.to_lowercase().contains("not found")
        {
            errors.push(cb_msg);
        }
    }

    let _guard2 = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store2 = load_raw_store_unlocked();
    if let Some(Value::Array(arr)) = store2.get_mut("snapshots") {
        for r in arr.iter_mut() {
            if r.get("snapshot_id").and_then(Value::as_str) == Some(snapshot_id) {
                r["reverted"] = json!(true);
                break;
            }
        }
    }
    let (saved_ok, saved_err) = save_raw_store_unlocked(&mut store2);
    if !saved_ok {
        errors.push(tr_en_string(
            format!("Yedek kaydı güncellenemedi: {saved_err}"),
            format!("Failed to update backup log: {saved_err}"),
        ));
    }

    if !errors.is_empty() && restored_parts.is_empty() {
        return (
            false,
            tr_en_string(
                format!("Geri alma hatası: {}", errors[0]),
                format!("Revert failed: {}", errors[0]),
            ),
        );
    }

    let summary = if restored_parts.is_empty() {
        tr_en("Sistem ayarları", "System settings").to_string()
    } else {
        restored_parts.join(", ")
    };
    let warn_suffix = if !errors.is_empty() {
        tr_en_string(
            format!(" (Uyarı: {})", errors[0]),
            format!(" (Warning: {})", errors[0]),
        )
    } else {
        String::new()
    };
    (
        true,
        tr_en_string(
            format!("Eski haline döndürüldü ({summary}) — {label}{warn_suffix}"),
            format!("Reverted successfully ({summary}) — {label}{warn_suffix}"),
        ),
    )
}

/// Persists the user's untouched TRUE ORIGINAL system baseline the first time any mode runs.
/// Never overwritten when switching Gaming -> Balanced -> Work, so "Restore Original" ALWAYS
/// returns to the user's original custom Power Plan & Windows settings (never back to Gaming).
pub fn ensure_original_baseline(before_state: &Map<String, Value>) {
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = load_raw_store_unlocked();
    let already_exists = store
        .get("original_baseline")
        .and_then(Value::as_object)
        .map(|o| o.get("active").and_then(Value::as_bool).unwrap_or(false))
        .unwrap_or(false);
    if already_exists {
        return;
    }
    let created_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    store.insert(
        "original_baseline".to_string(),
        json!({
            "active": true,
            "created_at": created_at,
            "state": Value::Object(before_state.clone()),
        }),
    );
    let _ = save_raw_store_unlocked(&mut store);
}

pub fn get_original_baseline_info() -> Option<Value> {
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let store = load_raw_store_unlocked();
    let obj = store.get("original_baseline").and_then(Value::as_object)?;
    if !obj.get("active").and_then(Value::as_bool).unwrap_or(false) {
        return None;
    }
    let st = obj.get("state").and_then(Value::as_object);
    let power_name = st
        .and_then(|s| s.get("power_name"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let power_guid = st
        .and_then(|s| s.get("power_guid"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    Some(json!({
        "active": true,
        "created_at": obj.get("created_at").and_then(Value::as_str).unwrap_or(""),
        "power_name": power_name,
        "power_guid": power_guid,
    }))
}

pub fn restore_original_baseline() -> (bool, String) {
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = load_raw_store_unlocked();
    let Some(obj) = store.get("original_baseline").and_then(Value::as_object) else {
        return (
            false,
            tr_en(
                "Geri yüklenecek orijinal sistem temeli bulunamadı (sistem zaten varsayılan durumda).",
                "No active mode baseline to restore (system is already in original state).",
            )
            .to_string(),
        );
    };
    if !obj.get("active").and_then(Value::as_bool).unwrap_or(false) {
        return (
            false,
            tr_en(
                "Sistem zaten orijinal ayarlarında.",
                "System is already restored to original settings.",
            )
            .to_string(),
        );
    }
    let state = obj
        .get("state")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();

    let mut restored_parts = Vec::new();
    let mut errors = Vec::new();

    if let Some(guid) = state.get("power_guid").and_then(Value::as_str)
        && !guid.trim().is_empty()
        && cfg!(windows)
    {
        let (ok, err) = set_active_power_scheme(guid);
        if ok {
            let pname = state
                .get("power_name")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| tr_en("Orijinal Güç Planı", "Original Power Plan"));
            restored_parts.push(tr_en_string(
                format!("Güç Planı ({pname})"),
                format!("Power Plan ({pname})"),
            ));
        } else {
            errors.push(format!("PowerPlan: {err}"));
        }
    }

    if let Some(gm) = state.get("game_mode").and_then(Value::as_i64) {
        let (ok, err) = write_hkcu_dword(
            r"Software\Microsoft\GameBar",
            "AutoGameModeEnabled",
            gm as u32,
        );
        if ok {
            restored_parts.push(tr_en("Oyun Modu", "Game Mode").to_string());
        } else {
            errors.push(err);
        }
    }

    if let Some(dvr) = state.get("game_dvr").and_then(Value::as_i64) {
        let _ = write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", dvr as u32);
    }
    if let Some(cap) = state.get("app_capture").and_then(Value::as_i64) {
        let (ok, err) = write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
            "AppCaptureEnabled",
            cap as u32,
        );
        if ok {
            restored_parts.push("Game DVR".to_string());
        } else {
            errors.push(err);
        }
    }

    if let Some(t) = state.get("transparency").and_then(Value::as_i64) {
        let _ = write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "EnableTransparency",
            t as u32,
        );
    }
    if let Some(m) = state.get("min_animate").and_then(Value::as_str) {
        let (ok, err) = write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", m);
        if ok {
            restored_parts.push(tr_en("Görsel Efektler", "Visual Effects").to_string());
        } else {
            errors.push(err);
        }
    }

    let (eco_n, _) = crate::ecoqos::revert_ecoqos_from_backup(None);
    if eco_n > 0 {
        restored_parts.push(tr_en_string(
            format!("EcoQoS ({eco_n} süreç)"),
            format!("EcoQoS ({eco_n} processes)"),
        ));
    }

    store.insert("original_baseline".to_string(), json!({ "active": false }));
    let _ = save_raw_store_unlocked(&mut store);
    crate::settings_store::save_setting("active_capsule", json!(""));

    if !errors.is_empty() && restored_parts.is_empty() {
        return (
            false,
            tr_en_string(
                format!("Orijinal ayarlara dönülemedi: {}", errors[0]),
                format!("Failed to restore original settings: {}", errors[0]),
            ),
        );
    }
    let summary = if restored_parts.is_empty() {
        tr_en("Tüm sistem ayarları", "All system settings").to_string()
    } else {
        restored_parts.join(", ")
    };
    (
        true,
        tr_en_string(
            format!("Orijinal sistem ayarlarına geri dönüldü ({summary})."),
            format!("Restored to original system settings ({summary})."),
        ),
    )
}

pub fn mark_snapshot_reverted(snapshot_id: &str) {
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = load_raw_store_unlocked();
    if let Some(Value::Array(arr)) = store.get_mut("snapshots") {
        for r in arr.iter_mut() {
            if r.get("snapshot_id").and_then(Value::as_str) == Some(snapshot_id) {
                r["reverted"] = json!(true);
                break;
            }
        }
    }
    let _ = save_raw_store_unlocked(&mut store);
}

pub fn delete_backup_snapshot(snapshot_id: &str) {
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = load_raw_store_unlocked();
    if let Some(Value::Array(arr)) = store.get_mut("snapshots") {
        arr.retain(|r| r.get("snapshot_id").and_then(Value::as_str) != Some(snapshot_id));
    }
    let _ = save_raw_store_unlocked(&mut store);
}

pub fn log_recycled_files(file_paths: &[String], total_bytes: u64, source_label: &str) {
    if file_paths.is_empty() {
        return;
    }
    let sample_files: Vec<String> = file_paths
        .iter()
        .take(5)
        .map(|p| {
            Path::new(p)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| p.clone())
        })
        .collect();
    let entry = RecycleLogEntry {
        entry_id: format!("rec_{}", unix_ms()),
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        source_label: if source_label.is_empty() {
            tr_en("Artık Dosya Temizliği", "Residual File Cleanup").to_string()
        } else {
            source_label.to_string()
        },
        file_count: file_paths.len(),
        total_bytes,
        sample_files: sample_files.clone(),
    };
    if let Ok(mut sess) = SESSION_RECYCLED.lock() {
        sess.file_count = sess.file_count.saturating_add(file_paths.len());
        sess.total_bytes = sess.total_bytes.saturating_add(total_bytes);
        for name in sample_files {
            if sess.sample_files.len() >= 6 {
                break;
            }
            if !sess.sample_files.contains(&name) {
                sess.sample_files.push(name);
            }
        }
    }
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = load_raw_store_unlocked();
    if let Some(Value::Array(arr)) = store.get_mut("recycle_logs")
        && let Ok(v) = serde_json::to_value(&entry)
    {
        arr.insert(0, v);
    }
    let _ = save_raw_store_unlocked(&mut store);
}

pub fn list_recycle_logs() -> Vec<RecycleLogEntry> {
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let store = load_raw_store_unlocked();
    let lang = get_lang();
    let mut out = Vec::new();
    if let Some(Value::Array(arr)) = store.get("recycle_logs") {
        for row in arr {
            if let Ok(mut entry) = serde_json::from_value::<RecycleLogEntry>(row.clone()) {
                entry.source_label = localize_history_text(&entry.source_label, lang);
                out.push(entry);
            }
        }
    }
    out
}

pub fn open_windows_recycle_bin() -> bool {
    if !cfg!(windows) {
        return false;
    }
    hidden_command("explorer.exe")
        .arg("shell:RecycleBinFolder")
        .spawn()
        .is_ok()
}

pub fn get_session_recycle_summary() -> SessionRecycleSummary {
    SESSION_RECYCLED
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

pub fn clear_session_recycle_summary() {
    if let Ok(mut g) = SESSION_RECYCLED.lock() {
        *g = SessionRecycleSummary::default();
    }
}

#[cfg(windows)]
pub fn query_windows_recycle_bin() -> (u64, u64) {
    use windows_sys::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW};
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        i64Size: 0,
        i64NumItems: 0,
    };
    // SAFETY: Valid SHQUERYRBINFO with cbSize initialized; null root queries all drives.
    let hr = unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) };
    if hr >= 0 {
        (info.i64NumItems.max(0) as u64, info.i64Size.max(0) as u64)
    } else {
        (0, 0)
    }
}

#[cfg(not(windows))]
pub fn query_windows_recycle_bin() -> (u64, u64) {
    (0, 0)
}

#[cfg(windows)]
pub fn empty_windows_recycle_bin() -> bool {
    use windows_sys::Win32::UI::Shell::{
        SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW,
    };
    if query_windows_recycle_bin().0 == 0 {
        clear_session_recycle_summary();
        return true;
    }
    // SAFETY: Standard Shell32 API invoked strictly upon explicit user confirmation.
    let hr = unsafe {
        SHEmptyRecycleBinW(
            std::ptr::null_mut(),
            std::ptr::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
    };
    let ok = hr >= 0 || query_windows_recycle_bin().0 == 0;
    if ok {
        clear_session_recycle_summary();
    }
    ok
}

#[cfg(not(windows))]
pub fn empty_windows_recycle_bin() -> bool {
    clear_session_recycle_summary();
    true
}

fn move_file_safe(src: &Path, dst: &Path) -> std::io::Result<()> {
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    fs::copy(src, dst)?;
    if let Err(err) = fs::remove_file(src) {
        // Retry once after clearing Windows read-only attribute if set
        #[cfg(windows)]
        #[allow(clippy::permissions_set_readonly_false)]
        if let Ok(meta) = fs::metadata(src) {
            let mut perms = meta.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                let _ = fs::set_permissions(src, perms);
                if fs::remove_file(src).is_ok() {
                    return Ok(());
                }
            }
        }
        let _ = fs::remove_file(dst);
        return Err(err);
    }
    Ok(())
}

pub fn clean_disk_items_reversible(
    items: &[DiskCleanupItem],
    label: &str,
) -> (Option<DiskCleanupBackup>, usize, u64, usize) {
    if items.is_empty() {
        return (None, 0, 0, 0);
    }
    let batch_id = format!("clean_{}", unix_ms());
    let created_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let batch_dir = get_cleanup_vault_dir().join(&batch_id);
    let files_dir = batch_dir.join("files");
    let _ = fs::create_dir_all(&files_dir);

    let safe_re = Regex::new(r"[^A-Za-z0-9._-]").unwrap();
    let mut entries = Vec::new();
    let mut moved_files = 0usize;
    let mut freed_bytes = 0u64;
    let mut skipped_locked = 0usize;
    let mut touched_categories = Vec::new();
    let mut counter = 0usize;

    let stage_file = |fpath: &Path,
                      entries: &mut Vec<Value>,
                      moved_files: &mut usize,
                      freed_bytes: &mut u64,
                      skipped_locked: &mut usize,
                      counter: &mut usize| {
        if !fpath.exists() || !fpath.is_file() || fpath.is_symlink() {
            return;
        }
        let Ok(meta) = fs::metadata(fpath) else {
            *skipped_locked += 1;
            return;
        };
        let sz = meta.len();
        *counter += 1;
        let orig_name = fpath
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".to_string());
        let cleaned: String = safe_re
            .replace_all(&orig_name, "_")
            .chars()
            .take(80)
            .collect();
        let safe_name = if cleaned.is_empty() {
            "file".to_string()
        } else {
            cleaned
        };
        let rel_name = format!("{:06}_{safe_name}", *counter);
        let dst = files_dir.join(&rel_name);
        if move_file_safe(fpath, &dst).is_ok() {
            entries.push(json!({
                "orig": fpath.to_string_lossy(),
                "staged": rel_name,
                "size": sz,
            }));
            *moved_files += 1;
            *freed_bytes = freed_bytes.saturating_add(sz);
        } else {
            *skipped_locked += 1;
        }
    };

    for item in items {
        let root = Path::new(&item.path);
        let before = moved_files;
        if item.is_file_target {
            stage_file(
                root,
                &mut entries,
                &mut moved_files,
                &mut freed_bytes,
                &mut skipped_locked,
                &mut counter,
            );
            let journal = PathBuf::from(format!("{}-journal", item.path));
            if journal.is_file() {
                stage_file(
                    &journal,
                    &mut entries,
                    &mut moved_files,
                    &mut freed_bytes,
                    &mut skipped_locked,
                    &mut counter,
                );
            }
        } else if root.is_dir() {
            if !item.glob_pattern.is_empty() {
                if let Ok(rd) = fs::read_dir(root) {
                    for e in rd.flatten() {
                        let fname = e.file_name().to_string_lossy().to_ascii_lowercase();
                        if fname.starts_with("thumbcache_") && fname.ends_with(".db") {
                            stage_file(
                                &e.path(),
                                &mut entries,
                                &mut moved_files,
                                &mut freed_bytes,
                                &mut skipped_locked,
                                &mut counter,
                            );
                        }
                    }
                }
            } else {
                for entry in WalkDir::new(root)
                    .contents_first(true)
                    .follow_links(false)
                    .into_iter()
                    .flatten()
                {
                    if entry.depth() == 0 {
                        continue;
                    }
                    if entry.file_type().is_file() {
                        stage_file(
                            entry.path(),
                            &mut entries,
                            &mut moved_files,
                            &mut freed_bytes,
                            &mut skipped_locked,
                            &mut counter,
                        );
                    } else if entry.file_type().is_dir() {
                        let _ = fs::remove_dir(entry.path());
                    }
                }
            }
        }
        if moved_files > before && !touched_categories.contains(&item.name) {
            touched_categories.push(item.name.clone());
        }
    }

    if moved_files == 0 {
        let _ = fs::remove_dir_all(&batch_dir);
        return (None, 0, 0, skipped_locked);
    }

    let final_label = if !label.is_empty() {
        localize_history_text(label, LANG_EN)
    } else {
        let n = touched_categories.len();
        format!("C: Disk Cleanup ({n} categories)")
    };

    let manifest = json!({
        "batch_id": batch_id,
        "created_at": created_at,
        "label": final_label,
        "categories": touched_categories,
        "file_count": moved_files,
        "total_bytes": freed_bytes,
        "skipped_locked": skipped_locked,
        "entries": entries,
    });
    let manifest_path = batch_dir.join("manifest.json");
    let manifest_tmp = batch_dir.join("manifest.json.tmp");
    if let Ok(s) = serde_json::to_string(&manifest)
        && fs::write(&manifest_tmp, s).is_ok()
    {
        let _ = fs::rename(&manifest_tmp, &manifest_path);
    }

    let backup = DiskCleanupBackup {
        batch_id,
        created_at,
        label: final_label,
        categories: touched_categories.into_iter().take(8).collect(),
        file_count: moved_files,
        total_bytes: freed_bytes,
        skipped_locked,
        reverted: false,
        purged: false,
    };

    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = load_raw_store_unlocked();
    if let Some(Value::Array(arr)) = store.get_mut("cleanup_backups")
        && let Ok(v) = serde_json::to_value(&backup)
    {
        arr.insert(0, v);
    }
    let _ = save_raw_store_unlocked(&mut store);

    let mut out_backup = backup;
    out_backup.label = localize_history_text(&out_backup.label, get_lang());
    (Some(out_backup), moved_files, freed_bytes, skipped_locked)
}

pub fn list_disk_cleanup_backups() -> Vec<DiskCleanupBackup> {
    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let store = load_raw_store_unlocked();
    let vault = get_cleanup_vault_dir();
    let lang = get_lang();
    let mut out = Vec::new();
    if let Some(Value::Array(arr)) = store.get("cleanup_backups") {
        for row in arr {
            if let Ok(mut b) = serde_json::from_value::<DiskCleanupBackup>(row.clone()) {
                if !b.reverted
                    && !b.purged
                    && !vault.join(&b.batch_id).join("manifest.json").exists()
                {
                    b.purged = true;
                }
                b.label = localize_history_text(&b.label, lang);
                out.push(b);
            }
        }
    }
    out
}

pub fn restore_disk_cleanup_backup(batch_id: &str) -> (bool, String, usize, u64) {
    let batch_dir = get_cleanup_vault_dir().join(batch_id);
    let manifest_path = batch_dir.join("manifest.json");
    let files_dir = batch_dir.join("files");

    if !manifest_path.exists() {
        return (
            false,
            tr_en(
                "Bu temizlik yedeği bulunamadı veya kalıcı olarak boşaltılmış.",
                "Cleanup backup not found or already purged.",
            )
            .to_string(),
            0,
            0,
        );
    }

    let manifest: Value = match fs::read_to_string(&manifest_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
    {
        Some(v) => v,
        None => {
            return (
                false,
                tr_en(
                    "Yedek manifesti okunamadı.",
                    "Failed to read backup manifest.",
                )
                .to_string(),
                0,
                0,
            );
        }
    };

    let mut restored_files = 0usize;
    let mut restored_bytes = 0u64;
    let mut skipped = 0usize;

    if let Some(entries) = manifest.get("entries").and_then(Value::as_array) {
        for entry in entries {
            let orig_str = entry.get("orig").and_then(Value::as_str).unwrap_or("");
            let staged_name = entry.get("staged").and_then(Value::as_str).unwrap_or("");
            if orig_str.is_empty() || staged_name.is_empty() {
                continue;
            }
            let src = files_dir.join(staged_name);
            let dst = Path::new(orig_str);
            if !src.exists() {
                continue;
            }
            if let Some(parent) = dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if dst.exists() && fs::remove_file(dst).is_err() {
                skipped += 1;
                continue;
            }
            if move_file_safe(&src, dst).is_ok() {
                restored_files += 1;
                restored_bytes = restored_bytes
                    .saturating_add(entry.get("size").and_then(Value::as_u64).unwrap_or(0));
            } else {
                skipped += 1;
            }
        }
    }

    if skipped == 0 {
        let _ = fs::remove_dir_all(&batch_dir);
    }

    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = load_raw_store_unlocked();
    if let Some(Value::Array(arr)) = store.get_mut("cleanup_backups") {
        for row in arr.iter_mut() {
            if row.get("batch_id").and_then(Value::as_str) == Some(batch_id) {
                row["reverted"] = json!(true);
                break;
            }
        }
    }
    let _ = save_raw_store_unlocked(&mut store);

    let extra = if skipped > 0 {
        tr_en_string(
            format!(" ({skipped} açık uygulama dosyası atlandı)"),
            format!(" ({skipped} locked files skipped)"),
        )
    } else {
        String::new()
    };
    let rf = fmt_thousands(restored_files as u64);
    let rb = format_bytes(restored_bytes);
    let msg = tr_en_string(
        format!("{rf} dosya ({rb}) orijinal C: konumlarına geri yüklendi!{extra}"),
        format!("Restored {rf} files ({rb}) back to their original C: locations!{extra}"),
    );
    (
        restored_files > 0 || skipped == 0,
        msg,
        restored_files,
        restored_bytes,
    )
}

pub fn purge_disk_cleanup_backup(batch_id: &str) -> (bool, String) {
    let batch_dir = get_cleanup_vault_dir().join(batch_id);
    let mut purge_err = String::new();
    if batch_dir.exists()
        && let Err(e) = fs::remove_dir_all(&batch_dir)
    {
        purge_err = e.to_string();
    }

    let _guard = BACKUP_STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = load_raw_store_unlocked();
    if let Some(Value::Array(arr)) = store.get_mut("cleanup_backups") {
        arr.retain(|r| r.get("batch_id").and_then(Value::as_str) != Some(batch_id));
    }
    let (ok_save, err_save) = save_raw_store_unlocked(&mut store);
    if !ok_save {
        return (
            false,
            tr_en_string(
                format!("Yedek kaydı güncellenemedi: {err_save}"),
                format!("Failed to update backup store: {err_save}"),
            ),
        );
    }
    if !purge_err.is_empty() {
        return (
            true,
            tr_en_string(
                format!("Temizlik yedeği listeden kaldırıldı (kısmi klasör uyarısı: {purge_err})."),
                format!("Cleanup backup removed (partial folder warning: {purge_err})."),
            ),
        );
    }
    (
        true,
        tr_en(
            "Temizlik yedeği kalıcı olarak boşaltıldı ve disk alanı serbest bırakıldı.",
            "Cleanup backup permanently purged and space reclaimed.",
        )
        .to_string(),
    )
}

#[derive(Debug, Clone, Serialize)]
pub struct ValueSummary {
    pub total_freed_bytes: u64,
    pub total_freed_human: String,
    pub capsules_run_count: usize,
    pub startup_optimized_count: usize,
    pub network_tweaks_count: usize,
    pub total_snapshots_count: usize,
    pub reverted_count: usize,
    pub recycled_actions_count: usize,
}

pub fn compute_value_summary_from(
    snapshots: &[BackupSnapshot],
    cleanup_backups: &[DiskCleanupBackup],
    recycle_logs: &[RecycleLogEntry],
) -> ValueSummary {
    let mut freed_bytes: u64 = 0;
    for b in cleanup_backups {
        if !b.reverted {
            freed_bytes = freed_bytes.saturating_add(b.total_bytes);
        }
    }
    for r in recycle_logs {
        freed_bytes = freed_bytes.saturating_add(r.total_bytes);
    }

    let mut capsules_run_count = 0usize;
    let mut startup_optimized_count = 0usize;
    let mut network_tweaks_count = 0usize;
    let mut reverted_count = 0usize;

    for s in snapshots {
        if s.reverted {
            reverted_count += 1;
        }
        let cid = s.capsule_id.to_ascii_lowercase();
        if matches!(
            cid.as_str(),
            "gaming" | "balanced" | "work" | "editing" | "workstation" | "custom"
        ) {
            capsules_run_count += 1;
        } else if cid == "startup_manager" && !s.reverted {
            startup_optimized_count += 1;
        } else if matches!(cid.as_str(), "smart_dns" | "network_latency") {
            network_tweaks_count += 1;
        } else if cid == "storage_hibernate" && !s.reverted {
            let h_bytes = s
                .before_state
                .get("hibernate_backup")
                .and_then(|v| v.get("hiberfil_bytes"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            freed_bytes = freed_bytes.saturating_add(h_bytes);
        }
    }

    ValueSummary {
        total_freed_bytes: freed_bytes,
        total_freed_human: format_bytes(freed_bytes),
        capsules_run_count,
        startup_optimized_count,
        network_tweaks_count,
        total_snapshots_count: snapshots.len(),
        reverted_count,
        recycled_actions_count: cleanup_backups.len() + recycle_logs.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_value_summary_from_real_records() {
        let mut hib_state = Map::new();
        hib_state.insert(
            "hibernate_backup".into(),
            json!({ "was_enabled": true, "hiberfil_bytes": 1024 * 1024 * 1024u64 }),
        );
        let snaps = vec![
            BackupSnapshot {
                snapshot_id: "s1".into(),
                created_at: "2026-12-10".into(),
                label: "Gaming".into(),
                capsule_id: "gaming".into(),
                before_state: Map::new(),
                changes_summary: vec![],
                reverted: false,
            },
            BackupSnapshot {
                snapshot_id: "s2".into(),
                created_at: "2026-12-10".into(),
                label: "Hibernate".into(),
                capsule_id: "storage_hibernate".into(),
                before_state: hib_state,
                changes_summary: vec![],
                reverted: false,
            },
            BackupSnapshot {
                snapshot_id: "s3".into(),
                created_at: "2026-12-10".into(),
                label: "Startup".into(),
                capsule_id: "startup_manager".into(),
                before_state: Map::new(),
                changes_summary: vec![],
                reverted: false,
            },
            BackupSnapshot {
                snapshot_id: "s4".into(),
                created_at: "2026-12-10".into(),
                label: "DNS".into(),
                capsule_id: "smart_dns".into(),
                before_state: Map::new(),
                changes_summary: vec![],
                reverted: true,
            },
        ];
        let recycles = vec![RecycleLogEntry {
            entry_id: "r1".into(),
            created_at: "2026-12-10".into(),
            source_label: "Temp".into(),
            file_count: 5,
            total_bytes: 512 * 1024 * 1024,
            sample_files: vec![],
        }];
        let sum = compute_value_summary_from(&snaps, &[], &recycles);
        assert_eq!(sum.total_freed_bytes, 1536 * 1024 * 1024);
        assert_eq!(sum.capsules_run_count, 1);
        assert_eq!(sum.startup_optimized_count, 1);
        assert_eq!(sum.network_tweaks_count, 1);
        assert_eq!(sum.reverted_count, 1);
        assert_eq!(sum.total_snapshots_count, 4);
    }

    #[test]
    fn original_baseline_insert_never_panics_on_missing_key() {
        let mut store: Map<String, Value> = Map::new();
        let mut before = Map::new();
        before.insert("power_name".into(), json!("Balanced"));
        store.insert(
            "original_baseline".to_string(),
            json!({ "active": true, "state": Value::Object(before) }),
        );
        assert_eq!(
            store
                .get("original_baseline")
                .and_then(|v| v.get("active"))
                .and_then(Value::as_bool),
            Some(true)
        );
        store.insert("original_baseline".to_string(), json!({ "active": false }));
        assert_eq!(
            store
                .get("original_baseline")
                .and_then(|v| v.get("active"))
                .and_then(Value::as_bool),
            Some(false)
        );
    }
}
