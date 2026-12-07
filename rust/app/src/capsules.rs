use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sysinfo::{ProcessesToUpdate, System};

use crate::backup_manager::{
    BackupSnapshot, capture_windows_settings_state, clean_disk_items_reversible,
    create_backup_snapshot, get_backup_snapshot, log_recycled_files, restore_backup_snapshot,
    update_snapshot_changes,
};
use crate::i18n::{fmt_thousands, tr_en, tr_en_string};
use crate::scanner::{
    DiagnosticFinding, DiskCleanupItem, DuplicateGroup, ScanResult, analyze_downloads_lifecycle,
    capture_system_snapshot, format_bytes, scan_c_drive_cleanup_items, send_to_recycle_bin,
};
use crate::sensors::apply_windows_cooling_policy;
use crate::settings_store::{load_settings, save_setting, save_settings};
use crate::win_helpers::{
    POWER_BALANCED, POWER_HIGH, hidden_command, read_hkcu_dword, run_hidden_command,
    set_active_power_scheme, write_hkcu_dword, write_hkcu_str,
};

pub const CAPSULE_GAMING: &str = "gaming";
pub const CAPSULE_BALANCED: &str = "balanced";
pub const CAPSULE_EDITING: &str = "editing";
pub const CAPSULE_WORKSTATION: &str = "workstation";
pub const CAPSULE_CUSTOM: &str = "custom";

pub const AUTO_CAPSULE_MODE_AUTO: &str = "auto";
pub const AUTO_CAPSULE_MODE_SUGGEST: &str = "suggest";

fn now_epoch_f64() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapsuleSpec {
    pub capsule_id: String,
    pub icon: String,
    pub title: String,
    pub subtitle: String,
    pub accent_color: String,
    pub highlights: Vec<String>,
    pub badge: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapsuleRunResult {
    pub capsule_id: String,
    pub ok: bool,
    pub summary: String,
    pub changes: Vec<String>,
    pub snapshot: BackupSnapshot,
    pub before_metrics: HashMap<String, f64>,
    pub after_metrics: HashMap<String, f64>,
    pub after_state: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DryRunSettingChange {
    pub key: String,
    pub category: String,
    pub name: String,
    pub current_value: String,
    pub target_value: String,
    pub already_optimal: bool,
    pub status_label: String,
    pub reversible: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapsuleDryRunPreview {
    pub capsule_id: String,
    pub capsule_title: String,
    pub capsule_icon: String,
    pub items: Vec<DryRunSettingChange>,
    pub will_change_count: usize,
    pub already_optimal_count: usize,
    pub total_checks: usize,
    pub estimated_cache_bytes: u64,
    pub estimated_cache_human: String,
    pub estimated_cache_files: usize,
    pub reversible: bool,
    pub reversibility_summary: String,
    pub custom_apps: Vec<String>,
    pub matching_running_apps: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapsuleDeltaReport {
    pub capsule_id: String,
    pub capsule_title: String,
    pub snapshot_id: String,
    pub reversible: bool,
    pub cleanup_batch_id: String,
    pub ram_before_mb: f64,
    pub ram_after_mb: f64,
    pub ram_delta_mb: f64,
    pub ram_delta_text: String,
    pub disk_before_gb: f64,
    pub disk_after_gb: f64,
    pub disk_delta_mb: f64,
    pub disk_delta_text: String,
    pub cache_freed_mb: f64,
    pub process_before: i64,
    pub process_after: i64,
    pub process_delta: i64,
    pub service_before: i64,
    pub service_after: i64,
    pub service_delta: i64,
    pub changed_settings_count: usize,
    pub already_optimal_count: usize,
    pub changed_settings: Vec<HashMap<String, String>>,
    pub summary_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickCheckCategory {
    pub cat_id: String,
    pub icon: String,
    pub title: String,
    pub status_text: String,
    pub detail_text: String,
    pub severity: String,
    pub can_auto_fix: bool,
    pub target_section: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateSafetyAdvice {
    pub risk_level: String,
    pub badge_text: String,
    pub why_duplicate: String,
    pub safe_recommendation: String,
    pub default_selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingAutoFixPlan {
    pub finding_id: String,
    pub action_title: String,
    pub steps: Vec<String>,
    pub safety_note: String,
    pub warning_note: String,
}

pub fn get_capsule_specs(custom_apps: Option<&[String]>) -> Vec<CapsuleSpec> {
    let apps: Vec<String> = match custom_apps {
        Some(list) => list
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        None => Vec::new(),
    };

    let custom_sub = if !apps.is_empty() {
        let preview = apps.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
        let dots = if apps.len() > 3 { "..." } else { "" };
        tr_en_string(
            format!("Seçili uygulamalar: {preview}{dots}"),
            format!("Selected apps: {preview}{dots}"),
        )
    } else {
        tr_en(
            "Kendi seçtiğin uygulamalar için özel öncelik & performans kapsülü",
            "Build a tailored priority & performance capsule for your chosen apps",
        )
        .to_string()
    };
    let custom_badge = if !apps.is_empty() {
        let n = apps.len();
        tr_en_string(format!("{n} Uygulama"), format!("{n} Apps"))
    } else {
        tr_en("Özelleştir", "Customize").to_string()
    };

    vec![
        CapsuleSpec {
            capsule_id: CAPSULE_GAMING.into(),
            icon: "🎮".into(),
            title: tr_en("Oyun Kapsülü", "Optimize for Gaming").into(),
            subtitle: tr_en(
                "Maksimum FPS, düşük gecikme ve sıfır arka plan kesintisi",
                "Max FPS, low input latency & zero background interrupts",
            )
            .into(),
            accent_color: "#818CF8".into(),
            highlights: vec![
                tr_en(
                    "• Yüksek Performans güç planı & Aktif Soğutma",
                    "• High Performance power plan & Active Cooling",
                )
                .into(),
                tr_en(
                    "• Windows Oyun Modu AÇIK + Xbox Game DVR KAPALI",
                    "• Windows Game Mode ON + Xbox Game DVR OFF",
                )
                .into(),
                tr_en(
                    "• Düşük DWM gecikmesi + DNS & önbellek temizliği",
                    "• Low DWM latency + DNS & cache cleanup",
                )
                .into(),
            ],
            badge: tr_en("FPS & Gecikme", "FPS & Latency").into(),
        },
        CapsuleSpec {
            capsule_id: CAPSULE_BALANCED.into(),
            icon: "🌿".into(),
            title: tr_en("Dengeli / Günlük Kullanım", "Balanced / Daily Use").into(),
            subtitle: tr_en(
                "Tarayıcı, film/dizi izleme, sosyal medya ve sessiz günlük akış için ideal",
                "Ideal for web browsing, movies/streaming, social media & quiet daily use",
            )
            .into(),
            accent_color: "#4ADE80".into(),
            highlights: vec![
                tr_en(
                    "• Dengeli güç planı & sessiz/serin fan politikası",
                    "• Balanced power plan & whisper-quiet cooling policy",
                )
                .into(),
                tr_en(
                    "• Akıcı tarayıcı & video akışı (Game DVR kapalı, net arayüz)",
                    "• Smooth browser & video playback (Game DVR off, crisp UI)",
                )
                .into(),
                tr_en(
                    "• Hızlı sayfa yükleme için DNS yenileme + güvenli önbellek temizliği",
                    "• DNS flush for snappy browsing + safe temp cache cleanup",
                )
                .into(),
            ],
            badge: tr_en("Günlük & Medya", "Daily & Media").into(),
        },
        CapsuleSpec {
            capsule_id: CAPSULE_EDITING.into(),
            icon: "🎬".into(),
            title: tr_en("Kurgu & Tasarım", "Optimize for Editing").into(),
            subtitle: tr_en(
                "Premiere, DaVinci, After Effects, Blender & Photoshop için kararlı hız",
                "Steady throughput for Premiere, DaVinci, Blender & Photoshop",
            )
            .into(),
            accent_color: "#38BDF8".into(),
            highlights: vec![
                tr_en(
                    "• Yüksek Performans güç + GPU NVENC için Game DVR KAPALI",
                    "• High Performance power + Game DVR OFF to free NVENC",
                )
                .into(),
                tr_en(
                    "• Medya / geçici önbellek temizliği (projelere dokunmaz)",
                    "• Safe media/temp cache cleanup (projects untouched)",
                )
                .into(),
                tr_en(
                    "• Görsel netlik korunur + Aktif termal soğutma",
                    "• Clean UI preserved + Active thermal cooling",
                )
                .into(),
            ],
            badge: tr_en("Render & RAM", "Render & RAM").into(),
        },
        CapsuleSpec {
            capsule_id: CAPSULE_WORKSTATION.into(),
            icon: "💻".into(),
            title: tr_en("İş İstasyonu", "Optimize for Workstation").into(),
            subtitle: tr_en(
                "Yazılım geliştirme, yerel AI ve çoklu görev için dengeli verimlilik",
                "Balanced efficiency for coding, local AI & heavy multitasking",
            )
            .into(),
            accent_color: "#22C55E".into(),
            highlights: vec![
                tr_en(
                    "• Dengeli güç planı & akıcı standart masaüstü efektleri",
                    "• Balanced power plan & smooth standard UI effects",
                )
                .into(),
                tr_en(
                    "• DNS yenileme + geçici önbellek temizliği",
                    "• DNS flush + safe temporary cache cleanup",
                )
                .into(),
                tr_en(
                    "• Geliştirici diskleri (Ollama/HF/WSL2/npm) korunur",
                    "• Dev caches (Ollama/HF/WSL2/npm) safely preserved",
                )
                .into(),
            ],
            badge: tr_en("Kod & AI", "Dev & AI").into(),
        },
        CapsuleSpec {
            capsule_id: CAPSULE_CUSTOM.into(),
            icon: "🧩".into(),
            title: tr_en("Özel Uygulamalar", "Optimize for Custom Apps").into(),
            subtitle: custom_sub,
            accent_color: "#F59E0B".into(),
            highlights: vec![
                tr_en(
                    "• Seçtiğin uygulamalara canlı Yüksek CPU Önceliği verir",
                    "• Boosts live CPU priority for your chosen apps",
                )
                .into(),
                tr_en(
                    "• Yüksek Performans güç planı + Game DVR KAPALI",
                    "• High Performance power + Game DVR OFF",
                )
                .into(),
                tr_en(
                    "• %100 geri alınabilir otomatik Snapshot yedeği",
                    "• 100% reversible automatic Snapshot backup",
                )
                .into(),
            ],
            badge: custom_badge,
        },
    ]
}

const COMMON_APP_SUGGESTIONS: &[(&str, &str)] = &[
    ("DaVinci Resolve", "Resolve.exe"),
    ("Adobe Premiere Pro", "Adobe Premiere Pro.exe"),
    ("Adobe After Effects", "AfterFX.exe"),
    ("Adobe Photoshop", "Photoshop.exe"),
    ("Blender", "blender.exe"),
    ("OBS Studio", "obs64.exe"),
    ("Visual Studio Code", "Code.exe"),
    ("Google Chrome", "chrome.exe"),
    ("Discord", "Discord.exe"),
    ("Valorant", "VALORANT-Win64-Shipping.exe"),
    ("CS2", "cs2.exe"),
    ("League of Legends", "League of Legends.exe"),
];

const SYSTEM_PROCS_IGNORE: &[&str] = &[
    "svchost.exe",
    "system",
    "registry",
    "idle",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "dwm.exe",
    "explorer.exe",
    "conhost.exe",
    "runtimebroker.exe",
    "searchhost.exe",
    "taskhostw.exe",
    "sihost.exe",
    "ctfmon.exe",
    "fontdrvhost.exe",
    "smss.exe",
    "spoolsv.exe",
    "memory compression",
    "system idle process",
    "audiodg.exe",
    "dllhost.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "textinputhost.exe",
    "applicationframehost.exe",
    "securityhealthservice.exe",
    "msmpeng.exe",
];

pub fn discover_user_apps(limit: usize) -> Vec<(String, String)> {
    let mut order: Vec<(String, String)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (label, exe) in COMMON_APP_SUGGESTIONS {
        let low = exe.to_ascii_lowercase();
        if seen.insert(low.clone()) {
            order.push(((*label).to_string(), low));
        }
    }

    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let mut running: Vec<(String, String, u64)> = Vec::new();
    for p in sys.processes().values() {
        let name = p.name().to_string_lossy().to_string();
        let low = name.to_ascii_lowercase();
        if !low.ends_with(".exe")
            || SYSTEM_PROCS_IGNORE.contains(&low.as_str())
            || seen.contains(&low)
        {
            continue;
        }
        let rss = p.memory();
        if rss >= 40 * 1024 * 1024 {
            let stem = Path::new(&name)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| name.clone());
            running.push((format!("{stem} ({name})"), low, rss));
        }
    }
    running.sort_by_key(|a| std::cmp::Reverse(a.2));
    for (lbl, low, _) in running {
        if seen.insert(low.clone()) {
            order.push((lbl, low));
        }
    }
    order.truncate(limit);
    order
}

fn estimate_reclaimable_temp_cache(scan_result: Option<&ScanResult>) -> (u64, usize) {
    if let Some(sr) = scan_result
        && !sr.junk_categories.is_empty()
    {
        let b: u64 = sr.junk_categories.iter().map(|c| c.total_bytes).sum();
        let f: usize = sr
            .junk_categories
            .iter()
            .map(|c| c.file_count as usize)
            .sum();
        return (b, f);
    }
    let tmp = std::env::temp_dir();
    let mut bytes = 0u64;
    let mut files = 0usize;
    if let Ok(rd) = fs::read_dir(&tmp) {
        for (idx, entry) in rd.flatten().enumerate() {
            if idx >= 450 {
                break;
            }
            let p = entry.path();
            if p.is_file()
                && !p.is_symlink()
                && let Ok(m) = entry.metadata()
            {
                bytes = bytes.saturating_add(m.len());
                files += 1;
            }
        }
    }
    (bytes, files)
}

fn count_matching_custom_processes(apps: &[String]) -> (usize, usize) {
    if apps.is_empty() {
        return (0, 0);
    }
    let tokens: Vec<String> = apps
        .iter()
        .map(|a| normalize_proc_token(a))
        .filter(|s| !s.is_empty())
        .collect();
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let mut matching = 0usize;
    let mut already_hi = 0usize;
    for (pid, p) in sys.processes() {
        let pname = p.name().to_string_lossy().to_ascii_lowercase();
        let stem = pname.strip_suffix(".exe").unwrap_or(&pname);
        if tokens.iter().any(|tok| {
            let tstem = tok.strip_suffix(".exe").unwrap_or(tok);
            pname.contains(tok) || stem == tstem || tok.contains(&pname)
        }) {
            matching += 1;
            if is_process_high_priority(pid.as_u32()) {
                already_hi += 1;
            }
        }
    }
    (matching, already_hi)
}

#[cfg(windows)]
fn is_process_high_priority(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        ABOVE_NORMAL_PRIORITY_CLASS, GetPriorityClass, HIGH_PRIORITY_CLASS, OpenProcess,
        PROCESS_QUERY_LIMITED_INFORMATION, REALTIME_PRIORITY_CLASS,
    };
    // SAFETY: Standard Win32 handle open/query/close with validity checks.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let prio = GetPriorityClass(h);
        CloseHandle(h);
        prio == ABOVE_NORMAL_PRIORITY_CLASS
            || prio == HIGH_PRIORITY_CLASS
            || prio == REALTIME_PRIORITY_CLASS
    }
}

#[cfg(not(windows))]
fn is_process_high_priority(_pid: u32) -> bool {
    false
}

#[cfg(windows)]
fn set_process_priority(pid: u32, class: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_SET_INFORMATION, SetPriorityClass,
    };
    // SAFETY: Standard Win32 handle open/set/close.
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let ok = SetPriorityClass(h, class) != 0;
        CloseHandle(h);
        ok
    }
}

#[cfg(windows)]
fn empty_process_working_set(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::EmptyWorkingSet;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_SET_QUOTA,
    };
    // SAFETY: Standard Win32 handle open/EmptyWorkingSet/close.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA, 0, pid);
        if h.is_null() {
            return false;
        }
        let ok = EmptyWorkingSet(h) != 0;
        CloseHandle(h);
        ok
    }
}

fn boost_selected_processes(apps: &[String]) -> usize {
    if apps.is_empty() {
        return 0;
    }
    let tokens: Vec<String> = apps
        .iter()
        .map(|a| normalize_proc_token(a))
        .filter(|s| !s.is_empty())
        .collect();
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let mut boosted = 0usize;
    #[cfg(windows)]
    let class = windows_sys::Win32::System::Threading::ABOVE_NORMAL_PRIORITY_CLASS;
    for (pid, p) in sys.processes() {
        let pname = p.name().to_string_lossy().to_ascii_lowercase();
        let stem = pname.strip_suffix(".exe").unwrap_or(&pname);
        if tokens.iter().any(|tok| {
            let tstem = tok.strip_suffix(".exe").unwrap_or(tok);
            pname.contains(tok) || stem == tstem || tok.contains(&pname)
        }) {
            #[cfg(windows)]
            if set_process_priority(pid.as_u32(), class) {
                boosted += 1;
            }
            #[cfg(not(windows))]
            let _ = (pid, &mut boosted);
        }
    }
    boosted
}

pub fn preview_capsule_changes(
    capsule_id: &str,
    scan_result: Option<&ScanResult>,
    custom_apps: Option<&[String]>,
) -> CapsuleDryRunPreview {
    let cur = capture_windows_settings_state();
    let cur_guid = cur
        .get("power_guid")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let cur_power_name = cur
        .get("power_name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| tr_en("Bilinmiyor", "Unknown"))
        .to_string();
    let cur_gm = cur.get("game_mode").and_then(Value::as_i64).unwrap_or(1);
    let cur_dvr = cur.get("game_dvr").and_then(Value::as_i64).unwrap_or(1);
    let cur_cap = cur.get("app_capture").and_then(Value::as_i64).unwrap_or(1);
    let cur_trans = cur.get("transparency").and_then(Value::as_i64).unwrap_or(1);
    let cur_anim = cur
        .get("min_animate")
        .and_then(Value::as_str)
        .unwrap_or("1")
        .to_string();

    let saved = load_settings();
    let dns_recent = (now_epoch_f64()
        - saved
            .get("dns_flushed_at")
            .and_then(Value::as_f64)
            .unwrap_or(0.0))
        < 900.0;
    let apps: Vec<String> = match custom_apps {
        Some(list) => list
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        None => saved
            .get("custom_capsule_apps")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default(),
    };

    let (est_bytes, est_files) = estimate_reclaimable_temp_cache(scan_result);
    let est_human = format_bytes(est_bytes);

    let status_lbl = |opt: bool| -> String {
        if opt {
            tr_en("Zaten Optimize", "Already Optimized").to_string()
        } else {
            tr_en("Değiştirilecek", "Will Change").to_string()
        }
    };

    let mut items = Vec::new();
    let mut matching_running = 0usize;

    // 1) power_plan (ALL)
    let (tgt_guid, tgt_name) = if matches!(
        capsule_id,
        CAPSULE_GAMING | CAPSULE_EDITING | CAPSULE_CUSTOM
    ) {
        (POWER_HIGH, tr_en("Yüksek Performans", "High Performance"))
    } else {
        (POWER_BALANCED, tr_en("Dengeli", "Balanced"))
    };
    let power_opt = cur_guid == tgt_guid;
    items.push(DryRunSettingChange {
        key: "power_plan".into(),
        category: tr_en("Güç Planı", "Power Plan").into(),
        name: tr_en("Windows Aktif Güç Planı", "Active Windows Power Plan").into(),
        current_value: cur_power_name,
        target_value: tgt_name.into(),
        already_optimal: power_opt,
        status_label: status_lbl(power_opt),
        reversible: true,
        detail: format!("powercfg /setactive ({}...)", &tgt_guid[..8]),
    });

    // 2) game_mode (gaming, editing, custom)
    if matches!(
        capsule_id,
        CAPSULE_GAMING | CAPSULE_EDITING | CAPSULE_CUSTOM
    ) {
        let gm_opt = cur_gm == 1;
        items.push(DryRunSettingChange {
            key: "game_mode".into(),
            category: tr_en("Windows Oyun Modu", "Windows Game Mode").into(),
            name: "AutoGameModeEnabled".into(),
            current_value: if cur_gm == 1 {
                tr_en_string(format!("Açık ({cur_gm})"), format!("Enabled ({cur_gm})"))
            } else {
                tr_en_string(format!("Kapalı ({cur_gm})"), format!("Disabled ({cur_gm})"))
            },
            target_value: tr_en("Açık (1)", "Enabled (1)").into(),
            already_optimal: gm_opt,
            status_label: status_lbl(gm_opt),
            reversible: true,
            detail: r"HKCU\Software\Microsoft\GameBar\AutoGameModeEnabled".into(),
        });
    }

    // 3) game_dvr (gaming, balanced, editing, custom)
    if matches!(
        capsule_id,
        CAPSULE_GAMING | CAPSULE_BALANCED | CAPSULE_EDITING | CAPSULE_CUSTOM
    ) {
        let dvr_opt = cur_dvr == 0 && cur_cap == 0;
        items.push(DryRunSettingChange {
            key: "game_dvr".into(),
            category: "Xbox Game DVR".into(),
            name: tr_en(
                "Arka Plan Video Kaydı (Game DVR)",
                "Background Capture (Game DVR)",
            )
            .into(),
            current_value: format!("GameDVR_Enabled: {cur_dvr} • AppCapture: {cur_cap}"),
            target_value: "GameDVR_Enabled: 0 • AppCapture: 0".into(),
            already_optimal: dvr_opt,
            status_label: status_lbl(dvr_opt),
            reversible: true,
            detail: r"HKCU\System\GameConfigStore\GameDVR_Enabled".into(),
        });
    }

    // 4) visual_effects (gaming, balanced, editing, workstation)
    if matches!(
        capsule_id,
        CAPSULE_GAMING | CAPSULE_BALANCED | CAPSULE_EDITING | CAPSULE_WORKSTATION
    ) {
        let (vis_opt, tgt_val, det) = if capsule_id == CAPSULE_GAMING {
            (
                cur_trans == 0 && cur_anim == "0",
                "Transparency: 0 • MinAnimate: 0",
                tr_en("Düşük DWM gecikmesi modu", "Low DWM latency mode"),
            )
        } else {
            (
                cur_trans == 1 && cur_anim == "1",
                "Transparency: 1 • MinAnimate: 1",
                tr_en(
                    "Standart masaüstü görsel akıcılığı",
                    "Standard desktop visual fluidity",
                ),
            )
        };
        items.push(DryRunSettingChange {
            key: "visual_effects".into(),
            category: tr_en("Görsel Efektler", "Visual Effects").into(),
            name: tr_en(
                "Saydamlık & Pencere Animasyonları",
                "Transparency & Window Animations",
            )
            .into(),
            current_value: format!("Transparency: {cur_trans} • MinAnimate: {cur_anim}"),
            target_value: tgt_val.into(),
            already_optimal: vis_opt,
            status_label: status_lbl(vis_opt),
            reversible: true,
            detail: det.into(),
        });
    }

    // 5) cooling_policy (gaming, editing, custom, balanced)
    if matches!(
        capsule_id,
        CAPSULE_GAMING | CAPSULE_EDITING | CAPSULE_CUSTOM | CAPSULE_BALANCED
    ) {
        let want_active = capsule_id != CAPSULE_BALANCED;
        let cur_fan_prof = saved
            .get("fan_profile")
            .and_then(Value::as_str)
            .unwrap_or("Otomatik");
        let cool_opt =
            (want_active && cur_fan_prof != "Sessiz") || (!want_active && cur_fan_prof == "Sessiz");
        items.push(DryRunSettingChange {
            key: "cooling_policy".into(),
            category: tr_en("Soğutma Politikası", "Cooling Policy").into(),
            name: tr_en(
                "Sistem Termal / Fan Politikası",
                "System Thermal / Cooling Policy",
            )
            .into(),
            current_value: if cur_fan_prof == "Sessiz" {
                tr_en("Sessiz / Pasif", "Quiet / Passive")
            } else {
                tr_en("Aktif Soğutma", "Active Cooling")
            }
            .into(),
            target_value: if want_active {
                tr_en("Aktif Soğutma", "Active Cooling")
            } else {
                tr_en("Sessiz / Pasif Soğutma", "Quiet / Passive Cooling")
            }
            .into(),
            already_optimal: cool_opt,
            status_label: status_lbl(cool_opt),
            reversible: true,
            detail: "powercfg /SETACVALUEINDEX SUB_PROCESSOR SYSCOOLPOL".into(),
        });
    }

    // 6) custom_apps_priority (ONLY custom)
    if capsule_id == CAPSULE_CUSTOM {
        let (mr, ah) = count_matching_custom_processes(&apps);
        matching_running = mr;
        if apps.is_empty() {
            items.push(DryRunSettingChange {
                key: "custom_apps_priority".into(),
                category: tr_en("Süreç Önceliği", "Process Priority").into(),
                name: tr_en("Özel Uygulama CPU Önceliği", "Custom App CPU Priority").into(),
                current_value: tr_en("Uygulama seçilmedi", "No apps selected").into(),
                target_value: tr_en(
                    "Seçilen uygulamalar → Yüksek Öncelik",
                    "Selected apps → Above Normal",
                )
                .into(),
                already_optimal: false,
                status_label: tr_en("Seçim Gerekli", "Selection Needed").into(),
                reversible: true,
                detail: tr_en(
                    "Süreç önceliği yalnızca çalışan uygulamalara oturum süresince uygulanır.",
                    "Applied to running matching processes for the session.",
                )
                .into(),
            });
        } else {
            let prio_opt = matching_running > 0 && ah >= matching_running;
            let n = apps.len();
            let det = format!(
                "{}{}",
                apps.iter().take(4).cloned().collect::<Vec<_>>().join(", "),
                if apps.len() > 4 { "..." } else { "" }
            );
            items.push(DryRunSettingChange {
                key: "custom_apps_priority".into(),
                category: tr_en("Süreç Önceliği", "Process Priority").into(),
                name: tr_en_string(
                    format!("Özel Uygulamalar ({n} kayıtlı)"),
                    format!("Custom Apps ({n} configured)"),
                ),
                current_value: tr_en_string(
                    format!("{matching_running} çalışan süreç ({ah} yüksek öncelikte)"),
                    format!("{matching_running} running ({ah} already boosted)"),
                ),
                target_value: tr_en("ABOVE_NORMAL CPU Önceliği", "ABOVE_NORMAL CPU Priority")
                    .into(),
                already_optimal: prio_opt,
                status_label: status_lbl(prio_opt),
                reversible: true,
                detail: det,
            });
        }
    }

    // 7) dns_cache (gaming, balanced, editing, workstation)
    if matches!(
        capsule_id,
        CAPSULE_GAMING | CAPSULE_BALANCED | CAPSULE_EDITING | CAPSULE_WORKSTATION
    ) {
        items.push(DryRunSettingChange {
            key: "dns_cache".into(),
            category: "DNS".into(),
            name: tr_en("DNS Çözümleyici Önbelleği", "DNS Resolver Cache").into(),
            current_value: if dns_recent {
                tr_en("Yakın zamanda yenilendi", "Recently flushed")
            } else {
                tr_en("Mevcut önbellek", "Cached entries")
            }
            .into(),
            target_value: tr_en(
                "Yenilenir (ipconfig /flushdns)",
                "Flushed (ipconfig /flushdns)",
            )
            .into(),
            already_optimal: dns_recent,
            status_label: status_lbl(dns_recent),
            reversible: true,
            detail: tr_en(
                "Güvenli ağ yenilemesi — bağlantı koparmaz, otomatik yeniden oluşur.",
                "Safe resolver refresh — automatically rebuilds on demand.",
            )
            .into(),
        });
    }

    // 8) temp_cache (ALL)
    let cache_opt = est_bytes < 1024 * 1024;
    let nf = fmt_thousands(est_files as u64);
    items.push(DryRunSettingChange {
        key: "temp_cache".into(),
        category: tr_en("Önbellek", "Cache").into(),
        name: tr_en(
            "Geçici Dosya & Sistem Önbelleği",
            "Temp Files & System Cache",
        )
        .into(),
        current_value: if cache_opt {
            tr_en("Temiz (< 1 MB)", "Clean (< 1 MB)").into()
        } else {
            tr_en_string(
                format!("{est_human} ({nf} dosya)"),
                format!("{est_human} ({nf} files)"),
            )
        },
        target_value: if cache_opt {
            tr_en("Değişiklik yok", "No change needed")
        } else {
            tr_en(
                "Geri Alınabilir Kasaya Taşınır",
                "Moved to Reversible Vault",
            )
        }
        .into(),
        already_optimal: cache_opt,
        status_label: status_lbl(cache_opt),
        reversible: true,
        detail: tr_en(
            "Dosyalar kalıcı silinmez; Snapshot geri alındığında orijinal konumuna döner.",
            "Files are vaulted, not permanently deleted; restored on snapshot revert.",
        )
        .into(),
    });

    let specs = get_capsule_specs(Some(&apps));
    let spec = specs.iter().find(|s| s.capsule_id == capsule_id);
    let capsule_title = spec
        .map(|s| s.title.clone())
        .unwrap_or_else(|| capsule_id.to_string());
    let capsule_icon = spec
        .map(|s| s.icon.clone())
        .unwrap_or_else(|| "⚡".to_string());

    let will_change_count = items.iter().filter(|i| !i.already_optimal).count();
    let already_optimal_count = items.iter().filter(|i| i.already_optimal).count();
    let total_checks = items.len();

    CapsuleDryRunPreview {
        capsule_id: capsule_id.to_string(),
        capsule_title,
        capsule_icon,
        items,
        will_change_count,
        already_optimal_count,
        total_checks,
        estimated_cache_bytes: est_bytes,
        estimated_cache_human: est_human,
        estimated_cache_files: est_files,
        reversible: true,
        reversibility_summary: tr_en(
            "%100 Geri Alınabilir — İşlem öncesi otomatik Snapshot + Geri Alınabilir Önbellek Kasası oluşturulur.",
            "100% Reversible — Automatic Snapshot + Reversible Cache Vault created before changes.",
        ).into(),
        custom_apps: apps,
        matching_running_apps: matching_running,
    }
}

fn build_reversible_temp_items(scan_result: Option<&ScanResult>) -> Vec<DiskCleanupItem> {
    if let Some(sr) = scan_result
        && !sr.junk_categories.is_empty()
    {
        return sr
            .junk_categories
            .iter()
            .enumerate()
            .map(|(idx, c)| DiskCleanupItem {
                item_id: format!("cap_tmp_{idx}"),
                category: tr_en("Önbellek", "Cache").into(),
                name: c.name.clone(),
                description: String::new(),
                path: c.path.clone(),
                total_bytes: c.total_bytes,
                file_count: c.file_count,
                is_file_target: false,
                is_cookie: false,
                default_selected: true,
                glob_pattern: String::new(),
            })
            .collect();
    }
    vec![DiskCleanupItem {
        item_id: "cap_tmp_0".into(),
        category: tr_en("Önbellek", "Cache").into(),
        name: "Temp (%TEMP%)".into(),
        description: String::new(),
        path: std::env::temp_dir().to_string_lossy().to_string(),
        total_bytes: 0,
        file_count: 0,
        is_file_target: false,
        is_cookie: false,
        default_selected: true,
        glob_pattern: String::new(),
    }]
}

fn capsule_display_label(capsule_id: &str) -> String {
    match capsule_id {
        CAPSULE_GAMING => tr_en("🎮 Oyun Kapsülü", "🎮 Gaming Capsule"),
        CAPSULE_BALANCED => tr_en(
            "🌿 Dengeli / Günlük Kullanım Kapsülü",
            "🌿 Balanced / Daily Use Capsule",
        ),
        CAPSULE_EDITING => tr_en("🎬 Kurgu & Tasarım Kapsülü", "🎬 Editing Capsule"),
        CAPSULE_WORKSTATION => tr_en("💻 İş İstasyonu Kapsülü", "💻 Workstation Capsule"),
        CAPSULE_CUSTOM => tr_en("🧩 Özel Uygulama Kapsülü", "🧩 Custom Apps Capsule"),
        _ => capsule_id,
    }
    .to_string()
}

pub fn run_capsule(
    capsule_id: &str,
    scan_result: Option<&ScanResult>,
    custom_apps: Option<&[String]>,
    trigger_app: &str,
    is_auto_trigger: bool,
) -> CapsuleRunResult {
    let cap_label = capsule_display_label(capsule_id);
    let snap_label = if is_auto_trigger && !trigger_app.is_empty() {
        tr_en_string(
            format!("🤖 Oto: {cap_label} ({trigger_app})"),
            format!("🤖 Auto: {cap_label} ({trigger_app})"),
        )
    } else {
        cap_label.clone()
    };

    let before_metrics = capture_system_snapshot();
    let mut before_state = capture_windows_settings_state();
    if is_auto_trigger {
        before_state.insert("auto_triggered".into(), json!(true));
    }
    if !trigger_app.is_empty() {
        before_state.insert("trigger_app".into(), json!(trigger_app));
    }
    let snapshot = create_backup_snapshot(&snap_label, capsule_id, Some(before_state), Vec::new());

    let mut changes = Vec::new();
    let mut warnings = Vec::new();
    let mut extra_before = Map::new();

    let flush_dns = |changes: &mut Vec<String>, warnings: &mut Vec<String>| {
        let (ok, _, err) = run_hidden_command(&["ipconfig", "/flushdns"], 8.0);
        if ok {
            save_setting("dns_flushed_at", json!(now_epoch_f64()));
            changes.push(tr_en("DNS Önbelleği → Yenilendi", "DNS Cache → Flushed").into());
        } else if !err.is_empty() {
            warnings.push(err);
        }
    };

    match capsule_id {
        CAPSULE_GAMING => {
            let (ok, err) = set_active_power_scheme(POWER_HIGH);
            if ok {
                changes.push(
                    tr_en(
                        "Güç Planı → Yüksek Performans",
                        "Power Plan → High Performance",
                    )
                    .into(),
                );
            } else {
                warnings.push(err);
            }
            let (ok, err) =
                write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1);
            if ok {
                changes.push(tr_en("Windows Oyun Modu → AÇIK", "Windows Game Mode → ON").into());
            } else {
                warnings.push(err);
            }
            let (ok1, _) = write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0);
            let (ok2, _) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                0,
            );
            if ok1 && ok2 {
                changes.push("Xbox Game DVR → KAPALI".into());
            }
            let (ok3, _) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "EnableTransparency",
                0,
            );
            let (ok4, _) =
                write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "0");
            if ok3 && ok4 {
                changes.push(
                    tr_en(
                        "Görsel Efektler → Düşük DWM Gecikmesi",
                        "Visual Effects → Low DWM Latency",
                    )
                    .into(),
                );
            }
            let (ok_c, _) = apply_windows_cooling_policy(true);
            if ok_c {
                changes.push(
                    tr_en(
                        "Soğutma Politikası → Aktif Soğutma",
                        "Cooling Policy → Active Cooling",
                    )
                    .into(),
                );
            }
            flush_dns(&mut changes, &mut warnings);
            if crate::ecoqos::is_ecoqos_enabled() {
                let (recs, summary) =
                    crate::ecoqos::apply_ecoqos_for_capsule(CAPSULE_GAMING, trigger_app);
                if !recs.is_empty() {
                    extra_before.insert(
                        "ecoqos_backup".into(),
                        crate::ecoqos::serialize_ecoqos_backup(&recs),
                    );
                }
                changes.push(summary);
            }
        }
        CAPSULE_BALANCED => {
            let (ok, err) = set_active_power_scheme(POWER_BALANCED);
            if ok {
                changes.push(tr_en("Güç Planı → Dengeli", "Power Plan → Balanced").into());
            } else {
                warnings.push(err);
            }
            let (ok1, _) = write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0);
            let (ok2, _) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                0,
            );
            if ok1 && ok2 {
                changes.push("Xbox Game DVR → KAPALI".into());
            }
            let (ok3, _) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "EnableTransparency",
                1,
            );
            let (ok4, _) =
                write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1");
            if ok3 && ok4 {
                changes.push(
                    tr_en(
                        "Görsel Efektler → Standart Akıcı",
                        "Visual Effects → Standard Smooth",
                    )
                    .into(),
                );
            }
            let (ok_c, _) = apply_windows_cooling_policy(false);
            if ok_c {
                changes.push(
                    tr_en(
                        "Soğutma Politikası → Sessiz / Pasif",
                        "Cooling Policy → Quiet / Passive",
                    )
                    .into(),
                );
            }
            flush_dns(&mut changes, &mut warnings);
            if crate::ecoqos::get_ecoqos_status(false).active {
                let (restored, _) = crate::ecoqos::revert_ecoqos_from_backup(None);
                if restored > 0 {
                    changes.push(tr_en_string(
                        format!("EcoQoS → {restored} süreç normal önceliğe döndürüldü"),
                        format!("EcoQoS → Restored {restored} process(es) to normal priority"),
                    ));
                }
            }
        }
        CAPSULE_EDITING => {
            let (ok, err) = set_active_power_scheme(POWER_HIGH);
            if ok {
                changes.push(
                    tr_en(
                        "Güç Planı → Yüksek Performans",
                        "Power Plan → High Performance",
                    )
                    .into(),
                );
            } else {
                warnings.push(err);
            }
            let (ok, _) = write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1);
            if ok {
                changes.push(tr_en("Windows Oyun Modu → AÇIK", "Windows Game Mode → ON").into());
            }
            let (ok1, _) = write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0);
            let (ok2, _) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                0,
            );
            if ok1 && ok2 {
                changes.push("Xbox Game DVR → KAPALI".into());
            }
            let (ok3, _) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "EnableTransparency",
                1,
            );
            let (ok4, _) =
                write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1");
            if ok3 && ok4 {
                changes.push(
                    tr_en(
                        "Görsel Efektler → Standart Netlik",
                        "Visual Effects → Crisp Standard",
                    )
                    .into(),
                );
            }
            let (ok_c, _) = apply_windows_cooling_policy(true);
            if ok_c {
                changes.push(
                    tr_en(
                        "Soğutma Politikası → Aktif Soğutma",
                        "Cooling Policy → Active Cooling",
                    )
                    .into(),
                );
            }
            flush_dns(&mut changes, &mut warnings);
            if crate::ecoqos::is_ecoqos_enabled() {
                let (recs, summary) =
                    crate::ecoqos::apply_ecoqos_for_capsule(CAPSULE_EDITING, trigger_app);
                if !recs.is_empty() {
                    extra_before.insert(
                        "ecoqos_backup".into(),
                        crate::ecoqos::serialize_ecoqos_backup(&recs),
                    );
                }
                changes.push(summary);
            }
        }
        CAPSULE_WORKSTATION => {
            let (ok, err) = set_active_power_scheme(POWER_BALANCED);
            if ok {
                changes.push(tr_en("Güç Planı → Dengeli", "Power Plan → Balanced").into());
            } else {
                warnings.push(err);
            }
            let (ok3, _) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "EnableTransparency",
                1,
            );
            let (ok4, _) =
                write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1");
            if ok3 && ok4 {
                changes.push(
                    tr_en(
                        "Görsel Efektler → Standart Akıcı",
                        "Visual Effects → Standard Smooth",
                    )
                    .into(),
                );
            }
            flush_dns(&mut changes, &mut warnings);
        }
        CAPSULE_CUSTOM => {
            let (ok, err) = set_active_power_scheme(POWER_HIGH);
            if ok {
                changes.push(
                    tr_en(
                        "Güç Planı → Yüksek Performans",
                        "Power Plan → High Performance",
                    )
                    .into(),
                );
            } else {
                warnings.push(err);
            }
            let (ok, _) = write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1);
            if ok {
                changes.push(tr_en("Windows Oyun Modu → AÇIK", "Windows Game Mode → ON").into());
            }
            let (ok1, _) = write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0);
            let (ok2, _) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                0,
            );
            if ok1 && ok2 {
                changes.push("Xbox Game DVR → KAPALI".into());
            }
            let (ok_c, _) = apply_windows_cooling_policy(true);
            if ok_c {
                changes.push(
                    tr_en(
                        "Soğutma Politikası → Aktif Soğutma",
                        "Cooling Policy → Active Cooling",
                    )
                    .into(),
                );
            }
            let apps = custom_apps.unwrap_or(&[]);
            let boosted = boost_selected_processes(apps);
            changes.push(tr_en_string(
                format!("Özel Uygulama Önceliği → {boosted} çalışan süreç hızlandırıldı"),
                format!("Custom App Priority → {boosted} running processes boosted"),
            ));
        }
        _ => {}
    }

    let temp_items = build_reversible_temp_items(scan_result);
    let (bk, moved_files, freed_bytes, _) = clean_disk_items_reversible(&temp_items, &snap_label);
    if moved_files > 0
        && let Some(b) = bk
    {
        extra_before.insert("cleanup_batch_id".into(), json!(b.batch_id));
        extra_before.insert("cleanup_freed_bytes".into(), json!(freed_bytes));
        extra_before.insert("cleanup_moved_files".into(), json!(moved_files));
        let mut s = Map::new();
        s.insert("temp_cleaned_at".into(), json!(now_epoch_f64()));
        s.insert(
            "temp_summary".into(),
            json!(format!(
                "{} / {} dosya",
                format_bytes(freed_bytes),
                fmt_thousands(moved_files as u64)
            )),
        );
        save_settings(s);
        changes.push(tr_en_string(
            format!(
                "Önbellek Kasası → {} ({} dosya) geri alınabilir taşındı",
                format_bytes(freed_bytes),
                fmt_thousands(moved_files as u64)
            ),
            format!(
                "Cache Vault → {} ({} files) moved reversibly",
                format_bytes(freed_bytes),
                fmt_thousands(moved_files as u64)
            ),
        ));
    }

    let warn_count = warnings.len();
    for w in &warnings {
        changes.push(tr_en_string(
            format!("⚠ Uyarı: {w}"),
            format!("⚠ Warning: {w}"),
        ));
    }

    let mut m = Map::new();
    m.insert("active_capsule".into(), json!(capsule_id));
    m.insert("last_capsule_at".into(), json!(now_epoch_f64()));
    save_settings(m);

    update_snapshot_changes(
        &snapshot.snapshot_id,
        changes.clone(),
        if extra_before.is_empty() {
            None
        } else {
            Some(extra_before.clone())
        },
    );

    let after_metrics = capture_system_snapshot();
    let after_state = capture_windows_settings_state();
    let ok = changes.len() > warn_count;
    let warn_note = if warn_count > 0 {
        tr_en_string(
            format!(" ({warn_count} uyarı)"),
            format!(" ({warn_count} warnings)"),
        )
    } else {
        String::new()
    };
    let n = changes.len();
    let summary = tr_en_string(
        format!(
            "{cap_label} uygulandı ({n} adım • Otomatik yedek alındı — 1 tıkla geri alınabilir){warn_note}."
        ),
        format!(
            "{cap_label} applied ({n} steps • Auto-snapshot saved — 1-click reversible){warn_note}."
        ),
    );

    let mut final_snap = snapshot;
    for (k, v) in extra_before {
        final_snap.before_state.insert(k, v);
    }
    final_snap.changes_summary = changes.clone();

    CapsuleRunResult {
        capsule_id: capsule_id.to_string(),
        ok,
        summary,
        changes,
        snapshot: final_snap,
        before_metrics,
        after_metrics,
        after_state,
    }
}

fn fmt_signed_mb(mb: f64) -> String {
    let sign = if mb > 0.05 {
        "+"
    } else if mb < -0.05 {
        "-"
    } else {
        ""
    };
    let val = mb.abs();
    if val >= 1024.0 {
        format!("{sign}{:.2} GB", val / 1024.0)
    } else {
        format!("{sign}{val:.1} MB")
    }
}

pub fn compute_capsule_delta(res: &CapsuleRunResult) -> CapsuleDeltaReport {
    let ram_before = res
        .before_metrics
        .get("free_ram_mb")
        .copied()
        .unwrap_or(0.0);
    let ram_after = res.after_metrics.get("free_ram_mb").copied().unwrap_or(0.0);
    let ram_delta_mb = ((ram_after - ram_before) * 10.0).round() / 10.0;

    let disk_before_gb = res
        .before_metrics
        .get("disk_free_gb")
        .copied()
        .unwrap_or(0.0);
    let disk_after_gb = res
        .after_metrics
        .get("disk_free_gb")
        .copied()
        .unwrap_or(0.0);
    let os_disk_delta_mb = (disk_after_gb - disk_before_gb) * 1024.0;
    let cleanup_freed_bytes = res
        .snapshot
        .before_state
        .get("cleanup_freed_bytes")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let cache_freed_mb = ((cleanup_freed_bytes as f64 / 1_048_576.0) * 100.0).round() / 100.0;
    let disk_delta_mb = if cleanup_freed_bytes > 0 {
        (os_disk_delta_mb.max(cache_freed_mb) * 10.0).round() / 10.0
    } else {
        (os_disk_delta_mb * 10.0).round() / 10.0
    };

    let process_before = res
        .before_metrics
        .get("process_count")
        .copied()
        .unwrap_or(0.0) as i64;
    let process_after = res
        .after_metrics
        .get("process_count")
        .copied()
        .unwrap_or(0.0) as i64;
    let service_before = res
        .before_metrics
        .get("running_services")
        .copied()
        .unwrap_or(0.0) as i64;
    let service_after = res
        .after_metrics
        .get("running_services")
        .copied()
        .unwrap_or(0.0) as i64;

    let mut changed_settings = Vec::new();
    let mut already_optimal_count = 0usize;
    let b = &res.snapshot.before_state;
    let a = &res.after_state;

    let mut cmp_item = |name: &str, before: String, after: String| {
        if before == after {
            already_optimal_count += 1;
        } else {
            let mut m = HashMap::new();
            m.insert("name".into(), name.to_string());
            m.insert("before".into(), before);
            m.insert("after".into(), after);
            changed_settings.push(m);
        }
    };

    cmp_item(
        tr_en("Güç Planı", "Power Plan"),
        b.get("power_name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        a.get("power_name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    );
    let gm_lbl = |v: i64| {
        if v == 1 {
            tr_en("Açık", "On")
        } else {
            tr_en("Kapalı", "Off")
        }
        .to_string()
    };
    cmp_item(
        tr_en("Windows Oyun Modu", "Windows Game Mode"),
        gm_lbl(b.get("game_mode").and_then(Value::as_i64).unwrap_or(1)),
        gm_lbl(a.get("game_mode").and_then(Value::as_i64).unwrap_or(1)),
    );
    cmp_item(
        "Xbox Game DVR",
        format!(
            "DVR:{} / Cap:{}",
            b.get("game_dvr").and_then(Value::as_i64).unwrap_or(1),
            b.get("app_capture").and_then(Value::as_i64).unwrap_or(1)
        ),
        format!(
            "DVR:{} / Cap:{}",
            a.get("game_dvr").and_then(Value::as_i64).unwrap_or(1),
            a.get("app_capture").and_then(Value::as_i64).unwrap_or(1)
        ),
    );
    cmp_item(
        tr_en("Görsel Efektler", "Visual Effects"),
        format!(
            "Trans:{} / Anim:{}",
            b.get("transparency").and_then(Value::as_i64).unwrap_or(1),
            b.get("min_animate").and_then(Value::as_str).unwrap_or("1")
        ),
        format!(
            "Trans:{} / Anim:{}",
            a.get("transparency").and_then(Value::as_i64).unwrap_or(1),
            a.get("min_animate").and_then(Value::as_str).unwrap_or("1")
        ),
    );

    if cleanup_freed_bytes > 0 {
        let mut m = HashMap::new();
        m.insert(
            "name".into(),
            tr_en("Önbellek Temizliği", "Cache Cleanup").into(),
        );
        m.insert("before".into(), format_bytes(cleanup_freed_bytes));
        m.insert(
            "after".into(),
            tr_en("Kasaya Taşındı ✓", "Vaulted ✓").into(),
        );
        changed_settings.push(m);
    }
    if res.changes.iter().any(|c| c.contains("DNS")) {
        let mut m = HashMap::new();
        m.insert("name".into(), tr_en("DNS Önbelleği", "DNS Cache").into());
        m.insert("before".into(), tr_en("Önbellekli", "Cached").into());
        m.insert("after".into(), tr_en("Yenilendi ✓", "Flushed ✓").into());
        changed_settings.push(m);
    }

    let cleanup_batch_id = res
        .snapshot
        .before_state
        .get("cleanup_batch_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    CapsuleDeltaReport {
        capsule_id: res.capsule_id.clone(),
        capsule_title: capsule_display_label(&res.capsule_id),
        snapshot_id: res.snapshot.snapshot_id.clone(),
        reversible: true,
        cleanup_batch_id,
        ram_before_mb: ram_before,
        ram_after_mb: ram_after,
        ram_delta_mb,
        ram_delta_text: fmt_signed_mb(ram_delta_mb),
        disk_before_gb,
        disk_after_gb,
        disk_delta_mb,
        disk_delta_text: fmt_signed_mb(disk_delta_mb),
        cache_freed_mb,
        process_before,
        process_after,
        process_delta: process_after - process_before,
        service_before,
        service_after,
        service_delta: service_after - service_before,
        changed_settings_count: changed_settings.len(),
        already_optimal_count,
        changed_settings,
        summary_actions: res.changes.clone(),
    }
}

pub fn build_quick_health_categories(scan_result: Option<&ScanResult>) -> Vec<QuickCheckCategory> {
    let Some(res) = scan_result else {
        return vec![
            QuickCheckCategory {
                cat_id: "cache".into(),
                icon: "🧹".into(),
                title: tr_en("Önbellek & Geçici Dosyalar", "Caches & Temp Files").into(),
                status_text: tr_en("Taramaya hazır", "Ready to scan").into(),
                detail_text: String::new(),
                severity: "info".into(),
                can_auto_fix: true,
                target_section: "Gelişmiş Araçlar".into(),
            },
            QuickCheckCategory {
                cat_id: "duplicates".into(),
                icon: "❐".into(),
                title: tr_en("Gereksiz Dosyalar", "Unnecessary Files").into(),
                status_text: tr_en("Taramaya hazır", "Ready to scan").into(),
                detail_text: String::new(),
                severity: "info".into(),
                can_auto_fix: false,
                target_section: "Gereksiz Dosyalar".into(),
            },
            QuickCheckCategory {
                cat_id: "performance".into(),
                icon: "⚡".into(),
                title: tr_en("Güç, Oyun Modu & Game DVR", "Power, Game Mode & Game DVR").into(),
                status_text: tr_en("Kontrol edilecek", "Pending check").into(),
                detail_text: String::new(),
                severity: "info".into(),
                can_auto_fix: true,
                target_section: "Kapsül Merkezi".into(),
            },
            QuickCheckCategory {
                cat_id: "bloat".into(),
                icon: "🛡".into(),
                title: tr_en(
                    "Arka Plan Bloatware & Servisler",
                    "Background Bloat & Services",
                )
                .into(),
                status_text: tr_en("Taramaya hazır", "Ready to scan").into(),
                detail_text: String::new(),
                severity: "info".into(),
                can_auto_fix: false,
                target_section: "Gelişmiş Araçlar".into(),
            },
            QuickCheckCategory {
                cat_id: "drivers_sys".into(),
                icon: "⚙".into(),
                title: tr_en("Sürücüler & Güvenlik", "Drivers & Security").into(),
                status_text: tr_en("Taramaya hazır", "Ready to scan").into(),
                detail_text: String::new(),
                severity: "info".into(),
                can_auto_fix: false,
                target_section: "Gelişmiş Araçlar".into(),
            },
        ];
    };

    let jb = res.total_junk_bytes;
    let cache_warn = jb >= 50 * 1024 * 1024;
    let df = res.total_duplicate_files;
    let db = res.total_duplicate_bytes;
    let dup_warn = df > 0;

    let live = capture_windows_settings_state();
    let dvr = live.get("game_dvr").and_then(Value::as_i64).unwrap_or(1);
    let cap = live.get("app_capture").and_then(Value::as_i64).unwrap_or(1);
    let gm = live.get("game_mode").and_then(Value::as_i64).unwrap_or(1);
    let perf_issues = usize::from(dvr != 0 || cap != 0) + usize::from(gm != 1);

    let vc = res.villain_count;
    let svcs = res.running_services_count;
    let bloat_warn = vc > 0 || svcs > 165;

    vec![
        QuickCheckCategory {
            cat_id: "cache".into(),
            icon: "🧹".into(),
            title: tr_en("Önbellek & Geçici Dosyalar", "Caches & Temp Files").into(),
            status_text: if cache_warn {
                tr_en_string(
                    format!("{} temizlenebilir", format_bytes(jb)),
                    format!("{} reclaimable", format_bytes(jb)),
                )
            } else {
                tr_en("Temiz ✓", "Clean ✓").into()
            },
            detail_text: tr_en_string(
                format!("{} dosya", fmt_thousands(res.total_junk_files)),
                format!("{} files", fmt_thousands(res.total_junk_files)),
            ),
            severity: if cache_warn { "warn" } else { "clean" }.into(),
            can_auto_fix: true,
            target_section: "Gelişmiş Araçlar".into(),
        },
        QuickCheckCategory {
            cat_id: "duplicates".into(),
            icon: "❐".into(),
            title: tr_en("Gereksiz Dosyalar", "Unnecessary Files").into(),
            status_text: if dup_warn {
                tr_en_string(
                    format!("{df} kopya ({})", format_bytes(db)),
                    format!("{df} files ({})", format_bytes(db)),
                )
            } else {
                tr_en("Temiz ✓", "Clean ✓").into()
            },
            detail_text: String::new(),
            severity: if dup_warn { "warn" } else { "clean" }.into(),
            can_auto_fix: false,
            target_section: "Gereksiz Dosyalar".into(),
        },
        QuickCheckCategory {
            cat_id: "performance".into(),
            icon: "⚡".into(),
            title: tr_en("Güç, Oyun Modu & Game DVR", "Power, Game Mode & Game DVR").into(),
            status_text: if perf_issues > 0 {
                tr_en_string(
                    format!("{perf_issues} ayar iyileştirilebilir"),
                    format!("{perf_issues} tweaks available"),
                )
            } else {
                tr_en("Optimize ✓", "Optimal ✓").into()
            },
            detail_text: String::new(),
            severity: if perf_issues > 0 { "warn" } else { "clean" }.into(),
            can_auto_fix: true,
            target_section: "Kapsül Merkezi".into(),
        },
        QuickCheckCategory {
            cat_id: "bloat".into(),
            icon: "🛡".into(),
            title: tr_en(
                "Arka Plan Bloatware & Servisler",
                "Background Bloat & Services",
            )
            .into(),
            status_text: if bloat_warn {
                tr_en_string(
                    format!("{vc} uyarı • {svcs} servis"),
                    format!("{vc} alerts • {svcs} services"),
                )
            } else {
                tr_en_string(
                    format!("Normal ({svcs} servis) ✓"),
                    format!("Normal ({svcs} services) ✓"),
                )
            },
            detail_text: String::new(),
            severity: if bloat_warn { "warn" } else { "clean" }.into(),
            can_auto_fix: false,
            target_section: "Gelişmiş Araçlar".into(),
        },
        QuickCheckCategory {
            cat_id: "drivers_sys".into(),
            icon: "⚙".into(),
            title: tr_en("Sürücüler & Güvenlik", "Drivers & Security").into(),
            status_text: if res.defender_enabled {
                tr_en("Defender Etkin ✓", "Defender Active ✓").into()
            } else {
                tr_en("Defender Kapalı !", "Defender Off !").into()
            },
            detail_text: String::new(),
            severity: if res.defender_enabled {
                "clean"
            } else {
                "warn"
            }
            .into(),
            can_auto_fix: false,
            target_section: "Gelişmiş Araçlar".into(),
        },
    ]
}

pub fn run_quick_health_fix(
    selected_ids: &[String],
    scan_result: Option<&ScanResult>,
) -> (bool, String, BackupSnapshot) {
    let label = tr_en("⚡ 1 Dakikalık Hızlı Bakım", "⚡ 1-Minute Quick Health Fix");
    let snap = create_backup_snapshot(label, "quick_check", None, Vec::new());
    let mut changes = Vec::new();
    let mut extra = Map::new();

    if selected_ids.iter().any(|id| id == "cache") {
        let items = build_reversible_temp_items(scan_result);
        let (bk, moved, freed, _) = clean_disk_items_reversible(&items, label);
        if moved > 0
            && let Some(b) = bk
        {
            extra.insert("cleanup_batch_id".into(), json!(b.batch_id));
            let mut s = Map::new();
            s.insert("temp_cleaned_at".into(), json!(now_epoch_f64()));
            s.insert(
                "temp_summary".into(),
                json!(format!(
                    "{} / {} dosya",
                    format_bytes(freed),
                    fmt_thousands(moved as u64)
                )),
            );
            save_settings(s);
            changes.push(tr_en_string(
                format!(
                    "Önbellek temizlendi: {} ({} dosya)",
                    format_bytes(freed),
                    fmt_thousands(moved as u64)
                ),
                format!(
                    "Cache cleaned: {} ({} files)",
                    format_bytes(freed),
                    fmt_thousands(moved as u64)
                ),
            ));
        }
    }

    if selected_ids.iter().any(|id| id == "performance") {
        let _ = write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1);
        let _ = write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0);
        let _ = write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
            "AppCaptureEnabled",
            0,
        );
        let _ = run_hidden_command(&["ipconfig", "/flushdns"], 8.0);
        save_setting("dns_flushed_at", json!(now_epoch_f64()));
        changes.push(
            tr_en(
                "Oyun Modu AÇIK + Game DVR KAPALI + DNS Yenilendi",
                "Game Mode ON + Game DVR OFF + DNS Flushed",
            )
            .into(),
        );
    }

    update_snapshot_changes(
        &snap.snapshot_id,
        changes.clone(),
        if extra.is_empty() { None } else { Some(extra) },
    );

    let msg = if changes.is_empty() {
        tr_en(
            "Hızlı bakım tamamlandı — sistem zaten temiz.",
            "Quick health fix complete — system already clean.",
        )
        .into()
    } else {
        changes.join(" • ")
    };
    (true, msg, snap)
}

pub fn analyze_duplicate_safety(group: &DuplicateGroup) -> DuplicateSafetyAdvice {
    const PROJECT_KEYS: &[&str] = &[
        ".dra",
        "mediafiles",
        "premiere",
        "davinci",
        "after effects",
        "adobe",
        "projects",
        "project",
        "assets",
        "unity",
        "unreal",
        "blender",
        "footage",
        "source",
        "src",
        "repository",
        "repo",
    ];
    let copy_re =
        Regex::new(r"(?i)(\(\d+\)|-\s*copy|-\s*kopya|\bcopy\b|\bkopya\b|^[0-9a-f]{6,}-)").unwrap();

    for c in &group.copies {
        let parent = Path::new(&c.path)
            .parent()
            .map(|p| p.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        if PROJECT_KEYS.iter().any(|k| parent.contains(k)) {
            return DuplicateSafetyAdvice {
                risk_level: "caution".into(),
                badge_text: tr_en(
                    "⚠ Proje Klasörü — Kontrol Et",
                    "⚠ Project Folder — Check First",
                )
                .into(),
                why_duplicate: tr_en(
                    "Bu kopya bir proje veya medya varlık klasörünün içinde bulunuyor.",
                    "This copy resides inside a project or media asset directory.",
                )
                .into(),
                safe_recommendation: tr_en(
                    "Silmeden önce projenin bu dosyaya referans verip vermediğini kontrol edin.",
                    "Verify no project references this path before deleting.",
                )
                .into(),
                default_selected: false,
            };
        }
    }

    if group.copies.iter().any(|c| {
        let fname = Path::new(&c.path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        copy_re.is_match(&fname)
    }) {
        return DuplicateSafetyAdvice {
            risk_level: "safe".into(),
            badge_text: tr_en("✓ Güvenle Silinebilir", "✓ Safe to Delete").into(),
            why_duplicate: tr_en(
                "Dosya adı tekrar indirme veya kopyalama kalıbı içeriyor.",
                "Filename matches a re-download or copy pattern.",
            )
            .into(),
            safe_recommendation: tr_en(
                "Orijinal korunarak Geri Dönüşüm Kutusuna taşınabilir.",
                "Safe to move to Recycle Bin while keeping original.",
            )
            .into(),
            default_selected: true,
        };
    }

    let orig_in_dl = group
        .original_path
        .to_ascii_lowercase()
        .contains("downloads");
    let all_copies_in_dl = !group.copies.is_empty()
        && group
            .copies
            .iter()
            .all(|c| c.path.to_ascii_lowercase().contains("downloads"));
    if all_copies_in_dl && !orig_in_dl {
        return DuplicateSafetyAdvice {
            risk_level: "safe".into(),
            badge_text: tr_en("✓ Güvenle Silinebilir", "✓ Safe to Delete").into(),
            why_duplicate: tr_en(
                "Orijinal kalıcı klasörde, kopyalar İndirilenler'de kalmış.",
                "Original is filed elsewhere while copies remain in Downloads.",
            )
            .into(),
            safe_recommendation: tr_en(
                "İndirilenler'deki kopyaları güvenle temizleyebilirsiniz.",
                "Safe to recycle copies in Downloads.",
            )
            .into(),
            default_selected: true,
        };
    }

    DuplicateSafetyAdvice {
        risk_level: "safe".into(),
        badge_text: tr_en("✓ Birebir Kopya (Güvenli)", "✓ Exact Duplicate (Safe)").into(),
        why_duplicate: tr_en(
            "İçerik SHA-256 özeti orijinal dosya ile %100 aynı.",
            "SHA-256 content hash is 100% identical to original.",
        )
        .into(),
        safe_recommendation: tr_en(
            "Geri Dönüşüm Kutusuna taşınabilir (geri alınabilir).",
            "Can be safely moved to Recycle Bin.",
        )
        .into(),
        default_selected: true,
    }
}

pub fn describe_finding_auto_fix(
    finding: &DiagnosticFinding,
    _scan: Option<&ScanResult>,
) -> FindingAutoFixPlan {
    let rid = finding.rec_id.as_str();
    let act = finding.action_type.as_str();
    if rid == "find_junk" || act == "clean_cache" {
        return FindingAutoFixPlan {
            finding_id: finding.rec_id.clone(),
            action_title: tr_en(
                "C: Önbellek & Geçici Dosyaları Güvenle Temizle",
                "Safely Clean C: Caches & Temp Files",
            )
            .into(),
            steps: vec![
                tr_en(
                    "C: diskindeki çerez dışı geçici ve önbellek dosyaları taranır.",
                    "Scan non-cookie temp and cache files on C:.",
                )
                .into(),
                tr_en(
                    "Dosyalar kalıcı silinmeden Geri Alınabilir Kasaya taşınır.",
                    "Move files to the Reversible Vault without permanent deletion.",
                )
                .into(),
            ],
            safety_note: tr_en(
                "Belgelerim klasörüne dokunulmaz, 1 tıkla geri alınabilir.",
                "Documents folder untouched; 1-click reversible.",
            )
            .into(),
            warning_note: String::new(),
        };
    }
    if rid == "find_duplicates" || act == "goto_duplicates" {
        return FindingAutoFixPlan {
            finding_id: finding.rec_id.clone(),
            action_title: tr_en("Güvenli Kopyaları Geri Dönüşüm Kutusuna Taşı", "Move Safe Duplicates to Recycle Bin").into(),
            steps: vec![tr_en("Yalnızca güvenli işaretli birebir SHA-256 kopyalar Geri Dönüşüm Kutusuna taşınır.", "Move only safe exact SHA-256 duplicates to Recycle Bin.").into()],
            safety_note: tr_en("Proje klasörleri korunur; Geri Dönüşüm Kutusundan kurtarılabilir.", "Project folders protected; recoverable from Recycle Bin.").into(),
            warning_note: String::new(),
        };
    }
    if rid == "find_large_dl" || act == "open_downloads" {
        return FindingAutoFixPlan {
            finding_id: finding.rec_id.clone(),
            action_title: tr_en("Eski İndirilen Kurulumları Temizle", "Clean Old Downloaded Installers").into(),
            steps: vec![tr_en("30+ günlük kurulu yazılım kurulumları ve 60+ günlük eski arşivler Geri Dönüşüm Kutusuna taşınır.", "Move 30+ day installed setups and 60+ day archives to Recycle Bin.").into()],
            safety_note: tr_en("Yeni (14 gün) dosyalar ve proje arşivleri korunur.", "Recent (14d) files and project archives are protected.").into(),
            warning_note: String::new(),
        };
    }
    if rid == "find_startup" || (act == "open_startup" && rid != "villain_webview_cluster") {
        return FindingAutoFixPlan {
            finding_id: finding.rec_id.clone(),
            action_title: tr_en("Gereksiz Başlangıç Kayıtlarını Kapat", "Disable Non-Essential Startup Entries").into(),
            steps: vec![tr_en("Defender, sürücü ve temel Windows kayıtları korunarak HKCU Run kayıtları yedeklenip kapatılır.", "Backup and disable non-essential HKCU Run entries while protecting Defender & drivers.").into()],
            safety_note: tr_en("Otomatik Snapshot ile 1 tıkla geri yüklenir.", "1-click restore via automatic Snapshot.").into(),
            warning_note: String::new(),
        };
    }
    if rid == "villain_webview_cluster" {
        return FindingAutoFixPlan {
            finding_id: finding.rec_id.clone(),
            action_title: tr_en(
                "WebView2 & Widgets Bellek Hafifletme",
                "Trim WebView2 & Widgets Memory",
            )
            .into(),
            steps: vec![
                tr_en(
                    "Windows Widgets görev çubuğu kaydı yedeklenip kapatılır.",
                    "Backup and disable Windows Widgets taskbar setting.",
                )
                .into(),
                tr_en(
                    "Arka plan WebView2 / Widgets çalışma kümesi belleği sıkıştırılır.",
                    "Trim background WebView2 / Widgets working sets.",
                )
                .into(),
            ],
            safety_note: tr_en(
                "Otomatik Snapshot ile geri alınabilir.",
                "Reversible via automatic Snapshot.",
            )
            .into(),
            warning_note: String::new(),
        };
    }
    FindingAutoFixPlan {
        finding_id: finding.rec_id.clone(),
        action_title: tr_en("Arka Plan Bellek & Önbellek Optimizasyonu", "Background Memory & Cache Optimization").into(),
        steps: vec![tr_en("Sistem dışı arka plan süreçlerinin çalışma belleği sıkıştırılır (EmptyWorkingSet).", "Trim non-system background process working sets (EmptyWorkingSet).").into()],
        safety_note: tr_en("Çalışan uygulamaları kapatmaz, güvenlidir.", "Does not close running apps; safe.").into(),
        warning_note: String::new(),
    }
}

fn optimize_background_processes(keywords: &[&str], trim_all_non_critical: bool) -> (usize, f64) {
    const PROTECTED: &[&str] = &[
        "system",
        "idle",
        "registry",
        "smss.exe",
        "csrss.exe",
        "wininit.exe",
        "services.exe",
        "lsass.exe",
        "svchost.exe",
        "explorer.exe",
        "dwm.exe",
        "audiodg.exe",
        "taskmgr.exe",
    ];
    let my_pid = std::process::id();
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let ram_before = sys.used_memory() as f64 / (1024.0 * 1024.0);
    let mut trimmed = 0usize;

    for (pid, proc_info) in sys.processes() {
        let p = pid.as_u32();
        if p <= 4 || p == my_pid {
            continue;
        }
        let pname = proc_info.name().to_string_lossy().to_ascii_lowercase();
        if PROTECTED.contains(&pname.as_str()) {
            continue;
        }
        let matches = if trim_all_non_critical {
            true
        } else {
            keywords.iter().any(|k| pname.contains(k))
        };
        if matches {
            #[cfg(windows)]
            {
                if !keywords.is_empty() {
                    let _ = set_process_priority(
                        p,
                        windows_sys::Win32::System::Threading::BELOW_NORMAL_PRIORITY_CLASS,
                    );
                }
                if empty_process_working_set(p) {
                    trimmed += 1;
                }
            }
            #[cfg(not(windows))]
            let _ = &mut trimmed;
        }
    }
    std::thread::sleep(Duration::from_millis(250));
    sys.refresh_memory();
    let ram_after = sys.used_memory() as f64 / (1024.0 * 1024.0);
    (trimmed, (ram_before - ram_after).max(0.0))
}

pub fn execute_finding_auto_fix(
    finding: &DiagnosticFinding,
    scan_result: Option<&ScanResult>,
) -> (bool, String) {
    let rid = finding.rec_id.as_str();
    let act = finding.action_type.as_str();

    if matches!(rid, "find_junk" | "find_disk_low" | "find_disk_warn") || act == "clean_cache" {
        let targets: Vec<DiskCleanupItem> = scan_c_drive_cleanup_items()
            .into_iter()
            .filter(|i| !i.is_cookie)
            .collect();
        let (_, moved, freed, _) = clean_disk_items_reversible(
            &targets,
            tr_en("AI Bulgu Temizliği", "AI Finding Cleanup"),
        );
        return (
            true,
            tr_en_string(
                format!(
                    "{} ({} dosya) geri alınabilir kasaya taşındı.",
                    format_bytes(freed),
                    fmt_thousands(moved as u64)
                ),
                format!(
                    "{} ({} files) moved to reversible vault.",
                    format_bytes(freed),
                    fmt_thousands(moved as u64)
                ),
            ),
        );
    }

    if rid == "find_duplicates" || act == "goto_duplicates" {
        let mut safe_paths = Vec::new();
        if let Some(sr) = scan_result {
            for g in &sr.duplicate_groups {
                if analyze_duplicate_safety(g).risk_level == "safe" {
                    for c in &g.copies {
                        safe_paths.push(c.path.clone());
                    }
                }
            }
        }
        let (moved, freed, _) = send_to_recycle_bin(&safe_paths);
        if moved > 0 {
            log_recycled_files(
                &safe_paths,
                freed,
                tr_en("AI Kopya Dosya Temizliği", "AI Duplicate Cleanup"),
            );
        }
        return (
            true,
            tr_en_string(
                format!(
                    "{moved} güvenli kopya Geri Dönüşüm Kutusuna taşındı ({}).",
                    format_bytes(freed)
                ),
                format!(
                    "{moved} safe duplicates moved to Recycle Bin ({}).",
                    format_bytes(freed)
                ),
            ),
        );
    }

    if rid == "find_large_dl" || act == "open_downloads" {
        let items = analyze_downloads_lifecycle(15.0);
        let paths: Vec<String> = items
            .into_iter()
            .filter(|i| i.default_selected && !i.protected)
            .map(|i| i.path)
            .collect();
        let (moved, freed, _) = send_to_recycle_bin(&paths);
        if moved > 0 {
            log_recycled_files(
                &paths,
                freed,
                tr_en(
                    "İndirilenler Yaşam Döngüsü Temizliği",
                    "Downloads Lifecycle Cleanup",
                ),
            );
        }
        return (
            true,
            tr_en_string(
                format!(
                    "{moved} eski kurulum/arşiv temizlendi ({}).",
                    format_bytes(freed)
                ),
                format!(
                    "{moved} old installers/archives recycled ({}).",
                    format_bytes(freed)
                ),
            ),
        );
    }

    if rid == "find_startup" || (act == "open_startup" && rid != "villain_webview_cluster") {
        let mut disabled_map = Map::new();
        #[cfg(windows)]
        {
            const KEEP: &[&str] = &[
                "security",
                "defender",
                "realtek",
                "nvidia",
                "amd",
                "intel",
                "onedrive",
                "coreoptimizer",
                "windows",
                "audio",
                "synaptics",
                "touchpad",
                "bluetooth",
                "hid",
            ];
            use winreg::RegKey;
            use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
            if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(
                r"Software\Microsoft\Windows\CurrentVersion\Run",
                KEY_READ | KEY_WRITE,
            ) {
                let entries: Vec<(String, String)> = key
                    .enum_values()
                    .flatten()
                    .map(|(k, v)| (k, v.to_string()))
                    .collect();
                for (name, val) in entries {
                    let low = name.to_ascii_lowercase();
                    if KEEP.iter().any(|k| low.contains(k)) {
                        continue;
                    }
                    if key.delete_value(&name).is_ok() {
                        disabled_map.insert(name, json!(val));
                    }
                }
            }
        }
        if !disabled_map.is_empty() {
            let mut before = capture_windows_settings_state();
            let count = disabled_map.len();
            before.insert("disabled_startup_run".into(), Value::Object(disabled_map));
            create_backup_snapshot(
                tr_en(
                    "🚀 Başlangıç Uygulamaları Optimizasyonu",
                    "🚀 Startup Apps Optimization",
                ),
                "auto_fix",
                Some(before),
                vec![tr_en_string(
                    format!("{count} başlangıç kaydı kapatıldı"),
                    format!("{count} startup items disabled"),
                )],
            );
            return (
                true,
                tr_en_string(
                    format!("{count} gereksiz başlangıç kaydı yedeklenerek kapatıldı."),
                    format!("{count} startup items backed up and disabled."),
                ),
            );
        }
        return (
            true,
            tr_en(
                "Kapatılacak gereksiz HKCU başlangıç kaydı bulunmadı.",
                "No non-essential HKCU startup entries to disable.",
            )
            .into(),
        );
    }

    if rid == "villain_webview_cluster" {
        let old_w = read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "TaskbarDa",
            Some(1),
        )
        .unwrap_or(1);
        let mut before = capture_windows_settings_state();
        before.insert("widgets_da".into(), json!(old_w));
        let _ = write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "TaskbarDa",
            0,
        );
        let (cnt, mb) = optimize_background_processes(
            &[
                "msedgewebview2",
                "ms-teams",
                "crossdeviceservice",
                "widgetservice",
                "widgets",
            ],
            false,
        );
        create_backup_snapshot(
            "WebView2 & Widgets",
            "auto_fix",
            Some(before),
            vec![tr_en_string(
                format!("Widgets kapatıldı • {cnt} süreç sıkıştırıldı ({mb:.0} MB)"),
                format!("Widgets disabled • {cnt} processes trimmed ({mb:.0} MB)"),
            )],
        );
        return (
            true,
            tr_en_string(
                format!("WebView2/Widgets hafifletildi ({cnt} süreç, ~{mb:.0} MB boşaltıldı)."),
                format!("WebView2/Widgets trimmed ({cnt} processes, ~{mb:.0} MB freed)."),
            ),
        );
    }

    if rid == "villain_defender_off" {
        let _ = run_hidden_command(
            &[
                "powershell",
                "-NoProfile",
                "-Command",
                "Set-MpPreference -DisableRealtimeMonitoring $false",
            ],
            12.0,
        );
        let _ = hidden_command("cmd")
            .args(["/C", "start", "", "windowsdefender:"])
            .spawn();
        return (
            true,
            tr_en(
                "Windows Defender gerçek zamanlı koruma açma komutu gönderildi.",
                "Sent command to enable Windows Defender real-time protection.",
            )
            .into(),
        );
    }

    if rid == "find_dev_disk_hogs" {
        let dev_ids = [
            "cache_pip",
            "cache_uv",
            "cache_npm",
            "cache_npm_local",
            "cache_yarn",
        ];
        let targets: Vec<DiskCleanupItem> = scan_c_drive_cleanup_items()
            .into_iter()
            .filter(|i| dev_ids.contains(&i.item_id.as_str()))
            .collect();
        let (_, moved, freed, _) = clean_disk_items_reversible(
            &targets,
            tr_en("Geliştirici Önbelleği Temizliği", "Dev Cache Cleanup"),
        );
        return (
            true,
            tr_en_string(
                format!(
                    "Geliştirici paket önbelleği temizlendi: {} ({moved} dosya).",
                    format_bytes(freed)
                ),
                format!(
                    "Dev package caches cleaned: {} ({moved} files).",
                    format_bytes(freed)
                ),
            ),
        );
    }

    let keywords: &[&str] = match rid {
        "villain_oem_bloat" => &[
            "hpsupport",
            "hpjumpstart",
            "dellsupport",
            "supportassist",
            "lenovovantage",
            "imcontroller",
            "armourycrate",
            "acercare",
        ],
        "villain_copilot_host" => &["workloadssessionhost"],
        "villain_onedrive" => &["onedrive"],
        "villain_wsearch" => &["searchindexer", "searchprotocolhost"],
        "villain_trial_av" => &["mcafee", "norton", "avast", "avg", "ccleaner", "iobit"],
        _ => &[],
    };
    let (cnt, mb) = optimize_background_processes(keywords, keywords.is_empty());
    (
        true,
        tr_en_string(
            format!("{cnt} arka plan süreci optimize edildi (~{mb:.0} MB RAM rahatlatıldı)."),
            format!("{cnt} background processes optimized (~{mb:.0} MB RAM trimmed)."),
        ),
    )
}

pub fn normalize_proc_token(name: &str) -> String {
    let raw = name.trim().to_ascii_lowercase();
    if let Ok(re) = Regex::new(r"\(([^()]+\.exe)\)")
        && let Some(caps) = re.captures(&raw)
        && let Some(m) = caps.get(1)
    {
        return m.as_str().to_string();
    }
    Path::new(&raw)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or(raw)
}

const DEFAULT_GAMING_EXES: &[&str] = &[
    "cs2.exe",
    "csgo.exe",
    "valorant-win64-shipping.exe",
    "valorant.exe",
    "league of legends.exe",
    "dota2.exe",
    "fortniteclient-win64-shipping.exe",
    "r5apex.exe",
    "tslgame.exe",
    "gta5.exe",
    "cyberpunk2077.exe",
    "eldenring.exe",
    "overwatch.exe",
    "cod.exe",
    "modernwarfare.exe",
    "blackops6.exe",
    "rustclient.exe",
    "bg3.exe",
    "bg3_dx11.exe",
    "witcher3.exe",
    "rdr2.exe",
    "helldivers2.exe",
    "warframe.x64.exe",
    "destiny2.exe",
    "rocketleague.exe",
    "fc24.exe",
    "fc25.exe",
    "forzahorizon5.exe",
    "rainbowsix.exe",
    "escapefromtarkov.exe",
    "deadlock.exe",
    "marvel-win64-shipping.exe",
];

const DEFAULT_EDITING_EXES: &[&str] = &[
    "resolve.exe",
    "davinci resolve.exe",
    "adobe premiere pro.exe",
    "afterfx.exe",
    "photoshop.exe",
    "blender.exe",
    "illustrator.exe",
    "indesign.exe",
    "lightroom.exe",
    "audition.exe",
    "cinema 4d.exe",
    "maya.exe",
    "3dsmax.exe",
    "houdini.exe",
    "unrealeditor.exe",
    "unity.exe",
    "obs64.exe",
    "capcut.exe",
];

const DEFAULT_WORKSTATION_EXES: &[&str] = &[
    "code.exe",
    "pycharm64.exe",
    "idea64.exe",
    "webstorm64.exe",
    "clion64.exe",
    "rider.exe",
    "devenv.exe",
    "studio64.exe",
    "cursor.exe",
    "windsurf.exe",
    "ollama.exe",
    "lm studio.exe",
    "docker desktop.exe",
];

pub fn match_process_to_capsule(
    process_name: &str,
    custom_apps: &[String],
) -> Option<&'static str> {
    let norm = normalize_proc_token(process_name);
    let stem = norm.strip_suffix(".exe").unwrap_or(&norm);
    for c in custom_apps {
        let cn = normalize_proc_token(c);
        let cs = cn.strip_suffix(".exe").unwrap_or(&cn);
        if norm == cn || (!stem.is_empty() && stem == cs) {
            return Some(CAPSULE_CUSTOM);
        }
    }
    if DEFAULT_GAMING_EXES.contains(&norm.as_str()) {
        return Some(CAPSULE_GAMING);
    }
    if DEFAULT_EDITING_EXES.contains(&norm.as_str()) {
        return Some(CAPSULE_EDITING);
    }
    if DEFAULT_WORKSTATION_EXES.contains(&norm.as_str()) {
        return Some(CAPSULE_WORKSTATION);
    }
    None
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoCapsuleStatus {
    pub enabled: bool,
    pub mode: String,
    pub revert_enabled: bool,
    pub cooldown_sec: i64,
    pub revert_delay_sec: i64,
    pub active_snapshot_id: String,
    pub trigger_app: String,
    pub triggered_capsule_id: String,
    pub manual_override: bool,
    pub last_event: Option<Value>,
}

pub struct AutoCapsuleWatcher {
    inner: Arc<Mutex<AutoCapsuleInner>>,
}

struct AutoCapsuleInner {
    enabled: bool,
    mode: String,
    revert_enabled: bool,
    cooldown_sec: i64,
    revert_delay_sec: i64,
    active_snapshot_id: String,
    trigger_app: String,
    triggered_capsule_id: String,
    manual_override: bool,
    last_event: Option<Value>,
    last_trigger_mono: Option<Instant>,
    missing_since_mono: Option<Instant>,
}

impl AutoCapsuleWatcher {
    pub fn new() -> Self {
        let saved = load_settings();
        let enabled = saved
            .get("auto_capsule_enabled")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let raw_mode = saved
            .get("auto_capsule_mode")
            .and_then(Value::as_str)
            .unwrap_or(AUTO_CAPSULE_MODE_SUGGEST);
        let mode = if raw_mode == AUTO_CAPSULE_MODE_AUTO {
            AUTO_CAPSULE_MODE_AUTO.to_string()
        } else {
            AUTO_CAPSULE_MODE_SUGGEST.to_string()
        };
        let revert_enabled = saved
            .get("auto_capsule_revert_enabled")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let cooldown_sec = saved
            .get("auto_capsule_cooldown_sec")
            .and_then(Value::as_i64)
            .unwrap_or(60)
            .clamp(15, 600);
        let revert_delay_sec = saved
            .get("auto_capsule_revert_delay_sec")
            .and_then(Value::as_i64)
            .unwrap_or(12)
            .clamp(5, 120);
        let mut active_snapshot_id = saved
            .get("auto_capsule_active_snapshot_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if !active_snapshot_id.is_empty() {
            let valid = get_backup_snapshot(&active_snapshot_id).is_some_and(|s| !s.reverted);
            if !valid {
                active_snapshot_id.clear();
            }
        }
        let trigger_app = if active_snapshot_id.is_empty() {
            String::new()
        } else {
            saved
                .get("auto_capsule_trigger_app")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string()
        };
        let triggered_capsule_id = if active_snapshot_id.is_empty() {
            String::new()
        } else {
            saved
                .get("auto_capsule_triggered_id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string()
        };
        let manual_override = saved
            .get("auto_capsule_manual_override")
            .and_then(Value::as_bool)
            .unwrap_or(false);

        Self {
            inner: Arc::new(Mutex::new(AutoCapsuleInner {
                enabled,
                mode,
                revert_enabled,
                cooldown_sec,
                revert_delay_sec,
                active_snapshot_id,
                trigger_app,
                triggered_capsule_id,
                manual_override,
                last_event: None,
                last_trigger_mono: None,
                missing_since_mono: None,
            })),
        }
    }

    fn persist(st: &AutoCapsuleInner) {
        let mut m = Map::new();
        m.insert("auto_capsule_enabled".into(), json!(st.enabled));
        m.insert("auto_capsule_mode".into(), json!(st.mode));
        m.insert(
            "auto_capsule_revert_enabled".into(),
            json!(st.revert_enabled),
        );
        m.insert("auto_capsule_cooldown_sec".into(), json!(st.cooldown_sec));
        m.insert(
            "auto_capsule_revert_delay_sec".into(),
            json!(st.revert_delay_sec),
        );
        m.insert(
            "auto_capsule_active_snapshot_id".into(),
            json!(st.active_snapshot_id),
        );
        m.insert("auto_capsule_trigger_app".into(), json!(st.trigger_app));
        m.insert(
            "auto_capsule_triggered_id".into(),
            json!(st.triggered_capsule_id),
        );
        m.insert(
            "auto_capsule_manual_override".into(),
            json!(st.manual_override),
        );
        save_settings(m);
    }

    pub fn get_status(&self) -> AutoCapsuleStatus {
        let st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        AutoCapsuleStatus {
            enabled: st.enabled,
            mode: st.mode.clone(),
            revert_enabled: st.revert_enabled,
            cooldown_sec: st.cooldown_sec,
            revert_delay_sec: st.revert_delay_sec,
            active_snapshot_id: st.active_snapshot_id.clone(),
            trigger_app: st.trigger_app.clone(),
            triggered_capsule_id: st.triggered_capsule_id.clone(),
            manual_override: st.manual_override,
            last_event: st.last_event.clone(),
        }
    }

    pub fn update_config(
        &self,
        enabled: Option<bool>,
        mode: Option<&str>,
        revert_enabled: Option<bool>,
        cooldown_sec: Option<i64>,
        revert_delay_sec: Option<i64>,
    ) -> AutoCapsuleStatus {
        let mut st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(en) = enabled {
            st.enabled = en;
            if en {
                st.manual_override = false;
            }
        }
        if let Some(m) = mode {
            let low = m.trim().to_ascii_lowercase();
            if low == AUTO_CAPSULE_MODE_AUTO || low == AUTO_CAPSULE_MODE_SUGGEST {
                st.mode = low;
            }
        }
        if let Some(rev) = revert_enabled {
            st.revert_enabled = rev;
        }
        if let Some(cd) = cooldown_sec {
            st.cooldown_sec = cd.clamp(15, 600);
        }
        if let Some(rd) = revert_delay_sec {
            st.revert_delay_sec = rd.clamp(5, 120);
        }
        Self::persist(&st);
        AutoCapsuleStatus {
            enabled: st.enabled,
            mode: st.mode.clone(),
            revert_enabled: st.revert_enabled,
            cooldown_sec: st.cooldown_sec,
            revert_delay_sec: st.revert_delay_sec,
            active_snapshot_id: st.active_snapshot_id.clone(),
            trigger_app: st.trigger_app.clone(),
            triggered_capsule_id: st.triggered_capsule_id.clone(),
            manual_override: st.manual_override,
            last_event: st.last_event.clone(),
        }
    }

    pub fn notify_manual_override(&self) {
        let mut st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        st.manual_override = true;
        st.active_snapshot_id.clear();
        st.trigger_app.clear();
        st.triggered_capsule_id.clear();
        st.missing_since_mono = None;
        st.last_trigger_mono = Some(Instant::now());
        Self::persist(&st);
    }

    pub fn notify_manual_revert(&self, snapshot_id: &str) {
        let mut st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if snapshot_id.is_empty() || snapshot_id == st.active_snapshot_id {
            st.active_snapshot_id.clear();
            st.trigger_app.clear();
            st.triggered_capsule_id.clear();
            st.missing_since_mono = None;
        }
        st.manual_override = false;
        st.last_trigger_mono = Some(Instant::now());
        Self::persist(&st);
    }

    pub fn revert_active_now(&self) -> (bool, String) {
        let sid = {
            let st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            st.active_snapshot_id.clone()
        };
        if sid.is_empty() {
            return (
                false,
                tr_en(
                    "Geri alınacak aktif otomatik kapsül bulunamadı.",
                    "No active auto-capsule snapshot to revert.",
                )
                .into(),
            );
        }
        let (ok, msg) = restore_backup_snapshot(&sid);
        if ok {
            let mut st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            st.active_snapshot_id.clear();
            st.trigger_app.clear();
            st.triggered_capsule_id.clear();
            st.missing_since_mono = None;
            Self::persist(&st);
        }
        (ok, msg)
    }

    pub fn cooldown_ready(&self) -> bool {
        let st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        st.last_trigger_mono
            .map(|t| t.elapsed().as_secs() >= st.cooldown_sec.max(15) as u64)
            .unwrap_or(true)
    }

    pub fn record_auto_trigger(&self, snapshot_id: &str, trigger_app: &str, capsule_id: &str) {
        let mut st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        st.active_snapshot_id = snapshot_id.to_string();
        st.trigger_app = trigger_app.to_string();
        st.triggered_capsule_id = capsule_id.to_string();
        st.missing_since_mono = None;
        st.last_trigger_mono = Some(Instant::now());
        st.last_event = Some(json!({
            "kind": "applied",
            "app": trigger_app,
            "capsule_id": capsule_id,
            "snapshot_id": snapshot_id,
        }));
        Self::persist(&st);
    }

    pub fn mark_trigger_running(&self) {
        let mut st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        st.missing_since_mono = None;
    }

    pub fn check_revert_delay_elapsed(&self) -> Option<(String, String, String)> {
        let mut st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if st.active_snapshot_id.is_empty() || !st.revert_enabled {
            return None;
        }
        let now = Instant::now();
        let since = *st.missing_since_mono.get_or_insert(now);
        if now.duration_since(since).as_secs() >= st.revert_delay_sec.max(5) as u64 {
            Some((
                st.active_snapshot_id.clone(),
                st.trigger_app.clone(),
                st.triggered_capsule_id.clone(),
            ))
        } else {
            None
        }
    }
}
