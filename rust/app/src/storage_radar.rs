use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sysinfo::{ProcessesToUpdate, System};
use walkdir::WalkDir;

use crate::i18n::{tr_en, tr_en_string};
use crate::scanner::{DriveInfo, format_bytes, get_available_drives};
use crate::win_helpers::{is_windows_admin, run_hidden_output};

#[derive(Debug, Clone, Serialize)]
pub struct PhysicalDiskHealth {
    pub name: String,
    pub media_type: String,
    pub bus_type: String,
    pub health_status: String,
    pub severity: String, // "ok" | "warn" | "critical"
    pub size_bytes: u64,
    pub size_human: String,
    pub temperature_c: Option<i64>,
    pub wear_pct: Option<i64>,
    pub remaining_life_pct: Option<i64>,
    pub power_on_hours: Option<u64>,
    pub read_errors: Option<u64>,
    pub write_errors: Option<u64>,
    pub smart_note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiskWriterProc {
    pub name: String,
    pub written_bytes: u64,
    pub written_human: String,
    pub read_bytes: u64,
    pub read_human: String,
    pub proc_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct HeavySpaceItem {
    pub item_id: String,
    pub name: String,
    pub category: String,
    pub path: String,
    pub size_bytes: u64,
    pub size_human: String,
    pub reclaimable: bool,
    pub severity: String, // "warn" | "info" | "ok"
    pub status_badge: String,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TreemapNode {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub size_human: String,
    pub pct: f64,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct BreadcrumbItem {
    pub label: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TreemapReport {
    pub ok: bool,
    pub root_path: String,
    pub parent_path: String,
    pub total_scanned_bytes: u64,
    pub total_scanned_human: String,
    pub breadcrumbs: Vec<BreadcrumbItem>,
    pub nodes: Vec<TreemapNode>,
    pub scanned_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StorageRadarReport {
    pub ok: bool,
    pub scanned_at: String,
    pub is_admin: bool,
    pub drives: Vec<DriveInfo>,
    pub physical_disks: Vec<PhysicalDiskHealth>,
    pub top_writers: Vec<DiskWriterProc>,
    pub heavy_items: Vec<HeavySpaceItem>,
    pub total_heavy_bytes: u64,
    pub total_heavy_human: String,
    pub reclaimable_bytes: u64,
    pub reclaimable_human: String,
    pub treemap: TreemapReport,
}

#[derive(Debug, Deserialize)]
struct PsDiskRow {
    name: Option<String>,
    media_type: Option<String>,
    bus_type: Option<String>,
    health_status: Option<String>,
    size: Option<u64>,
    temp: Option<i64>,
    wear: Option<i64>,
    hours: Option<u64>,
    read_err: Option<u64>,
    write_err: Option<u64>,
}

fn decode_media_type(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "3" | "hdd" => "HDD",
        "4" | "ssd" => "SSD",
        "5" | "scm" => "SCM",
        _ => "Disk",
    }
}

fn decode_bus_type(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "17" | "nvme" => "NVMe",
        "11" | "sata" => "SATA",
        "7" | "usb" => "USB",
        "8" | "raid" => "RAID",
        "3" | "ata" => "ATA",
        "10" | "sas" => "SAS",
        _ => "Storage",
    }
}

fn decode_health_status(raw: &str) -> (String, String) {
    match raw.trim().to_ascii_lowercase().as_str() {
        "0" | "healthy" => (tr_en("Sağlıklı", "Healthy").to_string(), "ok".to_string()),
        "1" | "warning" => (tr_en("Uyarı", "Warning").to_string(), "warn".to_string()),
        "2" | "unhealthy" => (
            tr_en("Kritik", "Unhealthy").to_string(),
            "critical".to_string(),
        ),
        _ => (
            tr_en("Bilinmiyor", "Unknown").to_string(),
            "warn".to_string(),
        ),
    }
}

fn read_physical_disks_health(admin: bool) -> Vec<PhysicalDiskHealth> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let ps = r#"[Console]::OutputEncoding=[System.Text.Encoding]::UTF8
$OutputEncoding=[System.Text.Encoding]::UTF8
$ErrorActionPreference='SilentlyContinue'
$disks = Get-CimInstance -Namespace root\Microsoft\Windows\Storage -ClassName MSFT_PhysicalDisk -ErrorAction SilentlyContinue
$out = [System.Collections.Generic.List[object]]::new()
foreach ($d in $disks) {
  $rc = $null
  if ($d.UniqueId) {
    $pd = Get-PhysicalDisk -UniqueId $d.UniqueId -ErrorAction SilentlyContinue
    if ($pd) { $rc = $pd | Get-StorageReliabilityCounter -ErrorAction SilentlyContinue }
  }
  $wearVal = if ($rc -and $null -ne $rc.Wear) { [int]$rc.Wear } elseif ($null -ne $d.Wear) { [int]$d.Wear } else { $null }
  $out.Add([pscustomobject]@{
    name = [string]$d.FriendlyName
    media_type = [string]$d.MediaType
    bus_type = [string]$d.BusType
    health_status = [string]$d.HealthStatus
    size = [uint64]$d.Size
    temp = if ($rc -and $null -ne $rc.Temperature) { [int]$rc.Temperature } else { $null }
    wear = $wearVal
    hours = if ($rc -and $null -ne $rc.PowerOnHours) { [uint64]$rc.PowerOnHours } else { $null }
    read_err = if ($rc -and $null -ne $rc.ReadErrorsTotal) { [uint64]$rc.ReadErrorsTotal } else { $null }
    write_err = if ($rc -and $null -ne $rc.WriteErrorsTotal) { [uint64]$rc.WriteErrorsTotal } else { $null }
  })
}
if ($out.Count -eq 0) { '[]' } else { ConvertTo-Json -InputObject @($out) -Compress -Depth 3 }"#;

    let (ok, stdout, _) = run_hidden_output(
        &[
            "powershell",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            ps,
        ],
        7.0,
    );
    if !ok || stdout.trim().is_empty() {
        return Vec::new();
    }
    let Ok(parsed) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Vec::new();
    };
    let rows = match parsed {
        Value::Array(arr) => arr,
        obj @ Value::Object(_) => vec![obj],
        _ => return Vec::new(),
    };

    rows.into_iter()
        .filter_map(|v| serde_json::from_value::<PsDiskRow>(v).ok())
        .map(|r| {
            let (health_status, mut severity) =
                decode_health_status(r.health_status.as_deref().unwrap_or("0"));
            let wear = r.wear.filter(|w| (0..=100).contains(w));
            let rem = wear.map(|w| (100 - w).clamp(0, 100));
            if wear.is_some_and(|w| w >= 85) {
                severity = "critical".into();
            } else if wear.is_some_and(|w| w >= 65) && severity == "ok" {
                severity = "warn".into();
            }
            if r.temp.is_some_and(|t| t >= 70) && severity == "ok" {
                severity = "warn".into();
            }

            let has_smart = r.temp.is_some() || wear.is_some() || r.hours.is_some();
            let smart_note = if has_smart {
                tr_en(
                    "Canlı S.M.A.R.T. sensör verisi okundu.",
                    "Live S.M.A.R.T. telemetry read.",
                )
                .to_string()
            } else if !admin {
                tr_en(
                    "Windows sağlık durumu doğrulandı • Sıcaklık/TBW sayaçları için Yönetici olarak çalıştırın.",
                    "Windows health verified • Run as Administrator for temperature/wear SMART counters.",
                )
                .to_string()
            } else {
                tr_en(
                    "Windows sağlık durumu doğrulandı (sürücü S.M.A.R.T. sayaçlarını paylaşmadı).",
                    "Windows health verified (controller did not expose SMART counters).",
                )
                .to_string()
            };

            let sz = r.size.unwrap_or(0);
            PhysicalDiskHealth {
                name: r
                    .name
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "Physical Disk".into()),
                media_type: decode_media_type(r.media_type.as_deref().unwrap_or("")).into(),
                bus_type: decode_bus_type(r.bus_type.as_deref().unwrap_or("")).into(),
                health_status,
                severity,
                size_bytes: sz,
                size_human: format_bytes(sz),
                temperature_c: r.temp.filter(|t| (5..=110).contains(t)),
                wear_pct: wear,
                remaining_life_pct: rem,
                power_on_hours: r.hours,
                read_errors: r.read_err,
                write_errors: r.write_err,
                smart_note,
            }
        })
        .collect()
}

pub fn read_top_disk_writers(limit: usize) -> Vec<DiskWriterProc> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);

    let mut grouped: HashMap<String, (u64, u64, usize)> = HashMap::new();
    for proc_info in sys.processes().values() {
        let du = proc_info.disk_usage();
        if du.total_written_bytes == 0 && du.total_read_bytes == 0 {
            continue;
        }
        let name = proc_info.name().to_string_lossy().to_string();
        if name.is_empty() {
            continue;
        }
        let entry = grouped.entry(name).or_insert((0, 0, 0));
        entry.0 = entry.0.saturating_add(du.total_written_bytes);
        entry.1 = entry.1.saturating_add(du.total_read_bytes);
        entry.2 += 1;
    }

    let mut rows: Vec<DiskWriterProc> = grouped
        .into_iter()
        .filter(|(_, (w, _, _))| *w >= 1024 * 1024) // >= 1 MB written
        .map(|(name, (w, r, cnt))| DiskWriterProc {
            name,
            written_bytes: w,
            written_human: format_bytes(w),
            read_bytes: r,
            read_human: format_bytes(r),
            proc_count: cnt,
        })
        .collect();
    rows.sort_by_key(|a| std::cmp::Reverse(a.written_bytes));
    rows.truncate(limit);
    rows
}

fn dir_size_bounded(path: &Path, max_entries: usize, budget: Duration) -> (u64, bool) {
    let start = Instant::now();
    let mut total = 0u64;
    let mut seen = 0usize;
    let mut truncated = false;

    for entry in WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
    {
        seen += 1;
        if entry.file_type().is_file()
            && let Ok(meta) = entry.metadata()
        {
            total = total.saturating_add(meta.len());
        }
        if seen >= max_entries || (seen.is_multiple_of(512) && start.elapsed() >= budget) {
            truncated = true;
            break;
        }
    }
    (total, truncated)
}

pub fn scan_heavy_bloat_targets() -> Vec<HeavySpaceItem> {
    let mut items = Vec::new();

    // 1) DriverStore GPU packages (detect active + superseded old NVIDIA/AMD/Intel packages)
    let ds = Path::new(r"C:\Windows\System32\DriverStore\FileRepository");
    if ds.is_dir()
        && let Ok(rd) = fs::read_dir(ds)
    {
        let mut gpu_pkgs: Vec<(String, PathBuf, u64, std::time::SystemTime)> = Vec::new();
        for ent in rd.flatten() {
            let fname = ent.file_name().to_string_lossy().to_string();
            let low = fname.to_ascii_lowercase();
            let is_gpu_pkg = low.starts_with("nv_disp")
                || low.starts_with("nvlt")
                || low.starts_with("nvdm")
                || low.starts_with("u0")
                || low.starts_with("iigd")
                || low.starts_with("igdlh");
            if !is_gpu_pkg {
                continue;
            }
            let p = ent.path();
            if !p.is_dir() {
                continue;
            }
            let (sz, _) = dir_size_bounded(&p, 25_000, Duration::from_millis(600));
            if sz < 25 * 1024 * 1024 {
                continue;
            }
            let mtime = ent
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            gpu_pkgs.push((fname, p, sz, mtime));
        }
        gpu_pkgs.sort_by_key(|x| std::cmp::Reverse(x.3));
        if gpu_pkgs.len() > 1 {
            let old_total: u64 = gpu_pkgs[1..].iter().map(|x| x.2).sum();
            let old_cnt = gpu_pkgs.len() - 1;
            items.push(HeavySpaceItem {
                item_id: "heavy_driverstore_old".into(),
                name: tr_en_string(
                    format!("Eski GPU Sürücü Kalıntıları ({old_cnt} paket)"),
                    format!("Superseded GPU Driver Packages ({old_cnt} old)"),
                ),
                category: tr_en("Sürücü Deposu", "DriverStore").into(),
                path: ds.to_string_lossy().into(),
                size_bytes: old_total,
                size_human: format_bytes(old_total),
                reclaimable: true,
                severity: "warn".into(),
                status_badge: tr_en("Geri Kazanılabilir", "Reclaimable").into(),
                hint: tr_en(
                    "Aktif sürücü dışında kalan eski paketler — Disk Temizleme (cleanmgr) veya DriverStore Explorer ile güvenle silinebilir.",
                    "Old GPU packages left behind by updates — safely removable via Windows Disk Cleanup or DriverStore Explorer.",
                )
                .into(),
            });
        } else if let Some((fname, p, sz, _)) = gpu_pkgs.first() {
            items.push(HeavySpaceItem {
                item_id: "heavy_driverstore_active".into(),
                name: tr_en(
                    "Aktif GPU Sürücü Paketi (DriverStore)",
                    "Active GPU Driver Package (DriverStore)",
                )
                .into(),
                category: tr_en("Sürücü Deposu", "DriverStore").into(),
                path: p.to_string_lossy().into(),
                size_bytes: *sz,
                size_human: format_bytes(*sz),
                reclaimable: false,
                severity: "ok".into(),
                status_badge: tr_en("Aktif • Eski Kalıntı Yok", "Active • Clean").into(),
                hint: tr_en_string(
                    format!(
                        "Yalnızca aktif paket ({fname}) bulunuyor — eski GPU sürücü birikmesi yok."
                    ),
                    format!(
                        "Only the active package ({fname}) is present — no superseded GPU bloat."
                    ),
                ),
            });
        }
    }

    // 2) C:\NVIDIA and C:\AMD extracted installer directories
    for (id, label_tr, label_en, raw_path) in [
        (
            "heavy_c_nvidia",
            "NVIDIA Eski Kurulum Klasörü (C:\\NVIDIA)",
            "NVIDIA Old Installer Folder (C:\\NVIDIA)",
            r"C:\NVIDIA",
        ),
        (
            "heavy_c_amd",
            "AMD Eski Kurulum Klasörü (C:\\AMD)",
            "AMD Old Installer Folder (C:\\AMD)",
            r"C:\AMD",
        ),
        (
            "heavy_windows_old",
            "Eski Windows Yükseltme Klasörü (Windows.old)",
            "Old Windows Upgrade Folder (Windows.old)",
            r"C:\Windows.old",
        ),
    ] {
        let p = Path::new(raw_path);
        if p.is_dir() {
            let (sz, _) = dir_size_bounded(p, 25_000, Duration::from_millis(700));
            if sz >= 20 * 1024 * 1024 {
                items.push(HeavySpaceItem {
                    item_id: id.into(),
                    name: tr_en(label_tr, label_en).into(),
                    category: tr_en("Kurulum Kalıntısı", "Installer Leftover").into(),
                    path: raw_path.into(),
                    size_bytes: sz,
                    size_human: format_bytes(sz),
                    reclaimable: true,
                    severity: "warn".into(),
                    status_badge: tr_en("Geri Kazanılabilir", "Reclaimable").into(),
                    hint: tr_en(
                        "Kurulum tamamlandıktan sonra gerekmez; klasörü açıp güvenle temizleyebilirsiniz.",
                        "No longer needed after installation finishes; safe to open and remove.",
                    )
                    .into(),
                });
            }
        }
    }

    // 3) C:\hiberfil.sys (Hibernation file)
    let hiber = Path::new(r"C:\hiberfil.sys");
    if let Ok(meta) = fs::metadata(hiber)
        && meta.len() >= 100 * 1024 * 1024
    {
        items.push(HeavySpaceItem {
            item_id: "heavy_hiberfil".into(),
            name: tr_en(
                "Windows Hazırda Bekletme Dosyası (hiberfil.sys)",
                "Windows Hibernation File (hiberfil.sys)",
            )
            .into(),
            category: tr_en("Sistem Dosyası", "System File").into(),
            path: r"C:\".into(),
            size_bytes: meta.len(),
            size_human: format_bytes(meta.len()),
            reclaimable: true,
            severity: "warn".into(),
            status_badge: tr_en("İsteğe Bağlı Kazanç", "Optional Savings").into(),
            hint: tr_en(
                "Masaüstü PC'de Hazırda Beklet kullanmıyorsanız yönetici CMD'de 'powercfg /h off' ile anında kazanılır.",
                "If you don't use Hibernate on a desktop PC, 'powercfg /h off' in elevated CMD frees this space immediately.",
            )
            .into(),
        });
    }

    // 4) Windows Update Download Cache & Delivery Optimization
    let wu_dl = Path::new(r"C:\Windows\SoftwareDistribution\Download");
    if wu_dl.is_dir() {
        let (sz, _) = dir_size_bounded(wu_dl, 15_000, Duration::from_millis(500));
        if sz >= 50 * 1024 * 1024 {
            items.push(HeavySpaceItem {
                item_id: "heavy_wu_download".into(),
                name: tr_en(
                    "Windows Update İndirme Önbelleği",
                    "Windows Update Download Cache",
                )
                .into(),
                category: "Windows Update".into(),
                path: wu_dl.to_string_lossy().into(),
                size_bytes: sz,
                size_human: format_bytes(sz),
                reclaimable: true,
                severity: "info".into(),
                status_badge: tr_en("Geri Kazanılabilir", "Reclaimable").into(),
                hint: tr_en(
                    "Tamamlanmış güncelleme indirmelerinin önbelleği; Windows Disk Temizleme ile silinebilir.",
                    "Cached Windows Update packages; safely cleared via Windows Disk Cleanup.",
                )
                .into(),
            });
        }
    }

    // 5) NVIDIA Shader Cache (DXCache + GLCache)
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        let nv_root = PathBuf::from(&local_app).join("NVIDIA");
        let mut nv_bytes = 0u64;
        for sub in ["DXCache", "GLCache"] {
            let p = nv_root.join(sub);
            if p.is_dir() {
                let (s, _) = dir_size_bounded(&p, 15_000, Duration::from_millis(400));
                nv_bytes = nv_bytes.saturating_add(s);
            }
        }
        if nv_bytes >= 50 * 1024 * 1024 {
            items.push(HeavySpaceItem {
                item_id: "heavy_nv_shaders".into(),
                name: tr_en(
                    "NVIDIA Shader Önbelleği (DXCache & GLCache)",
                    "NVIDIA Shader Cache (DXCache & GLCache)",
                )
                .into(),
                category: tr_en("GPU Önbelleği", "GPU Cache").into(),
                path: nv_root.to_string_lossy().into(),
                size_bytes: nv_bytes,
                size_human: format_bytes(nv_bytes),
                reclaimable: true,
                severity: "info".into(),
                status_badge: tr_en("Yeniden Oluşur", "Rebuilds Auto").into(),
                hint: tr_en(
                    "Oyun gölgelendirici önbelleği; silinirse oyunlar ilk açılışta taze olarak yeniden derler.",
                    "Compiled game shaders; safely regenerates on next game launch if cleared.",
                )
                .into(),
            });
        }
    }

    // 6) Steam leftover downloading / shadercache folders across C: and D:
    for root in [
        r"C:\Program Files (x86)\Steam\steamapps",
        r"D:\SteamLibrary\steamapps",
        r"D:\Steam\steamapps",
    ] {
        let base = Path::new(root);
        if !base.is_dir() {
            continue;
        }
        for (sub, lbl_tr, lbl_en) in [
            (
                "downloading",
                "Steam Yarım Kalan İndirmeler",
                "Steam Partial Downloads",
            ),
            (
                "shadercache",
                "Steam Shader Önbelleği",
                "Steam Shader Cache",
            ),
        ] {
            let p = base.join(sub);
            if p.is_dir() {
                let (sz, _) = dir_size_bounded(&p, 15_000, Duration::from_millis(500));
                if sz >= 50 * 1024 * 1024 {
                    items.push(HeavySpaceItem {
                        item_id: format!("heavy_steam_{sub}_{}", root[..1].to_ascii_lowercase()),
                        name: tr_en_string(
                            format!("{lbl_tr} ({}:)", &root[..1]),
                            format!("{lbl_en} ({}:)", &root[..1]),
                        ),
                        category: "Steam".into(),
                        path: p.to_string_lossy().into(),
                        size_bytes: sz,
                        size_human: format_bytes(sz),
                        reclaimable: true,
                        severity: "warn".into(),
                        status_badge: tr_en("Geri Kazanılabilir", "Reclaimable").into(),
                        hint: tr_en(
                            "Tamamlanmamış veya eski Steam indirme/shader kalıntıları.",
                            "Leftover Steam partial downloads or shader cache files.",
                        )
                        .into(),
                    });
                }
            }
        }
    }

    items.sort_by_key(|a| std::cmp::Reverse(a.size_bytes));
    items
}

pub fn build_breadcrumbs(path: &Path) -> Vec<BreadcrumbItem> {
    let mut crumbs = Vec::new();
    let mut acc = PathBuf::new();
    for comp in path.components() {
        use std::path::Component;
        match comp {
            Component::Prefix(p) => {
                acc.push(p.as_os_str());
            }
            Component::RootDir => {
                acc.push(comp.as_os_str());
                let lbl = acc.to_string_lossy().trim_end_matches('\\').to_string();
                crumbs.push(BreadcrumbItem {
                    label: if lbl.is_empty() { r"\".into() } else { lbl },
                    path: acc.to_string_lossy().into(),
                });
            }
            Component::Normal(seg) => {
                acc.push(seg);
                crumbs.push(BreadcrumbItem {
                    label: seg.to_string_lossy().into(),
                    path: acc.to_string_lossy().into(),
                });
            }
            _ => {}
        }
    }
    crumbs
}

pub fn scan_treemap_path(raw_path: &str) -> TreemapReport {
    let t0 = Instant::now();
    let normalized = {
        let trimmed = raw_path.trim();
        if trimmed.is_empty() {
            r"C:\".to_string()
        } else if trimmed.len() == 2 && trimmed.ends_with(':') {
            format!(r"{trimmed}\")
        } else {
            trimmed.to_string()
        }
    };
    let root = PathBuf::from(&normalized);
    if !root.is_dir() {
        return TreemapReport {
            ok: false,
            root_path: normalized,
            parent_path: String::new(),
            total_scanned_bytes: 0,
            total_scanned_human: "0 B".into(),
            breadcrumbs: Vec::new(),
            nodes: Vec::new(),
            scanned_ms: t0.elapsed().as_millis() as u64,
        };
    }

    let parent_path = root
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let breadcrumbs = build_breadcrumbs(&root);

    let mut dir_entries = Vec::new();
    let mut direct_files: Vec<(String, PathBuf, u64)> = Vec::new();

    if let Ok(rd) = fs::read_dir(&root) {
        for ent in rd.flatten() {
            let p = ent.path();
            let name = ent.file_name().to_string_lossy().to_string();
            let low = name.to_ascii_lowercase();
            // Skip Windows virtual reparse traps & recycle/system volume info
            if matches!(
                low.as_str(),
                "$recycle.bin" | "system volume information" | "documents and settings"
            ) {
                continue;
            }
            let Ok(ft) = ent.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                dir_entries.push((name, p));
            } else if ft.is_file()
                && let Ok(meta) = ent.metadata()
                && meta.len() >= 1024 * 1024
            {
                direct_files.push((name, p, meta.len()));
            }
        }
    }

    // Parallel folder sizing across up to 6 worker threads with strict per-folder budget
    let worker_count = dir_entries.len().clamp(1, 6);
    let chunk_size = dir_entries.len().div_ceil(worker_count).max(1);
    let mut handles = Vec::new();
    for chunk in dir_entries.chunks(chunk_size) {
        let batch: Vec<(String, PathBuf)> = chunk.to_vec();
        handles.push(thread::spawn(move || {
            let mut out = Vec::with_capacity(batch.len());
            for (name, p) in batch {
                let (sz, trunc) = dir_size_bounded(&p, 90_000, Duration::from_millis(1600));
                if sz > 0 {
                    out.push((name, p, true, sz, trunc));
                }
            }
            out
        }));
    }

    let mut raw_nodes: Vec<(String, PathBuf, bool, u64, bool)> = Vec::new();
    for h in handles {
        if let Ok(part) = h.join() {
            raw_nodes.extend(part);
        }
    }
    for (name, p, sz) in direct_files {
        raw_nodes.push((name, p, false, sz, false));
    }

    raw_nodes.sort_by_key(|a| std::cmp::Reverse(a.3));
    let total_bytes: u64 = raw_nodes.iter().map(|n| n.3).sum();
    raw_nodes.truncate(16);

    let nodes: Vec<TreemapNode> = raw_nodes
        .into_iter()
        .map(|(name, p, is_dir, sz, truncated)| {
            let pct = if total_bytes > 0 {
                ((sz as f64 / total_bytes as f64) * 1000.0).round() / 10.0
            } else {
                0.0
            };
            TreemapNode {
                name,
                path: p.to_string_lossy().into(),
                is_dir,
                size_bytes: sz,
                size_human: format_bytes(sz),
                pct,
                truncated,
            }
        })
        .collect();

    TreemapReport {
        ok: true,
        root_path: root.to_string_lossy().into(),
        parent_path,
        total_scanned_bytes: total_bytes,
        total_scanned_human: format_bytes(total_bytes),
        breadcrumbs,
        nodes,
        scanned_ms: t0.elapsed().as_millis() as u64,
    }
}

pub fn run_storage_radar(treemap_path: &str) -> StorageRadarReport {
    let admin = is_windows_admin();
    let drives = get_available_drives();
    let t_path = treemap_path.to_string();

    let disks_h = thread::spawn(move || read_physical_disks_health(admin));
    let writers_h = thread::spawn(|| read_top_disk_writers(6));
    let heavy_h = thread::spawn(scan_heavy_bloat_targets);
    let tree_h = thread::spawn(move || scan_treemap_path(&t_path));

    let physical_disks = disks_h.join().unwrap_or_default();
    let top_writers = writers_h.join().unwrap_or_default();
    let heavy_items = heavy_h.join().unwrap_or_default();
    let treemap = tree_h.join().unwrap_or_else(|_| TreemapReport {
        ok: false,
        root_path: treemap_path.into(),
        parent_path: String::new(),
        total_scanned_bytes: 0,
        total_scanned_human: "0 B".into(),
        breadcrumbs: Vec::new(),
        nodes: Vec::new(),
        scanned_ms: 0,
    });

    let total_heavy_bytes: u64 = heavy_items.iter().map(|i| i.size_bytes).sum();
    let reclaimable_bytes: u64 = heavy_items
        .iter()
        .filter(|i| i.reclaimable)
        .map(|i| i.size_bytes)
        .sum();

    StorageRadarReport {
        ok: true,
        scanned_at: Local::now().format("%H:%M:%S").to_string(),
        is_admin: admin,
        drives,
        physical_disks,
        top_writers,
        heavy_items,
        total_heavy_bytes,
        total_heavy_human: format_bytes(total_heavy_bytes),
        reclaimable_bytes,
        reclaimable_human: format_bytes(reclaimable_bytes),
        treemap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_storage_bus_and_media_types() {
        assert_eq!(decode_media_type("4"), "SSD");
        assert_eq!(decode_media_type("SSD"), "SSD");
        assert_eq!(decode_media_type("3"), "HDD");
        assert_eq!(decode_bus_type("17"), "NVMe");
        assert_eq!(decode_bus_type("NVMe"), "NVMe");
        assert_eq!(decode_bus_type("11"), "SATA");
    }

    #[test]
    fn builds_windows_breadcrumbs() {
        let crumbs = build_breadcrumbs(Path::new(r"C:\Users\user\Downloads"));
        assert!(crumbs.len() >= 4);
        assert_eq!(crumbs[0].label, "C:");
        assert_eq!(crumbs.last().unwrap().label, "Downloads");
    }
}
