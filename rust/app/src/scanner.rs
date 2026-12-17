use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Local, NaiveDate};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sysinfo::{Disks, ProcessesToUpdate, System};
use walkdir::WalkDir;

use crate::i18n::{fmt_thousands, tr_en, tr_en_string};
use crate::settings_store::home_dir;
use crate::win_helpers::{
    is_windows_admin, read_hklm_dword, read_hklm_str, run_hidden_output, shell_execute_elevated,
};

pub fn format_bytes(num_bytes: u64) -> String {
    if num_bytes < 1024 {
        return format!("{num_bytes} B");
    }
    let kb = num_bytes as f64 / 1024.0;
    if kb < 1024.0 {
        return format!("{kb:.1} KB");
    }
    let mb = kb / 1024.0;
    if mb < 1024.0 {
        return format!("{mb:.1} MB");
    }
    let gb = mb / 1024.0;
    format!("{gb:.2} GB")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JunkCategory {
    pub name: String,
    pub path: String,
    pub total_bytes: u64,
    pub file_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskCleanupItem {
    pub item_id: String,
    pub category: String,
    pub name: String,
    pub description: String,
    pub path: String,
    pub total_bytes: u64,
    pub file_count: u64,
    pub is_file_target: bool,
    pub is_cookie: bool,
    pub default_selected: bool,
    pub glob_pattern: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateItem {
    pub item_id: String,
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriveInfo {
    pub letter: String,
    pub mountpoint: String,
    pub total_gb: f64,
    pub free_gb: f64,
    pub used_pct: f64,
    pub is_system: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub group_id: String,
    pub title: String,
    pub match_percent: i64,
    pub original_path: String,
    pub copies: Vec<DuplicateItem>,
    pub drive: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetricData {
    pub key: String,
    pub title: String,
    pub value: String,
    pub subtitle: String,
    pub ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSpecs {
    pub cpu_name: String,
    pub ram_total: String,
    pub gpu_name: String,
    pub motherboard: String,
    pub bios_version: String,
    pub directx_version: String,
    pub os_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticFinding {
    pub rec_id: String,
    pub category: String,
    pub title: String,
    pub impact: String,
    pub description: String,
    pub action_type: String,
    pub target_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevDiskHog {
    pub name: String,
    pub path: String,
    pub total_bytes: u64,
    pub category: String,
    pub hint: String,
    pub report_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VillainClusterStatus {
    pub name: String,
    pub category: String,
    pub process_count: usize,
    pub ram_mb: f64,
    pub status: String,
    pub detail: String,
    pub action_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevDiskItemStatus {
    pub name: String,
    pub category: String,
    pub path: String,
    pub exists: bool,
    pub total_bytes: u64,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadLifecycleItem {
    pub item_id: String,
    pub name: String,
    pub path: String,
    pub extension: String,
    pub size_bytes: u64,
    pub size_human: String,
    pub created_at: String,
    pub modified_at: String,
    pub last_accessed_at: String,
    pub age_days: i64,
    pub untouched_days: i64,
    pub installed_match: String,
    pub status_key: String,
    pub status_label: String,
    pub priority_score: i64,
    pub protected: bool,
    pub default_selected: bool,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub health_score: i64,
    pub junk_categories: Vec<JunkCategory>,
    pub total_junk_bytes: u64,
    pub total_junk_files: u64,
    pub duplicate_groups: Vec<DuplicateGroup>,
    pub total_duplicate_files: usize,
    pub total_duplicate_bytes: u64,
    pub metrics: Vec<SystemMetricData>,
    pub findings: Vec<DiagnosticFinding>,
    pub startup_items: Vec<String>,
    pub top_ram_processes: Vec<(String, f64)>,
    pub large_downloads_count: usize,
    pub large_downloads_bytes: u64,
    pub uptime_hours: f64,
    pub dev_disk_hogs: Vec<DevDiskHog>,
    pub running_services_count: usize,
    pub defender_enabled: bool,
    pub villain_count: usize,
    pub downloads_lifecycle: Vec<DownloadLifecycleItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegritySummaryItem {
    pub severity: String,
    pub category: String,
    pub headline: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegritySummary {
    pub score: i64,
    pub overall_severity: String,
    pub overall_title: String,
    pub overall_subtitle: String,
    pub sfc_plain_status: String,
    pub recommended_action: String,
    pub plain_items: Vec<IntegritySummaryItem>,
    pub technical_details: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemIntegrityReport {
    pub checked_files: usize,
    pub healthy_files: usize,
    pub missing_files: Vec<String>,
    pub corrupt_files: Vec<String>,
    pub missing_dirs: Vec<String>,
    pub cbs_issues: Vec<String>,
    pub service_warnings: Vec<String>,
    pub healthy_services: usize,
    pub total_services: usize,
    pub sfc_ran: bool,
    pub sfc_summary: String,
    pub is_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverInfo {
    pub device_name: String,
    #[serde(default)]
    pub model: String,
    pub category: String,
    pub provider: String,
    pub version: String,
    #[serde(default)]
    pub display_version: String,
    pub driver_date: String,
    pub age_days: i64,
    pub age_label: String,
    pub status: String,
    pub priority: i64,
    pub official_url: String,
    pub official_label: String,
    pub official_hint: String,
    pub status_label: String,
    #[serde(default)]
    pub inf_name: String,
    #[serde(default)]
    pub hardware_id: String,
    #[serde(default, skip_serializing)]
    pub compat_id: String,
    #[serde(default, skip_serializing)]
    pub device_class: String,
    #[serde(default)]
    pub latest_version: String,
    #[serde(default)]
    pub latest_model: String,
    #[serde(default)]
    pub latest_date: String,
    #[serde(default)]
    pub latest_title: String,
    #[serde(default = "default_update_unchecked")]
    pub update_status: String,
}

fn default_update_unchecked() -> String {
    "unchecked".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverScanReport {
    pub drivers: Vec<DriverInfo>,
    pub outdated_count: usize,
    pub check_count: usize,
    pub uptodate_count: usize,
    pub total_count: usize,
    pub scan_warning: String,
    #[serde(default)]
    pub wu_checked: bool,
    #[serde(default)]
    pub wu_checked_at: String,
    #[serde(default)]
    pub wu_updates_found: usize,
    #[serde(default)]
    pub wu_note: String,
}

fn system_drive() -> String {
    std::env::var("SystemDrive")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "C:".to_string())
        .trim_end_matches('\\')
        .to_ascii_uppercase()
}

pub(crate) fn env_path(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

pub fn scan_dir_size(root: &Path, max_files: usize) -> (u64, u64) {
    if !root.exists() || !root.is_dir() {
        return (0, 0);
    }
    let mut total_bytes: u64 = 0;
    let mut count: u64 = 0;
    for entry in WalkDir::new(root).follow_links(false).into_iter().flatten() {
        if entry.file_type().is_file()
            && let Ok(meta) = entry.metadata()
        {
            total_bytes = total_bytes.saturating_add(meta.len());
            count += 1;
            if count as usize >= max_files {
                break;
            }
        }
    }
    (total_bytes, count)
}

fn scan_dir_size_glob(root: &Path, prefix: &str, suffix: &str, max_files: usize) -> (u64, u64) {
    if !root.exists() || !root.is_dir() {
        return (0, 0);
    }
    let mut total_bytes: u64 = 0;
    let mut count: u64 = 0;
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_symlink() || !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if name.starts_with(prefix)
                && name.ends_with(suffix)
                && let Ok(meta) = entry.metadata()
            {
                total_bytes = total_bytes.saturating_add(meta.len());
                count += 1;
                if count as usize >= max_files {
                    break;
                }
            }
        }
    }
    (total_bytes, count)
}

pub fn get_available_drives() -> Vec<DriveInfo> {
    let sys_drv = system_drive();
    let disks = Disks::new_with_refreshed_list();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for d in disks.list() {
        let mp = d.mount_point().to_string_lossy().to_string();
        if mp.is_empty() || d.total_space() == 0 {
            continue;
        }
        let letter = mp.trim_end_matches(['\\', '/']).to_ascii_uppercase();
        if letter.is_empty() || !seen.insert(letter.clone()) {
            continue;
        }
        let total = d.total_space() as f64;
        let free = d.available_space() as f64;
        let used_pct = if total > 0.0 {
            ((total - free) / total * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };
        let is_system = letter == sys_drv;
        out.push(DriveInfo {
            letter,
            mountpoint: mp,
            total_gb: total / (1024.0 * 1024.0 * 1024.0),
            free_gb: free / (1024.0 * 1024.0 * 1024.0),
            used_pct: (used_pct * 10.0).round() / 10.0,
            is_system,
        });
    }
    out.sort_by(|a, b| {
        (if a.is_system { 0 } else { 1 }, &a.letter)
            .cmp(&(if b.is_system { 0 } else { 1 }, &b.letter))
    });
    out
}

struct TopRamCache {
    sys: System,
    last_at: Instant,
    cached: Vec<(String, f64)>,
}

static TOP_RAM_CACHE: OnceLock<Mutex<TopRamCache>> = OnceLock::new();

pub fn get_top_ram_processes(limit: usize) -> Vec<(String, f64)> {
    let lock = TOP_RAM_CACHE.get_or_init(|| {
        Mutex::new(TopRamCache {
            sys: System::new(),
            last_at: Instant::now() - Duration::from_secs(10),
            cached: Vec::new(),
        })
    });
    let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
    if state.cached.is_empty() || state.last_at.elapsed() >= Duration::from_secs(4) {
        state.sys.refresh_processes(ProcessesToUpdate::All, true);
        let mut by_name: HashMap<String, f64> = HashMap::new();
        for proc_info in state.sys.processes().values() {
            let name = proc_info.name().to_string_lossy().to_string();
            let key = if name.is_empty() {
                "Bilinmeyen".to_string()
            } else {
                name
            };
            let mb = proc_info.memory() as f64 / (1024.0 * 1024.0);
            *by_name.entry(key).or_insert(0.0) += mb;
        }
        let mut pairs: Vec<(String, f64)> = by_name.into_iter().collect();
        pairs.sort_by(|a, b| b.1.total_cmp(&a.1));
        pairs.truncate(12);
        state.cached = pairs;
        state.last_at = Instant::now();
    }
    state.cached.iter().take(limit).cloned().collect()
}

struct LiveSysSampler {
    sys: System,
    last_cpu_pct: f64,
    last_cpu_at: Instant,
}

static LIVE_SYS_SAMPLER: OnceLock<Mutex<LiveSysSampler>> = OnceLock::new();

/// Samples live CPU% and RAM usage using a persistent `sysinfo::System` baseline.
/// Returns `(cpu_pct, cores_phys, cores_log, ram_used_gb, ram_total_gb, ram_pct)`.
pub fn read_live_cpu_ram() -> (f64, usize, usize, f64, f64, f64) {
    let lock = LIVE_SYS_SAMPLER.get_or_init(|| {
        let mut sys = System::new();
        sys.refresh_memory();
        sys.refresh_cpu_usage();
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        sys.refresh_cpu_usage();
        let cpu = (sys.global_cpu_usage() as f64).clamp(0.0, 100.0);
        Mutex::new(LiveSysSampler {
            sys,
            last_cpu_pct: cpu,
            last_cpu_at: Instant::now(),
        })
    });

    let mut sampler = lock.lock().unwrap_or_else(|e| e.into_inner());
    sampler.sys.refresh_memory();
    if sampler.last_cpu_at.elapsed() >= Duration::from_millis(350) {
        sampler.sys.refresh_cpu_usage();
        let raw = sampler.sys.global_cpu_usage() as f64;
        if raw.is_finite() {
            sampler.last_cpu_pct = raw.clamp(0.0, 100.0);
        }
        sampler.last_cpu_at = Instant::now();
    }

    let cpu_pct = sampler.last_cpu_pct;
    let cores_phys = sampler.sys.physical_core_count().unwrap_or(0);
    let cores_log = sampler.sys.cpus().len().max(1);
    let total_bytes = sampler.sys.total_memory() as f64;
    let used_bytes = sampler.sys.used_memory() as f64;
    let ram_total_gb = total_bytes / (1024.0 * 1024.0 * 1024.0);
    let ram_used_gb = used_bytes / (1024.0 * 1024.0 * 1024.0);
    let ram_pct = if total_bytes > 0.0 {
        ((used_bytes / total_bytes) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    (
        cpu_pct,
        cores_phys,
        cores_log,
        ram_used_gb,
        ram_total_gb,
        ram_pct,
    )
}

pub fn get_live_system_metrics(non_blocking: bool) -> Vec<SystemMetricData> {
    if !non_blocking {
        std::thread::sleep(Duration::from_millis(150));
    }
    let (cpu_pct, cores_phys, cores_log, ram_used_gb, ram_total_gb, ram_pct) = read_live_cpu_ram();

    let drv = system_drive();
    let drives = get_available_drives();
    let sys_disk = drives
        .iter()
        .find(|d| d.is_system)
        .or_else(|| drives.first());
    let (disk_total_gb, disk_free_gb, disk_pct) = sys_disk
        .map(|d| (d.total_gb, d.free_gb, d.used_pct))
        .unwrap_or((0.0, 0.0, 0.0));
    let disk_used_gb = (disk_total_gb - disk_free_gb).max(0.0);

    let cpu_state = if cpu_pct >= 75.0 {
        tr_en("Yüksek yük", "High load")
    } else if cpu_pct >= 45.0 {
        tr_en("Orta yük", "Moderate load")
    } else {
        tr_en("Normal yük", "Normal load")
    };
    let ram_state = if ram_pct >= 80.0 {
        tr_en("Yüksek", "High")
    } else if ram_pct >= 55.0 {
        tr_en("Dengeli", "Balanced")
    } else {
        tr_en("Rahat", "Comfortable")
    };

    vec![
        SystemMetricData {
            key: "CPU".to_string(),
            title: tr_en("CPU Kullanımı", "CPU Usage").to_string(),
            value: tr_en_string(format!("%{cpu_pct:.0}"), format!("{cpu_pct:.0}%")),
            subtitle: tr_en_string(
                format!("{cores_phys} Fiziksel / {cores_log} Mantıksal • {cpu_state}"),
                format!("{cores_phys} Physical / {cores_log} Logical • {cpu_state}"),
            ),
            ratio: (cpu_pct / 100.0).clamp(0.0, 1.0),
        },
        SystemMetricData {
            key: "RAM".to_string(),
            title: tr_en("RAM Belleği", "Memory (RAM)").to_string(),
            value: format!("{ram_used_gb:.1} / {ram_total_gb:.1} GB"),
            subtitle: tr_en_string(
                format!("%{ram_pct:.0} kullanımda • {ram_state}"),
                format!("{ram_pct:.0}% used • {ram_state}"),
            ),
            ratio: (ram_pct / 100.0).clamp(0.0, 1.0),
        },
        SystemMetricData {
            key: "Disk".to_string(),
            title: tr_en_string(format!("Disk Alanı ({drv})"), format!("Disk Space ({drv})")),
            value: format!("{disk_used_gb:.0} / {disk_total_gb:.0} GB"),
            subtitle: tr_en_string(
                format!("%{disk_pct:.0} dolu • {disk_free_gb:.1} GB boş"),
                format!("{disk_pct:.0}% used • {disk_free_gb:.1} GB free"),
            ),
            ratio: (disk_pct / 100.0).clamp(0.0, 1.0),
        },
    ]
}

pub fn get_system_specs() -> SystemSpecs {
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_cpu_usage();
    let cores_phys = sys.physical_core_count().unwrap_or(0);
    let cores_log = sys.cpus().len();
    let ram_gb = sys.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0);

    let mut cpu_name = read_hklm_str(
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
        tr_en("Bilinmeyen İşlemci", "Unknown Processor"),
    );
    if cores_phys > 0 {
        cpu_name = format!("{cpu_name} ({cores_phys}C/{cores_log}T)");
    }

    let bb_mfg = read_hklm_str(
        r"HARDWARE\DESCRIPTION\System\BIOS",
        "BaseBoardManufacturer",
        "",
    );
    let bb_prod = read_hklm_str(r"HARDWARE\DESCRIPTION\System\BIOS", "BaseBoardProduct", "");
    let mobo = format!("{bb_mfg} {bb_prod}").trim().to_string();
    let motherboard = if mobo.is_empty() {
        tr_en("Tespit Edilemedi", "Not Detected").to_string()
    } else {
        mobo
    };

    let bios_v = read_hklm_str(r"HARDWARE\DESCRIPTION\System\BIOS", "BIOSVersion", "");
    let bios_d = read_hklm_str(r"HARDWARE\DESCRIPTION\System\BIOS", "BIOSReleaseDate", "");
    let bios_version = if !bios_v.is_empty() && !bios_d.is_empty() {
        format!("{bios_v} ({bios_d})")
    } else if !bios_v.is_empty() {
        bios_v
    } else {
        tr_en("Bilinmiyor", "Unknown").to_string()
    };

    let mut product = read_hklm_str(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "ProductName",
        "Windows",
    );
    let disp_ver = read_hklm_str(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "DisplayVersion",
        "",
    );
    let build_str = read_hklm_str(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
        "",
    );
    if build_str.parse::<u32>().unwrap_or(0) >= 22000 {
        product = product.replace("Windows 10", "Windows 11");
    }
    let os_version = if !build_str.is_empty() {
        format!("{product} {disp_ver} (Build {build_str})")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        product
    };

    let sys_root = env_path("SystemRoot").unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let directx_version = if sys_root.join("System32").join("d3d12.dll").exists() {
        "DirectX 12".to_string()
    } else if sys_root.join("System32").join("d3d11.dll").exists() {
        "DirectX 11".to_string()
    } else {
        let v = read_hklm_str(r"SOFTWARE\Microsoft\DirectX", "Version", "");
        if v.is_empty() {
            "DirectX".to_string()
        } else {
            v
        }
    };

    let mut gpu_name = tr_en("Tespit Edilemedi", "Not Detected").to_string();
    let mut ram_speed_suffix = String::new();
    if cfg!(windows) {
        let ps = concat!(
            "$g = (Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Name) -join ', '; ",
            "$r = (Get-CimInstance Win32_PhysicalMemory -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Speed); ",
            "@{ gpu=[string]$g; speed=[string]$r } | ConvertTo-Json -Compress"
        );
        let (ok, out, _) = run_hidden_output(&["powershell", "-NoProfile", "-Command", ps], 4.0);
        if ok && let Ok(v) = serde_json::from_str::<Value>(&out) {
            if let Some(g) = v.get("gpu").and_then(Value::as_str)
                && !g.trim().is_empty()
            {
                gpu_name = g.trim().to_string();
            }
            if let Some(sp) = v.get("speed").and_then(Value::as_str)
                && sp.trim().chars().all(|c| c.is_ascii_digit())
                && !sp.trim().is_empty()
            {
                ram_speed_suffix = format!(" • {} MHz", sp.trim());
            }
        }
    }

    SystemSpecs {
        cpu_name,
        ram_total: format!("{ram_gb:.1} GB{ram_speed_suffix}"),
        gpu_name,
        motherboard,
        bios_version,
        directx_version,
        os_version,
    }
}

pub fn is_defender_realtime_enabled() -> bool {
    let val = read_hklm_dword(
        r"SOFTWARE\Microsoft\Windows Defender\Real-Time Protection",
        "DisableRealtimeMonitoring",
        Some(0),
    );
    val != Some(1)
}

pub fn count_running_windows_services() -> usize {
    if !cfg!(windows) {
        return 0;
    }
    let (ok, out, _) = run_hidden_output(
        &[
            "powershell",
            "-NoProfile",
            "-Command",
            "(Get-Service | Where-Object { $_.Status -eq 'Running' }).Count",
        ],
        4.0,
    );
    if ok {
        out.trim().parse::<usize>().unwrap_or(0)
    } else {
        0
    }
}

pub fn capture_system_snapshot() -> HashMap<String, f64> {
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let free_ram_mb = sys.available_memory() as f64 / (1024.0 * 1024.0);
    let total = sys.total_memory() as f64;
    let ram_percent = if total > 0.0 {
        (sys.used_memory() as f64 / total) * 100.0
    } else {
        0.0
    };
    let drives = get_available_drives();
    let disk_free_gb = drives
        .iter()
        .find(|d| d.is_system)
        .map(|d| d.free_gb)
        .unwrap_or(0.0);

    let mut m = HashMap::new();
    m.insert("free_ram_mb".into(), free_ram_mb);
    m.insert("ram_percent".into(), ram_percent);
    m.insert("disk_free_gb".into(), disk_free_gb);
    m.insert("process_count".into(), sys.processes().len() as f64);
    m.insert(
        "running_services".into(),
        count_running_windows_services() as f64,
    );
    m
}

pub fn scan_c_drive_cleanup_items() -> Vec<DiskCleanupItem> {
    let sd = system_drive();
    let local =
        env_path("LOCALAPPDATA").unwrap_or_else(|| home_dir().join("AppData").join("Local"));
    let roaming = env_path("APPDATA").unwrap_or_else(|| home_dir().join("AppData").join("Roaming"));
    let progdata =
        env_path("ProgramData").unwrap_or_else(|| PathBuf::from(format!(r"{sd}\ProgramData")));
    let user_temp = std::env::temp_dir();

    struct Cand {
        id: String,
        cat: String,
        name: String,
        desc: String,
        path: PathBuf,
        is_file: bool,
        is_cookie: bool,
        glob: String,
    }

    let cat_temp = tr_en("Geçici Dosyalar", "Temp Files").to_string();
    let cat_sys = tr_en("Sistem & Günlük", "System & Logs").to_string();
    let cat_cookie = tr_en("Çerezler", "Cookies").to_string();
    let cat_browser = tr_en("Tarayıcı Önbelleği", "Browser Cache").to_string();
    let cat_gpu = tr_en("GPU & Sistem Önbelleği", "GPU & System Cache").to_string();
    let cat_app = tr_en("Uygulama Önbelleği", "App Cache").to_string();
    let cat_dev = tr_en("Geliştirici Önbelleği", "Dev Cache").to_string();

    let mut candidates = vec![
        Cand {
            id: "temp_user".into(),
            cat: cat_temp.clone(),
            name: tr_en(
                "Kullanıcı Geçici Dosyaları (%TEMP%)",
                "User Temp Files (%TEMP%)",
            )
            .into(),
            desc: tr_en(
                "Uygulamaların bıraktığı geçici kurulum ve çalışma artıkları",
                "Temporary setup and runtime leftovers",
            )
            .into(),
            path: user_temp,
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "temp_windows".into(),
            cat: cat_temp,
            name: tr_en("Windows Sistem Geçici Dosyaları", "Windows System Temp").into(),
            desc: tr_en(
                "C:\\Windows\\Temp altındaki geçici dosyalar",
                "Temp files under C:\\Windows\\Temp",
            )
            .into(),
            path: PathBuf::from(format!(r"{sd}\Windows\Temp")),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "wer_user".into(),
            cat: cat_sys.clone(),
            name: tr_en(
                "Windows Hata Raporları (Kullanıcı)",
                "Windows Error Reports (User)",
            )
            .into(),
            desc: tr_en(
                "Eski uygulama çökme ve WER raporları",
                "Old crash and WER logs",
            )
            .into(),
            path: local.join(r"Microsoft\Windows\WER"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "wer_sys".into(),
            cat: cat_sys.clone(),
            name: tr_en("Windows Hata Rapor Kuyruğu", "Windows Error Report Queue").into(),
            desc: tr_en(
                "Sistem geneli bekleyen hata raporları",
                "System-wide queued error reports",
            )
            .into(),
            path: progdata.join(r"Microsoft\Windows\WER\ReportQueue"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "crash_dumps".into(),
            cat: cat_sys,
            name: tr_en("Uygulama Çökme Dökümleri (CrashDumps)", "App Crash Dumps").into(),
            desc: tr_en(
                "Çöken uygulamaların oluşturduğu büyük .dmp kayıtları",
                "Large .dmp files from crashed apps",
            )
            .into(),
            path: local.join("CrashDumps"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cookies_chrome".into(),
            cat: cat_cookie.clone(),
            name: tr_en("Google Chrome Çerezleri", "Google Chrome Cookies").into(),
            desc: tr_en(
                "Oturum ve site takip çerezleri (geri alınabilir)",
                "Session and tracking cookies (reversible)",
            )
            .into(),
            path: local.join(r"Google\Chrome\User Data\Default\Network\Cookies"),
            is_file: true,
            is_cookie: true,
            glob: String::new(),
        },
        Cand {
            id: "cookies_edge".into(),
            cat: cat_cookie.clone(),
            name: tr_en("Microsoft Edge Çerezleri", "Microsoft Edge Cookies").into(),
            desc: tr_en(
                "Edge site takip çerezleri (geri alınabilir)",
                "Edge cookies (reversible)",
            )
            .into(),
            path: local.join(r"Microsoft\Edge\User Data\Default\Network\Cookies"),
            is_file: true,
            is_cookie: true,
            glob: String::new(),
        },
        Cand {
            id: "cookies_brave".into(),
            cat: cat_cookie.clone(),
            name: tr_en("Brave Çerezleri", "Brave Cookies").into(),
            desc: tr_en("Brave tarayıcı çerezleri", "Brave browser cookies").into(),
            path: local.join(r"BraveSoftware\Brave-Browser\User Data\Default\Network\Cookies"),
            is_file: true,
            is_cookie: true,
            glob: String::new(),
        },
        Cand {
            id: "cookies_opera".into(),
            cat: cat_cookie.clone(),
            name: tr_en("Opera GX Çerezleri", "Opera GX Cookies").into(),
            desc: tr_en("Opera GX tarayıcı çerezleri", "Opera GX cookies").into(),
            path: roaming.join(r"Opera Software\Opera GX Stable\Network\Cookies"),
            is_file: true,
            is_cookie: true,
            glob: String::new(),
        },
        Cand {
            id: "cookies_opera_std".into(),
            cat: cat_cookie.clone(),
            name: tr_en("Opera Çerezleri", "Opera Cookies").into(),
            desc: tr_en("Opera tarayıcı çerezleri", "Opera cookies").into(),
            path: roaming.join(r"Opera Software\Opera Stable\Network\Cookies"),
            is_file: true,
            is_cookie: true,
            glob: String::new(),
        },
        Cand {
            id: "cache_chrome".into(),
            cat: cat_browser.clone(),
            name: tr_en("Google Chrome Önbelleği", "Google Chrome Cache").into(),
            desc: tr_en("Web sayfası ve medya önbelleği", "Web page & media cache").into(),
            path: local.join(r"Google\Chrome\User Data\Default\Cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "codecache_chrome".into(),
            cat: cat_browser.clone(),
            name: tr_en("Google Chrome Kod Önbelleği", "Google Chrome Code Cache").into(),
            desc: tr_en(
                "Derlenmiş JavaScript/Wasm önbelleği",
                "Compiled JS/Wasm cache",
            )
            .into(),
            path: local.join(r"Google\Chrome\User Data\Default\Code Cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_edge".into(),
            cat: cat_browser.clone(),
            name: tr_en("Microsoft Edge Önbelleği", "Microsoft Edge Cache").into(),
            desc: tr_en("Edge web önbelleği", "Edge web cache").into(),
            path: local.join(r"Microsoft\Edge\User Data\Default\Cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "codecache_edge".into(),
            cat: cat_browser.clone(),
            name: tr_en("Microsoft Edge Kod Önbelleği", "Microsoft Edge Code Cache").into(),
            desc: tr_en("Edge JS/Wasm kod önbelleği", "Edge JS/Wasm code cache").into(),
            path: local.join(r"Microsoft\Edge\User Data\Default\Code Cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_brave".into(),
            cat: cat_browser.clone(),
            name: tr_en("Brave Önbelleği", "Brave Cache").into(),
            desc: tr_en("Brave web önbelleği", "Brave web cache").into(),
            path: local.join(r"BraveSoftware\Brave-Browser\User Data\Default\Cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_operagx".into(),
            cat: cat_browser.clone(),
            name: tr_en("Opera GX Önbelleği", "Opera GX Cache").into(),
            desc: tr_en("Opera GX web önbelleği", "Opera GX web cache").into(),
            path: roaming.join(r"Opera Software\Opera GX Stable\Cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_opera".into(),
            cat: cat_browser.clone(),
            name: tr_en("Opera Önbelleği", "Opera Cache").into(),
            desc: tr_en("Opera web önbelleği", "Opera web cache").into(),
            path: roaming.join(r"Opera Software\Opera Stable\Cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_d3d".into(),
            cat: cat_gpu.clone(),
            name: tr_en("DirectX Shader Önbelleği", "DirectX Shader Cache").into(),
            desc: tr_en(
                "Otomatik yeniden oluşan Direct3D shader önbelleği",
                "Auto-rebuilt Direct3D shader cache",
            )
            .into(),
            path: local.join("D3DSCache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_nvidia_dx".into(),
            cat: cat_gpu.clone(),
            name: tr_en("NVIDIA DXCache", "NVIDIA DXCache").into(),
            desc: tr_en(
                "NVIDIA derlenmiş shader önbelleği",
                "NVIDIA compiled shader cache",
            )
            .into(),
            path: local.join(r"NVIDIA\DXCache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_amd_dx".into(),
            cat: cat_gpu.clone(),
            name: tr_en("AMD DxCache", "AMD DxCache").into(),
            desc: tr_en(
                "AMD derlenmiş shader önbelleği",
                "AMD compiled shader cache",
            )
            .into(),
            path: local.join(r"AMD\DxCache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_thumbs".into(),
            cat: cat_gpu,
            name: tr_en("Windows Küçük Resim Önbelleği", "Windows Thumbnail Cache").into(),
            desc: tr_en(
                "Explorer önizleme küçük resim veritabanları",
                "Explorer thumbnail cache DBs",
            )
            .into(),
            path: local.join(r"Microsoft\Windows\Explorer"),
            is_file: false,
            is_cookie: false,
            glob: "thumbcache_*.db".into(),
        },
        Cand {
            id: "cache_discord".into(),
            cat: cat_app.clone(),
            name: tr_en("Discord Önbelleği", "Discord Cache").into(),
            desc: tr_en("Discord medya ve görsel önbelleği", "Discord media cache").into(),
            path: roaming.join(r"discord\Cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_spotify".into(),
            cat: cat_app,
            name: tr_en("Spotify Önbelleği", "Spotify Storage Cache").into(),
            desc: tr_en("Spotify akış önbelleği", "Spotify streaming cache").into(),
            path: local.join(r"Spotify\Storage"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_pip".into(),
            cat: cat_dev.clone(),
            name: tr_en("Python pip Önbelleği", "Python pip Cache").into(),
            desc: tr_en(
                "İndirilmiş wheel/tarball paket önbelleği",
                "Downloaded wheel/tarball cache",
            )
            .into(),
            path: local.join(r"pip\cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_uv".into(),
            cat: cat_dev.clone(),
            name: tr_en("uv Paket Önbelleği", "uv Package Cache").into(),
            desc: tr_en("uv Python paket önbelleği", "uv Python package cache").into(),
            path: local.join(r"uv\cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_npm".into(),
            cat: cat_dev.clone(),
            name: tr_en("npm Önbelleği (Roaming)", "npm Cache (Roaming)").into(),
            desc: tr_en("Node.js npm paket önbelleği", "Node.js npm cache").into(),
            path: roaming.join("npm-cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_npm_local".into(),
            cat: cat_dev.clone(),
            name: tr_en("npm Önbelleği (Local)", "npm Cache (Local)").into(),
            desc: tr_en("Node.js yerel npm önbelleği", "Node.js local npm cache").into(),
            path: local.join("npm-cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
        Cand {
            id: "cache_yarn".into(),
            cat: cat_dev,
            name: tr_en("Yarn Paket Önbelleği", "Yarn Package Cache").into(),
            desc: tr_en("Yarn indirme önbelleği", "Yarn download cache").into(),
            path: local.join(r"Yarn\Cache"),
            is_file: false,
            is_cookie: false,
            glob: String::new(),
        },
    ];

    if let Ok(entries) = fs::read_dir(roaming.join(r"Mozilla\Firefox\Profiles")) {
        for (idx, entry) in entries.flatten().enumerate() {
            let p = entry.path();
            let cfile = p.join("cookies.sqlite");
            if p.is_dir() && cfile.is_file() {
                let pname: String = entry
                    .file_name()
                    .to_string_lossy()
                    .chars()
                    .take(16)
                    .collect();
                candidates.push(Cand {
                    id: format!("cookies_ff_{idx}"),
                    cat: cat_cookie.clone(),
                    name: tr_en_string(
                        format!("Firefox Çerezleri ({pname})"),
                        format!("Firefox Cookies ({pname})"),
                    ),
                    desc: tr_en(
                        "Firefox profil çerez veritabanı",
                        "Firefox profile cookie database",
                    )
                    .into(),
                    path: cfile,
                    is_file: true,
                    is_cookie: true,
                    glob: String::new(),
                });
            }
        }
    }
    if let Ok(entries) = fs::read_dir(local.join(r"Mozilla\Firefox\Profiles")) {
        for (idx, entry) in entries.flatten().enumerate() {
            let p = entry.path();
            let cdir = p.join("cache2");
            if p.is_dir() && cdir.is_dir() {
                let pname: String = entry
                    .file_name()
                    .to_string_lossy()
                    .chars()
                    .take(16)
                    .collect();
                candidates.push(Cand {
                    id: format!("cache_ff_{idx}"),
                    cat: cat_browser.clone(),
                    name: tr_en_string(
                        format!("Firefox Önbelleği ({pname})"),
                        format!("Firefox Cache ({pname})"),
                    ),
                    desc: tr_en(
                        "Firefox profil önbellek dosyaları",
                        "Firefox profile cache files",
                    )
                    .into(),
                    path: cdir,
                    is_file: false,
                    is_cookie: false,
                    glob: String::new(),
                });
            }
        }
    }

    let mut seen = HashSet::new();
    let mut items = Vec::new();
    for c in candidates {
        let path_str = c.path.to_string_lossy().to_string();
        if path_str.len() >= 2 && path_str.as_bytes()[1] == b':' {
            let drv = path_str[..2].to_ascii_uppercase();
            if drv != sd {
                continue;
            }
        }
        let dedup_key = if c.glob.is_empty() {
            path_str.to_ascii_lowercase()
        } else {
            format!("{}|{}", path_str.to_ascii_lowercase(), c.glob)
        };
        if !seen.insert(dedup_key) {
            continue;
        }
        let (sz, cnt) = if c.is_file {
            if c.path.is_file() && !c.path.is_symlink() {
                (fs::metadata(&c.path).map(|m| m.len()).unwrap_or(0), 1)
            } else {
                (0, 0)
            }
        } else if !c.glob.is_empty() {
            scan_dir_size_glob(&c.path, "thumbcache_", ".db", 8000)
        } else {
            scan_dir_size(&c.path, 8000)
        };

        if (c.is_file && sz > 0) || (!c.is_file && (cnt > 0 || sz > 0)) {
            items.push(DiskCleanupItem {
                item_id: c.id,
                category: c.cat,
                name: c.name,
                description: c.desc,
                path: path_str,
                total_bytes: sz,
                file_count: cnt,
                is_file_target: c.is_file,
                is_cookie: c.is_cookie,
                default_selected: true,
                glob_pattern: c.glob,
            });
        }
    }

    items.sort_by(|a, b| {
        (
            if a.is_cookie { 0 } else { 1 },
            std::cmp::Reverse(a.total_bytes),
        )
            .cmp(&(
                if b.is_cookie { 0 } else { 1 },
                std::cmp::Reverse(b.total_bytes),
            ))
    });
    items
}

pub fn scan_junk_categories() -> Vec<JunkCategory> {
    let mut out: Vec<JunkCategory> = scan_c_drive_cleanup_items()
        .into_iter()
        .filter(|it| !it.is_cookie && !it.is_file_target && it.glob_pattern.is_empty())
        .map(|it| JunkCategory {
            name: it.name,
            path: it.path,
            total_bytes: it.total_bytes,
            file_count: it.file_count,
        })
        .collect();
    out.sort_by_key(|a| std::cmp::Reverse(a.total_bytes));
    out
}

pub fn scan_dev_disk_inventory() -> Vec<DevDiskItemStatus> {
    let home = home_dir();
    let local = env_path("LOCALAPPDATA").unwrap_or_else(|| home.join("AppData").join("Local"));
    let roaming = env_path("APPDATA").unwrap_or_else(|| home.join("AppData").join("Roaming"));
    let cat_ai = tr_en("AI Modelleri", "AI Models").to_string();
    let cat_dev = tr_en("Geliştirici", "Developer").to_string();
    let cat_vdisk = tr_en("Sanal Disk", "Virtual Disk").to_string();

    let targets: Vec<(&str, &str, PathBuf, &str)> = vec![
        (
            "Ollama Yerel AI Modelleri",
            &cat_ai,
            home.join(r".ollama\models"),
            "ollama list / ollama rm",
        ),
        (
            "Hugging Face Hub Modelleri",
            &cat_ai,
            home.join(r".cache\huggingface\hub"),
            "huggingface-cli delete-cache",
        ),
        (
            "LM Studio Yerel Modelleri",
            &cat_ai,
            home.join(r".lmstudio\models"),
            "LM Studio > My Models",
        ),
        (
            "Playwright Tarayıcı Önbelleği",
            &cat_dev,
            local.join("ms-playwright"),
            "npx playwright uninstall",
        ),
        (
            ".NET NuGet Paket Önbelleği",
            &cat_dev,
            home.join(r".nuget\packages"),
            "dotnet nuget locals all --clear",
        ),
        (
            "pnpm Paket Deposu (Store)",
            &cat_dev,
            local.join(r"pnpm\store"),
            "pnpm store prune",
        ),
        (
            "uv Python Paket Önbelleği",
            &cat_dev,
            local.join(r"uv\cache"),
            "uv cache clean",
        ),
        (
            "pip Python Paket Önbelleği",
            &cat_dev,
            local.join(r"pip\cache"),
            "pip cache purge",
        ),
        (
            "npm Paket Önbelleği",
            &cat_dev,
            roaming.join("npm-cache"),
            "npm cache clean --force",
        ),
        (
            "Yarn Paket Önbelleği",
            &cat_dev,
            local.join(r"Yarn\Cache"),
            "yarn cache clean",
        ),
    ];

    let mut out = Vec::new();
    for (name, cat, path, hint) in targets {
        let exists = path.exists();
        let total_bytes = if exists {
            scan_dir_size(&path, 10_000).0
        } else {
            0
        };
        out.push(DevDiskItemStatus {
            name: name.to_string(),
            category: cat.to_string(),
            path: path.to_string_lossy().to_string(),
            exists,
            total_bytes,
            hint: hint.to_string(),
        });
    }

    let pkgs_dir = local.join("Packages");
    let mut wsl_total: u64 = 0;
    let mut wsl_path = pkgs_dir.clone();
    let mut wsl_exists = false;
    if let Ok(entries) = fs::read_dir(&pkgs_dir) {
        for e in entries.flatten() {
            let vhdx = e.path().join("LocalState").join("ext4.vhdx");
            if vhdx.is_file()
                && let Ok(m) = fs::metadata(&vhdx)
            {
                wsl_total = wsl_total.saturating_add(m.len());
                wsl_path = vhdx;
                wsl_exists = true;
            }
        }
    }
    out.push(DevDiskItemStatus {
        name: "WSL2 Sanal Diskleri (ext4.vhdx)".to_string(),
        category: cat_vdisk,
        path: wsl_path.to_string_lossy().to_string(),
        exists: wsl_exists,
        total_bytes: wsl_total,
        hint: "wsl --shutdown & Optimize-VHD".to_string(),
    });

    out.sort_by_key(|a| std::cmp::Reverse((a.total_bytes, a.exists)));
    out
}

pub fn scan_dev_disk_hogs() -> Vec<DevDiskHog> {
    let min_report = 100 * 1024 * 1024u64;
    let mut hogs = Vec::new();
    for item in scan_dev_disk_inventory() {
        let is_wsl = item.name.starts_with("WSL2");
        let threshold = if is_wsl {
            500 * 1024 * 1024
        } else {
            min_report
        };
        if item.exists && item.total_bytes >= threshold {
            let cat = if is_wsl {
                "Sanal Disk"
            } else if item.category.contains("AI") {
                "AI Modelleri"
            } else {
                "Geliştirici Önbelleği"
            };
            hogs.push(DevDiskHog {
                name: item.name,
                path: item.path,
                total_bytes: item.total_bytes,
                category: cat.to_string(),
                hint: item.hint,
                report_only: true,
            });
        }
    }
    hogs.sort_by_key(|a| std::cmp::Reverse(a.total_bytes));
    hogs
}

fn proc_ram_map() -> HashMap<String, (usize, f64)> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let mut map: HashMap<String, (usize, f64)> = HashMap::new();
    for p in sys.processes().values() {
        let name = p.name().to_string_lossy().to_ascii_lowercase();
        let mb = p.memory() as f64 / (1024.0 * 1024.0);
        let entry = map.entry(name).or_insert((0, 0.0));
        entry.0 += 1;
        entry.1 += mb;
    }
    map
}

fn sum_cluster(
    procs: &HashMap<String, (usize, f64)>,
    prefixes: &[&str],
    exacts: &[&str],
) -> (usize, f64) {
    let mut cnt = 0usize;
    let mut mb = 0.0f64;
    for (pname, (c, m)) in procs {
        if exacts.iter().any(|e| pname == e) || prefixes.iter().any(|pf| pname.starts_with(pf)) {
            cnt += *c;
            mb += *m;
        }
    }
    (cnt, (mb * 10.0).round() / 10.0)
}

pub fn get_villain_radar() -> (Vec<VillainClusterStatus>, usize, bool) {
    let procs = proc_ram_map();
    let svc_cnt = count_running_windows_services();
    let defender_ok = is_defender_realtime_enabled();

    let mut clusters = Vec::new();

    let (c1, m1) = sum_cluster(
        &procs,
        &[
            "mcafee",
            "mcapexe",
            "mccsp",
            "mcuicnt",
            "norton",
            "webadvisor",
            "ccleaner",
            "glary",
            "driverbooster",
            "ascservice",
        ],
        &["ns.exe", "asctray.exe"],
    );
    clusters.push(VillainClusterStatus {
        name: tr_en(
            "Deneme Antivirüs / Sahte Temizleyici",
            "Trial AV / Fake Optimizer",
        )
        .into(),
        category: tr_en("Güvenlik / Bloatware", "Security / Bloatware").into(),
        process_count: c1,
        ram_mb: m1,
        status: if c1 > 0 { "Kritik" } else { "Temiz" }.into(),
        detail: if c1 > 0 {
            tr_en_string(
                format!("{c1} süreç aktif ({m1:.0} MB RAM)"),
                format!("{c1} processes active ({m1:.0} MB RAM)"),
            )
        } else {
            tr_en("Tespit edilmedi", "Not detected").into()
        },
        action_type: if c1 > 0 { "open_apps" } else { "none" }.into(),
    });

    let (c2, m2) = sum_cluster(
        &procs,
        &[
            "hpsupport",
            "hpjumpstart",
            "dellsupport",
            "supportassist",
            "lenovovantage",
            "imcontroller",
            "armourycrate",
            "acercare",
        ],
        &[],
    );
    let trig2 = c2 >= 3 || m2 >= 180.0;
    clusters.push(VillainClusterStatus {
        name: tr_en(
            "OEM Üretici Bloatware Yardımcıları",
            "OEM Bloatware Helpers",
        )
        .into(),
        category: "OEM".into(),
        process_count: c2,
        ram_mb: m2,
        status: if trig2 { "Uyarı" } else { "Temiz" }.into(),
        detail: tr_en_string(
            format!("{c2} süreç ({m2:.0} MB RAM)"),
            format!("{c2} processes ({m2:.0} MB RAM)"),
        ),
        action_type: if trig2 { "open_apps" } else { "none" }.into(),
    });

    let (c3, m3) = sum_cluster(&procs, &["workloadssessionhost"], &[]);
    let trig3 = m3 >= 500.0;
    clusters.push(VillainClusterStatus {
        name: tr_en(
            "Copilot+ AI Arka Plan Süreci",
            "Copilot+ AI Background Host",
        )
        .into(),
        category: "Windows AI".into(),
        process_count: c3,
        ram_mb: m3,
        status: if trig3 { "Uyarı" } else { "Temiz" }.into(),
        detail: tr_en_string(
            format!("{c3} süreç ({m3:.0} MB RAM)"),
            format!("{c3} processes ({m3:.0} MB RAM)"),
        ),
        action_type: if trig3 { "open_taskmgr" } else { "none" }.into(),
    });

    let (c4, m4) = sum_cluster(
        &procs,
        &[
            "msedgewebview2",
            "ms-teams",
            "crossdeviceservice",
            "widgetservice",
            "widgets",
        ],
        &[],
    );
    let trig4 = m4 >= 450.0;
    clusters.push(VillainClusterStatus {
        name: tr_en(
            "WebView2 / Teams / Widgets Kümesi",
            "WebView2 / Teams / Widgets Cluster",
        )
        .into(),
        category: "WebView2".into(),
        process_count: c4,
        ram_mb: m4,
        status: if trig4 { "Uyarı" } else { "Temiz" }.into(),
        detail: tr_en_string(
            format!("{c4} süreç ({m4:.0} MB RAM)"),
            format!("{c4} processes ({m4:.0} MB RAM)"),
        ),
        action_type: if trig4 { "open_startup" } else { "none" }.into(),
    });

    let (c5, m5) = sum_cluster(&procs, &["searchindexer", "searchprotocolhost"], &[]);
    let trig5 = m5 >= 300.0;
    clusters.push(VillainClusterStatus {
        name: tr_en("Windows Search İndeksleyici", "Windows Search Indexer").into(),
        category: "Indexing".into(),
        process_count: c5,
        ram_mb: m5,
        status: if trig5 { "Uyarı" } else { "Temiz" }.into(),
        detail: tr_en_string(
            format!("{c5} süreç ({m5:.0} MB RAM)"),
            format!("{c5} processes ({m5:.0} MB RAM)"),
        ),
        action_type: if trig5 {
            "open_search_settings"
        } else {
            "none"
        }
        .into(),
    });

    let (c6, m6) = sum_cluster(&procs, &["onedrive"], &[]);
    let trig6 = m6 >= 350.0;
    clusters.push(VillainClusterStatus {
        name: "OneDrive".into(),
        category: tr_en("Bulut Senkronizasyon", "Cloud Sync").into(),
        process_count: c6,
        ram_mb: m6,
        status: if trig6 { "Uyarı" } else { "Temiz" }.into(),
        detail: tr_en_string(
            format!("{c6} süreç ({m6:.0} MB RAM)"),
            format!("{c6} processes ({m6:.0} MB RAM)"),
        ),
        action_type: if trig6 { "open_taskmgr" } else { "none" }.into(),
    });

    (clusters, svc_cnt, defender_ok)
}

fn scan_windows_villains() -> (Vec<DiagnosticFinding>, i64, usize, bool, usize) {
    let (clusters, svc_cnt, defender_ok) = get_villain_radar();
    let mut findings = Vec::new();
    let mut penalty: i64 = 0;

    let specs = [
        ("villain_trial_av", "Yüksek", 10, "open_apps"),
        ("villain_oem_bloat", "Orta", 6, "open_apps"),
        ("villain_copilot_host", "Orta", 6, "open_taskmgr"),
        ("villain_webview_cluster", "Orta", 5, "open_startup"),
        ("villain_wsearch", "Düşük", 4, "open_search_settings"),
        ("villain_onedrive", "Düşük", 4, "open_taskmgr"),
    ];
    for (cluster, (rec_id, impact, pen, action)) in clusters.iter().zip(specs.iter()) {
        if cluster.status != "Temiz" {
            penalty += *pen;
            findings.push(DiagnosticFinding {
                rec_id: (*rec_id).into(),
                category: "Fazlalık".into(),
                title: format!("{} ({:.0} MB)", cluster.name, cluster.ram_mb),
                impact: (*impact).into(),
                description: cluster.detail.clone(),
                action_type: (*action).into(),
                target_path: None,
            });
        }
    }

    if svc_cnt > 150 {
        penalty += 4;
        findings.push(DiagnosticFinding {
            rec_id: "villain_services_high".into(),
            category: "Fazlalık".into(),
            title: tr_en_string(
                format!("Yüksek Arka Plan Servis Sayısı ({svc_cnt})"),
                format!("High Running Services Count ({svc_cnt})"),
            ),
            impact: "Düşük".into(),
            description: tr_en(
                "150'den fazla aktif Windows servisi çalışıyor.",
                "Over 150 active Windows services running.",
            )
            .into(),
            action_type: "open_startup".into(),
            target_path: None,
        });
    }

    let build = read_hklm_str(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
        "",
    )
    .parse::<u32>()
    .unwrap_or(0);
    let disp = read_hklm_str(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "DisplayVersion",
        "",
    );
    if (build > 0 && build < 22000) || matches!(disp.as_str(), "21H2" | "22H2" | "23H2") {
        findings.push(DiagnosticFinding {
            rec_id: "villain_os_eol".into(),
            category: "Eksik".into(),
            title: tr_en(
                "Windows Sürümü Eski / Destek Sonu Yakın",
                "Windows Version Outdated / Near EOL",
            )
            .into(),
            impact: "Orta".into(),
            description: tr_en_string(
                format!("Mevcut sürüm: {disp} (Build {build})"),
                format!("Current version: {disp} (Build {build})"),
            ),
            action_type: "open_updates".into(),
            target_path: None,
        });
    }

    if !defender_ok {
        penalty += 8;
        findings.push(DiagnosticFinding {
            rec_id: "villain_defender_off".into(),
            category: "Eksik".into(),
            title: tr_en(
                "Windows Defender Gerçek Zamanlı Koruma Kapalı",
                "Windows Defender Real-Time Protection Off",
            )
            .into(),
            impact: "Yüksek".into(),
            description: tr_en(
                "Gerçek zamanlı zararlı yazılım koruması devre dışı görünüyor.",
                "Real-time malware protection appears disabled.",
            )
            .into(),
            action_type: "open_security".into(),
            target_path: None,
        });
    }

    let vcount = findings.len();
    (findings, penalty, svc_cnt, defender_ok, vcount)
}

const DL_NOISE_TOKENS: &[&str] = &[
    "setup",
    "installer",
    "install",
    "win",
    "win32",
    "win64",
    "x64",
    "x86",
    "amd64",
    "arm64",
    "windows",
    "microsoft",
    "update",
    "updater",
    "upgrade",
    "full",
    "release",
    "official",
    "portable",
    "standalone",
    "offline",
    "online",
    "web",
    "client",
    "launcher",
    "manager",
    "build",
    "beta",
    "alpha",
    "final",
    "latest",
    "free",
    "pro",
    "plus",
    "lite",
    "edition",
    "desktop",
    "app",
    "application",
    "program",
    "software",
    "package",
    "pack",
    "driver",
    "drivers",
    "files",
    "file",
    "download",
    "downloads",
    "archive",
    "compressed",
    "version",
    "ver",
    "rev",
    "rc",
    "en",
    "us",
    "tr",
    "global",
    "multi",
    "universal",
    "bundle",
    "redist",
    "studio",
    "tools",
    "tool",
    "helper",
    "service",
    "runtime",
    "sdk",
    "bin",
    "dist",
    "user",
];

const PROJECT_ARCHIVE_SIGNALS: &[&str] = &[
    "src",
    "source",
    "project",
    "proje",
    "repo",
    "github",
    "gitlab",
    "bitbucket",
    "backup",
    "yedek",
    "odev",
    "homework",
    "tez",
    "thesis",
    "rapor",
    "report",
    "sunum",
    "presentation",
    "workspace",
    "code",
    "kod",
    "photos",
    "fotograf",
    "belge",
    "docs",
    "document",
    "master",
    "main",
    "branch",
    "export",
    "dataset",
    "model",
    "weights",
    "checkpoint",
    "portfolio",
    "design",
    "figma",
    "psd",
    "blender",
    "render",
    "footage",
    "raw",
    "notes",
    "notlar",
];

fn tokenize_app_name(raw: &str) -> Vec<String> {
    let camel_re = Regex::new(r"([a-z])([A-Z])").unwrap();
    let ver_re = Regex::new(r"(?i)\bv?\d+(?:\.\d+)+[a-z0-9-]*\b").unwrap();
    let bit_re = Regex::new(r"(?i)\b(?:32|64)\s*bit\b").unwrap();
    let tok_re = Regex::new(r"[a-zA-Z0-9]+").unwrap();

    let s = camel_re.replace_all(raw, "$1 $2");
    let s = ver_re.replace_all(&s, " ");
    let s = bit_re.replace_all(&s, " ");

    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for m in tok_re.find_iter(&s) {
        let t = m.as_str().to_ascii_lowercase();
        if t.len() < 2
            || t.chars().all(|c| c.is_ascii_digit())
            || DL_NOISE_TOKENS.contains(&t.as_str())
        {
            continue;
        }
        if seen.insert(t.clone()) {
            out.push(t);
        }
    }
    out
}

fn collect_installed_app_signatures() -> Vec<(String, Vec<String>)> {
    let mut sigs = Vec::new();
    let mut seen = HashSet::new();
    let mut add = |name: &str| {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return;
        }
        let toks = tokenize_app_name(trimmed);
        if toks.is_empty() {
            return;
        }
        let key = toks.join(" ");
        if seen.insert(key) {
            sigs.push((trimmed.to_string(), toks));
        }
    };

    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        let hives = [
            (
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
            (
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
            (
                HKEY_CURRENT_USER,
                r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
        ];
        for (hive, path) in hives {
            if let Ok(root) = RegKey::predef(hive).open_subkey(path) {
                for sub_name in root.enum_keys().flatten() {
                    if let Ok(sk) = root.open_subkey(&sub_name)
                        && let Ok(dn) = sk.get_value::<String, _>("DisplayName")
                    {
                        add(&dn);
                    }
                }
            }
        }
    }

    for env_k in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(dir) = env_path(env_k)
            && let Ok(entries) = fs::read_dir(dir)
        {
            for e in entries.flatten() {
                if e.path().is_dir() {
                    add(&e.file_name().to_string_lossy());
                }
            }
        }
    }
    if let Some(local) = env_path("LOCALAPPDATA")
        && let Ok(entries) = fs::read_dir(local.join("Programs"))
    {
        for e in entries.flatten() {
            if e.path().is_dir() {
                add(&e.file_name().to_string_lossy());
            }
        }
    }
    sigs
}

fn match_download_to_installed(stem: &str, sigs: &[(String, Vec<String>)]) -> String {
    let f_tokens = tokenize_app_name(stem);
    if f_tokens.is_empty() {
        return String::new();
    }
    let f_set: HashSet<&str> = f_tokens.iter().map(String::as_str).collect();
    let f_joined: String = f_tokens.concat();

    let mut best_score = 0usize;
    let mut best_name = String::new();
    for (disp, app_toks) in sigs {
        let overlap: Vec<&str> = app_toks
            .iter()
            .map(String::as_str)
            .filter(|t| f_set.contains(t))
            .collect();
        let score = if overlap.is_empty() {
            let app_joined: String = app_toks.concat();
            if f_joined.len() >= 5
                && app_joined.len() >= 5
                && (app_joined == f_joined
                    || (app_joined.len() >= 6 && f_joined.contains(&app_joined)))
            {
                80
            } else {
                0
            }
        } else if overlap.len() == 1 {
            let only = overlap[0];
            if only.len() >= 4
                && (app_toks.first().map(String::as_str) == Some(only)
                    || f_tokens.first().map(String::as_str) == Some(only))
            {
                60 + (only.len() * 2).min(25)
            } else {
                0
            }
        } else {
            90 + overlap.len() * 15
        };
        if score > best_score {
            best_score = score;
            best_name = disp.clone();
        }
    }
    best_name
}

fn looks_like_project_archive(stem: &str) -> bool {
    let low = stem.to_ascii_lowercase();
    if [
        "proje",
        "project",
        "yedek",
        "backup",
        "odev",
        "thesis",
        "source",
        "workspace",
    ]
    .iter()
    .any(|s| low.contains(s))
    {
        return true;
    }
    let tok_re = Regex::new(r"[a-zA-Z0-9]+").unwrap();
    tok_re
        .find_iter(&low)
        .any(|m| PROJECT_ARCHIVE_SIGNALS.contains(&m.as_str()))
}

pub fn analyze_downloads_lifecycle(_min_size_mb: f64) -> Vec<DownloadLifecycleItem> {
    analyze_downloads_lifecycle_days(30)
}

/// Windows Storage Sense-style Downloads lifecycle analyzer:
/// Finds ALL forgotten/untouched files in Downloads (PDFs, images, videos, docs, archives,
/// installers, etc.) not opened or modified for at least `min_unused_days` (default 30 days).
/// Pass `0` to inspect all regular files in Downloads.
pub fn analyze_downloads_lifecycle_days(min_unused_days: i64) -> Vec<DownloadLifecycleItem> {
    let dl_dir = home_dir().join("Downloads");
    if !dl_dir.is_dir() {
        return Vec::new();
    }
    let min_bytes: u64 = 4 * 1024; // Ignore tiny 0-byte / stub files (< 4 KB)
    let ignored_exts = [".crdownload", ".part", ".tmp", ".opdownload", ".partial", ".ini"];
    let archive_exts = [".zip", ".rar", ".7z", ".tar", ".gz", ".bz2", ".xz"];
    let sigs = collect_installed_app_signatures();
    let now_ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(&dl_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_symlink() || !p.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            let name_low = name.to_ascii_lowercase();
            if name_low == "desktop.ini" || name_low == "thumbs.db" || name.starts_with("~$") {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            let sz = meta.len();
            if sz < min_bytes {
                continue;
            }
            let ext = p
                .extension()
                .map(|e| format!(".{}", e.to_string_lossy().to_ascii_lowercase()))
                .unwrap_or_default();
            if ignored_exts.contains(&ext.as_str()) {
                continue;
            }
            let is_arch = archive_exts.contains(&ext.as_str());
            let stem = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let ctime = meta
                .created()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(now_ts);
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(now_ts);
            let atime = meta
                .accessed()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(mtime);

            let last_used_ts = atime.max(mtime).max(ctime);
            let untouched_days = ((now_ts - last_used_ts) / 86_400).max(0);
            let age_days = ((now_ts - ctime) / 86_400).max(0);

            if min_unused_days > 0 && untouched_days < min_unused_days {
                continue;
            }

            let fmt_ts = |secs: i64| -> String {
                DateTime::from_timestamp(secs, 0)
                    .map(|dt| {
                        dt.with_timezone(&Local)
                            .format("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_default()
            };
            let fmt_date = |secs: i64| -> String {
                DateTime::from_timestamp(secs, 0)
                    .map(|dt| dt.with_timezone(&Local).format("%Y-%m-%d").to_string())
                    .unwrap_or_default()
            };
            let last_used_date = fmt_date(last_used_ts);

            let installer_exts = [".exe", ".msi", ".msix", ".appx", ".iso"];
            let is_inst = installer_exts.contains(&ext.as_str());
            let matched_app = if is_inst || is_arch {
                match_download_to_installed(&stem, &sigs)
            } else {
                String::new()
            };
            let is_project = matched_app.is_empty() && is_arch && looks_like_project_archive(&stem);

            let (status_key, status_label, priority_score, protected, default_selected, rec): (
                &str,
                String,
                i64,
                bool,
                bool,
                String,
            ) = if untouched_days < 14 {
                (
                    "recent_active",
                    tr_en("Son 14 Günde Kullanıldı", "Used Within 14 Days").to_string(),
                    5,
                    true,
                    false,
                    tr_en_string(
                        format!(
                            "Son erişim: {last_used_date} ({untouched_days} gün önce) — yakın zamanda kullanıldığı için korunur."
                        ),
                        format!(
                            "Last opened: {last_used_date} ({untouched_days}d ago) — protected as recently used."
                        ),
                    ),
                )
            } else if is_project {
                (
                    "protected_project",
                    tr_en(
                        "Proje / Yedek Arşivi • Korunur",
                        "Project / Backup Archive • Protected",
                    )
                    .to_string(),
                    10,
                    true,
                    false,
                    tr_en_string(
                        format!(
                            "Son erişim: {last_used_date} ({untouched_days} gündür açılmadı) — proje/yedek arşivi görünüyor, otomatik seçilmez."
                        ),
                        format!(
                            "Last opened: {last_used_date} ({untouched_days}d untouched) — looks like a project/backup archive, protected."
                        ),
                    ),
                )
            } else if !matched_app.is_empty() && untouched_days >= 30 {
                (
                    "installed_old",
                    tr_en_string(
                        format!("Kurulu • {untouched_days} Gündür Açılmadı"),
                        format!("Installed • {untouched_days}d Unused"),
                    ),
                    100,
                    false,
                    true,
                    tr_en_string(
                        format!(
                            "'{matched_app}' zaten kurulu ve dosya {untouched_days} gündür açılmadı (son: {last_used_date}) — Geri Dönüşüm Kutusu'na taşınabilir."
                        ),
                        format!(
                            "'{matched_app}' appears installed and untouched for {untouched_days} days (last: {last_used_date}) — safe to recycle."
                        ),
                    ),
                )
            } else if untouched_days >= 60 {
                (
                    "forgotten_old",
                    tr_en_string(
                        format!("Unutulmuş • {untouched_days} Gündür Açılmadı"),
                        format!("Forgotten • {untouched_days}d Unused"),
                    ),
                    85,
                    false,
                    true,
                    tr_en_string(
                        format!(
                            "Son açılma: {last_used_date} ({untouched_days} gündür hiç açılmadı) — uzun süredir kullanılmıyor, Geri Dönüşüm Kutusu'na taşınabilir."
                        ),
                        format!(
                            "Last opened: {last_used_date} (untouched for {untouched_days} days) — forgotten download, safe to recycle."
                        ),
                    ),
                )
            } else if untouched_days >= 30 {
                (
                    "forgotten_30d",
                    tr_en_string(
                        format!("{untouched_days} Gündür Açılmadı"),
                        format!("{untouched_days}d Unopened"),
                    ),
                    75,
                    false,
                    true,
                    tr_en_string(
                        format!(
                            "Son açılma: {last_used_date} ({untouched_days} gündür açılmamış) — 30+ gündür kullanılmıyor, Geri Dönüşüm Kutusu'na taşınabilir."
                        ),
                        format!(
                            "Last opened: {last_used_date} (unopened for {untouched_days} days) — unused for 30+ days, candidate for Recycle Bin."
                        ),
                    ),
                )
            } else if !matched_app.is_empty() {
                (
                    "installed_recent",
                    tr_en_string(
                        format!("Kurulu Görünüyor • {untouched_days} Gün"),
                        format!("Appears Installed • {untouched_days}d"),
                    ),
                    60,
                    false,
                    false,
                    tr_en_string(
                        format!(
                            "'{matched_app}' ile eşleşiyor (son erişim: {last_used_date}) — isterseniz silebilirsiniz."
                        ),
                        format!(
                            "Matches '{matched_app}' (last opened: {last_used_date}) — optional cleanup."
                        ),
                    ),
                )
            } else {
                (
                    "aging_file",
                    tr_en_string(
                        format!("{untouched_days} Gündür Açılmadı"),
                        format!("{untouched_days}d Unused"),
                    ),
                    35,
                    false,
                    false,
                    tr_en_string(
                        format!(
                            "Son açılma: {last_used_date} ({untouched_days} gün önce) — gerekmiyorsa temizleyebilirsiniz."
                        ),
                        format!(
                            "Last opened: {last_used_date} ({untouched_days} days ago) — review and recycle if unneeded."
                        ),
                    ),
                )
            };

            let abs_str = p.to_string_lossy().to_string();
            let mut hasher = Sha256::new();
            hasher.update(abs_str.to_ascii_lowercase().as_bytes());
            let hash_hex = format!("{:x}", hasher.finalize());
            let item_id = format!("dl_{}", &hash_hex[..10]);

            out.push(DownloadLifecycleItem {
                item_id,
                name,
                path: abs_str,
                extension: ext,
                size_bytes: sz,
                size_human: format_bytes(sz),
                created_at: fmt_ts(ctime),
                modified_at: fmt_ts(mtime),
                last_accessed_at: fmt_ts(last_used_ts),
                age_days,
                untouched_days,
                installed_match: matched_app,
                status_key: status_key.into(),
                status_label,
                priority_score,
                protected,
                default_selected,
                recommendation: rec,
            });
        }
    }

    out.sort_by(|a, b| {
        (
            std::cmp::Reverse(a.priority_score),
            std::cmp::Reverse(a.untouched_days),
            std::cmp::Reverse(a.size_bytes),
            a.name.to_ascii_lowercase(),
        )
            .cmp(&(
                std::cmp::Reverse(b.priority_score),
                std::cmp::Reverse(b.untouched_days),
                std::cmp::Reverse(b.size_bytes),
                b.name.to_ascii_lowercase(),
            ))
    });
    out
}

const PROTECTED_DUP_DIR_TOKENS: &[&str] = &[
    "documents",
    "belgeler",
    "my documents",
    "saved games",
    "my games",
    "savegames",
    "gamesaves",
    "game saves",
    "saves",
    "save",
    "steam",
    "epic games",
    "riot games",
    "ubisoft",
    "rockstar",
    "electronic arts",
    "ea games",
    "paradox",
    "larian",
    "fromsoftware",
    "cd projekt",
    "minecraft",
    "roblox",
    "appdata",
    "programdata",
];

const PROTECTED_SAVE_EXTENSIONS: &[&str] = &[
    ".sav", ".save", ".srm", ".slot", ".ess", ".fos", ".skse", ".sl2", ".bak", ".cfg", ".ini",
    ".dat",
];

const USER_DUPLICATE_EXTENSIONS: &[&str] = &[
    ".pdf", ".doc", ".docx", ".xls", ".xlsx", ".ppt", ".pptx", ".odt", ".ods", ".odp", ".rtf",
    ".txt", ".csv", ".epub", ".jpg", ".jpeg", ".png", ".gif", ".bmp", ".webp", ".tiff", ".tif",
    ".svg", ".heic", ".psd", ".ai", ".raw", ".cr2", ".nef", ".mp4", ".mkv", ".avi", ".mov", ".wmv",
    ".flv", ".webm", ".m4v", ".mpeg", ".mpg", ".3gp", ".mp3", ".wav", ".flac", ".aac", ".ogg",
    ".m4a", ".wma", ".zip", ".rar", ".7z", ".tar", ".gz", ".iso", ".exe", ".msi", ".apk",
];

fn is_protected_duplicate_path(path: &Path) -> bool {
    if let Some(ext) = path.extension() {
        let e = format!(".{}", ext.to_string_lossy().to_ascii_lowercase());
        if PROTECTED_SAVE_EXTENSIONS.contains(&e.as_str()) {
            return true;
        }
    }
    for comp in path.components() {
        let part = comp.as_os_str().to_string_lossy().to_ascii_lowercase();
        if PROTECTED_DUP_DIR_TOKENS
            .iter()
            .any(|tok| part == *tok || (tok.len() >= 5 && part.contains(tok)))
        {
            return true;
        }
    }
    false
}

fn partial_hash(path: &Path, size: u64) -> Option<[u8; 32]> {
    let mut f = File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 65_536];
    let n = f.read(&mut buf).ok()?;
    hasher.update(&buf[..n]);
    if size > 131_072 {
        f.seek(SeekFrom::End(-65_536)).ok()?;
        let n2 = f.read(&mut buf).ok()?;
        hasher.update(&buf[..n2]);
    }
    Some(hasher.finalize().into())
}

fn full_hash(path: &Path) -> Option<[u8; 32]> {
    let mut f = File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 262_144];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(hasher.finalize().into())
}

#[allow(dead_code)]
pub fn scan_duplicates_for_drive(
    drive_letter: &str,
    min_file_bytes: u64,
    max_depth: usize,
    max_scanned_files: usize,
    max_groups: usize,
) -> Vec<DuplicateGroup> {
    let norm = drive_letter
        .trim_end_matches(['\\', '/'])
        .to_ascii_uppercase();
    if norm != system_drive() {
        return Vec::new();
    }
    let home = home_dir();
    let roots: Vec<PathBuf> = ["Downloads", "Desktop", "Pictures", "Videos", "Music"]
        .iter()
        .map(|sub| home.join(sub))
        .filter(|p| p.is_dir() && !is_protected_duplicate_path(p))
        .collect();

    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    let mut seen_paths = HashSet::new();
    let mut scanned = 0usize;

    for root in roots {
        let walker = WalkDir::new(&root)
            .max_depth(max_depth)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| {
                if e.depth() == 0 {
                    return true;
                }
                if e.file_type().is_dir() {
                    let low = e.file_name().to_string_lossy().to_ascii_lowercase();
                    if low.starts_with('.')
                        || low.starts_with('$')
                        || low == "node_modules"
                        || low == ".git"
                        || low.contains("save")
                        || low.contains("backup")
                        || low.contains("document")
                        || low.contains("belgeler")
                        || is_protected_duplicate_path(e.path())
                    {
                        return false;
                    }
                }
                true
            });
        for entry in walker.flatten() {
            if !entry.file_type().is_file() {
                continue;
            }
            let p = entry.path();
            if is_protected_duplicate_path(p) {
                continue;
            }
            let ext = p
                .extension()
                .map(|e| format!(".{}", e.to_string_lossy().to_ascii_lowercase()))
                .unwrap_or_default();
            if !USER_DUPLICATE_EXTENSIONS.contains(&ext.as_str()) {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            let sz = meta.len();
            if sz < min_file_bytes {
                continue;
            }
            let key = p.to_string_lossy().to_ascii_lowercase();
            if seen_paths.insert(key) {
                by_size.entry(sz).or_default().push(p.to_path_buf());
                scanned += 1;
                if scanned >= max_scanned_files {
                    break;
                }
            }
        }
        if scanned >= max_scanned_files {
            break;
        }
    }

    let mut by_partial: HashMap<(u64, [u8; 32]), Vec<PathBuf>> = HashMap::new();
    for (sz, paths) in by_size {
        if paths.len() < 2 {
            continue;
        }
        for p in paths {
            if let Some(h) = partial_hash(&p, sz) {
                by_partial.entry((sz, h)).or_default().push(p);
            }
        }
    }

    let mut by_full: HashMap<(u64, [u8; 32]), Vec<PathBuf>> = HashMap::new();
    for ((sz, _), paths) in by_partial {
        if paths.len() < 2 {
            continue;
        }
        for p in paths {
            if let Some(h) = full_hash(&p) {
                by_full.entry((sz, h)).or_default().push(p);
            }
        }
    }

    let mut raw_groups: Vec<(u64, Vec<PathBuf>)> = by_full
        .into_iter()
        .filter(|(_, paths)| paths.len() >= 2)
        .map(|((sz, _), paths)| (sz, paths))
        .collect();
    raw_groups.sort_by(|a, b| {
        let wa = a.0.saturating_mul((a.1.len() - 1) as u64);
        let wb = b.0.saturating_mul((b.1.len() - 1) as u64);
        (wb, b.0).cmp(&(wa, a.0))
    });
    raw_groups.truncate(max_groups);

    let drive_tag = norm.replace([':', '\\', '/'], "");
    let drive_tag = if drive_tag.is_empty() {
        "DRV".to_string()
    } else {
        drive_tag
    };
    let mut groups = Vec::new();
    let mut item_counter = 0usize;

    for (g_idx, (sz, mut paths)) in raw_groups.into_iter().enumerate() {
        paths.sort_by(|a, b| {
            let la = a.to_string_lossy().len();
            let lb = b.to_string_lossy().len();
            let ma = fs::metadata(a).and_then(|m| m.modified()).ok();
            let mb = fs::metadata(b).and_then(|m| m.modified()).ok();
            (la, ma).cmp(&(lb, mb))
        });
        let original = paths.remove(0);
        let title = original
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".to_string());
        let copies = paths
            .into_iter()
            .map(|cp| {
                item_counter += 1;
                DuplicateItem {
                    item_id: format!("dup_{drive_tag}_{item_counter}"),
                    path: cp.to_string_lossy().to_string(),
                    size_bytes: sz,
                }
            })
            .collect();
        groups.push(DuplicateGroup {
            group_id: format!("grp_{drive_tag}_{}", g_idx + 1),
            title,
            match_percent: 100,
            original_path: original.to_string_lossy().to_string(),
            copies,
            drive: norm.clone(),
        });
    }
    groups
}

pub fn get_startup_items() -> Vec<String> {
    let mut items = HashSet::new();
    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            if let Ok(key) =
                RegKey::predef(hive).open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
            {
                for (name, _) in key.enum_values().flatten() {
                    if !name.trim().is_empty() {
                        items.insert(name);
                    }
                }
            }
        }
    }
    if let Some(roaming) = env_path("APPDATA") {
        let dir = roaming.join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        if let Ok(entries) = fs::read_dir(dir) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if !name.eq_ignore_ascii_case("desktop.ini")
                    && let Some(stem) = e.path().file_stem()
                {
                    items.insert(stem.to_string_lossy().to_string());
                }
            }
        }
    }
    let mut list: Vec<String> = items.into_iter().collect();
    list.sort();
    list
}

fn scan_large_downloads() -> (usize, u64) {
    let dl = home_dir().join("Downloads");
    let exts = [".exe", ".msi", ".iso", ".zip", ".rar", ".7z"];
    let min_b = 50 * 1024 * 1024u64;
    let mut count = 0usize;
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(&dl) {
        for e in entries.flatten() {
            let p = e.path();
            if !p.is_file() || p.is_symlink() {
                continue;
            }
            let ext = p
                .extension()
                .map(|x| format!(".{}", x.to_string_lossy().to_ascii_lowercase()))
                .unwrap_or_default();
            if exts.contains(&ext.as_str())
                && let Ok(m) = e.metadata()
                && m.len() >= min_b
            {
                count += 1;
                total = total.saturating_add(m.len());
            }
        }
    }
    (count, total)
}

pub fn run_real_system_scan<F>(mut progress_cb: F) -> ScanResult
where
    F: FnMut(i64, &str, &str),
{
    progress_cb(
        10,
        tr_en("Canlı metrikler okunuyor...", "Reading live metrics..."),
        tr_en("Taranıyor...", "Scanning..."),
    );
    let metrics = get_live_system_metrics(false);
    let uptime_hours = System::uptime() as f64 / 3600.0;

    progress_cb(
        28,
        tr_en(
            "Geçici dosyalar ve önbellekler taranıyor...",
            "Scanning temp files & caches...",
        ),
        tr_en("Taranıyor...", "Scanning..."),
    );
    let junk_categories = scan_junk_categories();
    let total_junk_bytes: u64 = junk_categories.iter().map(|c| c.total_bytes).sum();
    let total_junk_files: u64 = junk_categories.iter().map(|c| c.file_count).sum();

    progress_cb(
        45,
        tr_en(
            "İndirilenler yaşam döngüsü analiz ediliyor...",
            "Analyzing Downloads lifecycle...",
        ),
        tr_en("Taranıyor...", "Scanning..."),
    );
    let (large_downloads_count, large_downloads_bytes) = scan_large_downloads();
    let downloads_lifecycle = analyze_downloads_lifecycle(15.0);

    let duplicate_groups = Vec::new();
    let total_duplicate_files: usize = 0;
    let total_duplicate_bytes: u64 = 0;

    progress_cb(
        68,
        tr_en(
            "Geliştirici diskleri ve başlangıç öğeleri inceleniyor...",
            "Inspecting dev disks & startup items...",
        ),
        tr_en("Taranıyor...", "Scanning..."),
    );
    let dev_disk_hogs = scan_dev_disk_hogs();
    let startup_items = get_startup_items();
    let top_ram_processes = get_top_ram_processes(5);

    progress_cb(
        90,
        tr_en(
            "Arka plan suçluları analiz ediliyor...",
            "Analyzing background villains...",
        ),
        tr_en("Taranıyor...", "Scanning..."),
    );
    let (
        villain_findings,
        villain_penalty,
        running_services_count,
        defender_enabled,
        villain_count,
    ) = scan_windows_villains();

    let mut score: i64 = 100 - villain_penalty.min(22);
    let mut findings = Vec::new();

    let drives = get_available_drives();
    if let Some(sd) = drives.iter().find(|d| d.is_system) {
        if sd.used_pct >= 90.0 || sd.free_gb < 15.0 {
            score -= 22;
            findings.push(DiagnosticFinding {
                rec_id: "find_disk_low".into(),
                category: "Eksik".into(),
                title: tr_en_string(
                    format!(
                        "Sistem Diski Kritik Düzeyde Dolu ({:.1} GB boş)",
                        sd.free_gb
                    ),
                    format!("System Drive Critically Full ({:.1} GB free)", sd.free_gb),
                ),
                impact: "Yüksek".into(),
                description: tr_en(
                    "C: diskinde boş alan kritik düzeyde az.",
                    "Free space on C: drive is critically low.",
                )
                .into(),
                action_type: "open_storage".into(),
                target_path: Some(sd.mountpoint.clone()),
            });
        } else if sd.used_pct >= 80.0 || sd.free_gb < 35.0 {
            score -= 10;
            findings.push(DiagnosticFinding {
                rec_id: "find_disk_warn".into(),
                category: "Eksik".into(),
                title: tr_en_string(
                    format!("Sistem Diski Dolmaya Başladı ({:.1} GB boş)", sd.free_gb),
                    format!("System Drive Getting Full ({:.1} GB free)", sd.free_gb),
                ),
                impact: "Orta".into(),
                description: tr_en(
                    "SSD performansı için en az %20 boş alan önerilir.",
                    "Keep at least 20% free space for SSD performance.",
                )
                .into(),
                action_type: "open_storage".into(),
                target_path: Some(sd.mountpoint.clone()),
            });
        }
    }

    let mut sys = System::new();
    sys.refresh_memory();
    let ram_total_gb = sys.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0);
    let ram_pct = if ram_total_gb > 0.0 {
        (sys.used_memory() as f64 / sys.total_memory() as f64) * 100.0
    } else {
        0.0
    };
    if ram_pct >= 80.0 {
        score -= 15;
        findings.push(DiagnosticFinding {
            rec_id: "find_ram_high".into(),
            category: "Eksik".into(),
            title: tr_en_string(
                format!("Yüksek RAM Kullanımı (%{ram_pct:.0})"),
                format!("High RAM Usage ({ram_pct:.0}%)"),
            ),
            impact: "Yüksek".into(),
            description: tr_en(
                "Arka plan belleği sıkıştırarak anlık rahatlama sağlanabilir.",
                "Trimming background memory can reclaim RAM immediately.",
            )
            .into(),
            action_type: "open_taskmgr".into(),
            target_path: None,
        });
    } else if ram_total_gb <= 8.5 {
        score -= 6;
        findings.push(DiagnosticFinding {
            rec_id: "find_ram_cap".into(),
            category: "Eksik".into(),
            title: tr_en(
                "Sınırlı RAM Kapasitesi (<= 8 GB)",
                "Limited RAM Capacity (<= 8 GB)",
            )
            .into(),
            impact: "Orta".into(),
            description: tr_en(
                "Arka plan uygulamalarını hafif tutmanız önerilir.",
                "Keeping background apps light is recommended.",
            )
            .into(),
            action_type: "open_taskmgr".into(),
            target_path: None,
        });
    }

    if total_junk_bytes >= 300 * 1024 * 1024 {
        let gb = 1024 * 1024 * 1024u64;
        score -= if total_junk_bytes >= gb { 12 } else { 7 };
        let top_path = junk_categories
            .first()
            .map(|c| c.path.clone())
            .unwrap_or_else(|| std::env::temp_dir().to_string_lossy().to_string());
        findings.push(DiagnosticFinding {
            rec_id: "find_junk".into(),
            category: "Fazlalık".into(),
            title: tr_en_string(
                format!(
                    "Temizlenebilir Önbellek ({})",
                    format_bytes(total_junk_bytes)
                ),
                format!("Cleanable Cache ({})", format_bytes(total_junk_bytes)),
            ),
            impact: if total_junk_bytes >= gb {
                "Yüksek"
            } else {
                "Orta"
            }
            .into(),
            description: tr_en_string(
                format!(
                    "{} geçici/önbellek dosyası güvenli kasayla temizlenebilir.",
                    fmt_thousands(total_junk_files)
                ),
                format!(
                    "{} temp/cache files can be cleaned reversibly.",
                    fmt_thousands(total_junk_files)
                ),
            ),
            action_type: "clean_cache".into(),
            target_path: Some(top_path),
        });
    }

    if total_duplicate_files > 0 {
        score -= if total_duplicate_bytes >= 500 * 1024 * 1024 {
            10
        } else {
            5
        };
        findings.push(DiagnosticFinding {
            rec_id: "find_duplicates".into(),
            category: "Fazlalık".into(),
            title: tr_en_string(
                format!(
                    "{total_duplicate_files} Kopya Dosya ({})",
                    format_bytes(total_duplicate_bytes)
                ),
                format!(
                    "{total_duplicate_files} Duplicate Files ({})",
                    format_bytes(total_duplicate_bytes)
                ),
            ),
            impact: if total_duplicate_bytes >= 200 * 1024 * 1024 {
                "Orta"
            } else {
                "Düşük"
            }
            .into(),
            description: tr_en(
                "Birebir SHA-256 eşleşen kopyalar Geri Dönüşüm Kutusuna taşınabilir.",
                "Exact SHA-256 duplicates can be safely moved to Recycle Bin.",
            )
            .into(),
            action_type: "goto_duplicates".into(),
            target_path: None,
        });
    }

    let stale_dl_bytes: u64 = downloads_lifecycle
        .iter()
        .filter(|d| !d.protected)
        .map(|d| d.size_bytes)
        .sum();
    let stale_dl_count = downloads_lifecycle.iter().filter(|d| !d.protected).count();
    let effective_dl_bytes = stale_dl_bytes.max(large_downloads_bytes);
    if stale_dl_count > 0 || large_downloads_count > 0 {
        score -= 5;
        findings.push(DiagnosticFinding {
            rec_id: "find_large_dl".into(),
            category: "Fazlalık".into(),
            title: tr_en_string(
                format!(
                    "30+ Gündür Açılmayan İndirilenler ({stale_dl_count} dosya • {})",
                    format_bytes(effective_dl_bytes)
                ),
                format!(
                    "Downloads Unopened for 30+ Days ({stale_dl_count} files • {})",
                    format_bytes(effective_dl_bytes)
                ),
            ),
            impact: "Düşük".into(),
            description: tr_en(
                "30+ gündür hiç açılmamış unutulmuş dosyalar Geri Dönüşüm Kutusu'na taşınabilir.",
                "Forgotten files unopened for 30+ days can be safely recycled.",
            )
            .into(),
            action_type: "open_downloads".into(),
            target_path: Some(home_dir().join("Downloads").to_string_lossy().to_string()),
        });
    }

    if startup_items.len() >= 7 {
        score -= 8;
        findings.push(DiagnosticFinding {
            rec_id: "find_startup".into(),
            category: "Fazlalık".into(),
            title: tr_en_string(
                format!("Çok Sayıda Başlangıç Uygulaması ({})", startup_items.len()),
                format!("Many Startup Applications ({})", startup_items.len()),
            ),
            impact: "Orta".into(),
            description: tr_en(
                "Gereksiz başlangıç kayıtları açılış süresini uzatır.",
                "Unnecessary startup entries slow down boot.",
            )
            .into(),
            action_type: "open_startup".into(),
            target_path: None,
        });
    }

    if uptime_hours >= 120.0 {
        score -= 4;
        findings.push(DiagnosticFinding {
            rec_id: "find_uptime".into(),
            category: "Eksik".into(),
            title: tr_en_string(
                format!("Uzun Süredir Yeniden Başlatılmamış ({uptime_hours:.0} saat)"),
                format!("Long System Uptime ({uptime_hours:.0} hours)"),
            ),
            impact: "Düşük".into(),
            description: tr_en("Sistemi yeniden başlatmak bellek parçalanmasını ve bekleyen güncellemeleri temizler.", "Restarting clears memory fragmentation and pending updates.").into(),
            action_type: "open_updates".into(),
            target_path: None,
        });
    }

    let dev_total: u64 = dev_disk_hogs.iter().map(|h| h.total_bytes).sum();
    if dev_total >= 500 * 1024 * 1024 {
        findings.push(DiagnosticFinding {
            rec_id: "find_dev_disk_hogs".into(),
            category: "Fazlalık".into(),
            title: tr_en_string(
                format!(
                    "Geliştirici / AI Disk Envanteri ({})",
                    format_bytes(dev_total)
                ),
                format!("Developer / AI Disk Usage ({})", format_bytes(dev_total)),
            ),
            impact: if dev_total >= 3 * 1024 * 1024 * 1024 {
                "Orta"
            } else {
                "Düşük"
            }
            .into(),
            description: tr_en(
                "Yerel AI modelleri ve paket önbellekleri yer kaplıyor (salt okunur rapor).",
                "Local AI models and dev caches occupy space (report only).",
            )
            .into(),
            action_type: "open_folder".into(),
            target_path: dev_disk_hogs.first().map(|h| h.path.clone()),
        });
    }

    findings.extend(villain_findings);

    if findings.is_empty() {
        findings.push(DiagnosticFinding {
            rec_id: "find_healthy".into(),
            category: "Durum".into(),
            title: tr_en("Sistem Sağlıklı Görünüyor", "System Looks Healthy").into(),
            impact: "İyi".into(),
            description: tr_en(
                "Kritik bir performans engeli tespit edilmedi.",
                "No critical performance bottlenecks detected.",
            )
            .into(),
            action_type: "none".into(),
            target_path: None,
        });
    }

    score = score.clamp(15, 100);

    ScanResult {
        health_score: score,
        junk_categories,
        total_junk_bytes,
        total_junk_files,
        duplicate_groups,
        total_duplicate_files,
        total_duplicate_bytes,
        metrics,
        findings,
        startup_items,
        top_ram_processes,
        large_downloads_count,
        large_downloads_bytes,
        uptime_hours,
        dev_disk_hogs,
        running_services_count,
        defender_enabled,
        villain_count,
        downloads_lifecycle,
    }
}

#[cfg(windows)]
pub fn send_to_recycle_bin(paths: &[String]) -> (usize, u64, Vec<String>) {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHFILEOPSTRUCTW,
        SHFileOperationW,
    };

    let mut moved = 0usize;
    let mut freed = 0u64;
    let mut failed = Vec::new();

    for p_str in paths {
        let p = Path::new(p_str);
        if !p.exists() {
            continue;
        }
        let sz = if p.is_file() {
            fs::metadata(p).map(|m| m.len()).unwrap_or(0)
        } else {
            0
        };
        let mut wide: Vec<u16> = std::ffi::OsStr::new(p_str).encode_wide().collect();
        wide.push(0);
        wide.push(0); // double-null terminated

        let mut op = SHFILEOPSTRUCTW {
            hwnd: std::ptr::null_mut(),
            wFunc: FO_DELETE,
            pFrom: wide.as_ptr(),
            pTo: std::ptr::null(),
            fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI) as u16,
            fAnyOperationsAborted: 0,
            hNameMappings: std::ptr::null_mut(),
            lpszProgressTitle: std::ptr::null(),
        };
        // SAFETY: `wide` is double-null terminated and outlives the synchronous SHFileOperationW call.
        let res = unsafe { SHFileOperationW(&mut op) };
        if res == 0 && op.fAnyOperationsAborted == 0 && !p.exists() {
            moved += 1;
            freed = freed.saturating_add(sz);
        } else {
            failed.push(p_str.clone());
        }
    }
    (moved, freed, failed)
}

#[cfg(not(windows))]
pub fn send_to_recycle_bin(paths: &[String]) -> (usize, u64, Vec<String>) {
    (0, 0, paths.to_vec())
}

pub fn clean_temp_and_caches(categories: &[JunkCategory]) -> (u64, u64) {
    let mut deleted = 0u64;
    let mut freed = 0u64;
    for cat in categories {
        let root = Path::new(&cat.path);
        if !root.is_dir() {
            continue;
        }
        for entry in WalkDir::new(root)
            .contents_first(true)
            .follow_links(false)
            .into_iter()
            .flatten()
        {
            if entry.depth() == 0 {
                continue;
            }
            let p = entry.path();
            if entry.file_type().is_file() {
                let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
                if fs::remove_file(p).is_ok() {
                    deleted += 1;
                    freed = freed.saturating_add(sz);
                }
            } else if entry.file_type().is_dir() {
                let _ = fs::remove_dir(p);
            }
        }
    }
    (deleted, freed)
}

pub fn launch_elevated_sfc_verify() -> bool {
    shell_execute_elevated(
        "cmd.exe",
        r#"/k "echo Core Optimizer - Windows System File Check (sfc /verifyonly) && sfc /verifyonly""#,
        1,
    )
}

const CRITICAL_SYSTEM32_FILES: &[&str] = &[
    "ntoskrnl.exe",
    "kernel32.dll",
    "ntdll.dll",
    "user32.dll",
    "gdi32.dll",
    "advapi32.dll",
    "shell32.dll",
    "cmd.exe",
    "svchost.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "csrss.exe",
    "d3d12.dll",
    "d3d11.dll",
    "dxgi.dll",
    "ucrtbase.dll",
    "vcruntime140.dll",
    "msvcp140.dll",
    "netapi32.dll",
    "ws2_32.dll",
    "crypt32.dll",
    "ole32.dll",
    "comctl32.dll",
    "wininet.dll",
    "sfc.exe",
    "dism.exe",
    "taskmgr.exe",
    "dwm.exe",
    "msiexec.exe",
];

const CRITICAL_WINDOWS_SERVICES: &[&str] = &[
    "EventLog",
    "CryptSvc",
    "Dhcp",
    "Dnscache",
    "wuauserv",
    "BITS",
    "TrustedInstaller",
];

pub fn run_windows_integrity_scan() -> SystemIntegrityReport {
    let admin = is_windows_admin();
    let sys_root = env_path("SystemRoot").unwrap_or_else(|| PathBuf::from(r"C:\Windows"));

    let mut missing_dirs = Vec::new();
    for rel in [
        "System32",
        r"System32\drivers",
        "SysWOW64",
        "WinSxS",
        "Fonts",
        r"Logs\CBS",
    ] {
        let p = sys_root.join(rel);
        if !p.is_dir() {
            missing_dirs.push(p.to_string_lossy().to_string());
        }
    }

    let sys32 = sys_root.join("System32");
    let mut healthy_files = 0usize;
    let mut missing_files = Vec::new();
    let mut corrupt_files = Vec::new();
    for fname in CRITICAL_SYSTEM32_FILES {
        let p = sys32.join(fname);
        if !p.exists() {
            missing_files.push(p.to_string_lossy().to_string());
            continue;
        }
        match fs::metadata(&p) {
            Ok(meta) if meta.len() == 0 => {
                corrupt_files.push(format!("{} (0 byte — boş dosya)", p.display()));
            }
            Ok(_) => match File::open(&p) {
                Ok(mut f) => {
                    let mut magic = [0u8; 2];
                    if f.read_exact(&mut magic).is_ok() && &magic == b"MZ" {
                        healthy_files += 1;
                    } else {
                        corrupt_files.push(format!("{} (Geçersiz PE/MZ başlığı)", p.display()));
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                    healthy_files += 1;
                }
                Err(e) => {
                    corrupt_files.push(format!("{} ({e})", p.display()));
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                healthy_files += 1;
            }
            Err(e) => {
                corrupt_files.push(format!("{} ({e})", p.display()));
            }
        }
    }

    let mut cbs_issues = Vec::new();
    let cbs_path = sys_root.join(r"Logs\CBS\CBS.log");
    if let Ok(mut f) = File::open(&cbs_path) {
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        let start = len.saturating_sub(512_000);
        if f.seek(SeekFrom::Start(start)).is_ok() {
            let mut buf = Vec::new();
            if f.read_to_end(&mut buf).is_ok() {
                let text = String::from_utf8_lossy(&buf);
                let mut seen = HashSet::new();
                for line in text.lines() {
                    if !line.contains("[SR]") {
                        continue;
                    }
                    let low = line.to_ascii_lowercase();
                    if [
                        "cannot repair member file",
                        "hashes for file member",
                        "corrupt",
                        "do not match actual file",
                        "repair failed",
                    ]
                    .iter()
                    .any(|k| low.contains(k))
                    {
                        let trimmed = line.trim().to_string();
                        if seen.insert(trimmed.clone()) {
                            cbs_issues.push(trimmed);
                        }
                    }
                }
                if cbs_issues.len() > 15 {
                    cbs_issues = cbs_issues.split_off(cbs_issues.len() - 15);
                }
            }
        }
    }

    let mut healthy_services = 0usize;
    let mut service_warnings = Vec::new();
    if cfg!(windows) {
        let names_ps = CRITICAL_WINDOWS_SERVICES
            .iter()
            .map(|s| format!("'{s}'"))
            .collect::<Vec<_>>()
            .join(",");
        let ps = format!(
            "Get-Service -Name @({names_ps}) -ErrorAction SilentlyContinue | \
             Select-Object Name, @{{N='Status';E={{$_.Status.ToString()}}}}, @{{N='StartType';E={{$_.StartType.ToString()}}}} | ConvertTo-Json -Compress"
        );
        let (ok, out, _) = run_hidden_output(&["powershell", "-NoProfile", "-Command", &ps], 6.0);
        let mut found_map: HashMap<String, (String, String)> = HashMap::new();
        if ok && let Ok(v) = serde_json::from_str::<Value>(&out) {
            let rows = match v {
                Value::Array(arr) => arr,
                obj @ Value::Object(_) => vec![obj],
                _ => vec![],
            };
            for r in rows {
                let n = r
                    .get("Name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let st = r
                    .get("Status")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let start = r
                    .get("StartType")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_ascii_lowercase();
                found_map.insert(n, (st, start));
            }
        }
        for svc in CRITICAL_WINDOWS_SERVICES {
            match found_map.get(&svc.to_ascii_lowercase()) {
                None => service_warnings.push(format!("{svc}: Servis bulunamadı")),
                Some((status, start_type)) => {
                    if start_type == "disabled" {
                        service_warnings.push(format!("{svc}: Devre dışı (Disabled)"));
                    } else {
                        healthy_services += 1;
                        if matches!(*svc, "EventLog" | "CryptSvc" | "Dnscache")
                            && status != "running"
                        {
                            service_warnings.push(format!("{svc}: Çalışmıyor ({status})"));
                        }
                    }
                }
            }
        }
    }

    let mut sfc_ran = false;
    let mut sfc_summary = tr_en(
        "Yönetici yetkisi olmadığı için SFC atlandı; butondan salt-okunur başlatabilirsiniz.",
        "SFC skipped (not elevated); launch read-only SFC from the button.",
    )
    .to_string();
    if admin && cfg!(windows) {
        let (ok, out, err) = run_hidden_output(&["sfc", "/verifyonly"], 180.0);
        sfc_ran = true;
        let cleaned = out.replace('\0', "").trim().to_string();
        sfc_summary = if !cleaned.is_empty() {
            cleaned
        } else if !err.is_empty() {
            err
        } else if ok {
            "Windows Resource Protection did not find any integrity violations.".to_string()
        } else {
            "SFC tamamlanamadı.".to_string()
        };
    }

    SystemIntegrityReport {
        checked_files: CRITICAL_SYSTEM32_FILES.len(),
        healthy_files,
        missing_files,
        corrupt_files,
        missing_dirs,
        cbs_issues,
        service_warnings,
        healthy_services,
        total_services: CRITICAL_WINDOWS_SERVICES.len(),
        sfc_ran,
        sfc_summary,
        is_admin: admin,
    }
}

pub fn summarize_integrity_report(report: &SystemIntegrityReport) -> IntegritySummary {
    let missing_n = report.missing_files.len() + report.missing_dirs.len();
    let corrupt_n = report.corrupt_files.len();
    let cbs_n = report.cbs_issues.len();
    let svc_warn_n = report.service_warnings.len();
    let problem_n = missing_n + corrupt_n;

    let mut score = (100i64
        - (missing_n as i64) * 15
        - (corrupt_n as i64) * 15
        - (cbs_n as i64) * 6
        - (svc_warn_n as i64) * 5)
        .clamp(10, 100);

    let low_sfc = report.sfc_summary.to_ascii_lowercase();
    let (sfc_sev, sfc_plain_status) = if !report.sfc_ran {
        (
            "info",
            tr_en(
                "SFC henüz çalıştırılmadı (isteğe bağlı doğrulama)",
                "SFC not run yet (optional check)",
            )
            .to_string(),
        )
    } else if [
        "did not find any integrity violations",
        "herhangi bir bütünlük ihlali bulmadı",
        "bulmadi",
        "no integrity violations",
    ]
    .iter()
    .any(|k| low_sfc.contains(k))
    {
        (
            "ok",
            tr_en(
                "SFC bütünlük ihlali bulmadı ✓",
                "SFC found no integrity violations ✓",
            )
            .to_string(),
        )
    } else if [
        "found corrupt files",
        "bozuk dosyalar buldu",
        "integrity violations",
        "bütünlük ihlali",
    ]
    .iter()
    .any(|k| low_sfc.contains(k))
    {
        score = score.min(55);
        (
            "critical",
            tr_en(
                "SFC bozuk sistem dosyaları tespit etti!",
                "SFC found corrupt system files!",
            )
            .to_string(),
        )
    } else if [
        "could not perform",
        "çalıştırılamadı",
        "gerçekleştiremedi",
        "access is denied",
        "error",
    ]
    .iter()
    .any(|k| low_sfc.contains(k))
    {
        (
            "warn",
            tr_en(
                "SFC tamamlanamadı — yönetici olarak tekrar deneyin.",
                "SFC could not complete — retry elevated.",
            )
            .to_string(),
        )
    } else {
        (
            "info",
            tr_en("SFC taraması tamamlandı.", "SFC scan completed.").to_string(),
        )
    };

    let (overall_severity, overall_title, overall_subtitle, recommended_action) = if score >= 90
        && problem_n == 0
        && sfc_sev != "critical"
    {
        (
            "ok",
            tr_en("Sistem Dosyaları Sağlam", "System Files Healthy"),
            tr_en(
                "Çekirdek Windows bileşenleri ve servisleri sağlıklı görünüyor.",
                "Core Windows components and services look healthy.",
            ),
            tr_en("Ek onarım gerekmiyor.", "No repair action required."),
        )
    } else if score >= 65 && problem_n == 0 {
        (
            "warn",
            tr_en("Bazı Uyarılar Tespit Edildi", "Some Warnings Detected"),
            tr_en(
                "Küçük servis veya CBS kayıt uyarıları var; isteğe bağlı SFC doğrulaması yapabilirsiniz.",
                "Minor service or CBS warnings found; optional SFC verification recommended.",
            ),
            tr_en(
                "Salt-okunur 'sfc /verifyonly' çalıştırarak doğrulayın.",
                "Run read-only 'sfc /verifyonly' to verify.",
            ),
        )
    } else {
        (
            "critical",
            tr_en("Onarım Önerilir", "Repair Recommended"),
            tr_en(
                "Eksik veya bozuk sistem dosyası tespit edildi.",
                "Missing or corrupt system files were detected.",
            ),
            tr_en(
                "Yönetici komut isteminde 'DISM /Online /Cleanup-Image /RestoreHealth' ardından 'sfc /scannow' çalıştırın.",
                "Run 'DISM /Online /Cleanup-Image /RestoreHealth' then 'sfc /scannow' as Administrator.",
            ),
        )
    };

    let plain_items = vec![
        IntegritySummaryItem {
            severity: if problem_n == 0 { "ok" } else { "critical" }.into(),
            category: tr_en("Çekirdek Dosyalar", "Core Files").into(),
            headline: tr_en_string(
                format!(
                    "{}/{} çekirdek dosya sağlam",
                    report.healthy_files, report.checked_files
                ),
                format!(
                    "{}/{} core files healthy",
                    report.healthy_files, report.checked_files
                ),
            ),
            detail: if problem_n == 0 {
                tr_en(
                    "Eksik veya bozuk MZ/PE başlığı tespit edilmedi.",
                    "No missing or corrupt PE headers detected.",
                )
                .into()
            } else {
                tr_en_string(
                    format!("{missing_n} eksik, {corrupt_n} bozuk öğe."),
                    format!("{missing_n} missing, {corrupt_n} corrupt items."),
                )
            },
        },
        IntegritySummaryItem {
            severity: if svc_warn_n == 0 { "ok" } else { "warn" }.into(),
            category: tr_en("Temel Servisler", "Core Services").into(),
            headline: tr_en_string(
                format!(
                    "{}/{} temel servis hazır",
                    report.healthy_services, report.total_services
                ),
                format!(
                    "{}/{} core services ready",
                    report.healthy_services, report.total_services
                ),
            ),
            detail: if svc_warn_n == 0 {
                tr_en(
                    "EventLog, CryptSvc, Dnscache ve güncelleme servisleri aktif.",
                    "EventLog, CryptSvc, Dnscache and update services are active.",
                )
                .into()
            } else {
                report.service_warnings.join(" • ")
            },
        },
        IntegritySummaryItem {
            severity: if cbs_n == 0 { "ok" } else { "warn" }.into(),
            category: "CBS.log".into(),
            headline: if cbs_n == 0 {
                tr_en(
                    "CBS günlüğünde kritik kayıt yok",
                    "No critical CBS log entries",
                )
                .into()
            } else {
                tr_en_string(
                    format!("{cbs_n} CBS bütünlük kaydı bulundu"),
                    format!("{cbs_n} CBS integrity entries found"),
                )
            },
            detail: if cbs_n == 0 {
                tr_en(
                    "Son onarım günlükleri temiz.",
                    "Recent servicing logs look clean.",
                )
                .into()
            } else {
                report
                    .cbs_issues
                    .iter()
                    .take(3)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" | ")
            },
        },
        IntegritySummaryItem {
            severity: sfc_sev.into(),
            category: "Microsoft SFC".into(),
            headline: sfc_plain_status.clone(),
            detail: report.sfc_summary.clone(),
        },
    ];

    let mut technical_details = Vec::new();
    for d in &report.missing_dirs {
        technical_details.push(format!("[MISSING_DIR] {d}"));
    }
    for f in &report.missing_files {
        technical_details.push(format!("[MISSING_FILE] {f}"));
    }
    for f in &report.corrupt_files {
        technical_details.push(format!("[CORRUPT_FILE] {f}"));
    }
    for s in &report.service_warnings {
        technical_details.push(format!("[SERVICE] {s}"));
    }
    for c in &report.cbs_issues {
        technical_details.push(format!("[CBS] {c}"));
    }
    technical_details.push(format!("[SFC] {}", report.sfc_summary));

    IntegritySummary {
        score,
        overall_severity: overall_severity.into(),
        overall_title: overall_title.into(),
        overall_subtitle: overall_subtitle.into(),
        sfc_plain_status,
        recommended_action: recommended_action.into(),
        plain_items,
        technical_details,
    }
}

fn asus_board_download_url(motherboard: &str) -> Option<(String, String)> {
    let low = motherboard.to_ascii_lowercase();
    if low.contains("prime b450m-a ii") {
        return Some((
            "https://www.asus.com/motherboards-components/motherboards/prime/prime-b450m-a-ii/helpdesk_download/".into(),
            "ASUS PRIME B450M-A II Support".into(),
        ));
    }
    if low.contains("asus") {
        return Some((
            "https://www.asus.com/support/download-center/".into(),
            "ASUS Download Center".into(),
        ));
    }
    None
}

pub fn resolve_official_driver_source(
    provider: &str,
    device_name: &str,
    category: &str,
    motherboard: &str,
) -> (String, String, String) {
    let hay = format!("{provider} {device_name} {category}").to_ascii_lowercase();
    let contains_any = |keys: &[&str]| keys.iter().any(|k| hay.contains(k));

    if contains_any(&["nvidia", "geforce", "rtx", "gtx", "quadro"]) {
        return (
            "https://www.nvidia.com/en-us/drivers/".into(),
            "NVIDIA Official Drivers".into(),
            tr_en(
                "NVIDIA resmi sürücü indirme sayfası",
                "Official NVIDIA driver downloads",
            )
            .into(),
        );
    }
    if contains_any(&["advanced micro devices", "amd", "ryzen", "radeon"]) {
        if contains_any(&["radeon", "gpu", "display", "ekran", "graphics"]) {
            return (
                "https://www.amd.com/en/products/software/adrenalin.html".into(),
                "AMD Software: Adrenalin".into(),
                tr_en("AMD ekran kartı sürücüleri", "AMD graphics drivers").into(),
            );
        }
        return (
            "https://www.amd.com/en/support/download/drivers.html".into(),
            "AMD Drivers & Support".into(),
            tr_en("AMD yonga seti ve sürücüler", "AMD chipset & drivers").into(),
        );
    }
    if hay.contains("realtek") {
        if contains_any(&["audio", "ses", "sound", "media"]) {
            return (
                "https://www.realtek.com/Download/List?cate_id=593".into(),
                "Realtek HD Audio".into(),
                tr_en("Realtek ses sürücüsü", "Realtek audio drivers").into(),
            );
        }
        if contains_any(&[
            "gbe", "ethernet", "lan", "pcie", "ağ", "net", "wifi", "wi-fi", "wireless",
        ]) {
            return (
                "https://www.realtek.com/Download/List?cate_id=584".into(),
                "Realtek Network Drivers".into(),
                tr_en("Realtek ağ sürücüsü", "Realtek network drivers").into(),
            );
        }
        return (
            "https://www.realtek.com/Download/Index".into(),
            "Realtek Download Center".into(),
            tr_en(
                "Realtek resmi indirme merkezi",
                "Realtek official downloads",
            )
            .into(),
        );
    }
    if contains_any(&["logitech", "logi "]) {
        if contains_any(&["webcam", "camera", "kamera", "brio", "c310", "c920", "c922"]) {
            return ("https://www.logitech.com/en-us/video-collaboration/software/logi-tune-software.html".into(), "Logi Tune".into(), tr_en("Logitech kamera yazılımı", "Logitech webcam software").into());
        }
        if contains_any(&[
            "g hub", "gaming", "g pro", "g102", "g203", "g305", "g502", "g435", "g733",
        ]) {
            return (
                "https://www.logitechg.com/en-us/innovation/g-hub.html".into(),
                "Logitech G HUB".into(),
                tr_en("Logitech G oyun yazılımı", "Logitech G gaming software").into(),
            );
        }
        return (
            "https://www.logitech.com/en-us/software/logi-options-plus.html".into(),
            "Logi Options+".into(),
            tr_en("Logitech resmi yazılımı", "Logitech official software").into(),
        );
    }
    if hay.contains("intel") {
        if contains_any(&[
            "wi-fi",
            "wifi",
            "wireless",
            "ax200",
            "ax201",
            "ax210",
            "ax211",
            "be200",
            "bluetooth",
        ]) {
            return (
                "https://www.intel.com/content/www/us/en/download-center/home.html".into(),
                "Intel Download Center".into(),
                tr_en(
                    "Intel Wi-Fi / Bluetooth sürücüleri",
                    "Intel Wi-Fi / Bluetooth drivers",
                )
                .into(),
            );
        }
        return (
            "https://www.intel.com/content/www/us/en/support/detect.html".into(),
            "Intel Driver & Support Assistant".into(),
            tr_en(
                "Intel resmi sürücü yardımcısı",
                "Intel official driver assistant",
            )
            .into(),
        );
    }
    if hay.contains("asus") {
        if let Some((u, l)) = asus_board_download_url(motherboard) {
            return (
                u,
                l,
                tr_en(
                    "ASUS resmi anakart sürücüleri",
                    "Official ASUS board drivers",
                )
                .into(),
            );
        }
        return (
            "https://www.asus.com/support/download-center/".into(),
            "ASUS Download Center".into(),
            tr_en(
                "ASUS resmi indirme merkezi",
                "ASUS official download center",
            )
            .into(),
        );
    }
    for (keys, url, label) in [
        (
            &["msi", "micro-star"][..],
            "https://www.msi.com/support/download/",
            "MSI Support",
        ),
        (
            &["gigabyte"][..],
            "https://www.gigabyte.com/Support",
            "GIGABYTE Support",
        ),
        (
            &["asrock"][..],
            "https://www.asrock.com/support/index.asp",
            "ASRock Support",
        ),
        (
            &["lenovo"][..],
            "https://pcsupport.lenovo.com/",
            "Lenovo PC Support",
        ),
        (
            &["hewlett-packard", "hp inc", "hp "][..],
            "https://support.hp.com/us-en/drivers",
            "HP Drivers",
        ),
        (
            &["dell"][..],
            "https://www.dell.com/support/home/en-us",
            "Dell Support",
        ),
        (
            &["corsair"][..],
            "https://www.corsair.com/us/en/s/downloads",
            "CORSAIR Downloads",
        ),
        (
            &["razer"][..],
            "https://www.razer.com/synapse-4",
            "Razer Synapse",
        ),
        (
            &["steelseries"][..],
            "https://steelseries.com/gg",
            "SteelSeries GG",
        ),
        (
            &["hyperx"][..],
            "https://hyperx.com/pages/ngenuity",
            "HyperX NGENUITY",
        ),
        (
            &["tp-link"][..],
            "https://www.tp-link.com/en/support/download/",
            "TP-Link Support",
        ),
        (
            &["samsung"][..],
            "https://semiconductor.samsung.com/consumer-storage/support/tools/",
            "Samsung Magician",
        ),
        (
            &["western digital", "wdc", "sandisk"][..],
            "https://support-en.wd.com/app/products/downloads/softwaredownloads",
            "WD / SanDisk Support",
        ),
    ] {
        if contains_any(keys) {
            return (
                (*url).into(),
                (*label).into(),
                tr_en(
                    "Resmi üretici sürücü sayfası",
                    "Official vendor driver page",
                )
                .into(),
            );
        }
    }

    if let Some((u, l)) = asus_board_download_url(motherboard) {
        return (
            u,
            l,
            tr_en(
                "Anakart resmi destek sayfası",
                "Official motherboard support page",
            )
            .into(),
        );
    }
    (
        "https://www.catalog.update.microsoft.com/Home.aspx".into(),
        "Microsoft Update Catalog".into(),
        tr_en(
            "Microsoft resmi sürücü kataloğu",
            "Microsoft official driver catalog",
        )
        .into(),
    )
}

fn empty_driver_report(scan_warning: String) -> DriverScanReport {
    DriverScanReport {
        drivers: Vec::new(),
        outdated_count: 0,
        check_count: 0,
        uptodate_count: 0,
        total_count: 0,
        scan_warning,
        wu_checked: false,
        wu_checked_at: String::new(),
        wu_updates_found: 0,
        wu_note: String::new(),
    }
}

/// Converts WDDM 4-part NVIDIA display driver versions (e.g. `32.0.16.2140`) into the
/// familiar short version (`621.40 (32.0.16.2140)`), returning `version` unchanged otherwise.
fn format_readable_driver_version(
    provider: &str,
    device_name: &str,
    dev_class: &str,
    version: &str,
) -> String {
    let v = version.trim();
    if v.is_empty() {
        return String::new();
    }
    let is_nv = provider.to_ascii_lowercase().contains("nvidia")
        || device_name.to_ascii_lowercase().contains("nvidia");
    if is_nv && dev_class.eq_ignore_ascii_case("DISPLAY") {
        let parts: Vec<&str> = v.split('.').collect();
        if parts.len() == 4
            && parts[3].len() == 4
            && parts[2].chars().all(|c| c.is_ascii_digit())
            && parts[3].chars().all(|c| c.is_ascii_digit())
            && parts[2].parse::<u32>().unwrap_or(0) >= 10
        {
            let tail = format!("{}{}", parts[2], parts[3]);
            if tail.len() >= 5 {
                let last5 = &tail[tail.len() - 5..];
                return format!("{}.{} ({v})", &last5[0..3], &last5[3..5]);
            }
        }
    }
    v.to_string()
}

pub fn run_driver_scan(motherboard: &str) -> DriverScanReport {
    if !cfg!(windows) {
        return empty_driver_report(
            tr_en(
                "Sürücü taraması yalnızca Windows'ta desteklenir.",
                "Driver scan is only supported on Windows.",
            )
            .into(),
        );
    }

    let ps = concat!(
        "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; ",
        "Get-CimInstance Win32_PnPSignedDriver -ErrorAction SilentlyContinue | ",
        "Where-Object { $_.DeviceName -and $_.DriverDate } | ",
        "Select-Object DeviceName, FriendlyName, DeviceClass, DriverVersion, InfName, ",
        "@{N='HardwareId';E={$_.HardWareID}}, @{N='CompatId';E={$_.CompatID}}, ",
        "@{N='DriverDateIso';E={$_.DriverDate.ToString('yyyy-MM-dd')}}, Manufacturer, DriverProviderName | ",
        "ConvertTo-Json -Compress"
    );
    let (ok, out, err) = run_hidden_output(&["powershell", "-NoProfile", "-Command", ps], 20.0);
    if !ok || out.is_empty() {
        return empty_driver_report(if err.is_empty() {
            tr_en("Sürücü listesi okunamadı.", "Could not read driver list.").into()
        } else {
            err
        });
    }

    let rows: Vec<Value> = match serde_json::from_str::<Value>(&out) {
        Ok(Value::Array(arr)) => arr,
        Ok(obj @ Value::Object(_)) => vec![obj],
        _ => Vec::new(),
    };

    let skip_classes = [
        "PRINTQUEUE",
        "VOLUME",
        "SOFTWARECOMPONENT",
        "SWDEVICE",
        "SOFTWAREDEVICE",
        "WPD",
        "VOLUMESNAPSHOT",
    ];
    let today = Local::now().date_naive();
    let mut seen = HashSet::new();
    let mut drivers = Vec::new();

    for r in rows {
        let dev_name = r
            .get("DeviceName")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let date_iso = r
            .get("DriverDateIso")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if dev_name.is_empty() || date_iso.is_empty() {
            continue;
        }
        let dev_class = r
            .get("DeviceClass")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        if skip_classes.contains(&dev_class.as_str()) {
            continue;
        }
        let provider = r
            .get("DriverProviderName")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| r.get("Manufacturer").and_then(Value::as_str))
            .unwrap_or("Unknown")
            .trim()
            .to_string();
        if date_iso == "2006-06-21" && provider.to_ascii_lowercase().contains("microsoft") {
            continue;
        }
        if dev_name.to_ascii_lowercase().contains("wan miniport") {
            continue;
        }
        let version = r
            .get("DriverVersion")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if !seen.insert((dev_name.to_ascii_lowercase(), version.to_ascii_lowercase())) {
            continue;
        }

        let age_days = NaiveDate::parse_from_str(&date_iso, "%Y-%m-%d")
            .map(|d| (today - d).num_days().max(0))
            .unwrap_or(0);
        let (status, status_label) = if age_days >= 730 {
            ("outdated", tr_en("Eski", "Outdated"))
        } else if age_days >= 365 {
            ("check", tr_en("Kontrol", "Check"))
        } else {
            ("uptodate", tr_en("Güncel", "Up to Date"))
        };
        let age_label = if age_days < 30 {
            let d = age_days.max(1);
            tr_en_string(format!("{d} gün"), format!("{d}d"))
        } else if age_days < 365 {
            let m = ((age_days as f64 / 30.0).round() as i64).max(1);
            tr_en_string(format!("{m} ay"), format!("{m} mo"))
        } else {
            let y = age_days as f64 / 365.25;
            tr_en_string(format!("{y:.1} yıl"), format!("{y:.1} yr"))
        };

        let (cat_label, priority) = match dev_class.as_str() {
            "DISPLAY" => (tr_en("Ekran Kartı (GPU)", "Graphics (GPU)").to_string(), 0),
            "NET" => (tr_en("Ağ Bağdaştırıcısı", "Network Adapter").to_string(), 0),
            "MEDIA" => (tr_en("Ses & Medya", "Audio & Media").to_string(), 0),
            "BLUETOOTH" => ("Bluetooth".to_string(), 0),
            "SCSIADAPTER" => (
                tr_en("Depolama Denetleyici", "Storage Controller").to_string(),
                0,
            ),
            "DISKDRIVE" => (tr_en("Disk Sürücüsü", "Disk Drive").to_string(), 0),
            "USB" | "HIDCLASS" | "SYSTEM" | "MONITOR" | "CAMERA" | "IMAGE" | "AUDIOENDPOINT"
            | "HDC" | "PORTS" => (dev_class.clone(), 1),
            _ => (
                if dev_class.is_empty() {
                    tr_en("Donanım", "Hardware").to_string()
                } else {
                    dev_class.clone()
                },
                2,
            ),
        };

        let (official_url, official_label, official_hint) =
            resolve_official_driver_source(&provider, &dev_name, &cat_label, motherboard);

        let friendly = r
            .get("FriendlyName")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let model = if !friendly.is_empty() {
            friendly
        } else {
            dev_name.clone()
        };
        let inf_name = r
            .get("InfName")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let hardware_id = r
            .get("HardwareId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let compat_id = r
            .get("CompatId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let display_version =
            format_readable_driver_version(&provider, &dev_name, &dev_class, &version);

        drivers.push(DriverInfo {
            device_name: dev_name,
            model,
            category: cat_label,
            provider,
            version,
            display_version,
            driver_date: date_iso,
            age_days,
            age_label,
            status: status.into(),
            priority,
            official_url,
            official_label,
            official_hint,
            status_label: status_label.into(),
            inf_name,
            hardware_id,
            compat_id,
            device_class: dev_class,
            latest_version: String::new(),
            latest_model: String::new(),
            latest_date: String::new(),
            latest_title: String::new(),
            update_status: "unchecked".into(),
        });
    }

    sort_and_recount_drivers(&mut drivers);
    let (outdated_count, check_count, uptodate_count, total_count) = count_driver_states(&drivers);

    DriverScanReport {
        drivers,
        outdated_count,
        check_count,
        uptodate_count,
        total_count,
        scan_warning: String::new(),
        wu_checked: false,
        wu_checked_at: String::new(),
        wu_updates_found: 0,
        wu_note: String::new(),
    }
}

fn sort_and_recount_drivers(drivers: &mut [DriverInfo]) {
    drivers.sort_by(|a, b| {
        let wu_ord = |u: &str| if u == "available" { 0 } else { 1 };
        let st_ord = |s: &str| match s {
            "outdated" | "Eski" => 0,
            "check" | "Kontrol" => 1,
            _ => 2,
        };
        (
            wu_ord(&a.update_status),
            st_ord(&a.status),
            a.priority,
            std::cmp::Reverse(a.age_days),
            a.device_name.to_ascii_lowercase(),
        )
            .cmp(&(
                wu_ord(&b.update_status),
                st_ord(&b.status),
                b.priority,
                std::cmp::Reverse(b.age_days),
                b.device_name.to_ascii_lowercase(),
            ))
    });
}

fn count_driver_states(drivers: &[DriverInfo]) -> (usize, usize, usize, usize) {
    let outdated = drivers
        .iter()
        .filter(|d| d.status == "outdated" || d.update_status == "available")
        .count();
    let check = drivers
        .iter()
        .filter(|d| d.status == "check" && d.update_status != "available")
        .count();
    let ok = drivers
        .iter()
        .filter(|d| d.status == "uptodate" && d.update_status != "available")
        .count();
    (outdated, check, ok, drivers.len())
}

#[derive(Debug, Clone, Deserialize)]
struct WuDriverUpdate {
    #[serde(default, rename = "Title")]
    title: String,
    #[serde(default, rename = "DriverModel")]
    driver_model: String,
    #[serde(default, rename = "DriverClass")]
    driver_class: String,
    #[serde(default, rename = "DriverProvider")]
    driver_provider: String,
    #[serde(default, rename = "DriverManufacturer")]
    driver_manufacturer: String,
    #[serde(default, rename = "DriverHardwareID")]
    driver_hardware_id: String,
    #[serde(default, rename = "DriverVerDate")]
    driver_ver_date: String,
}

fn extract_version_from_wu_title(title: &str) -> String {
    let mut best_4 = String::new();
    let mut best_3 = String::new();
    for raw in title.split(|c: char| !c.is_ascii_digit() && c != '.') {
        let tok = raw.trim_matches('.');
        if tok.is_empty() || tok.contains("..") {
            continue;
        }
        let segs: Vec<&str> = tok.split('.').collect();
        if segs.iter().all(|s| !s.is_empty() && s.len() <= 5 && s.chars().all(|c| c.is_ascii_digit()))
        {
            if segs.len() == 4 {
                best_4 = tok.to_string();
            } else if segs.len() == 3 {
                best_3 = tok.to_string();
            }
        }
    }
    if !best_4.is_empty() { best_4 } else { best_3 }
}

fn hardware_id_matches(installed: &str, wu_id: &str) -> bool {
    let a = installed.trim().to_ascii_lowercase();
    let b = wu_id.trim().to_ascii_lowercase();
    if a.len() < 8 || b.len() < 8 {
        return false;
    }
    if a == b {
        return true;
    }
    let (longer, shorter) = if a.len() >= b.len() { (&a, &b) } else { (&b, &a) };
    if let Some(rest) = longer.strip_prefix(shorter.as_str()) {
        return rest.starts_with('&') || rest.starts_with('\\');
    }
    false
}

fn vendor_token(s: &str) -> &'static str {
    let low = s.to_ascii_lowercase();
    for v in [
        "nvidia", "amd", "advanced micro", "intel", "realtek", "qualcomm", "broadcom", "mediatek",
        "asus", "asustek", "msi", "gigabyte", "logitech", "razer", "corsair", "steelseries",
        "samsung", "western digital", "crucial", "kingston", "microsoft",
    ] {
        if low.contains(v) {
            return if v == "advanced micro" {
                "amd"
            } else if v == "asustek" {
                "asus"
            } else {
                v
            };
        }
    }
    ""
}

fn apply_wu_updates(rep: &mut DriverScanReport, updates: &[WuDriverUpdate]) -> usize {
    let mut matched_count = 0usize;
    for d in &mut rep.drivers {
        d.latest_version.clear();
        d.latest_model.clear();
        d.latest_date.clear();
        d.latest_title.clear();
        d.update_status = "up_to_date".into();

        let hit = updates
            .iter()
            .find(|u| {
                hardware_id_matches(&d.hardware_id, &u.driver_hardware_id)
                    || hardware_id_matches(&d.compat_id, &u.driver_hardware_id)
            })
            .or_else(|| {
                let d_name = d.device_name.trim().to_ascii_lowercase();
                let d_model = d.model.trim().to_ascii_lowercase();
                let d_vend = vendor_token(&format!("{} {}", d.provider, d.device_name));
                updates.iter().find(|u| {
                    let um = u.driver_model.trim().to_ascii_lowercase();
                    if um.is_empty() || (um != d_name && um != d_model) {
                        return false;
                    }
                    let uv = vendor_token(&format!(
                        "{} {} {}",
                        u.driver_provider, u.driver_manufacturer, u.title
                    ));
                    d_vend.is_empty() || uv.is_empty() || d_vend == uv
                })
            });

        if let Some(u) = hit {
            let raw_ver = extract_version_from_wu_title(&u.title);
            let cls = if !d.device_class.is_empty() {
                d.device_class.as_str()
            } else {
                u.driver_class.as_str()
            };
            let disp = if !raw_ver.is_empty() {
                format_readable_driver_version(&d.provider, &d.device_name, cls, &raw_ver)
            } else {
                String::new()
            };
            d.latest_version = disp;
            d.latest_model = if !u.driver_model.trim().is_empty() {
                u.driver_model.trim().to_string()
            } else {
                u.title.trim().to_string()
            };
            d.latest_date = u.driver_ver_date.trim().to_string();
            d.latest_title = u.title.trim().to_string();
            d.update_status = "available".into();
            d.status = "outdated".into();
            d.status_label = tr_en("Güncelleme Var", "Update Available").into();
            matched_count += 1;
        } else if d.age_days >= 365 {
            // No pending Windows Update; avoid labelling 2+ yr unchanged vendor drivers as broken-red.
            d.status = "check".into();
            d.status_label = tr_en("Kontrol", "Check").into();
        } else {
            d.status = "uptodate".into();
            d.status_label = tr_en("Güncel", "Up to Date").into();
        }
    }
    sort_and_recount_drivers(&mut rep.drivers);
    let (outdated, check, ok, total) = count_driver_states(&rep.drivers);
    rep.outdated_count = outdated;
    rep.check_count = check;
    rep.uptodate_count = ok;
    rep.total_count = total;
    rep.wu_checked = true;
    rep.wu_checked_at = Local::now().format("%H:%M:%S").to_string();
    rep.wu_updates_found = matched_count;
    matched_count
}

/// User-initiated opt-in query against Windows' built-in `Microsoft.Update.Session` COM API
/// (`IsInstalled=0 and Type='Driver'`). Never runs automatically in the background.
pub fn check_driver_updates_windows_update(rep: &mut DriverScanReport) -> bool {
    if !cfg!(windows) {
        rep.wu_note = tr_en(
            "Windows Update sorgusu yalnızca Windows'ta desteklenir.",
            "Windows Update lookup is only supported on Windows.",
        )
        .into();
        return false;
    }

    let ps = concat!(
        "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; ",
        "try { ",
        "$sess = New-Object -ComObject Microsoft.Update.Session; ",
        "$s = $sess.CreateUpdateSearcher(); ",
        "$s.Online = $true; ",
        "$res = $s.Search(\"IsInstalled=0 and Type='Driver'\"); ",
        "$items = @(); ",
        "foreach ($u in $res.Updates) { ",
        "$dt = ''; ",
        "try { if ($u.DriverVerDate) { $dt = ([datetime]$u.DriverVerDate).ToString('yyyy-MM-dd') } } catch {}; ",
        "$items += [PSCustomObject]@{ ",
        "Title=[string]$u.Title; ",
        "DriverModel=[string]$u.DriverModel; ",
        "DriverClass=[string]$u.DriverClass; ",
        "DriverProvider=[string]$u.DriverProvider; ",
        "DriverManufacturer=[string]$u.DriverManufacturer; ",
        "DriverHardwareID=[string]$u.DriverHardwareID; ",
        "DriverVerDate=$dt }; ",
        "}; ",
        "@{ ok=$true; items=$items; error='' } | ConvertTo-Json -Compress -Depth 4 ",
        "} catch { ",
        "@{ ok=$false; items=@(); error=$_.Exception.Message } | ConvertTo-Json -Compress ",
        "}"
    );

    let (ok, out, err) = run_hidden_output(&["powershell", "-NoProfile", "-Command", ps], 55.0);
    if !ok || out.trim().is_empty() {
        rep.wu_note = if !err.trim().is_empty() {
            err.trim().to_string()
        } else {
            tr_en(
                "Windows Update yanıt vermedi (çevrimdışı veya servis kapalı olabilir).",
                "Windows Update did not respond (offline or service may be disabled).",
            )
            .into()
        };
        return false;
    }

    let parsed: Value = match serde_json::from_str(out.trim()) {
        Ok(v) => v,
        Err(_) => {
            rep.wu_note = tr_en(
                "Windows Update çıktısı okunamadı.",
                "Could not parse Windows Update response.",
            )
            .into();
            return false;
        }
    };

    if !parsed.get("ok").and_then(Value::as_bool).unwrap_or(false) {
        let msg = parsed
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        rep.wu_note = if !msg.is_empty() {
            msg.to_string()
        } else {
            tr_en(
                "Windows Update sorgusu başarısız oldu.",
                "Windows Update query failed.",
            )
            .into()
        };
        return false;
    }

    let updates: Vec<WuDriverUpdate> = match parsed.get("items") {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| serde_json::from_value::<WuDriverUpdate>(v.clone()).ok())
            .collect(),
        Some(obj @ Value::Object(_)) => serde_json::from_value::<WuDriverUpdate>(obj.clone())
            .into_iter()
            .collect(),
        _ => Vec::new(),
    };

    rep.wu_note.clear();
    apply_wu_updates(rep, &updates);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_bytes_matches_python() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(10 * 1024 * 1024), "10.0 MB");
        assert_eq!(format_bytes(2 * 1024 * 1024 * 1024), "2.00 GB");
    }

    #[test]
    fn protected_paths_stay_safe() {
        assert!(is_protected_duplicate_path(Path::new(
            r"C:\Users\user\Documents\report.pdf"
        )));
        assert!(is_protected_duplicate_path(Path::new(
            r"C:\Users\user\Saved Games\game.sav"
        )));
        assert!(!is_protected_duplicate_path(Path::new(
            r"C:\Users\user\Downloads\photo.png"
        )));
    }

    #[test]
    fn driver_version_and_wu_matching_work() {
        assert_eq!(
            format_readable_driver_version(
                "NVIDIA",
                "NVIDIA GeForce RTX 3060 Ti",
                "DISPLAY",
                "32.0.16.2140"
            ),
            "621.40 (32.0.16.2140)"
        );
        assert_eq!(
            format_readable_driver_version("NVIDIA", "NVIDIA High Definition Audio", "MEDIA", "1.4.2.6"),
            "1.4.2.6"
        );
        assert_eq!(
            extract_version_from_wu_title("NVIDIA - Display - 32.0.16.3010"),
            "32.0.16.3010"
        );
        assert!(hardware_id_matches(
            r"PCI\VEN_10DE&DEV_2489&SUBSYS_883C1043&REV_A1",
            r"pci\ven_10de&dev_2489"
        ));
        assert!(!hardware_id_matches(
            r"PCI\VEN_10DE&DEV_2489&SUBSYS_883C1043",
            r"pci\ven_10de&dev_248"
        ));

        let mut rep = DriverScanReport {
            drivers: vec![
                DriverInfo {
                    device_name: "NVIDIA GeForce RTX 3060 Ti".into(),
                    model: "NVIDIA GeForce RTX 3060 Ti".into(),
                    category: "Graphics (GPU)".into(),
                    provider: "NVIDIA".into(),
                    version: "32.0.16.2140".into(),
                    display_version: "621.40 (32.0.16.2140)".into(),
                    driver_date: "2026-11-20".into(),
                    age_days: 28,
                    age_label: "28d".into(),
                    status: "uptodate".into(),
                    priority: 0,
                    official_url: String::new(),
                    official_label: String::new(),
                    official_hint: String::new(),
                    status_label: "Up to Date".into(),
                    inf_name: "oem76.inf".into(),
                    hardware_id: r"PCI\VEN_10DE&DEV_2489&SUBSYS_883C1043&REV_A1".into(),
                    compat_id: String::new(),
                    device_class: "DISPLAY".into(),
                    latest_version: String::new(),
                    latest_model: String::new(),
                    latest_date: String::new(),
                    latest_title: String::new(),
                    update_status: "unchecked".into(),
                },
                DriverInfo {
                    device_name: "Intel Chipset Device".into(),
                    model: "Intel Chipset Device".into(),
                    category: "SYSTEM".into(),
                    provider: "Intel".into(),
                    version: "10.1.19.1".into(),
                    display_version: "10.1.19.1".into(),
                    driver_date: "2022-01-10".into(),
                    age_days: 1500,
                    age_label: "4.1 yr".into(),
                    status: "outdated".into(),
                    priority: 1,
                    official_url: String::new(),
                    official_label: String::new(),
                    official_hint: String::new(),
                    status_label: "Outdated".into(),
                    inf_name: "oem12.inf".into(),
                    hardware_id: r"PCI\VEN_8086&DEV_7A23".into(),
                    compat_id: String::new(),
                    device_class: "SYSTEM".into(),
                    latest_version: String::new(),
                    latest_model: String::new(),
                    latest_date: String::new(),
                    latest_title: String::new(),
                    update_status: "unchecked".into(),
                },
            ],
            outdated_count: 1,
            check_count: 0,
            uptodate_count: 1,
            total_count: 2,
            scan_warning: String::new(),
            wu_checked: false,
            wu_checked_at: String::new(),
            wu_updates_found: 0,
            wu_note: String::new(),
        };
        let updates = vec![WuDriverUpdate {
            title: "NVIDIA - Display - 32.0.16.3010".into(),
            driver_model: "NVIDIA GeForce RTX 3060 Ti".into(),
            driver_class: "DISPLAY".into(),
            driver_provider: "NVIDIA".into(),
            driver_manufacturer: "NVIDIA".into(),
            driver_hardware_id: r"PCI\VEN_10DE&DEV_2489".into(),
            driver_ver_date: "2026-12-10".into(),
        }];
        let n = apply_wu_updates(&mut rep, &updates);
        assert_eq!(n, 1);
        assert_eq!(rep.drivers[0].update_status, "available");
        assert_eq!(rep.drivers[0].status, "outdated");
        assert_eq!(rep.drivers[0].latest_version, "630.10 (32.0.16.3010)");
        assert_eq!(rep.drivers[1].update_status, "up_to_date");
        assert_eq!(rep.drivers[1].status, "check");
    }
}
