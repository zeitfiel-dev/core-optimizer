use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use chrono::Local;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sysinfo::{ProcessesToUpdate, System};

use crate::i18n::{tr_en, tr_en_string};
use crate::settings_store::{load_settings, save_settings};

const BROWSER_TARGETS: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "brave.exe",
    "opera.exe",
    "opera_gx.exe",
    "vivaldi.exe",
    "firefox.exe",
];

const HELPER_TARGETS: &[&str] = &[
    "steamwebhelper.exe",
    "epicwebhelper.exe",
    "epicgameslauncher.exe",
    "eadesktop.exe",
    "eabackgroundservice.exe",
    "upc.exe",
    "ubisoftconnect.exe",
    "battle.net.exe",
    "agent.exe",
    "galaxyclient.exe",
    "galaxyclient helper.exe",
    "overwolf.exe",
    "overwolfbrowser.exe",
    "onedrive.exe",
    "dropbox.exe",
    "googledrivefs.exe",
    "teams.exe",
    "ms-teams.exe",
    "widgets.exe",
    "widgetservice.exe",
    "phoneexperiencehost.exe",
    "yourphone.exe",
    "adobeipcbroker.exe",
    "creative cloud.exe",
    "ccxprocess.exe",
    "coresync.exe",
    "googleupdate.exe",
    "microsoftedgeupdate.exe",
    "spotify.exe",
    "searchapp.exe",
    "searchhost.exe",
];

/// Hard-protected prefixes/names: games, anti-cheat, audio/voice, streaming, and core Windows.
const PROTECTED_PREFIXES: &[&str] = &[
    "coreoptimizer",
    "discord",
    "obs64",
    "obs32",
    "streamlabs",
    "nvidia broadcast",
    "steelseries",
    "voicemeeter",
    "krisp",
    "teamspeak",
    "audiodg",
    "valorant",
    "vgc",
    "vgtray",
    "riotclient",
    "cs2",
    "dota2",
    "league of legends",
    "easyanticheat",
    "battleye",
    "beservice",
    "faceit",
    "msmpeng",
    "antigravity",
    "dwm",
    "explorer",
    "svchost",
    "csrss",
    "lsass",
    "services",
    "winlogon",
    "wininit",
    "smss",
    "lsaiso",
    "registry",
    "ntoskrnl",
    "memcompression",
    "fontdrvhost",
    "sihost",
    "ctfmon",
    "tiworker",
    "trustedinstaller",
    "mpcmdrun",
    "nissrv",
    "securityhealth",
    "searchindexer",
    "system",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThrottledProcRecord {
    pub pid: u32,
    pub name: String,
    pub group: String,
    pub orig_priority: u32,
    pub ram_mb: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct EcoQosGroupSummary {
    pub name: String,
    pub count: usize,
    pub ram_mb: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct EcoQosStatus {
    pub enabled: bool,
    pub include_browsers: bool,
    pub active: bool,
    pub capsule_id: String,
    pub applied_at: String,
    pub throttled_count: usize,
    pub candidate_count: usize,
    pub total_ram_mb: f64,
    pub groups: Vec<EcoQosGroupSummary>,
    pub protected_note: String,
}

struct EcoQosRuntime {
    enabled: bool,
    include_browsers: bool,
    active: bool,
    capsule_id: String,
    applied_at: String,
    records: Vec<ThrottledProcRecord>,
}

static ECOQOS_STATE: OnceLock<Mutex<EcoQosRuntime>> = OnceLock::new();

fn runtime_lock() -> &'static Mutex<EcoQosRuntime> {
    ECOQOS_STATE.get_or_init(|| {
        let saved = load_settings();
        let enabled = saved
            .get("ecoqos_enabled")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let include_browsers = saved
            .get("ecoqos_include_browsers")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        Mutex::new(EcoQosRuntime {
            enabled,
            include_browsers,
            active: false,
            capsule_id: String::new(),
            applied_at: String::new(),
            records: Vec::new(),
        })
    })
}

pub fn is_process_currently_throttled(proc_name: &str) -> bool {
    let low = proc_name.trim().to_ascii_lowercase();
    if low.is_empty() {
        return false;
    }
    runtime_lock()
        .lock()
        .map(|g| {
            g.active
                && g.records
                    .iter()
                    .any(|r| r.name.eq_ignore_ascii_case(&low))
        })
        .unwrap_or(false)
}

pub fn is_protected_process(proc_name: &str, trigger_app: &str) -> bool {
    let low = proc_name.trim().to_ascii_lowercase();
    if low.is_empty() {
        return true;
    }
    let trig = trigger_app.trim().to_ascii_lowercase();
    if !trig.is_empty() && low == trig {
        return true;
    }
    PROTECTED_PREFIXES.iter().any(|p| low.starts_with(p))
}

pub fn classify_ecoqos_candidate(
    proc_name: &str,
    include_browsers: bool,
    trigger_app: &str,
) -> Option<&'static str> {
    if is_protected_process(proc_name, trigger_app) {
        return None;
    }
    let low = proc_name.trim().to_ascii_lowercase();
    if include_browsers && BROWSER_TARGETS.contains(&low.as_str()) {
        return Some("browser");
    }
    if HELPER_TARGETS.contains(&low.as_str()) {
        return Some("helper");
    }
    None
}

#[cfg(windows)]
fn apply_ecoqos_to_pid(pid: u32) -> Option<u32> {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        BELOW_NORMAL_PRIORITY_CLASS, GetPriorityClass, NORMAL_PRIORITY_CLASS, OpenProcess,
        PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        PROCESS_POWER_THROTTLING_STATE, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_INFORMATION,
        ProcessPowerThrottling, SetPriorityClass, SetProcessInformation,
    };

    // SAFETY: Standard Win32 process handle lifecycle with explicit CloseHandle.
    unsafe {
        let handle = OpenProcess(
            PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION,
            0,
            pid,
        );
        if handle.is_null() {
            return None;
        }
        let orig_prio = GetPriorityClass(handle);
        let saved_prio = if orig_prio == 0 {
            NORMAL_PRIORITY_CLASS
        } else {
            orig_prio
        };

        let p_ok = SetPriorityClass(handle, BELOW_NORMAL_PRIORITY_CLASS) != 0;
        let throttling = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
            StateMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        };
        let q_ok = SetProcessInformation(
            handle,
            ProcessPowerThrottling,
            (&throttling as *const PROCESS_POWER_THROTTLING_STATE).cast::<c_void>(),
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        ) != 0;

        let _ = CloseHandle(handle);
        if p_ok || q_ok { Some(saved_prio) } else { None }
    }
}

#[cfg(not(windows))]
fn apply_ecoqos_to_pid(_pid: u32) -> Option<u32> {
    None
}

#[cfg(windows)]
fn revert_ecoqos_for_pid(pid: u32, orig_priority: u32) -> bool {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        NORMAL_PRIORITY_CLASS, OpenProcess, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE,
        PROCESS_SET_INFORMATION, ProcessPowerThrottling, SetPriorityClass, SetProcessInformation,
    };

    // SAFETY: Standard Win32 process handle lifecycle with explicit CloseHandle.
    unsafe {
        let handle = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let restore_prio = if orig_priority == 0 {
            NORMAL_PRIORITY_CLASS
        } else {
            orig_priority
        };
        let p_ok = SetPriorityClass(handle, restore_prio) != 0;
        let throttling = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
            StateMask: 0,
        };
        let q_ok = SetProcessInformation(
            handle,
            ProcessPowerThrottling,
            (&throttling as *const PROCESS_POWER_THROTTLING_STATE).cast::<c_void>(),
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        ) != 0;

        let _ = CloseHandle(handle);
        p_ok || q_ok
    }
}

#[cfg(not(windows))]
fn revert_ecoqos_for_pid(_pid: u32, _orig_priority: u32) -> bool {
    false
}

fn summarize_groups(records: &[ThrottledProcRecord]) -> (Vec<EcoQosGroupSummary>, f64) {
    let mut map: BTreeMap<String, (usize, f64)> = BTreeMap::new();
    let mut total_mb = 0.0;
    for r in records {
        total_mb += r.ram_mb;
        let entry = map.entry(r.name.clone()).or_insert((0, 0.0));
        entry.0 += 1;
        entry.1 += r.ram_mb;
    }
    let mut groups: Vec<EcoQosGroupSummary> = map
        .into_iter()
        .map(|(name, (count, ram_mb))| EcoQosGroupSummary {
            name,
            count,
            ram_mb: (ram_mb * 10.0).round() / 10.0,
        })
        .collect();
    groups.sort_by(|a, b| b.ram_mb.total_cmp(&a.ram_mb));
    (groups, (total_mb * 10.0).round() / 10.0)
}

fn count_current_candidates(include_browsers: bool) -> usize {
    let my_pid = std::process::id();
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys.processes()
        .iter()
        .filter(|(pid, proc_info)| {
            pid.as_u32() != my_pid
                && classify_ecoqos_candidate(
                    &proc_info.name().to_string_lossy(),
                    include_browsers,
                    "",
                )
                .is_some()
        })
        .count()
}

pub fn is_ecoqos_enabled() -> bool {
    runtime_lock().lock().map(|g| g.enabled).unwrap_or(true)
}

pub fn get_ecoqos_status(scan_candidates: bool) -> EcoQosStatus {
    let (enabled, include_browsers, active, capsule_id, applied_at, records) = {
        let g = runtime_lock().lock().unwrap_or_else(|e| e.into_inner());
        (
            g.enabled,
            g.include_browsers,
            g.active,
            g.capsule_id.clone(),
            g.applied_at.clone(),
            g.records.clone(),
        )
    };
    let (groups, total_ram_mb) = summarize_groups(&records);
    let candidate_count = if scan_candidates {
        count_current_candidates(include_browsers)
    } else {
        records.len()
    };
    EcoQosStatus {
        enabled,
        include_browsers,
        active,
        capsule_id,
        applied_at,
        throttled_count: records.len(),
        candidate_count,
        total_ram_mb,
        groups,
        protected_note: tr_en(
            "Oyunlar, Anti-Cheat (Vanguard/EAC/VAC) ve Discord/OBS otomatik korunur.",
            "Games, Anti-Cheat (Vanguard/EAC/VAC), and Discord/OBS are always protected.",
        )
        .to_string(),
    }
}

pub fn update_ecoqos_config(enabled: Option<bool>, include_browsers: Option<bool>) -> EcoQosStatus {
    let mut patch = Map::new();
    {
        let mut g = runtime_lock().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(en) = enabled {
            g.enabled = en;
            patch.insert("ecoqos_enabled".into(), json!(en));
        }
        if let Some(inc) = include_browsers {
            g.include_browsers = inc;
            patch.insert("ecoqos_include_browsers".into(), json!(inc));
        }
    }
    if !patch.is_empty() {
        save_settings(patch);
    }
    get_ecoqos_status(true)
}

/// Applies Windows EcoQoS (Efficiency Mode) + BelowNormal priority to safe background helpers/browsers.
/// Returns `(records, human_summary_line)`.
pub fn apply_ecoqos_for_capsule(
    capsule_id: &str,
    trigger_app: &str,
) -> (Vec<ThrottledProcRecord>, String) {
    let include_browsers = runtime_lock()
        .lock()
        .map(|g| g.include_browsers)
        .unwrap_or(true);

    let my_pid = std::process::id();
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);

    let mut applied = Vec::new();
    for (pid, proc_info) in sys.processes() {
        let pid_u32 = pid.as_u32();
        if pid_u32 == my_pid {
            continue;
        }
        let pname = proc_info.name().to_string_lossy().to_string();
        let Some(group) = classify_ecoqos_candidate(&pname, include_browsers, trigger_app) else {
            continue;
        };
        if let Some(orig_prio) = apply_ecoqos_to_pid(pid_u32) {
            applied.push(ThrottledProcRecord {
                pid: pid_u32,
                name: pname,
                group: group.to_string(),
                orig_priority: orig_prio,
                ram_mb: (proc_info.memory() as f64 / (1024.0 * 1024.0) * 10.0).round() / 10.0,
            });
        }
    }

    let now_str = Local::now().format("%H:%M:%S").to_string();
    {
        let mut g = runtime_lock().lock().unwrap_or_else(|e| e.into_inner());
        for rec in &applied {
            if !g.records.iter().any(|r| r.pid == rec.pid) {
                g.records.push(rec.clone());
            }
        }
        g.active = !g.records.is_empty();
        if g.capsule_id.is_empty() || capsule_id != "manual" {
            g.capsule_id = capsule_id.to_string();
        }
        g.applied_at = now_str;
    }

    let (groups, _) = summarize_groups(&applied);
    let top_names = groups
        .iter()
        .take(3)
        .map(|g| g.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    let summary = if applied.is_empty() {
        tr_en(
            "Otomatik EcoQoS → Frenlenecek arka plan süreci bulunmadı (sistem zaten sakin)",
            "Auto EcoQoS → No background helper processes needed throttling",
        )
        .to_string()
    } else {
        tr_en_string(
            format!(
                "Otomatik EcoQoS → {} arka plan süreci Verimlilik Moduna alındı ({} • oyun/ses korundu)",
                applied.len(),
                top_names
            ),
            format!(
                "Auto EcoQoS → Placed {} background process(es) in Efficiency Mode ({} • games/audio protected)",
                applied.len(),
                top_names
            ),
        )
    };
    (applied, summary)
}

/// Applies Windows EcoQoS (Efficiency Mode) + BelowNormal priority to a single named process
/// (all running PIDs), strictly refusing protected Windows, anti-cheat, audio, and game processes.
/// Returns `(throttled_pid_count, was_protected, localized_message)`.
pub fn apply_ecoqos_to_process_name(proc_name: &str) -> (usize, bool, String) {
    let clean = proc_name.trim();
    if clean.is_empty() {
        return (
            0,
            true,
            tr_en("Geçersiz işlem adı.", "Invalid process name.").to_string(),
        );
    }
    let is_game = crate::capsules::match_process_to_capsule(clean, &[])
        == Some(crate::capsules::CAPSULE_GAMING);
    if is_protected_process(clean, "") || is_game {
        return (
            0,
            true,
            tr_en_string(
                format!("{clean} korumalı bir oyun veya sistem işlemidir; güvenliğiniz için kısıtlanmadı."),
                format!("{clean} is a protected game or system process and was not throttled."),
            ),
        );
    }

    let target_low = clean.to_ascii_lowercase();
    let my_pid = std::process::id();
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);

    let mut applied = Vec::new();
    for (pid, proc_info) in sys.processes() {
        let pid_u32 = pid.as_u32();
        if pid_u32 <= 4 || pid_u32 == my_pid {
            continue;
        }
        let pname = proc_info.name().to_string_lossy().to_string();
        if pname.to_ascii_lowercase() != target_low {
            continue;
        }
        if let Some(orig_prio) = apply_ecoqos_to_pid(pid_u32) {
            applied.push(ThrottledProcRecord {
                pid: pid_u32,
                name: pname,
                group: "targeted".to_string(),
                orig_priority: orig_prio,
                ram_mb: (proc_info.memory() as f64 / (1024.0 * 1024.0) * 10.0).round() / 10.0,
            });
        }
    }

    if !applied.is_empty() {
        let now_str = Local::now().format("%H:%M:%S").to_string();
        let mut g = runtime_lock().lock().unwrap_or_else(|e| e.into_inner());
        for rec in &applied {
            if !g.records.iter().any(|r| r.pid == rec.pid) {
                g.records.push(rec.clone());
            }
        }
        g.active = true;
        if g.capsule_id.is_empty() {
            g.capsule_id = "anomaly_fix".to_string();
        }
        g.applied_at = now_str;
    }

    let cnt = applied.len();
    let msg = if cnt > 0 {
        tr_en_string(
            format!("{clean} ({cnt} örnek) Verimlilik Moduna alındı — tek tıkla geri alınabilir."),
            format!("Placed {clean} ({cnt} instance(s)) in Efficiency Mode — 1-click reversible."),
        )
    } else {
        tr_en_string(
            format!("{clean} şu anda çalışmıyor veya yönetici izni gerektiriyor."),
            format!("{clean} is no longer running or requires administrator privileges."),
        )
    };
    (cnt, false, msg)
}

pub fn serialize_ecoqos_backup(records: &[ThrottledProcRecord]) -> Value {
    json!({
        "count": records.len(),
        "records": records,
    })
}

pub fn revert_ecoqos_from_backup(backup_obj: Option<&Map<String, Value>>) -> (usize, String) {
    let mut to_revert: Vec<ThrottledProcRecord> = Vec::new();
    if let Some(obj) = backup_obj
        && let Some(Value::Array(arr)) = obj.get("records")
    {
        for row in arr {
            if let Ok(rec) = serde_json::from_value::<ThrottledProcRecord>(row.clone()) {
                to_revert.push(rec);
            }
        }
    }

    if to_revert.is_empty() {
        let g = runtime_lock().lock().unwrap_or_else(|e| e.into_inner());
        to_revert = g.records.clone();
    }

    let mut restored = 0usize;
    for rec in &to_revert {
        if revert_ecoqos_for_pid(rec.pid, rec.orig_priority) {
            restored += 1;
        }
    }

    {
        let mut g = runtime_lock().lock().unwrap_or_else(|e| e.into_inner());
        g.active = false;
        g.capsule_id.clear();
        g.applied_at.clear();
        g.records.clear();
    }

    let msg = if restored > 0 {
        tr_en_string(
            format!("EcoQoS geri alındı — {restored} süreç normal önceliğine döndürüldü."),
            format!("EcoQoS reverted — restored {restored} process(es) to normal priority."),
        )
    } else {
        tr_en(
            "EcoQoS durumu temizlendi (önceden frenlenen süreçler kapandı veya normalde).",
            "EcoQoS state cleared (previously throttled processes exited or already normal).",
        )
        .to_string()
    };
    (restored, msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protects_games_anticheat_and_audio_apps() {
        assert!(classify_ecoqos_candidate("VALORANT-Win64-Shipping.exe", true, "").is_none());
        assert!(classify_ecoqos_candidate("vgc.exe", true, "").is_none());
        assert!(classify_ecoqos_candidate("Discord.exe", true, "").is_none());
        assert!(classify_ecoqos_candidate("obs64.exe", true, "").is_none());
        assert!(classify_ecoqos_candidate("CoreOptimizer.exe", true, "").is_none());
        assert!(classify_ecoqos_candidate("chrome.exe", true, "chrome.exe").is_none());
    }

    #[test]
    fn classifies_background_browsers_and_helpers() {
        assert_eq!(
            classify_ecoqos_candidate("chrome.exe", true, ""),
            Some("browser")
        );
        assert_eq!(classify_ecoqos_candidate("chrome.exe", false, ""), None);
        assert_eq!(
            classify_ecoqos_candidate("steamwebhelper.exe", false, ""),
            Some("helper")
        );
        assert_eq!(
            classify_ecoqos_candidate("OneDrive.exe", true, ""),
            Some("helper")
        );
    }

    #[test]
    fn targeted_throttle_refuses_games_and_core_system() {
        for name in ["cs2.exe", "r5apex.exe", "MsMpEng.exe", "TiWorker.exe", "TrustedInstaller.exe", "svchost.exe"] {
            let (cnt, prot, _) = apply_ecoqos_to_process_name(name);
            assert_eq!(cnt, 0, "expected 0 throttled for {name}");
            assert!(prot, "expected protected=true for {name}");
        }
    }
}
