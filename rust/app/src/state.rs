use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use chrono::Local;
use rand::Rng;
use serde_json::{Map, Value, json};

use crate::ai_optimizer::{AIAnalysisSnapshot, PROFILE_GAMING, normalize_profile_key};
use crate::backup_manager::{list_backup_snapshots, list_disk_cleanup_backups, list_recycle_logs};
use crate::capsules::{
    AutoCapsuleWatcher, CAPSULE_BALANCED, CAPSULE_EDITING, CAPSULE_GAMING, CAPSULE_WORKSTATION,
    analyze_duplicate_safety, build_quick_health_categories,
};
use crate::i18n::{LANG_TR, fmt_thousands, set_lang, tr_en, tr_en_string};
use crate::scanner::{
    DiskCleanupItem, DriverScanReport, ScanResult, SystemIntegrityReport, SystemSpecs,
    format_bytes, get_available_drives, get_live_system_metrics, get_system_specs,
    get_top_ram_processes, run_real_system_scan, scan_c_drive_cleanup_items,
};
use crate::sensors::read_thermal_snapshot;
use crate::settings_store::{load_settings, save_settings};

pub fn fan_curve_points(profile: &str) -> Vec<[f64; 2]> {
    match profile {
        "Sessiz" => vec![
            [30.0, 18.0],
            [50.0, 28.0],
            [65.0, 45.0],
            [80.0, 72.0],
            [90.0, 92.0],
        ],
        "Performans" => vec![
            [30.0, 38.0],
            [45.0, 52.0],
            [60.0, 72.0],
            [72.0, 90.0],
            [84.0, 100.0],
        ],
        "Turbo" => vec![
            [30.0, 58.0],
            [45.0, 74.0],
            [60.0, 90.0],
            [72.0, 100.0],
            [85.0, 100.0],
        ],
        _ => vec![
            [30.0, 25.0],
            [48.0, 38.0],
            [62.0, 58.0],
            [75.0, 80.0],
            [88.0, 100.0],
        ],
    }
}

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<Mutex<CoreOptimizerInner>>,
    pub session_token: Arc<String>,
    pub auto_capsule: Arc<AutoCapsuleWatcher>,
    pub window_actions: Arc<Mutex<Option<WindowActionCallbacks>>>,
}

#[derive(Clone)]
pub struct WindowActionCallbacks {
    pub minimize: Arc<dyn Fn() + Send + Sync>,
    pub hide_to_tray: Arc<dyn Fn() + Send + Sync>,
    pub confirm_exit: Arc<dyn Fn() + Send + Sync>,
}

pub struct CoreOptimizerInner {
    pub active_capsule_id: String,
    pub custom_apps: Vec<String>,
    pub ai_profile: String,
    pub fan_profile: String,
    pub guard_enabled: bool,

    pub system_specs: Option<SystemSpecs>,
    pub scan_result: Option<ScanResult>,
    pub is_scanning: bool,
    pub scan_pct: i64,
    pub scan_msg: String,
    pub scan_path: String,
    pub scan_status: String,

    pub c_cleanup_items: Vec<DiskCleanupItem>,
    pub dismissed_dup_ids: BTreeSet<String>,
    pub recycled_download_ids: BTreeSet<String>,
    pub applied_finding_ids: BTreeSet<String>,
    pub completed_goal_ids: BTreeSet<String>,
    pub applied_opt_ids: BTreeSet<String>,

    pub integrity_report: Option<SystemIntegrityReport>,
    pub driver_report: Option<DriverScanReport>,
    pub ai_snapshot: Option<AIAnalysisSnapshot>,

    pub anomalies: Vec<Value>,
    pub prev_gpu_temp: Option<f64>,
    pub prev_gpu_power: Option<f64>,

    pub last_heartbeat: Instant,
    pub shutdown_requested: bool,
}

impl AppState {
    pub fn new(session_token: String, load_specs_bg: bool) -> Self {
        let saved = load_settings();
        let lang = saved
            .get("language")
            .and_then(Value::as_str)
            .unwrap_or(LANG_TR);
        set_lang(lang);

        let str_vec = |key: &str| -> Vec<String> {
            saved
                .get(key)
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default()
        };

        let inner = CoreOptimizerInner {
            active_capsule_id: saved
                .get("active_capsule")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            custom_apps: str_vec("custom_capsule_apps"),
            ai_profile: normalize_profile_key(
                saved
                    .get("ai_profile")
                    .and_then(Value::as_str)
                    .unwrap_or(PROFILE_GAMING),
            ),
            fan_profile: saved
                .get("fan_profile")
                .and_then(Value::as_str)
                .unwrap_or("Otomatik")
                .to_string(),
            guard_enabled: saved
                .get("anomaly_guard_enabled")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            system_specs: None,
            scan_result: None,
            is_scanning: false,
            scan_pct: 0,
            scan_msg: String::new(),
            scan_path: String::new(),
            scan_status: String::new(),
            c_cleanup_items: Vec::new(),
            dismissed_dup_ids: BTreeSet::new(),
            recycled_download_ids: BTreeSet::new(),
            applied_finding_ids: str_vec("applied_finding_ids").into_iter().collect(),
            completed_goal_ids: str_vec("completed_goal_ids").into_iter().collect(),
            applied_opt_ids: str_vec("applied_opt_ids").into_iter().collect(),
            integrity_report: None,
            driver_report: None,
            ai_snapshot: None,
            anomalies: Vec::new(),
            prev_gpu_temp: None,
            prev_gpu_power: None,
            last_heartbeat: Instant::now(),
            shutdown_requested: false,
        };

        let state = Self {
            inner: Arc::new(Mutex::new(inner)),
            session_token: Arc::new(session_token),
            auto_capsule: Arc::new(AutoCapsuleWatcher::new()),
            window_actions: Arc::new(Mutex::new(None)),
        };

        if load_specs_bg {
            let inner_bg = state.inner.clone();
            std::thread::spawn(move || {
                let specs = get_system_specs();
                if let Ok(mut guard) = inner_bg.lock() {
                    guard.system_specs = Some(specs);
                }
            });
        }
        state
    }

    pub fn touch(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.last_heartbeat = Instant::now();
        }
    }

    pub fn persist_fixes_state(&self) {
        let payload = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let mut m = Map::new();
            m.insert(
                "applied_finding_ids".into(),
                json!(g.applied_finding_ids.iter().collect::<Vec<_>>()),
            );
            m.insert(
                "completed_goal_ids".into(),
                json!(g.completed_goal_ids.iter().collect::<Vec<_>>()),
            );
            m.insert(
                "applied_opt_ids".into(),
                json!(g.applied_opt_ids.iter().collect::<Vec<_>>()),
            );
            m.insert("active_capsule".into(), json!(g.active_capsule_id));
            m.insert("fan_profile".into(), json!(g.fan_profile));
            m.insert("ai_profile".into(), json!(g.ai_profile));
            m.insert("anomaly_guard_enabled".into(), json!(g.guard_enabled));
            m
        };
        save_settings(payload);
    }

    pub fn start_scan(&self) -> bool {
        {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if g.is_scanning {
                return false;
            }
            g.is_scanning = true;
            g.scan_pct = 4;
            g.scan_msg = tr_en(
                "Akıllı sistem taraması başlatılıyor...",
                "Starting smart system scan...",
            )
            .into();
            g.scan_path = r"C:\".into();
            g.scan_status = tr_en("Taranıyor...", "Scanning...").into();
            g.dismissed_dup_ids.clear();
            g.recycled_download_ids.clear();
        }

        let inner_bg = self.inner.clone();
        std::thread::spawn(move || {
            let inner_cb = inner_bg.clone();
            let res = run_real_system_scan(move |pct, msg, status| {
                let (title, path) = msg.split_once("||").unwrap_or((msg, ""));
                if let Ok(mut g) = inner_cb.lock() {
                    g.scan_pct = pct.clamp(0, 99);
                    g.scan_msg = title.trim().to_string();
                    g.scan_path = path.trim().to_string();
                    g.scan_status = status.to_string();
                }
            });
            let c_items = scan_c_drive_cleanup_items();
            if let Ok(mut g) = inner_bg.lock() {
                g.scan_result = Some(res);
                g.c_cleanup_items = c_items;
                g.scan_pct = 100;
                g.scan_msg = tr_en(
                    "Gerçek sistem taraması tamamlandı.",
                    "Real-time system scan complete.",
                )
                .into();
                g.scan_status = tr_en("Tamamlandı", "Completed").into();
                g.is_scanning = false;
            }
        });
        true
    }

    pub fn start_background_monitors(&self) {
        let state_wd = self.clone();
        std::thread::spawn(move || {
            let mut proc_sys = sysinfo::System::new();
            let mut high_cpu_streak = 0u32;

            // Warm up CPU/RAM baseline and initial GPU thermal reading immediately
            let (init_cpu, _, _, _, _, init_ram) = crate::scanner::read_live_cpu_ram();
            let mut prev_cpu = init_cpu;
            let mut prev_ram = init_ram;
            {
                let th0 = read_thermal_snapshot(false);
                if let Ok(mut g) = state_wd.inner.lock() {
                    g.prev_gpu_temp = th0.gpu_temp_c;
                    g.prev_gpu_power = th0.gpu_power_w;
                }
            }

            let mut tick = 0u64;
            let mut last_alert: HashMap<&'static str, Instant> = HashMap::new();

            loop {
                std::thread::sleep(std::time::Duration::from_millis(2500));
                if state_wd
                    .inner
                    .lock()
                    .map(|g| g.shutdown_requested)
                    .unwrap_or(true)
                {
                    break;
                }
                tick += 1;
                let (cpu, _, _, _, _, ram) = crate::scanner::read_live_cpu_ram();

                if tick % 4 == 1 {
                    let th = read_thermal_snapshot(false);
                    if let Ok(mut g) = state_wd.inner.lock() {
                        g.prev_gpu_temp = th.gpu_temp_c;
                        g.prev_gpu_power = th.gpu_power_w;
                    }
                }

                let guard_on = state_wd
                    .inner
                    .lock()
                    .map(|g| g.guard_enabled)
                    .unwrap_or(false);
                if guard_on {
                    let now = Instant::now();
                    let cooled = |k: &'static str, map: &HashMap<&'static str, Instant>| {
                        map.get(k)
                            .map(|t| now.duration_since(*t).as_secs() >= 90)
                            .unwrap_or(true)
                    };

                    if cpu >= 92.0 {
                        high_cpu_streak += 1;
                    } else {
                        high_cpu_streak = 0;
                    }
                    if (high_cpu_streak >= 2 || (cpu - prev_cpu >= 48.0 && cpu >= 86.0))
                        && cooled("cpu_spike", &last_alert)
                    {
                        last_alert.insert("cpu_spike", now);
                        state_wd.push_anomaly(
                            "cpu_spike",
                            "critical",
                            tr_en(
                                "Ani CPU Kasma / Yük Sıçraması!",
                                "Sudden CPU Lag / Load Spike!",
                            ),
                            &tr_en_string(
                                format!("İşlemci kullanımı %{cpu:.0} seviyesine yükseldi."),
                                format!("CPU usage spiked to {cpu:.0}%."),
                            ),
                            &format!("CPU %{cpu:.0}"),
                            "open_health_modal",
                        );
                    }

                    if (ram >= 88.0 || (ram - prev_ram >= 14.0 && ram >= 80.0))
                        && cooled("ram_pressure", &last_alert)
                    {
                        last_alert.insert("ram_pressure", now);
                        let sev = if ram >= 93.0 { "critical" } else { "warn" };
                        state_wd.push_anomaly(
                            "ram_pressure",
                            sev,
                            tr_en(
                                "Yüksek RAM Baskısı / Ani Bellek Artışı",
                                "High RAM Pressure / Memory Surge",
                            ),
                            &tr_en_string(
                                format!("RAM kullanımı %{ram:.0} düzeyinde."),
                                format!("RAM usage reached {ram:.0}%."),
                            ),
                            &format!("RAM %{ram:.0}"),
                            "open_health_modal",
                        );
                    }
                }

                if tick.is_multiple_of(4) {
                    // Auto-capsule process detection & auto-revert heartbeat (every 10s)
                    let custom_apps = state_wd
                        .inner
                        .lock()
                        .map(|g| g.custom_apps.clone())
                        .unwrap_or_default();
                    let status = state_wd.auto_capsule.get_status();

                    if !status.active_snapshot_id.is_empty() && !status.trigger_app.is_empty() {
                        proc_sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
                        let target_low = status.trigger_app.to_ascii_lowercase();
                        let still_running = proc_sys
                            .processes()
                            .values()
                            .any(|p| p.name().to_string_lossy().to_ascii_lowercase() == target_low);
                        if still_running {
                            state_wd.auto_capsule.mark_trigger_running();
                        } else if let Some((_, app_name, cap_id)) =
                            state_wd.auto_capsule.check_revert_delay_elapsed()
                        {
                            let (ok, _msg) = state_wd.auto_capsule.revert_active_now();
                            if ok {
                                if let Ok(mut g) = state_wd.inner.lock()
                                    && g.active_capsule_id == cap_id
                                {
                                    g.active_capsule_id.clear();
                                }
                                state_wd.persist_fixes_state();
                                state_wd.push_anomaly(
                                    "auto_capsule_reverted",
                                    "info",
                                    &tr_en_string(
                                        format!("{app_name} kapandı — Önceki Ayarlara Dönüldü"),
                                        format!("{app_name} closed — Previous Settings Restored"),
                                    ),
                                    tr_en(
                                        "Otomatik kapsül yedeği güvenle geri yüklendi.",
                                        "Auto-capsule snapshot was safely restored.",
                                    ),
                                    &app_name,
                                    "nav:backups",
                                );
                            }
                        }
                    } else if status.enabled
                        && !status.manual_override
                        && state_wd.auto_capsule.cooldown_ready()
                    {
                        proc_sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
                        for p in proc_sys.processes().values() {
                            let pname = p.name().to_string_lossy().to_string();
                            if let Some(cid) =
                                crate::capsules::match_process_to_capsule(&pname, &custom_apps)
                            {
                                if status.mode == "auto" {
                                    let res = crate::capsules::run_capsule(
                                        cid,
                                        None,
                                        Some(&custom_apps),
                                        &pname,
                                        true,
                                    );
                                    if !res.snapshot.snapshot_id.is_empty() {
                                        state_wd.auto_capsule.record_auto_trigger(
                                            &res.snapshot.snapshot_id,
                                            &pname,
                                            cid,
                                        );
                                        if let Ok(mut g) = state_wd.inner.lock() {
                                            g.active_capsule_id = cid.to_string();
                                        }
                                        state_wd.persist_fixes_state();
                                        state_wd.push_anomaly(
                                            "auto_capsule_applied",
                                            "info",
                                            &tr_en_string(
                                                format!("{pname} algılandı — Otomatik Kapsül Aktif"),
                                                format!("Detected {pname} — Auto Capsule Active"),
                                            ),
                                            &tr_en_string(
                                                format!("'{cid}' kapsülü otomatik başlatıldı (uygulama kapanınca geri alınır)."),
                                                format!("'{cid}' capsule launched automatically (reverts when app exits)."),
                                            ),
                                            &pname,
                                            "nav:backups",
                                        );
                                    }
                                } else {
                                    let now = Instant::now();
                                    let cooled = last_alert
                                        .get("auto_cap")
                                        .map(|t| {
                                            now.duration_since(*t).as_secs()
                                                >= status.cooldown_sec.max(180) as u64
                                        })
                                        .unwrap_or(true);
                                    if cooled {
                                        last_alert.insert("auto_cap", now);
                                        state_wd.push_anomaly(
                                            "auto_capsule_suggest",
                                            "warn",
                                            &tr_en_string(
                                                format!("{pname} algılandı — Kapsül Önerisi"),
                                                format!("Detected {pname} — Capsule Suggestion"),
                                            ),
                                            &tr_en_string(
                                                format!("{pname} çalışıyor. '{cid}' kapsülünü tek tıkla başlatabilirsin."),
                                                format!("{pname} is running. Start the '{cid}' capsule in one click."),
                                            ),
                                            &pname,
                                            &format!("run_capsule:{cid}"),
                                        );
                                    }
                                }
                                break;
                            }
                        }
                    }
                }

                prev_cpu = cpu;
                prev_ram = ram;
            }
        });
    }

    pub fn push_anomaly(
        &self,
        kind: &str,
        severity: &str,
        title: &str,
        message: &str,
        metric_badge: &str,
        action_hint: &str,
    ) -> Value {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let now_sec = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        let rnd: u32 = rand::thread_rng().gen_range(0..0x100_0000);
        let alert = json!({
            "alert_id": format!("al_{now_ms}_{rnd:06x}"),
            "timestamp": Local::now().format("%H:%M:%S").to_string(),
            "created_ts": now_sec,
            "kind": kind,
            "severity": severity,
            "title": title,
            "message": message,
            "metric_badge": metric_badge,
            "action_hint": action_hint,
            "os_notified": false,
        });
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.anomalies.insert(0, alert.clone());
        g.anomalies.truncate(20);
        alert
    }

    pub fn serialize_anomalies(&self) -> Vec<Value> {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.anomalies.iter().take(10).cloned().collect()
    }

    pub fn dismiss_anomaly(&self, alert_id: &str) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if alert_id.is_empty() {
            g.anomalies.clear();
        } else {
            g.anomalies
                .retain(|a| a.get("alert_id").and_then(Value::as_str) != Some(alert_id));
        }
    }

    pub fn serialize_cleanup_items(&self) -> Vec<Value> {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.c_cleanup_items
            .iter()
            .map(|it| {
                json!({
                    "item_id": it.item_id,
                    "category": it.category,
                    "name": it.name,
                    "description": it.description,
                    "path": it.path,
                    "total_bytes": it.total_bytes,
                    "size_human": format_bytes(it.total_bytes),
                    "file_count": it.file_count,
                    "is_cookie": it.is_cookie,
                    "default_selected": it.default_selected,
                })
            })
            .collect()
    }

    pub fn serialize_backups(&self) -> Value {
        let raw_snaps = list_backup_snapshots();
        let raw_cleanups = list_disk_cleanup_backups();
        let raw_recycles = list_recycle_logs();
        let value_summary = crate::backup_manager::compute_value_summary_from(
            &raw_snaps,
            &raw_cleanups,
            &raw_recycles,
        );
        let snapshots: Vec<Value> = raw_snaps
            .into_iter()
            .filter_map(|s| serde_json::to_value(s).ok())
            .collect();
        let cleanup_backups: Vec<Value> = raw_cleanups
            .into_iter()
            .map(|b| {
                let sz_h = format_bytes(b.total_bytes);
                let mut v = serde_json::to_value(b).unwrap_or_else(|_| json!({}));
                if let Some(m) = v.as_object_mut() {
                    m.insert("size_human".into(), json!(sz_h));
                }
                v
            })
            .collect();
        let recycle_logs: Vec<Value> = raw_recycles
            .into_iter()
            .map(|r| {
                let sz_h = format_bytes(r.total_bytes);
                let mut v = serde_json::to_value(r).unwrap_or_else(|_| json!({}));
                if let Some(m) = v.as_object_mut() {
                    m.insert("size_human".into(), json!(sz_h));
                }
                v
            })
            .collect();
        json!({
            "snapshots": snapshots,
            "cleanup_backups": cleanup_backups,
            "recycle_logs": recycle_logs,
            "value_summary": value_summary,
        })
    }

    pub fn serialize_auto_capsule(&self) -> Value {
        serde_json::to_value(self.auto_capsule.get_status()).unwrap_or_else(|_| json!({}))
    }

    pub fn serialize_scan(&self) -> Value {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let Some(ref res) = g.scan_result else {
            return Value::Null;
        };

        let sys_drv = std::env::var("SystemDrive")
            .unwrap_or_else(|_| "C:".to_string())
            .trim_end_matches('\\')
            .to_ascii_uppercase();

        let mut dup_groups_out = Vec::new();
        let mut dup_files_total = 0usize;
        let mut dup_bytes_total = 0u64;
        for grp in &res.duplicate_groups {
            if grp.drive.to_ascii_uppercase() != sys_drv {
                continue;
            }
            let remaining: Vec<_> = grp
                .copies
                .iter()
                .filter(|c| !g.dismissed_dup_ids.contains(&c.item_id))
                .cloned()
                .collect();
            if remaining.is_empty() {
                continue;
            }
            let total_b: u64 = remaining.iter().map(|c| c.size_bytes).sum();
            dup_files_total += remaining.len();
            dup_bytes_total = dup_bytes_total.saturating_add(total_b);
            let advice = analyze_duplicate_safety(grp);
            let copies_json: Vec<Value> = remaining
                .iter()
                .map(|c| {
                    json!({
                        "item_id": c.item_id,
                        "path": c.path,
                        "size_bytes": c.size_bytes,
                        "size_human": format_bytes(c.size_bytes),
                    })
                })
                .collect();
            dup_groups_out.push(json!({
                "group_id": grp.group_id,
                "title": grp.title,
                "match_percent": grp.match_percent,
                "original_path": grp.original_path,
                "drive": grp.drive,
                "total_bytes": total_b,
                "total_human": format_bytes(total_b),
                "advice": advice,
                "copies": copies_json,
            }));
        }

        let mut bonus: i64 = 0;
        let findings_json: Vec<Value> = res
            .findings
            .iter()
            .map(|f| {
                let applied = g.applied_finding_ids.contains(&f.rec_id);
                if applied {
                    let low = f.impact.to_lowercase();
                    if low.contains("yüksek") || low.contains("high") {
                        bonus += 8;
                    } else if low.contains("orta") || low.contains("medium") {
                        bonus += 5;
                    } else {
                        bonus += 3;
                    }
                }
                json!({
                    "rec_id": f.rec_id,
                    "category": f.category,
                    "title": f.title,
                    "impact": f.impact,
                    "description": f.description,
                    "action_type": f.action_type,
                    "target_path": f.target_path.clone().unwrap_or_default(),
                    "applied": applied,
                })
            })
            .collect();
        bonus += (g.completed_goal_ids.len() as i64 * 3).min(15);
        let health_score = (res.health_score + bonus).min(100);

        let dl_items: Vec<_> = res
            .downloads_lifecycle
            .iter()
            .filter(|d| {
                !g.recycled_download_ids.contains(&d.item_id) && Path::new(&d.path).exists()
            })
            .collect();
        let dl_rec_cnt = dl_items.iter().filter(|d| d.default_selected).count();
        let dl_prot_cnt = dl_items.iter().filter(|d| d.protected).count();

        let qh_cats: Vec<Value> = build_quick_health_categories(Some(res))
            .into_iter()
            .map(|mut c| {
                let completed = if g.completed_goal_ids.contains(&c.cat_id) {
                    c.severity = "clean".into();
                    c.status_text = tr_en("Tamamlandı ✓", "Completed ✓").into();
                    true
                } else {
                    c.severity == "clean"
                };
                json!({
                    "cat_id": c.cat_id,
                    "icon": c.icon,
                    "title": c.title,
                    "status_text": c.status_text,
                    "detail_text": c.detail_text,
                    "severity": c.severity,
                    "can_auto_fix": c.can_auto_fix,
                    "target_section": c.target_section,
                    "completed": completed,
                })
            })
            .collect();

        let top_ram: Vec<Value> = res
            .top_ram_processes
            .iter()
            .map(|(n, mb)| json!({ "name": n, "mb": (*mb * 10.0).round() / 10.0 }))
            .collect();

        json!({
            "health_score": health_score,
            "total_junk_bytes": res.total_junk_bytes,
            "total_junk_human": format_bytes(res.total_junk_bytes),
            "total_junk_files": res.total_junk_files,
            "total_duplicate_bytes": dup_bytes_total,
            "total_duplicate_human": format_bytes(dup_bytes_total),
            "total_duplicate_files": dup_files_total,
            "large_downloads_bytes": res.large_downloads_bytes,
            "large_downloads_human": format_bytes(res.large_downloads_bytes),
            "large_downloads_count": res.large_downloads_count,
            "downloads_lifecycle": dl_items,
            "downloads_recommended_count": dl_rec_cnt,
            "downloads_protected_count": dl_prot_cnt,
            "startup_count": res.startup_items.len(),
            "startup_items": res.startup_items.iter().take(12).collect::<Vec<_>>(),
            "running_services_count": res.running_services_count,
            "defender_enabled": res.defender_enabled,
            "findings": findings_json,
            "duplicate_groups": dup_groups_out,
            "quick_health": qh_cats,
            "top_ram_processes": top_ram,
            "metrics": res.metrics,
        })
    }
}

pub fn process_ai_chat(state: &AppState, prompt: &str) -> Value {
    // 0) Global Safety, Prompt-Injection, Length & Rate-Limit Policy Guard (enforced for Offline + Gemini + future Ollama)
    if let Some(blocked) = crate::ai_policy::enforce_chat_input_policy(prompt) {
        return blocked;
    }

    let low = prompt.trim().to_lowercase();
    let norm = crate::ai_qa_library::normalize_tr(prompt);

    if norm.is_empty() {
        return crate::ai_qa_library::off_topic_refusal_reply();
    }

    // 0a) Friendly greeting / help overview & live AI API status check
    if crate::ai_qa_library::is_ai_status_query(&norm) {
        return crate::ai_qa_library::ai_status_reply();
    }
    if crate::ai_qa_library::is_greeting_or_help(&norm) {
        return crate::ai_qa_library::greeting_reply();
    }

    // 0a2) Live Browser/App Cache Sizes & Installed Windows Apps Inspector (typo-tolerant, 100% consistent)
    if let Some(app_reply) = crate::ai_apps::try_answer_apps_or_cache_query(prompt) {
        return app_reply;
    }

    // 0a3) Live Local Hardware Inventory Engine (RAM brand/model/DDR/MHz/slots, CPU, GPU/VRAM/driver,
    // Motherboard/BIOS, SSD/NVMe models, Monitor/Hz, OS, Network, Audio, Full Specs)
    if let Some(hw_reply) = crate::ai_hardware::try_answer_hardware_query(prompt) {
        return hw_reply;
    }

    // 0b) If user has an External AI API connected (Gemini / Grok / DeepSeek / OpenAI / Ollama / ...):
    // In "always" mode, route every non-slash, non-live-telemetry system question straight to External AI
    // with rich anonymized hardware + relevant installed-app/cache context for maximum consistency!
    let is_live_diag_prompt = low.starts_with('/')
        || [
            "bana özel",
            "bana ozel",
            "sistem raporu",
            "canlı rapor",
            "canli rapor",
            "hata günlüğü",
            "hata gunlugu",
            "olay günlüğü",
            "olay gunlugu",
            "ram kullanımını ne",
            "ram kullanimini ne",
            "ramimi ne",
            "sıcaklık ve fan analizi",
            "sicaklik ve fan analizi",
            "c: diskinde",
            "yedek",
            "geri al",
            "personalized ai report",
            "what is using my ram",
            "analyze windows error",
        ]
        .iter()
        .any(|k| low.contains(k));

    let build_rich_anon_context = |cpu_s: &str, ram_s: &str, c_free: Option<&str>| -> String {
        if !crate::ai_provider::should_share_anon_context() {
            return String::new();
        }
        let mut chunks = Vec::new();
        let hw_s = crate::ai_hardware::format_anonymized_hw_summary();
        if !hw_s.is_empty() {
            chunks.push(hw_s);
        }
        if let Some(cf) = c_free {
            chunks.push(format!(
                "Live CPU: {cpu_s} | Live RAM: {ram_s} | C: Free: {cf}"
            ));
        } else {
            chunks.push(format!("Live CPU: {cpu_s} | Live RAM: {ram_s}"));
        }
        let app_s = crate::ai_apps::format_relevant_app_context(prompt);
        if !app_s.is_empty() {
            chunks.push(app_s);
        }
        chunks.join(" | ")
    };

    if !is_live_diag_prompt
        && crate::ai_qa_library::is_system_domain_query(&norm)
        && crate::ai_provider::is_external_ai_active()
        && crate::ai_provider::get_ai_mode() == "always"
    {
        let anon_ctx = if crate::ai_provider::should_share_anon_context() {
            let m = get_live_system_metrics(false);
            let cpu_s = m
                .iter()
                .find(|x| x.key == "CPU")
                .map(|x| x.value.as_str())
                .unwrap_or("—");
            let ram_s = m
                .iter()
                .find(|x| x.key == "RAM")
                .map(|x| x.value.as_str())
                .unwrap_or("—");
            build_rich_anon_context(cpu_s, ram_s, None)
        } else {
            String::new()
        };
        if let Ok(answer) = crate::ai_provider::ask_ai_for_system_question(prompt, &anon_ctx) {
            let prov_label = crate::ai_provider::get_active_provider_label();
            return json!({
                "source": "external_ai",
                "reply": format!("✨ {prov_label}:\n\n{answer}"),
                "actions": [
                    {
                        "label": tr_en("🌐 Tarayıcıda Google'da Ara", "🌐 Search in Google"),
                        "action": "open_ai_url",
                        "payload": crate::ai_provider::build_google_search_url(prompt)
                    }
                ]
            });
        }
    }

    // 0c) Context-aware Feature, App & Windows Knowledge Engine (answers "what is X?", "is it safe?", live startup lookup)
    if let Some(kb_reply) = crate::ai_knowledge::try_answer_knowledge_question(state, prompt) {
        return kb_reply;
    }

    // 0d) Expanded Offline System Q&A Library (60+ PC/Windows/FPS/Hardware/Network/Maintenance Q&As)
    if let Some(qa_reply) = crate::ai_qa_library::search_qa_library(prompt) {
        return qa_reply;
    }

    // 0e) Strict System-Domain Guard: politely refuse nonsense or off-topic questions without dumping PC stats
    if !crate::ai_qa_library::is_system_domain_query(&norm) {
        return crate::ai_qa_library::off_topic_refusal_reply();
    }

    let metrics = get_live_system_metrics(true);
    let m_map: HashMap<&str, &crate::scanner::SystemMetricData> =
        metrics.iter().map(|m| (m.key.as_str(), m)).collect();
    let drives = get_available_drives();
    let c_drv = drives
        .iter()
        .find(|d| d.is_system)
        .or_else(|| drives.first());
    let top_ram = get_top_ram_processes(5);

    let cpu_val = m_map.get("CPU").map(|m| m.value.as_str()).unwrap_or("—");
    let ram_val = m_map.get("RAM").map(|m| m.value.as_str()).unwrap_or("—");
    let ram_ratio = (m_map.get("RAM").map(|m| m.ratio).unwrap_or(0.0) * 100.0).round() as i64;
    let c_free_str = c_drv
        .map(|d| format!("{:.1} GB / {:.0} GB", d.free_gb, d.total_gb))
        .unwrap_or_else(|| "—".to_string());

    // 8) Backup & Revert (fast deterministic path used in recorded HTTP case `/yedek`)
    if low.starts_with("/gerial")
        || low.starts_with("/revert")
        || low.starts_with("/yedek")
        || low.starts_with("/backup")
        || ["geri al", "yedek", "revert", "backup", "undo"]
            .iter()
            .any(|k| low.contains(k))
    {
        let snaps = list_backup_snapshots();
        let c_bks: Vec<_> = list_disk_cleanup_backups()
            .into_iter()
            .filter(|b| !b.reverted && !b.purged)
            .collect();
        let latest_s = snaps
            .first()
            .map(|s| format!("\n• Son ayar yedeği: {} ({})", s.label, s.created_at))
            .unwrap_or_default();
        let latest_c = c_bks
            .first()
            .map(|b| {
                format!(
                    "\n• Son C: temizlik yedeği: {} ({})",
                    b.label,
                    format_bytes(b.total_bytes)
                )
            })
            .unwrap_or_default();
        let sn = snaps.len();
        let cn = c_bks.len();
        return json!({
            "reply": tr_en_string(
                format!("↺ Yedek & Geri Al Durumun:\n• {sn} sistem ayarı snapshot'ı\n• {cn} geri alınabilir C: temizlik yedeği{latest_s}{latest_c}\n\nİstediğin herhangi bir değişikliği tek tıkla orijinal haline döndürebilirsin."),
                format!("↺ Your Backup & Revert Vault:\n• {sn} system settings snapshot(s)\n• {cn} undoable C: disk cleanup backup(s){latest_s}{latest_c}\n\nRestore any change back to original in one click."),
            ),
            "actions": [
                {
                    "label": tr_en("↺ Yedek & Geri Al Merkezini Aç", "↺ Open Backup & Revert"),
                    "action": "nav",
                    "payload": "backups"
                }
            ]
        });
    }

    // 1b) Windows Error Center / Event Log Stutter Detective (explicit live log analysis only)
    if low.starts_with("/kasma")
        || low.starts_with("/hata")
        || low.starts_with("/stutter")
        || low.starts_with("/olay")
        || low.starts_with("/eventlog")
        || [
            "neden kast",
            "hata günlüğü",
            "hata gunlugu",
            "hata merkezi",
            "error log",
            "error center",
            "olay günlüğü",
            "olay gunlugu",
            "event log",
            "bilgisayarım kasıyor",
            "bilgisayarim kasiyor",
            "bilgisayarım donuyor",
            "bilgisayarim donuyor",
            "sistemim kasıyor",
            "sistemim kasiyor",
        ]
        .iter()
        .any(|k| low.contains(k))
    {
        let rep = crate::stutter_audit::run_stutter_audit(72);
        let top_lines = if rep.incidents.is_empty() {
            tr_en(
                "  • Son 72 saatte kritik GPU sıfırlaması, disk takılması veya çökme kaydı bulunmadı.",
                "  • No critical GPU resets, disk stalls, or app crashes found in the last 72h.",
            )
            .to_string()
        } else {
            rep.incidents
                .iter()
                .take(4)
                .enumerate()
                .map(|(i, inc)| {
                    format!(
                        "  {}. [{}] {} (×{} • {})",
                        i + 1,
                        inc.category_label,
                        inc.title,
                        inc.count,
                        inc.last_seen
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        let noise_note = if rep.noise_filtered_count > 0 {
            tr_en_string(
                format!(
                    "\n• {} adet zararsız Windows gürültüsü (DCOM 10016 vb.) otomatik ayıklandı.",
                    rep.noise_filtered_count
                ),
                format!(
                    "\n• Automatically filtered {} harmless Windows noise event(s) (DCOM 10016 etc.).",
                    rep.noise_filtered_count
                ),
            )
        } else {
            String::new()
        };
        return json!({
            "reply": tr_en_string(
                format!(
                    "🔍 Windows Hata Merkezi — Son 72 Saat Olay Günlüğü Analizi (Stabilite: {}/100):\n{}\n{top_lines}{noise_note}",
                    rep.stability_score, rep.verdict_title
                ),
                format!(
                    "🔍 Windows Error Center — Last 72h Event Log Analysis (Stability: {}/100):\n{}\n{top_lines}{noise_note}",
                    rep.stability_score, rep.verdict_title
                ),
            ),
            "actions": [
                {
                    "label": tr_en("🔍 Windows Hata Merkezini Aç", "🔍 Open Windows Error Center"),
                    "action": "open_tool",
                    "payload": "stutter"
                },
                {
                    "label": tr_en("✦ AI Sağlık Çözüm Planı", "✦ AI Health Fix Plan"),
                    "action": "open_health_modal",
                    "payload": ""
                }
            ]
        });
    }

    // 1) Thermal / Fan (explicit live temperature or fan check only)
    if low.starts_with("/fan")
        || [
            "sıcaklık analizi",
            "sicaklik analizi",
            "sıcaklık ve fan",
            "sicaklik ve fan",
            "sıcaklığım",
            "sicakligim",
            "kaç derece",
            "kac derece",
            "fan profil",
            "fan hız",
            "fan hiz",
            "çok ısınıyor",
            "cok isiniyor",
            "bilgisayarım ısınıyor",
            "bilgisayarim isiniyor",
            "live thermal",
            "check temp",
            "my temps",
        ]
        .iter()
        .any(|k| low.contains(k))
    {
        let th = read_thermal_snapshot(true);
        let fan_prof = state
            .inner
            .lock()
            .map(|g| g.fan_profile.clone())
            .unwrap_or_else(|_| "Otomatik".into());
        let max_t = th
            .cpu_temp_c
            .max(th.mobo_temp_c)
            .max(th.gpu_temp_c.unwrap_or(0.0));
        let (verdict, rec_prof) = if max_t >= 78.0 {
            (
                tr_en(
                    "🔥 Sistem şu an yüksek sıcaklıkta çalışıyor! 'Turbo' veya 'Performans' fan eğrisine geçmeni ve arka plan yükünü hafifletmeni öneririm.",
                    "🔥 Your PC is running hot right now! I recommend switching to 'Turbo' or 'Performans' cooling and trimming background load.",
                ),
                "Turbo",
            )
        } else if max_t >= 62.0 {
            (
                tr_en(
                    "⚠ Sıcaklıklar orta-yüksek seviyede. Oyun veya render sırasında 'Performans' profili termal darboğazı önler.",
                    "⚠ Temperatures are moderately warm. 'Performans' cooling profile will prevent thermal throttling during heavy loads.",
                ),
                "Performans",
            )
        } else {
            (
                tr_en(
                    "✓ Tüm sensörler serin ve ideal aralıkta! Daha sessiz çalışma için 'Sessiz' veya dengeli kullanım için 'Otomatik' profilde kalabilirsin.",
                    "✓ All sensors look cool and healthy! You can stay on 'Otomatik' or switch to 'Sessiz' for quieter acoustics.",
                ),
                "Sessiz",
            )
        };
        let gpu_txt = th
            .gpu_temp_c
            .map(|t| format!("{t:.0} °C ({})", th.gpu_name))
            .unwrap_or_else(|| "—".into());
        return json!({
            "reply": tr_en_string(
                format!("🌡 Canlı Termal Analiz (Aktif Profil: {fan_prof}):\n• İşlemci (CPU): {:.0} °C ({})\n• Ekran Kartı (GPU): {gpu_txt}\n• Anakart: {:.0} °C ({})\n\n{verdict}", th.cpu_temp_c, th.cpu_source, th.mobo_temp_c, th.mobo_source),
                format!("🌡 Live Thermal Analysis (Active Profile: {fan_prof}):\n• Processor (CPU): {:.0} °C ({})\n• Graphics (GPU): {gpu_txt}\n• Motherboard: {:.0} °C ({})\n\n{verdict}", th.cpu_temp_c, th.cpu_source, th.mobo_temp_c, th.mobo_source),
            ),
            "actions": [
                { "label": tr_en_string(format!("❄ {rec_prof} Fan Profilini Uygula"), format!("❄ Apply {rec_prof} Fan Profile")), "action": "set_fan_profile", "payload": rec_prof },
                { "label": tr_en("◐ Isı & Fan Eğrisini Aç", "◐ Open Thermal & Fan Curves"), "action": "open_tool", "payload": "thermal" }
            ]
        });
    }

    // 2) Live RAM Process Breakdown (only when explicitly asking about live RAM consumption / freeing)
    let mentions_cache_word = norm.contains("onbellek")
        || norm.contains("onbelleg")
        || norm.contains("onbelek")
        || norm.contains("onbeleg")
        || norm.contains("cache");
    if !mentions_cache_word
        && (low.starts_with("/ram")
            || [
                "ram kullanım",
                "ram kullanim",
                "bellek kullanım",
                "bellek kullanim",
                "ram'i ne",
                "rami ne",
                "ramimi ne",
                "belleği ne",
                "bellegi ne",
                "tüketiyor",
                "tuketiyor",
                "ram boşalt",
                "ram bosalt",
                "ram sıkıştır",
                "ram sikistir",
                "ram temizle",
                "what is using my ram",
                "ram usage",
                "memory usage",
            ]
            .iter()
            .any(|k| low.contains(k)))
    {
        let top_lines = top_ram
            .iter()
            .enumerate()
            .map(|(i, (n, mb))| format!("  {}. {n} — {mb:.0} MB", i + 1))
            .collect::<Vec<_>>()
            .join("\n");
        let tip = if ram_ratio >= 75 {
            tr_en(
                "• Bellek yükün %75 üzerinde — tek tıkla Win32 RAM sıkıştırma öneriyorum.",
                "• Memory load is above 75% — I recommend running 1-click Win32 RAM trimming now.",
            )
        } else {
            tr_en(
                "• Bellek dağılımın dengeli; yine de tek tıkla arka plan bellek sıkıştırma uygulayabilirsin.",
                "• Memory distribution looks healthy; you can still run a quick background RAM trim anytime.",
            )
        };
        return json!({
            "reply": tr_en_string(
                format!("◈ Canlı RAM Analizi (Kullanım: {ram_val}):\n{top_lines}\n\n✦ Sana Özel Önerilerim:\n{tip}"),
                format!("◈ Live RAM Breakdown (Usage: {ram_val}):\n{top_lines}\n\n✦ Specific Recommendations:\n{tip}"),
            ),
            "actions": [
                { "label": tr_en("⚡ RAM & Arka Planı Şimdi Rahatlat", "⚡ Trim Background RAM Now"), "action": "apply_finding", "payload": "find_ram_high" },
                { "label": tr_en("✦ AI Sağlık Çözüm Planı", "✦ AI Health Fix Plan"), "action": "open_health_modal", "payload": "" }
            ]
        });
    }

    // 5) Gaming (skip when user asks about a specific error code or hardware/game comparison so Gemini/Google handles it)
    let is_specific_error_or_compare = [
        "hatası",
        "hatasi",
        "kodu",
        "error",
        "van ",
        " vs ",
        "farkı",
        "farki",
        "hangisi",
        "nasıl çözülür",
        "nasil cozulur",
    ]
    .iter()
    .any(|k| low.contains(k));

    if low.starts_with("/gaming")
        || (!is_specific_error_or_compare
            && [
                "gaming kaps",
                "oyun kaps",
                "oyun modu aç",
                "oyun modu ac",
                "oyun için optimize",
                "oyun icin optimize",
                "fps optimizasyon plan",
                "gaming capsule",
            ]
            .iter()
            .any(|k| low.contains(k)))
    {
        return json!({
            "reply": tr_en_string(
                format!("🎮 Sistemine Özel FPS & Oyun Optimizasyon Planı:\n• Canlı RAM: {ram_val}\n\n1. Gaming Kapsülü ile Yüksek Performans güç planı + Windows Oyun Modu + Xbox Game DVR kapatma uygula.\n2. Oyun öncesi arka plan RAM belleğini sıkıştır.\n\nTüm değişiklikler öncesi otomatik snapshot alınır — tek tıkla geri dönebilirsin."),
                format!("🎮 Personalized FPS & Gaming Optimization Plan:\n• Live RAM: {ram_val}\n\n1. Launch the Gaming Capsule for High Performance power plan + Game Mode + disabling Xbox Game DVR.\n2. Trim background RAM before gaming.\n\nAn automatic snapshot is taken first — 100% reversible."),
            ),
            "actions": [
                { "label": tr_en("🎮 Gaming Kapsülünü Başlat", "🎮 Launch Gaming Capsule"), "action": "run_capsule", "payload": CAPSULE_GAMING },
                { "label": tr_en("⚡ WebView & RAM Hafiflet", "⚡ Trim WebView & RAM"), "action": "apply_finding", "payload": "villain_webview_cluster" }
            ]
        });
    }

    // 5b) Balanced (explicit capsule/mode request only — never hijack browser/app questions!)
    if low.starts_with("/dengeli")
        || low.starts_with("/gunluk")
        || low.starts_with("/daily")
        || low.starts_with("/balanced")
        || [
            "dengeli kaps",
            "günlük kaps",
            "gunluk kaps",
            "dengeli mod",
            "balanced capsule",
            "daily capsule",
        ]
        .iter()
        .any(|k| low.contains(k))
    {
        return json!({
            "reply": tr_en_string(
                format!("🌿 Dengeli / Günlük Kullanım Kapsülü (Anlık: CPU {cpu_val} • RAM {ram_val}):\n1. Windows Güç Planı Dengeli moda alınır, soğutma profili sessiz/serin günlük kullanıma geçer.\n2. Arka plan Xbox Game DVR kapatılarak tarayıcı, YouTube/Netflix film izleme ve sosyal medyada takılmalar önlenir.\n3. DNS önbelleği yenilenip geçici dosyalar güvenle temizlenir (%100 geri alınabilir)."),
                format!("🌿 Balanced / Daily Use Capsule (Live: CPU {cpu_val} • RAM {ram_val}):\n1. Switches to Balanced power & whisper-quiet cooling for comfortable daily browsing.\n2. Disables background Game DVR for stutter-free movie streaming, YouTube & social media.\n3. Flushes DNS & cleans temp caches with an automatic reversible snapshot."),
            ),
            "actions": [
                { "label": tr_en("🌿 Dengeli Kapsülü Başlat", "🌿 Launch Balanced Capsule"), "action": "run_capsule", "payload": CAPSULE_BALANCED },
                { "label": tr_en("◫ C: Tarayıcı Önbelleklerini Gör", "◫ View C: Browser Caches"), "action": "nav", "payload": "cleanup" }
            ]
        });
    }

    // 6) Editing (explicit capsule/optimization request only)
    if low.starts_with("/editing")
        || [
            "editing kaps",
            "kurgu kaps",
            "kurgu için optimize",
            "kurgu icin optimize",
            "render için optimize",
            "render icin optimize",
            "editing capsule",
        ]
        .iter()
        .any(|k| low.contains(k))
    {
        return json!({
            "reply": tr_en_string(
                format!("🎬 Video Kurgu & Render Optimizasyon Planı (C: Boş: {c_free_str} • RAM: {ram_val}):\n1. Editing Kapsülü ile Yüksek Performans güç planı uygula.\n2. C: diskindeki %TEMP% ve GPU shader önbelleklerini temizle.\n3. Proje klasörlerin otomatik KORUNUR."),
                format!("🎬 Video Editing & Render Plan (C: Free: {c_free_str} • RAM: {ram_val}):\n1. Launch the Editing Capsule for High Performance power.\n2. Clear C: temp & shader caches.\n3. Your project archives are automatically PROTECTED."),
            ),
            "actions": [
                { "label": tr_en("🎬 Editing Kapsülünü Başlat", "🎬 Launch Editing Capsule"), "action": "run_capsule", "payload": CAPSULE_EDITING },
                { "label": tr_en("◫ C: Önbellekleri İncele", "◫ Review C: Caches"), "action": "nav", "payload": "cleanup" }
            ]
        });
    }

    // 7) Workstation (explicit capsule/optimization request only)
    if low.starts_with("/workstation")
        || [
            "workstation kaps",
            "iş istasyonu kaps",
            "is istasyonu kaps",
            "workstation capsule",
        ]
        .iter()
        .any(|k| low.contains(k))
    {
        return json!({
            "reply": tr_en_string(
                format!("💻 Workstation & Kodlama Planı (CPU: {cpu_val} • RAM: {ram_val}):\n• Uzun IDE ve çoklu tarayıcı seansları için hızlı DNS, temiz önbellek ve dengeli çoklu görev ayarı uygulanır.\n• İşlem öncesi otomatik snapshot kaydedilir."),
                format!("💻 Workstation & Coding Plan (CPU: {cpu_val} • RAM: {ram_val}):\n• Applies fast DNS, cleans temp bloat, and tunes steady multitasking for IDEs & heavy browser sessions.\n• Automatic snapshot saved first."),
            ),
            "actions": [
                { "label": tr_en("💻 Workstation Kapsülünü Başlat", "💻 Launch Workstation Capsule"), "action": "run_capsule", "payload": CAPSULE_WORKSTATION }
            ]
        });
    }

    // 4) Cleanup / Disk (explicit C: disk cleanup report only — never hijack specific browser cache or general disk questions!)
    if low.starts_with("/temizle")
        || low.starts_with("/cleanup")
        || low.starts_with("/disk")
        || [
            "disk temizl",
            "c: diskinde",
            "c diskinde",
            "yer aç",
            "yer ac",
            "çerez temizl",
            "cerez temizl",
            "geçici dosya",
            "gecici dosya",
            "clean my disk",
            "disk cleanup",
            "free up space",
        ]
        .iter()
        .any(|k| low.contains(k))
    {
        let c_items = {
            let cur = state
                .inner
                .lock()
                .map(|g| g.c_cleanup_items.clone())
                .unwrap_or_default();
            if cur.is_empty() {
                scan_c_drive_cleanup_items()
            } else {
                cur
            }
        };
        let total_b: u64 = c_items.iter().map(|i| i.total_bytes).sum();
        let mut sorted = c_items;
        sorted.sort_by_key(|a| std::cmp::Reverse(a.total_bytes));
        let cat_lines = sorted
            .iter()
            .take(4)
            .map(|it| {
                format!(
                    "  • {}: {} ({} {})",
                    it.name,
                    format_bytes(it.total_bytes),
                    fmt_thousands(it.file_count),
                    tr_en("dosya", "files")
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        return json!({
            "reply": tr_en_string(
                format!("◫ C: Disk Alanı & Temizlik Raporu (Boş: {c_free_str}):\nToplam {}:\n{cat_lines}\n\n🛡 Belgelerim klasörüne asla dokunulmaz.", format_bytes(total_b)),
                format!("◫ C: Drive Space & Cleanup Report (Free: {c_free_str}):\nTotal {}:\n{cat_lines}\n\n🛡 Documents folder is strictly protected.", format_bytes(total_b)),
            ),
            "actions": [
                { "label": tr_en("◫ C: Disk Temizlemeyi Aç", "◫ Open C: Disk Cleanup"), "action": "nav", "payload": "cleanup" }
            ]
        });
    }

    // 3) Startup Apps Analysis (explicit startup list / boot optimization request only)
    if low.starts_with("/baslangic")
        || low.starts_with("/startup")
        || [
            "başlangıç uygulamalarım",
            "baslangic uygulamalarim",
            "başlangıç analiz",
            "baslangic analiz",
            "açılış uygulamalarım",
            "acilis uygulamalarim",
            "startup apps",
            "my startup",
        ]
        .iter()
        .any(|k| low.contains(k))
    {
        let st_items: Vec<String> = state
            .inner
            .lock()
            .ok()
            .and_then(|g| g.scan_result.as_ref().map(|s| s.startup_items.clone()))
            .unwrap_or_default();
        let st_cnt = st_items.len();
        let st_preview = if st_items.is_empty() {
            tr_en("Tarama verisi bekleniyor", "Waiting for scan").to_string()
        } else {
            let head = st_items
                .iter()
                .take(6)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            if st_cnt > 6 {
                format!("{head} (+{})", st_cnt - 6)
            } else {
                head
            }
        };
        let advice = if st_cnt >= 7 {
            tr_en_string(
                format!(
                    "Windows açılışında {st_cnt} uygulama otomatik başlıyor — ideal sayı 6 ve altıdır. Defender, ses ve ekran kartı sürücülerini koruyarak gereksiz başlangıç kayıtlarını otomatik kapatıp snapshot yedeğine alabilirim."
                ),
                format!(
                    "{st_cnt} apps launch automatically at Windows boot — ideally keep this at 6 or fewer. I can safely disable non-essential startup entries while protecting Defender & drivers, backed up to a 1-click snapshot."
                ),
            )
        } else {
            tr_en_string(
                format!("Başlangıç listen gayet sade ({st_cnt} öğe). Açılış süren iyi durumda."),
                format!(
                    "Your startup list is already tidy ({st_cnt} items). Boot performance looks good."
                ),
            )
        };
        return json!({
            "reply": tr_en_string(
                format!("🚀 Başlangıç Uygulamaları Analizi ({st_cnt} Öğe):\n• Tespit edilenler: {st_preview}\n\n{advice}"),
                format!("🚀 Startup Apps Analysis ({st_cnt} Items):\n• Detected: {st_preview}\n\n{advice}"),
            ),
            "actions": [
                {
                    "label": tr_en("🚀 Başlangıç Uygulamalarını Otomatik Optimize Et", "🚀 Auto-Optimize Startup Apps"),
                    "action": "apply_finding",
                    "payload": "find_startup"
                }
            ]
        });
    }

    // 9) Hardware Specs Profile (skip comparison/troubleshooting questions so Gemini/Google can answer them)
    if low.starts_with("/donanim")
        || low.starts_with("/specs")
        || (!is_specific_error_or_compare
            && [
                "donanım",
                "donanim",
                "specs",
                "hardware",
                "sistemim",
                "bilgisayarımın",
                "bilgisayarimin",
            ]
            .iter()
            .any(|k| low.contains(k)))
    {
        let specs = state.inner.lock().ok().and_then(|g| g.system_specs.clone());
        let hw = if let Some(s) = specs {
            format!(
                "• CPU: {}\n• GPU: {}\n• RAM: {}\n• Anakart: {}\n• BIOS: {}\n• OS: {}",
                s.cpu_name, s.gpu_name, s.ram_total, s.motherboard, s.bios_version, s.os_version
            )
        } else {
            tr_en("Donanım profili okunuyor...", "Reading hardware specs...").to_string()
        };
        return json!({
            "reply": tr_en_string(
                format!("◈ Canlı Donanım Profilin:\n{hw}\n\nAnlık Yük: CPU {cpu_val} • RAM {ram_val} • C: Boş {c_free_str}"),
                format!("◈ Live Hardware Profile:\n{hw}\n\nLive Load: CPU {cpu_val} • RAM {ram_val} • C: Free {c_free_str}"),
            ),
            "actions": [
                {
                    "label": tr_en("◈ Donanım Sekmesini Aç", "◈ Open Hardware Specs"),
                    "action": "open_tool",
                    "payload": "specs"
                }
            ]
        });
    }

    // Check whether the user explicitly asked for a live system status / diagnostic report;
    // otherwise route unmatched PC/Windows questions through Gemini AI (if configured) or 1-click Google Search fallback!
    let wants_live_report = low.starts_with("/rapor")
        || low.starts_with("/durum")
        || low.starts_with("/tara")
        || [
            "rapor",
            "durum",
            "analiz",
            "teşhis",
            "teshis",
            "öneri",
            "oneri",
            "sağlık",
            "saglik",
            "neden yavaş",
            "neden yavas",
            "bilgisayarım yavaş",
            "bilgisayarim yavas",
            "bilgisayarım nasıl",
            "bilgisayarim nasil",
            "report",
            "status",
            "diagnos",
            "health",
            "why is my pc slow",
        ]
        .iter()
        .any(|k| low.contains(k));

    if !wants_live_report {
        if crate::ai_provider::is_external_ai_active() {
            let anon_ctx = build_rich_anon_context(cpu_val, ram_val, Some(&c_free_str));
            return match crate::ai_provider::ask_ai_for_system_question(prompt, &anon_ctx) {
                Ok(answer) => {
                    let prov_label = crate::ai_provider::get_active_provider_label();
                    json!({
                        "source": "external_ai",
                        "reply": format!("✨ {prov_label}:\n\n{answer}"),
                        "actions": [
                            {
                                "label": tr_en("🌐 Tarayıcıda Google'da Ara", "🌐 Search in Google"),
                                "action": "open_ai_url",
                                "payload": crate::ai_provider::build_google_search_url(prompt)
                            }
                        ]
                    })
                }
                Err(err) => crate::ai_provider::browser_search_fallback_reply(prompt, Some(&err)),
            };
        }
        return crate::ai_provider::browser_search_fallback_reply(prompt, None);
    }

    // Explicit live status report (with actionable scan findings if available)
    let th = read_thermal_snapshot(false);
    let gpu_t_str = th
        .gpu_temp_c
        .map(|t| format!("{t:.0} °C"))
        .unwrap_or_else(|| "—".into());
    let (scan_score, actionable_lines) = {
        let g = state.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref scan) = g.scan_result {
            let lines: Vec<String> = scan
                .findings
                .iter()
                .filter(|f| f.action_type != "none" && !g.applied_finding_ids.contains(&f.rec_id))
                .take(4)
                .enumerate()
                .map(|(i, f)| format!("  {}. [{}] {}", i + 1, f.impact, f.title))
                .collect();
            (Some(scan.health_score), lines)
        } else {
            (None, Vec::new())
        }
    };
    if !actionable_lines.is_empty() {
        let issues_txt = actionable_lines.join("\n");
        let sc = scan_score.unwrap_or(85);
        return json!({
            "reply": tr_en_string(
                format!("✦ Kişisel Sistem Teşhis Raporu (Sağlık Skoru: {sc}/100):\n• CPU {cpu_val} ({:.0} °C) • GPU {gpu_t_str} • RAM {ram_val} • C: Boş {c_free_str}\n\nÖncelikli İyileştirme Önerileri:\n{issues_txt}", th.cpu_temp_c),
                format!("✦ Personalized System Diagnosis (Health Score: {sc}/100):\n• CPU {cpu_val} ({:.0} °C) • GPU {gpu_t_str} • RAM {ram_val} • C: Free {c_free_str}\n\nTop Actionable Improvements:\n{issues_txt}", th.cpu_temp_c),
            ),
            "actions": [
                { "label": tr_en("✦ AI Sağlık Çözüm Planı", "✦ AI Health Fix Plan"), "action": "open_health_modal", "payload": "" },
                { "label": tr_en("🎮 Gaming Kapsülü", "🎮 Gaming Capsule"), "action": "run_capsule", "payload": CAPSULE_GAMING }
            ]
        });
    }
    json!({
        "reply": tr_en_string(
            format!("✦ Canlı Sistem Raporu:\n• CPU {cpu_val} ({:.0} °C) • GPU {gpu_t_str} • Anakart {:.0} °C\n• RAM {ram_val} • C: Boş {c_free_str}\n\nOyun/kurgu öncesi kapsül başlatabilir veya taze sistem taraması çalıştırabilirsin.", th.cpu_temp_c, th.mobo_temp_c),
            format!("✦ Live System Report:\n• CPU {cpu_val} ({:.0} °C) • GPU {gpu_t_str} • Mobo {:.0} °C\n• RAM {ram_val} • C: Free {c_free_str}\n\nLaunch a Performance Capsule or run a fresh Smart Scan.", th.cpu_temp_c, th.mobo_temp_c),
        ),
        "actions": [
            { "label": tr_en("⟳ Yeni Sistem Taraması", "⟳ Run Smart Scan"), "action": "start_scan", "payload": "" },
            { "label": tr_en("🎮 Gaming Kapsülü", "🎮 Gaming Capsule"), "action": "run_capsule", "payload": CAPSULE_GAMING }
        ]
    })
}
