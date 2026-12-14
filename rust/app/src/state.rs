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
    AutoCapsuleWatcher, analyze_duplicate_safety, build_quick_health_categories,
};
use crate::i18n::{
    LANG_AUTO, detect_system_lang, normalize_lang_pref, set_lang, tr_en, tr_en_string,
};
use crate::scanner::{
    DiskCleanupItem, DriverScanReport, ScanResult, SystemIntegrityReport, SystemSpecs,
    format_bytes, get_system_specs, run_real_system_scan, scan_c_drive_cleanup_items,
};
use crate::sensors::read_thermal_snapshot;
use crate::settings_store::{load_settings, save_settings};

pub fn sample_live_top_processes(limit: usize) -> (Vec<Value>, Vec<Value>) {
    let mut sys = sysinfo::System::new();
    sys.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
    let cores = sys.cpus().len().max(1) as f64;
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    std::thread::sleep(std::time::Duration::from_millis(260));
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let mut grouped: HashMap<String, (f64, f64, usize)> = HashMap::new();
    for proc_info in sys.processes().values() {
        let name = proc_info.name().to_string_lossy().trim().to_string();
        if name.is_empty() {
            continue;
        }
        let low = name.to_ascii_lowercase();
        if low == "system idle process" || low == "idle" || low == "memory compression" {
            continue;
        }
        let cpu_pct = (proc_info.cpu_usage() as f64) / cores;
        let ram_mb = (proc_info.memory() as f64) / (1024.0 * 1024.0);
        let entry = grouped.entry(name).or_insert((0.0, 0.0, 0));
        entry.0 += cpu_pct;
        entry.1 += ram_mb;
        entry.2 += 1;
    }

    let mut rows: Vec<(String, f64, f64, usize)> = grouped
        .into_iter()
        .map(|(n, (c, r, cnt))| (n, (c * 10.0).round() / 10.0, (r * 10.0).round() / 10.0, cnt))
        .collect();

    rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let top_cpu: Vec<Value> = rows
        .iter()
        .filter(|r| r.1 >= 0.5)
        .take(limit)
        .map(|(n, c, r, cnt)| json!({ "name": n, "cpu_pct": c, "ram_mb": r, "count": cnt }))
        .collect();

    rows.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    let top_ram: Vec<Value> = rows
        .iter()
        .take(limit)
        .map(|(n, c, r, cnt)| json!({ "name": n, "cpu_pct": c, "ram_mb": r, "count": cnt }))
        .collect();

    (top_cpu, top_ram)
}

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
    pub set_theme: Arc<dyn Fn(String) + Send + Sync>,
    pub notify_os: Arc<dyn Fn(String, String, String) -> bool + Send + Sync>,
}

pub struct CoreOptimizerInner {
    pub lang_pref: String,
    pub color_scheme: String,
    pub capsule_prefs: HashMap<String, Vec<String>>,
    pub active_capsule_id: String,
    pub last_capsule_summary: String,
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
        let raw_pref = saved
            .get("language")
            .and_then(Value::as_str)
            .unwrap_or(LANG_AUTO);
        let lang_pref = normalize_lang_pref(raw_pref).to_string();
        if lang_pref == LANG_AUTO {
            set_lang(detect_system_lang());
        } else {
            set_lang(&lang_pref);
        }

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

        let color_scheme = match saved
            .get("color_scheme")
            .and_then(Value::as_str)
            .unwrap_or("dark")
        {
            "light" => "light".to_string(),
            "light dark" => "light dark".to_string(),
            _ => "dark".to_string(),
        };

        let capsule_prefs: HashMap<String, Vec<String>> = saved
            .get("capsule_prefs")
            .and_then(Value::as_object)
            .map(|obj| {
                obj.iter()
                    .filter_map(|(k, v)| {
                        let arr = v.as_array()?;
                        let keys: Vec<String> = arr
                            .iter()
                            .filter_map(Value::as_str)
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        Some((k.clone(), keys))
                    })
                    .collect()
            })
            .unwrap_or_default();

        let inner = CoreOptimizerInner {
            lang_pref,
            color_scheme,
            capsule_prefs,
            active_capsule_id: saved
                .get("active_capsule")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            last_capsule_summary: saved
                .get("last_capsule_summary")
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
                let restore_ecoqos_cap = {
                    if let Ok(mut guard) = inner_bg.lock() {
                        guard.system_specs = Some(specs);
                        let cap = guard.active_capsule_id.clone();
                        let wants_eco = matches!(cap.as_str(), "gaming" | "work" | "editing" | "workstation")
                            && guard
                                .capsule_prefs
                                .get(&cap)
                                .map(|keys| keys.iter().any(|k| k == "ecoqos"))
                                .unwrap_or(true);
                        if wants_eco { Some(cap) } else { None }
                    } else {
                        None
                    }
                };
                if let Some(cap_id) = restore_ecoqos_cap {
                    let eco_st = crate::ecoqos::get_ecoqos_status(false);
                    if eco_st.enabled {
                        let _ = crate::ecoqos::apply_ecoqos_for_capsule(&cap_id, "");
                    }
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
            m.insert("last_capsule_summary".into(), json!(g.last_capsule_summary));
            m.insert("color_scheme".into(), json!(g.color_scheme));
            m.insert("capsule_prefs".into(), json!(g.capsule_prefs));
            m.insert("fan_profile".into(), json!(g.fan_profile));
            m.insert("ai_profile".into(), json!(g.ai_profile));
            m.insert("anomaly_guard_enabled".into(), json!(g.guard_enabled));
            m
        };
        save_settings(payload);
    }

    pub fn relocalize_after_language_change(&self) {
        let new_cleanup = scan_c_drive_cleanup_items();
        let should_rescan = {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.c_cleanup_items = new_cleanup;
            g.anomalies.clear();
            let had_scan = g.scan_result.is_some();
            if g.is_scanning {
                g.scan_msg = tr_en("Sistem taranıyor...", "Scanning system...").into();
                g.scan_status = tr_en("Taranıyor...", "Scanning...").into();
                false
            } else {
                g.scan_result = None;
                g.scan_msg = tr_en(
                    "Dil güncellendi, taranıyor...",
                    "Language updated, scanning...",
                )
                .into();
                g.scan_status = tr_en("Hazır", "Ready").into();
                had_scan
            }
        };
        if should_rescan {
            let _ = self.start_scan();
        }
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
                        let (top_cpu, _) = sample_live_top_processes(5);
                        let top_summary: String = top_cpu
                            .iter()
                            .take(2)
                            .filter_map(|p| {
                                let n = p.get("name")?.as_str()?;
                                let c = p.get("cpu_pct")?.as_f64()?;
                                Some(tr_en_string(
                                    format!("{n} (%{c:.0})"),
                                    format!("{n} ({c:.0}%)"),
                                ))
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        let msg = if top_summary.is_empty() {
                            tr_en_string(
                                format!("İşlemci kullanımı %{cpu:.0} seviyesine yükseldi."),
                                format!("CPU usage spiked to {cpu:.0}%."),
                            )
                        } else {
                            tr_en_string(
                                format!(
                                    "İşlemci kullanımı %{cpu:.0} seviyesine yükseldi. En yüksek yük: {top_summary}."
                                ),
                                format!("CPU usage spiked to {cpu:.0}%. Top load: {top_summary}."),
                            )
                        };
                        state_wd.push_anomaly_with_culprits(
                            "cpu_spike",
                            "critical",
                            tr_en(
                                "Ani CPU Kasma / Yük Sıçraması!",
                                "Sudden CPU Lag / Load Spike!",
                            ),
                            &msg,
                            &tr_en_string(format!("CPU %{cpu:.0}"), format!("CPU {cpu:.0}%")),
                            "inspect_anomaly",
                            top_cpu,
                        );
                    }

                    if (ram >= 88.0 || (ram - prev_ram >= 14.0 && ram >= 80.0))
                        && cooled("ram_pressure", &last_alert)
                    {
                        last_alert.insert("ram_pressure", now);
                        let sev = if ram >= 93.0 { "critical" } else { "warn" };
                        let (_, top_ram) = sample_live_top_processes(5);
                        let top_summary: String = top_ram
                            .iter()
                            .take(2)
                            .filter_map(|p| {
                                let n = p.get("name")?.as_str()?;
                                let r = p.get("ram_mb")?.as_f64()?;
                                Some(format!("{n} ({r:.0} MB)"))
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        let msg = if top_summary.is_empty() {
                            tr_en_string(
                                format!("RAM kullanımı %{ram:.0} düzeyinde."),
                                format!("RAM usage reached {ram:.0}%."),
                            )
                        } else {
                            tr_en_string(
                                format!(
                                    "RAM kullanımı %{ram:.0} düzeyinde. En çok kullanan: {top_summary}."
                                ),
                                format!("RAM usage reached {ram:.0}%. Top memory: {top_summary}."),
                            )
                        };
                        state_wd.push_anomaly_with_culprits(
                            "ram_pressure",
                            sev,
                            tr_en(
                                "Yüksek RAM Baskısı / Ani Bellek Artışı",
                                "High RAM Pressure / Memory Surge",
                            ),
                            &msg,
                            &tr_en_string(format!("RAM %{ram:.0}"), format!("RAM {ram:.0}%")),
                            "inspect_anomaly",
                            top_ram,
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
        self.push_anomaly_with_culprits(
            kind,
            severity,
            title,
            message,
            metric_badge,
            action_hint,
            Vec::new(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn push_anomaly_with_culprits(
        &self,
        kind: &str,
        severity: &str,
        title: &str,
        message: &str,
        metric_badge: &str,
        action_hint: &str,
        culprits: Vec<Value>,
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
        let os_notified = if let Ok(guard) = self.window_actions.lock()
            && let Some(cb) = guard.as_ref()
        {
            (cb.notify_os)(title.to_string(), message.to_string(), severity.to_string())
        } else {
            false
        };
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
            "culprits": culprits,
            "os_notified": os_notified,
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
                let loc_cat = match f.category.as_str() {
                    "Fazlalık" => tr_en("Fazlalık", "Background Load"),
                    "Eksik" => tr_en("Eksik", "Missing"),
                    "Performans" => tr_en("Performans", "Performance"),
                    "Depolama" => tr_en("Depolama", "Storage"),
                    "Güvenlik" => tr_en("Güvenlik", "Security"),
                    "Ağ" => tr_en("Ağ", "Network"),
                    "Başlangıç" => tr_en("Başlangıç", "Startup"),
                    other => other,
                };
                let loc_imp = match f.impact.as_str() {
                    "Yüksek" => tr_en("Yüksek", "High"),
                    "Orta" => tr_en("Orta", "Medium"),
                    "Düşük" => tr_en("Düşük", "Low"),
                    "Bilgi" => tr_en("Bilgi", "Info"),
                    other => other,
                };
                json!({
                    "rec_id": f.rec_id,
                    "category": loc_cat,
                    "title": f.title,
                    "impact": loc_imp,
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
