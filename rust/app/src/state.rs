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

#[cfg(windows)]
pub fn get_foreground_process_name() -> String {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };
    // SAFETY: Standard Win32 query on foreground HWND; handle is always closed.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return String::new();
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid <= 4 {
            return String::new();
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return String::new();
        }
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0;
        let _ = CloseHandle(h);
        if !ok || len == 0 {
            return String::new();
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        Path::new(&full)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default()
    }
}

#[cfg(not(windows))]
pub fn get_foreground_process_name() -> String {
    String::new()
}

#[cfg(windows)]
pub fn is_user_in_fullscreen_app() -> bool {
    use windows_sys::Win32::UI::Shell::{
        QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
        QUERY_USER_NOTIFICATION_STATE, SHQueryUserNotificationState,
    };
    // SAFETY: Standard Win32 shell notification state query taking a valid out-pointer.
    unsafe {
        let mut st: QUERY_USER_NOTIFICATION_STATE = 0;
        SHQueryUserNotificationState(&mut st) == 0
            && matches!(st, QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE)
    }
}

#[cfg(not(windows))]
pub fn is_user_in_fullscreen_app() -> bool {
    false
}

fn build_process_row(name: &str, cpu_pct: f64, ram_mb: f64, count: usize) -> Value {
    let protected = crate::ecoqos::is_protected_process(name, "")
        || crate::capsules::match_process_to_capsule(name, &[])
            == Some(crate::capsules::CAPSULE_GAMING);
    let throttled = crate::ecoqos::is_process_currently_throttled(name);
    json!({
        "name": name,
        "cpu_pct": cpu_pct,
        "ram_mb": ram_mb,
        "count": count,
        "protected": protected,
        "throttled": throttled,
    })
}

pub fn sample_live_top_processes(limit: usize) -> (Vec<Value>, Vec<Value>) {
    let mut sys = sysinfo::System::new();
    sample_live_top_processes_with(&mut sys, limit)
}

fn sample_live_top_processes_with(
    sys: &mut sysinfo::System,
    limit: usize,
) -> (Vec<Value>, Vec<Value>) {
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
        .map(|(n, c, r, cnt)| build_process_row(n, *c, *r, *cnt))
        .collect();

    rows.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    let top_ram: Vec<Value> = rows
        .iter()
        .take(limit)
        .map(|(n, c, r, cnt)| build_process_row(n, *c, *r, *cnt))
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
    pub snoozed_alerts: HashMap<String, Instant>,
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
            snoozed_alerts: HashMap::new(),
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
            // Keep the background watchdog below normal priority so it never preempts active games.
            #[cfg(windows)]
            unsafe {
                use windows_sys::Win32::System::Threading::{
                    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
                };
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
            }

            let mut proc_sys = sysinfo::System::new();
            let mut high_cpu_streak = 0u32;
            let mut high_ram_streak = 0u32;
            let mut cpu_recovered = true;
            let mut ram_recovered = true;
            let mut last_cpu_dedup: Option<String> = None;
            let mut last_ram_dedup: Option<String> = None;
            let mut last_cpu_scan: Option<Instant> = None;
            let mut last_ram_scan: Option<Instant> = None;
            let mut last_culprit_alert: HashMap<String, Instant> = HashMap::new();
            let mut suggested_this_launch: std::collections::HashSet<String> =
                std::collections::HashSet::new();

            // Warm up CPU/RAM baseline (defer thermal subprocess until UI is actively polled).
            let _ = crate::scanner::read_live_cpu_ram();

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

                let (guard_on, ui_active, custom_apps) = state_wd
                    .inner
                    .lock()
                    .map(|g| {
                        (
                            g.guard_enabled,
                            g.last_heartbeat.elapsed().as_secs() < 15,
                            g.custom_apps.clone(),
                        )
                    })
                    .unwrap_or((false, false, Vec::new()));

                // Only query nvidia-smi / WMI thermal sensors when the UI is actually open and
                // no fullscreen game is active (spawning nvidia-smi every 10s stalls GPU frames).
                if tick % 4 == 1 && ui_active && !is_user_in_fullscreen_app() {
                    let th = read_thermal_snapshot(false);
                    if let Ok(mut g) = state_wd.inner.lock() {
                        g.prev_gpu_temp = th.gpu_temp_c;
                        g.prev_gpu_power = th.gpu_power_w;
                    }
                }

                if guard_on {
                    let now = Instant::now();
                    let fg_name = get_foreground_process_name();
                    let fg_low = fg_name.to_ascii_lowercase();
                    let fg_cap = if fg_name.is_empty() {
                        None
                    } else {
                        crate::capsules::match_process_to_capsule(&fg_name, &custom_apps)
                    };
                    let in_fullscreen = is_user_in_fullscreen_app();
                    let in_game_fg =
                        in_fullscreen || fg_cap == Some(crate::capsules::CAPSULE_GAMING);

                    // ---- CPU spike detection (sustained + hysteresis + per-culprit cooldown) ----
                    if cpu < 75.0 {
                        cpu_recovered = true;
                        high_cpu_streak = 0;
                    } else {
                        let cpu_thresh = if in_game_fg { 94.0 } else { 92.0 };
                        if cpu >= cpu_thresh {
                            high_cpu_streak += 1;
                        } else {
                            high_cpu_streak = 0;
                        }
                    }

                    let cpu_need_ticks = if in_game_fg { 5 } else { 4 }; // 12.5s in game, 10s desktop
                    let cpu_global_gap = if in_game_fg { 600 } else { 300 }; // 10m game, 5m desktop
                    let cpu_global_ready = last_alert
                        .get("cpu_spike")
                        .map(|t| now.duration_since(*t).as_secs() >= cpu_global_gap)
                        .unwrap_or(true);
                    let cpu_scan_ready = last_cpu_scan
                        .map(|t| now.duration_since(t).as_secs() >= 60)
                        .unwrap_or(true);

                    if high_cpu_streak >= cpu_need_ticks && cpu_global_ready && cpu_scan_ready {
                        last_cpu_scan = Some(now);
                        let (top_cpu, _) = sample_live_top_processes_with(&mut proc_sys, 6);
                        let primary = top_cpu.first().and_then(|p| {
                            Some((
                                p.get("name")?.as_str()?.to_string(),
                                p.get("cpu_pct")?.as_f64()?,
                            ))
                        });
                        if let Some((ref prim_name, _)) = primary
                            && !prim_name.to_ascii_lowercase().starts_with("coreoptimizer")
                        {
                            let prim_low = prim_name.to_ascii_lowercase();
                            let running_game = top_cpu.iter().find_map(|p| {
                                let n = p.get("name")?.as_str()?;
                                (crate::capsules::match_process_to_capsule(n, &custom_apps)
                                    == Some(crate::capsules::CAPSULE_GAMING))
                                .then(|| n.to_string())
                            });
                            let game_active = in_game_fg || running_game.is_some();
                            let top_bg = top_cpu.iter().find_map(|p| {
                                let n = p.get("name")?.as_str()?;
                                let c = p.get("cpu_pct")?.as_f64()?;
                                let nl = n.to_ascii_lowercase();
                                if c >= 12.0
                                    && nl != fg_low
                                    && !nl.starts_with("coreoptimizer")
                                    && crate::capsules::match_process_to_capsule(n, &custom_apps)
                                        != Some(crate::capsules::CAPSULE_GAMING)
                                {
                                    Some((n.to_string(), c))
                                } else {
                                    None
                                }
                            });
                            let dedup = top_bg
                                .as_ref()
                                .map(|(n, _)| n.to_ascii_lowercase())
                                .unwrap_or_else(|| prim_low.clone());

                            let is_snoozed = state_wd.is_anomaly_snoozed("cpu_spike", &dedup)
                                || state_wd.is_anomaly_snoozed("cpu_spike", &prim_low);
                            let in_heavy = game_active
                                || fg_cap.is_some()
                                || crate::capsules::match_process_to_capsule(prim_name, &custom_apps)
                                    .is_some();
                            let culprit_cd: u64 = if game_active && top_bg.is_none() {
                                2700 // 45 min: active game itself is the main load (once per match)
                            } else if in_heavy {
                                1800 // 30 min while gaming or running heavy creator/dev apps
                            } else {
                                1200 // 20 min on normal desktop
                            };
                            let dedup_key = format!("cpu_spike:{dedup}");
                            let culprit_ready = last_culprit_alert
                                .get(&dedup_key)
                                .map(|t| now.duration_since(*t).as_secs() >= culprit_cd)
                                .unwrap_or(true);
                            let same_ongoing =
                                !cpu_recovered && last_cpu_dedup.as_deref() == Some(dedup.as_str());

                            if !is_snoozed && culprit_ready && !same_ongoing {
                                last_alert.insert("cpu_spike", now);
                                last_culprit_alert.insert(dedup_key, now);
                                last_cpu_dedup = Some(dedup);
                                cpu_recovered = false;
                                high_cpu_streak = 0;

                                let mut summary_parts: Vec<String> = Vec::new();
                                if let Some((ref bg_n, bg_c)) = top_bg
                                    && game_active
                                    && bg_n.to_ascii_lowercase() != prim_low
                                {
                                    summary_parts.push(tr_en_string(
                                        format!("{bg_n} (%{bg_c:.0})"),
                                        format!("{bg_n} ({bg_c:.0}%)"),
                                    ));
                                }
                                for p in top_cpu.iter().take(2) {
                                    if summary_parts.len() >= 2 {
                                        break;
                                    }
                                    if let (Some(n), Some(c)) = (
                                        p.get("name").and_then(Value::as_str),
                                        p.get("cpu_pct").and_then(Value::as_f64),
                                    ) {
                                        let entry = tr_en_string(
                                            format!("{n} (%{c:.0})"),
                                            format!("{n} ({c:.0}%)"),
                                        );
                                        if !summary_parts.contains(&entry) {
                                            summary_parts.push(entry);
                                        }
                                    }
                                }
                                let top_summary = summary_parts.join(", ");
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
                                        format!(
                                            "CPU usage spiked to {cpu:.0}%. Top load: {top_summary}."
                                        ),
                                    )
                                };
                                let sev = if game_active && top_bg.is_none() {
                                    "warn"
                                } else {
                                    "critical"
                                };
                                let meta = json!({
                                    "foreground_app": if !fg_name.is_empty() { fg_name.clone() } else { running_game.clone().unwrap_or_default() },
                                    "in_game": game_active,
                                    "primary_culprit": prim_name,
                                    "top_bg_culprit": top_bg.as_ref().map(|(n, c)| json!({ "name": n, "cpu_pct": c })),
                                    "peak_pct": cpu.round(),
                                });
                                state_wd.push_anomaly_rich(
                                    "cpu_spike",
                                    sev,
                                    tr_en(
                                        "Ani CPU Kasma / Yük Sıçraması!",
                                        "Sudden CPU Lag / Load Spike!",
                                    ),
                                    &msg,
                                    &tr_en_string(format!("CPU %{cpu:.0}"), format!("CPU {cpu:.0}%")),
                                    "inspect_anomaly",
                                    top_cpu,
                                    Some(meta),
                                );
                            }
                        }
                    }

                    // ---- RAM pressure detection (sustained + hysteresis + cooldown) ----
                    if ram < 80.0 {
                        ram_recovered = true;
                        high_ram_streak = 0;
                    } else {
                        let ram_thresh = if in_game_fg { 92.0 } else { 90.0 };
                        if ram >= ram_thresh {
                            high_ram_streak += 1;
                        } else {
                            high_ram_streak = 0;
                        }
                    }

                    let ram_global_gap = if in_game_fg { 900 } else { 420 };
                    let ram_global_ready = last_alert
                        .get("ram_pressure")
                        .map(|t| now.duration_since(*t).as_secs() >= ram_global_gap)
                        .unwrap_or(true);
                    let ram_scan_ready = last_ram_scan
                        .map(|t| now.duration_since(t).as_secs() >= 60)
                        .unwrap_or(true);

                    if high_ram_streak >= 3 && ram_global_ready && ram_scan_ready {
                        last_ram_scan = Some(now);
                        let (_, top_ram) = sample_live_top_processes_with(&mut proc_sys, 6);
                        let prim_name = top_ram
                            .first()
                            .and_then(|p| p.get("name"))
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let prim_low = prim_name.to_ascii_lowercase();
                        let dedup_key = format!("ram_pressure:{prim_low}");
                        let culprit_cd: u64 = if in_game_fg { 2700 } else { 1200 };
                        let culprit_ready = last_culprit_alert
                            .get(&dedup_key)
                            .map(|t| now.duration_since(*t).as_secs() >= culprit_cd)
                            .unwrap_or(true);
                        let same_ongoing =
                            !ram_recovered && last_ram_dedup.as_deref() == Some(prim_low.as_str());
                        let is_snoozed = state_wd.is_anomaly_snoozed("ram_pressure", &prim_low);

                        if !is_snoozed && culprit_ready && !same_ongoing {
                            last_alert.insert("ram_pressure", now);
                            last_culprit_alert.insert(dedup_key, now);
                            last_ram_dedup = Some(prim_low);
                            ram_recovered = false;
                            high_ram_streak = 0;

                            let sev = if ram >= 94.0 { "critical" } else { "warn" };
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
                                    format!(
                                        "RAM usage reached {ram:.0}%. Top memory: {top_summary}."
                                    ),
                                )
                            };
                            let meta = json!({
                                "foreground_app": fg_name,
                                "in_game": in_game_fg,
                                "primary_culprit": prim_name,
                                "peak_pct": ram.round(),
                            });
                            state_wd.push_anomaly_rich(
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
                                Some(meta),
                            );
                        }
                    }
                }

                if tick.is_multiple_of(4) {
                    // Auto-capsule process detection & auto-revert heartbeat (every 10s).
                    // Refresh names/PIDs only (zero CPU/RAM/disk/env overhead while gaming).
                    let (custom_apps, cur_active_cap) = state_wd
                        .inner
                        .lock()
                        .map(|g| (g.custom_apps.clone(), g.active_capsule_id.clone()))
                        .unwrap_or_else(|_| (Vec::new(), String::new()));
                    let status = state_wd.auto_capsule.get_status();

                    if status.mode == "auto" {
                        suggested_this_launch.clear();
                    }

                    if !status.active_snapshot_id.is_empty() && !status.trigger_app.is_empty() {
                        proc_sys.refresh_processes_specifics(
                            sysinfo::ProcessesToUpdate::All,
                            true,
                            sysinfo::ProcessRefreshKind::nothing(),
                        );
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
                                let (title, msg) = format_auto_opt_toast("reverted", &app_name, &cap_id);
                                state_wd.push_anomaly(
                                    "auto_capsule_reverted",
                                    "info",
                                    &title,
                                    &msg,
                                    &app_name,
                                    "nav:backups",
                                );
                            }
                        }
                    } else if status.enabled
                        && !status.manual_override
                        && state_wd.auto_capsule.cooldown_ready()
                    {
                        proc_sys.refresh_processes_specifics(
                            sysinfo::ProcessesToUpdate::All,
                            true,
                            sysinfo::ProcessRefreshKind::nothing(),
                        );
                        let fg_low = get_foreground_process_name().to_ascii_lowercase();
                        let mut running_names: std::collections::HashSet<String> =
                            std::collections::HashSet::new();
                        // Pick highest-priority candidate (foreground > gaming > custom > work)
                        // instead of arbitrary HashMap order so CS2 always beats e.g. code.exe.
                        let mut best: Option<(u8, String, &'static str)> = None;
                        for p in proc_sys.processes().values() {
                            let pname = p.name().to_string_lossy().to_string();
                            let plow = pname.to_ascii_lowercase();
                            running_names.insert(plow.clone());
                            if let Some(cid) =
                                crate::capsules::match_process_to_capsule(&pname, &custom_apps)
                            {
                                let prio: u8 = if !fg_low.is_empty() && plow == fg_low {
                                    4
                                } else if cid == crate::capsules::CAPSULE_GAMING {
                                    3
                                } else if cid == crate::capsules::CAPSULE_CUSTOM {
                                    2
                                } else {
                                    1
                                };
                                if best.as_ref().map(|b| prio > b.0).unwrap_or(true) {
                                    best = Some((prio, pname, cid));
                                }
                            }
                        }
                        // Forget apps that have exited so re-launching them later works normally.
                        suggested_this_launch.retain(|n| running_names.contains(n));

                        if let Some((_, pname, cid)) = best {
                            let plow = pname.to_ascii_lowercase();
                            if cur_active_cap == cid {
                                // Already in the matching mode; nothing to switch or notify.
                            } else if status.mode == "auto" {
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
                                    let (title, msg) = format_auto_opt_toast("applied", &pname, cid);
                                    if cid == crate::capsules::CAPSULE_GAMING {
                                        // Gaming Mode is already applied; wait briefly (up to 3.5s)
                                        // for the game window to take foreground so the toast isn't
                                        // lost during Steam's launcher splash / display mode switch.
                                        let st_toast = state_wd.clone();
                                        let pn = pname.clone();
                                        let pl = plow.clone();
                                        let cid_s = cid.to_string();
                                        std::thread::spawn(move || {
                                            for _ in 0..7 {
                                                if get_foreground_process_name()
                                                    .eq_ignore_ascii_case(&pn)
                                                {
                                                    std::thread::sleep(
                                                        std::time::Duration::from_millis(800),
                                                    );
                                                    break;
                                                }
                                                std::thread::sleep(
                                                    std::time::Duration::from_millis(500),
                                                );
                                            }
                                            st_toast.push_anomaly_rich(
                                                "auto_capsule_applied",
                                                "info",
                                                &title,
                                                &msg,
                                                &pn,
                                                "nav:backups",
                                                Vec::new(),
                                                Some(json!({ "primary_culprit": pl, "capsule_id": cid_s })),
                                            );
                                        });
                                    } else {
                                        state_wd.push_anomaly_rich(
                                            "auto_capsule_applied",
                                            "info",
                                            &title,
                                            &msg,
                                            &pname,
                                            "nav:backups",
                                            Vec::new(),
                                            Some(json!({ "primary_culprit": plow, "capsule_id": cid })),
                                        );
                                    }
                                }
                            } else {
                                // Explicit "Suggest Only" mode: notify AT MOST ONCE per app launch
                                // and respect a 60-minute per-app cooldown (never spam mid-match).
                                let now = Instant::now();
                                let sug_key = format!("auto_cap:{plow}");
                                let cooled = last_culprit_alert
                                    .get(&sug_key)
                                    .map(|t| now.duration_since(*t).as_secs() >= 3600)
                                    .unwrap_or(true);
                                let snoozed =
                                    state_wd.is_anomaly_snoozed("auto_capsule_suggest", &plow);
                                if !suggested_this_launch.contains(&plow) && cooled && !snoozed {
                                    suggested_this_launch.insert(plow.clone());
                                    last_culprit_alert.insert(sug_key, now);
                                    let (title, msg) =
                                        format_auto_opt_toast("suggest", &pname, cid);
                                    state_wd.push_anomaly_rich(
                                        "auto_capsule_suggest",
                                        "warn",
                                        &title,
                                        &msg,
                                        &pname,
                                        &format!("run_capsule:{cid}"),
                                        Vec::new(),
                                        Some(json!({ "primary_culprit": plow, "capsule_id": cid })),
                                    );
                                }
                            }
                        }
                    }
                }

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
        self.push_anomaly_rich(
            kind,
            severity,
            title,
            message,
            metric_badge,
            action_hint,
            culprits,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn push_anomaly_rich(
        &self,
        kind: &str,
        severity: &str,
        title: &str,
        message: &str,
        metric_badge: &str,
        action_hint: &str,
        culprits: Vec<Value>,
        meta: Option<Value>,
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
        let mut obj = Map::new();
        obj.insert("alert_id".into(), json!(format!("al_{now_ms}_{rnd:06x}")));
        obj.insert(
            "timestamp".into(),
            json!(Local::now().format("%H:%M:%S").to_string()),
        );
        obj.insert("created_ts".into(), json!(now_sec));
        obj.insert("kind".into(), json!(kind));
        obj.insert("severity".into(), json!(severity));
        obj.insert("title".into(), json!(title));
        obj.insert("message".into(), json!(message));
        obj.insert("metric_badge".into(), json!(metric_badge));
        obj.insert("action_hint".into(), json!(action_hint));
        obj.insert("culprits".into(), json!(culprits));
        obj.insert("os_notified".into(), json!(os_notified));
        if let Some(Value::Object(m)) = meta {
            for (k, v) in m {
                obj.insert(k, v);
            }
        }
        let alert = Value::Object(obj);
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.anomalies.insert(0, alert.clone());
        g.anomalies.truncate(20);
        alert
    }

    pub fn snooze_anomaly(&self, kind: &str, culprit: &str, duration_secs: u64) {
        let dur = std::time::Duration::from_secs(duration_secs.clamp(60, 86400));
        let until = Instant::now() + dur;
        let k = kind.trim().to_ascii_lowercase();
        let c = culprit.trim().to_ascii_lowercase();
        if let Ok(mut g) = self.inner.lock() {
            if k.is_empty() || k == "*" {
                g.snoozed_alerts.insert("*".to_string(), until);
            } else if c.is_empty() {
                g.snoozed_alerts.insert(k, until);
            } else {
                g.snoozed_alerts.insert(format!("{k}:{c}"), until);
            }
        }
    }

    pub fn is_anomaly_snoozed(&self, kind: &str, culprit: &str) -> bool {
        let now = Instant::now();
        let k = kind.trim().to_ascii_lowercase();
        let c = culprit.trim().to_ascii_lowercase();
        if let Ok(mut g) = self.inner.lock() {
            g.snoozed_alerts.retain(|_, until| *until > now);
            if g.snoozed_alerts.contains_key("*") || g.snoozed_alerts.contains_key(&k) {
                return true;
            }
            if !c.is_empty() && g.snoozed_alerts.contains_key(&format!("{k}:{c}")) {
                return true;
            }
        }
        false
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
            if let Some(target) = g
                .anomalies
                .iter()
                .find(|a| a.get("alert_id").and_then(Value::as_str) == Some(alert_id))
                .cloned()
                && let Some(kind) = target.get("kind").and_then(Value::as_str)
            {
                let until = Instant::now() + std::time::Duration::from_secs(1800);
                if let Some(prim) = target.get("primary_culprit").and_then(Value::as_str)
                    && !prim.is_empty()
                {
                    g.snoozed_alerts
                        .insert(format!("{}:{}", kind.to_ascii_lowercase(), prim.to_ascii_lowercase()), until);
                }
                if let Some(bg) = target
                    .get("top_bg_culprit")
                    .and_then(|v| v.get("name"))
                    .and_then(Value::as_str)
                    && !bg.is_empty()
                {
                    g.snoozed_alerts
                        .insert(format!("{}:{}", kind.to_ascii_lowercase(), bg.to_ascii_lowercase()), until);
                }
            }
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
                let (cat_key, loc_cat) = match f.category.as_str() {
                    "Fazlalık" => ("bloat", tr_en("Fazlalık", "Background Load")),
                    "Eksik" => ("missing", tr_en("Eksik", "Missing")),
                    "Performans" => ("performance", tr_en("Performans", "Performance")),
                    "Depolama" => ("storage", tr_en("Depolama", "Storage")),
                    "Güvenlik" => ("security", tr_en("Güvenlik", "Security")),
                    "Ağ" => ("network", tr_en("Ağ", "Network")),
                    "Başlangıç" => ("startup", tr_en("Başlangıç", "Startup")),
                    "Durum" => ("status", tr_en("Durum", "Status")),
                    other => ("other", other),
                };
                let (imp_key, loc_imp) = match f.impact.as_str() {
                    "Yüksek" => ("high", tr_en("Yüksek", "High")),
                    "Orta" => ("medium", tr_en("Orta", "Medium")),
                    "Düşük" => ("low", tr_en("Düşük", "Low")),
                    "Bilgi" => ("info", tr_en("Bilgi", "Info")),
                    "İyi" => ("good", tr_en("İyi", "Good")),
                    other => ("info", other),
                };
                json!({
                    "rec_id": f.rec_id,
                    "category": loc_cat,
                    "category_key": cat_key,
                    "title": f.title,
                    "impact": loc_imp,
                    "impact_key": imp_key,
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

fn format_auto_opt_toast(kind: &str, app: &str, cid: &str) -> (String, String) {
    let mode_lbl = crate::capsules::capsule_display_label(cid);
    let lang = crate::i18n::get_lang();
    let title = match lang {
        "tr" => "Akıllı Optimizasyon",
        "fr" => "Optimisation intelligente",
        "ru" => "Умная оптимизация",
        "zh" => "智能优化",
        "ja" => "スマート最適化",
        "es" => "Optimización inteligente",
        "de" => "Smarte Optimierung",
        "pt" => "Otimização inteligente",
        "ko" => "스마트 최적화",
        "it" => "Ottimizzazione smart",
        _ => "Smart Optimization",
    }
    .to_string();
    let msg = match (kind, lang) {
        ("applied", "tr") => {
            format!("{app} algılandı — {mode_lbl} aktif edildi. Kapanınca otomatik geri alınır.")
        }
        ("applied", "fr") => {
            format!("{app} détecté — {mode_lbl} activé. Restauration auto à la fermeture.")
        }
        ("applied", "ru") => {
            format!("Обнаружен {app} — включён «{mode_lbl}». Откат после закрытия.")
        }
        ("applied", "zh") => format!("检测到 {app} — 已切换至{mode_lbl}，关闭后自动恢复。"),
        ("applied", "ja") => format!("{app} を検出 — {mode_lbl}に切り替えました。終了時に元に戻ります。"),
        ("applied", "es") => {
            format!("{app} detectado — {mode_lbl} activado. Se restaura al cerrar.")
        }
        ("applied", "de") => {
            format!("{app} erkannt — {mode_lbl} aktiviert. Wird beim Beenden zurückgesetzt.")
        }
        ("applied", "pt") => {
            format!("{app} detectado — {mode_lbl} ativado. Restaura ao fechar.")
        }
        ("applied", "ko") => format!("{app} 감지됨 — {mode_lbl}로 전환되었습니다. 종료 시 자동 복원됩니다."),
        ("applied", "it") => {
            format!("{app} rilevato — {mode_lbl} attivata. Ripristino automatico alla chiusura.")
        }
        ("applied", _) => {
            format!("Detected {app} — Switched to {mode_lbl}. Restores automatically on exit.")
        }

        ("reverted", "tr") => format!("{app} kapandı — Önceki ayarlara otomatik dönüldü."),
        ("reverted", "fr") => format!("{app} fermé — Paramètres précédents restaurés."),
        ("reverted", "ru") => format!("{app} закрыт — Предыдущие настройки восстановлены."),
        ("reverted", "zh") => format!("{app} 已关闭 — 已自动恢复之前的设置。"),
        ("reverted", "ja") => format!("{app} が終了しました — 元の設定に戻しました。"),
        ("reverted", "es") => format!("{app} se cerró — Configuración anterior restaurada."),
        ("reverted", "de") => format!("{app} beendet — Vorherige Einstellungen wiederhergestellt."),
        ("reverted", "pt") => format!("{app} fechado — Configurações anteriores restauradas."),
        ("reverted", "ko") => format!("{app} 종료됨 — 이전 설정으로 복원되었습니다."),
        ("reverted", "it") => format!("{app} chiuso — Impostazioni precedenti ripristinate."),
        ("reverted", _) => format!("{app} closed — Previous settings restored."),

        (_, "tr") => format!("{app} algılandı — {mode_lbl} profiline tek tıkla geçebilirsin."),
        (_, "fr") => format!("{app} détecté — Activez {mode_lbl} en un clic."),
        (_, "ru") => format!("Обнаружен {app} — Включите «{mode_lbl}» в один клик."),
        (_, "zh") => format!("检测到 {app} — 可一键切换至{mode_lbl}。"),
        (_, "ja") => format!("{app} を検出 — ワンクリックで{mode_lbl}に切り替えられます。"),
        (_, "es") => format!("{app} detectado — Cambia a {mode_lbl} en un clic."),
        (_, "de") => format!("{app} erkannt — Mit 1 Klick zu {mode_lbl} wechseln."),
        (_, "pt") => format!("{app} detectado — Ative o {mode_lbl} em um clique."),
        (_, "ko") => format!("{app} 감지됨 — 한 번의 클릭으로 {mode_lbl}로 전환할 수 있습니다."),
        (_, "it") => format!("{app} rilevato — Passa a {mode_lbl} con un clic."),
        (_, _) => format!("Detected {app} — Switch to {mode_lbl} in one click."),
    };
    (title, msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anomaly_snooze_and_dismiss_auto_mute() {
        let st = AppState::new("test_tok".into(), false);
        assert!(!st.is_anomaly_snoozed("cpu_spike", "cs2.exe"));
        st.snooze_anomaly("cpu_spike", "CS2.EXE", 600);
        assert!(st.is_anomaly_snoozed("cpu_spike", "cs2.exe"));
        assert!(!st.is_anomaly_snoozed("cpu_spike", "chrome.exe"));

        let alert = st.push_anomaly_rich(
            "cpu_spike",
            "critical",
            "Spike",
            "Msg",
            "CPU 98%",
            "inspect_anomaly",
            vec![],
            Some(json!({
                "primary_culprit": "cs2.exe",
                "top_bg_culprit": { "name": "chrome.exe", "cpu_pct": 28.0 },
            })),
        );
        let aid = alert.get("alert_id").and_then(Value::as_str).unwrap();
        st.dismiss_anomaly(aid);
        assert!(st.is_anomaly_snoozed("cpu_spike", "chrome.exe"));
        assert!(!st.is_anomaly_snoozed("ram_pressure", "chrome.exe"));

        st.snooze_anomaly("*", "", 300);
        assert!(st.is_anomaly_snoozed("ram_pressure", "anything.exe"));
    }
}
