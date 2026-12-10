use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use chrono::Local;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::backup_manager::{
    create_backup_snapshot, list_backup_snapshots, mark_snapshot_reverted,
};
use crate::i18n::{tr_en, tr_en_string};
use crate::win_helpers::{
    is_windows_admin, run_hidden_command, run_hidden_output, shell_execute_elevated,
};

#[derive(Debug, Clone, Serialize)]
pub struct StartupEntry {
    pub item_id: String,
    pub name: String,
    pub kind: String, // "hkcu_run" | "hklm_run" | "hklm_run32" | "startup_folder" | "scheduled_task"
    pub source_label: String,
    pub command: String,
    pub task_path: String, // only for scheduled_task (e.g. "\GoogleSystem\GoogleUpdater\...")
    pub enabled: bool,
    pub impact: String, // "high" | "medium" | "low"
    pub impact_label: String,
    pub estimated_boot_ms: u32,
    pub protected: bool,
    pub requires_admin: bool,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BootTimeEstimate {
    pub bios_post_ms: Option<u64>,
    pub base_windows_ms: u64,
    pub before_total_ms: u64,
    pub after_total_ms: u64,
    pub saved_ms: u64,
    pub potential_extra_ms: u64,
    pub active_apps_ms: u64,
    pub saved_pct: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct StartupManagerReport {
    pub ok: bool,
    pub scanned_at: String,
    pub is_admin: bool,
    pub total_count: usize,
    pub enabled_count: usize,
    pub disabled_count: usize,
    pub high_impact_count: usize,
    pub startup_count: usize,
    pub task_count: usize,
    pub boot_estimate: BootTimeEstimate,
    pub items: Vec<StartupEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StartupToggleResult {
    pub ok: bool,
    pub item_id: String,
    pub enabled: bool,
    pub message: String,
    pub snapshot_id: String,
}

const APPROVED_ENABLED_BYTES: [u8; 12] = [0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const APPROVED_DISABLED_BYTES: [u8; 12] = [0x03, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

fn is_approved_enabled(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return true;
    }
    // Windows StartupApproved: even first byte (0x02, 0x06, 0x00) = Enabled; odd (0x03, 0x07) = Disabled
    (bytes[0] & 1) == 0
}

fn is_protected_entry(name: &str, command: &str, task_path: &str) -> bool {
    let hay = format!("{} {} {}", name, command, task_path).to_ascii_lowercase();
    let cmd_low = command.to_ascii_lowercase();
    let tp_low = task_path.to_ascii_lowercase();

    // 1. Core Windows Task Scheduler namespaces
    if tp_low.starts_with(r"\microsoft\windows\")
        || tp_low.starts_with(r"\microsoft\windows defender\")
        || tp_low.starts_with(r"\microsoft\xblgamesave\")
    {
        return true;
    }

    // 2. Any binary living inside Windows OS directories or DriverStore
    let windows_system_paths = [
        r"\windows\system32\",
        r"\windows\syswow64\",
        r"\windows\explorer.exe",
        r"\windows\systemapps\",
        r"%windir%\",
        r"%systemroot%\",
        r"\driverstore\",
    ];
    if windows_system_paths.iter().any(|p| cmd_low.contains(p)) {
        return true;
    }

    // 3. Critical Windows shell, security, antivirus, anti-cheat, core audio/GPU/input drivers
    let protected_tokens = [
        // Windows Security & OS Shell
        "securityhealth",
        "windefend",
        "windowsdefender",
        "msascuil",
        "windows security",
        "createexplorershell",
        "explorer.exe",
        "ctfmon",
        "user_feed_synchronization",
        "msfeedssync",
        "taskhostw",
        "sihost",
        "dwm.exe",
        "rundll32",
        "svchost",
        // Antivirus & Endpoint Security
        "eset",
        "kaspersky",
        "bitdefender",
        "malwarebytes",
        "avast",
        "avgsvc",
        "norton",
        "mcafee",
        "sophos",
        "crowdstrike",
        "sentinelone",
        // Anti-Cheat Drivers
        "vgtray",
        "vgc.exe",
        "easyanticheat",
        "battleye",
        "faceit",
        // Core Audio, GPU, Chipset & Input Drivers
        "rtkauduservice",
        "realtek",
        "nahimic",
        "wavessvc",
        "dolby",
        "nvbackend",
        "nvcontainer",
        "igfx",
        "igcctray",
        "amdrsserv",
        "synaptics",
        "etdctrl",
        // Core Optimizer itself (managed cleanly from App Settings)
        "coreoptimizer",
    ];
    protected_tokens.iter().any(|tok| hay.contains(tok))
}

fn classify_entry(
    name: &str,
    command: &str,
    kind: &str,
    protected: bool,
) -> (&'static str, String, String) {
    if protected {
        return (
            "low",
            tr_en("Korumalı", "Protected").into(),
            tr_en(
                "Kritik sistem/güvenlik bileşeni — yanlışlıkla kapatılmaya karşı korumalıdır.",
                "Critical system/security component — protected against accidental disabling.",
            )
            .into(),
        );
    }

    let hay = format!("{} {}", name, command).to_ascii_lowercase();
    let high_patterns: &[(&str, &str, &str)] = &[
        (
            "discord",
            "Açılışta ağır Electron/Chromium yükler — yalnızca ihtiyacınız olduğunda açabilirsiniz.",
            "Loads heavy Electron/Chromium at boot — safe to launch manually when needed.",
        ),
        (
            "steam",
            "Oyun istemcisi açılışta arka plan servisleri ve tarayıcı başlatır.",
            "Game client spawns background services and browser helpers at boot.",
        ),
        (
            "epicgames",
            "Epic Games başlatıcısı açılışta RAM ve ağ kullanır.",
            "Epic Games Launcher consumes RAM & network on startup.",
        ),
        (
            "teams",
            "Microsoft Teams açılışta yüksek RAM kullanır.",
            "Microsoft Teams consumes heavy RAM at Windows login.",
        ),
        (
            "onedrive",
            "Bulut senkronizasyonu kullanmıyorsanız açılıştan güvenle kaldırabilirsiniz.",
            "Safe to disable if you do not actively sync OneDrive on startup.",
        ),
        (
            "spotify",
            "Müzik uygulaması açılışta WebView/Electron süreci başlatır.",
            "Music app launches background Electron processes at login.",
        ),
        (
            "chrome",
            "Tarayıcı arka plan ön yükleyicisi açılışı yavaşlatabilir.",
            "Browser background pre-loader can slow down Windows startup.",
        ),
        (
            "msedge",
            "Edge arka plan başlatıcısı / güncelleyicisi oturum açılışında RAM tüketir.",
            "Edge background pre-loader/updater consumes RAM at login.",
        ),
        (
            "adobe",
            "Adobe Creative Cloud ve güncelleyici arka plan süreçleri açılışta yük oluşturur.",
            "Adobe Creative Cloud & updater background helpers add boot overhead.",
        ),
        (
            "overwolf",
            "Oyun içi yer paylaşımı uygulaması açılışta ek RAM/CPU tüketir.",
            "In-game overlay consumes extra RAM/CPU from login.",
        ),
        (
            "razer",
            "Çevre birimi yazılımı açılışta birden fazla servis başlatır.",
            "Peripheral suite starts multiple background services on boot.",
        ),
        (
            "armoury",
            "Anakart/OEM yardımcı yazılımı açılışta yüksek bellek kullanabilir.",
            "OEM utility suite can use noticeable memory at boot.",
        ),
        (
            "icue",
            "RGB/çevre birimi yazılımı açılışta arka plan yükü ekler.",
            "RGB/peripheral software adds background startup load.",
        ),
        (
            "lghub",
            "Logitech G HUB açılışta yüksek RAM kullanabilir.",
            "Logitech G HUB can add startup memory overhead.",
        ),
    ];

    for (pat, tr_h, en_h) in high_patterns {
        if hay.contains(pat) {
            return (
                "high",
                tr_en("Yüksek Etki", "High Impact").into(),
                tr_en(tr_h, en_h).into(),
            );
        }
    }

    if kind == "scheduled_task"
        || hay.contains("update")
        || hay.contains("helper")
        || hay.contains("tray")
    {
        return (
            "medium",
            tr_en("Orta Etki", "Medium Impact").into(),
            if kind == "scheduled_task" {
                tr_en(
                    "Üçüncü parti arka plan güncelleyici / zamanlanmış görev — gerekmezse güvenle durdurulabilir.",
                    "Third-party background updater / scheduled task — safe to disable if unused.",
                )
                .into()
            } else {
                tr_en(
                    "Arka plan güncelleyici veya sistem tepsisi yardımcısı — açılışı hızlandırmak için kapatılabilir.",
                    "Background updater or tray helper — can be disabled to speed up boot.",
                )
                .into()
            },
        );
    }

    (
        "low",
        tr_en("Düşük Etki", "Low Impact").into(),
        tr_en(
            "Standart başlangıç kaydı — tek tıkla kapatıp Yedek & Geri Al'dan döndürebilirsiniz.",
            "Standard startup entry — toggle off and revert anytime from Backup & Undo.",
        )
        .into(),
    )
}

fn estimate_entry_boot_ms(
    name: &str,
    command: &str,
    kind: &str,
    impact: &str,
    protected: bool,
) -> u32 {
    if protected {
        return 0;
    }
    let hay = format!("{} {}", name, command).to_ascii_lowercase();
    let weighted: &[(&str, u32)] = &[
        ("discord", 1900),
        ("teams", 2100),
        ("adobe", 1800),
        ("overwolf", 1700),
        ("icue", 1700),
        ("armourysocket", 1500),
        ("armoury", 1400),
        ("razer", 1500),
        ("lghub", 1450),
        ("steelseries", 1350),
        ("steam", 1450),
        ("epicgames", 1400),
        ("onedrive", 1150),
        ("spotify", 1150),
        ("chrome", 1050),
        ("msedge", 1000),
        ("opera", 900),
        ("noisecancel", 850),
        ("acpower", 750),
        ("p508", 650),
        ("googleupdater", 600),
    ];
    for (pat, ms) in weighted {
        if hay.contains(pat) {
            return *ms;
        }
    }
    match (impact, kind) {
        ("high", _) => 1300,
        ("medium", "scheduled_task") => 550,
        ("medium", _) => 650,
        (_, "scheduled_task") => 300,
        _ => 250,
    }
}

#[cfg(windows)]
fn read_bios_post_time_ms() -> Option<u64> {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    let key = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Power")
        .ok()?;
    let ms: u32 = key.get_value("FwPOSTTime").ok()?;
    if (500..=120_000).contains(&ms) {
        Some(u64::from(ms))
    } else {
        None
    }
}

#[cfg(not(windows))]
fn read_bios_post_time_ms() -> Option<u64> {
    None
}

fn compute_boot_estimate(items: &[StartupEntry], bios_post_ms: Option<u64>) -> BootTimeEstimate {
    const BASE_WINDOWS_MS: u64 = 6_500;
    let mut all_apps_ms = 0u64;
    let mut active_apps_ms = 0u64;
    let mut potential_extra_ms = 0u64;

    for it in items {
        if it.protected || it.estimated_boot_ms == 0 {
            continue;
        }
        let ms = u64::from(it.estimated_boot_ms);
        all_apps_ms += ms;
        if it.enabled {
            active_apps_ms += ms;
            if it.impact == "high" {
                potential_extra_ms += ms;
            }
        }
    }

    let base_plus_bios = BASE_WINDOWS_MS + bios_post_ms.unwrap_or(0);
    let before_total_ms = base_plus_bios + all_apps_ms;
    let after_total_ms = base_plus_bios + active_apps_ms;
    let saved_ms = before_total_ms.saturating_sub(after_total_ms);
    let saved_pct = (saved_ms * 100 + before_total_ms / 2)
        .checked_div(before_total_ms)
        .unwrap_or(0) as u32;

    BootTimeEstimate {
        bios_post_ms,
        base_windows_ms: BASE_WINDOWS_MS,
        before_total_ms,
        after_total_ms,
        saved_ms,
        potential_extra_ms,
        active_apps_ms,
        saved_pct,
    }
}

fn make_item_id(kind: &str, key: &str) -> String {
    let mut slug = String::with_capacity(kind.len() + key.len() + 2);
    slug.push_str(kind);
    slug.push(':');
    for ch in key.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.' | '\\' | ' ') {
            slug.push(ch);
        } else {
            slug.push('_');
        }
    }
    slug
}

#[cfg(windows)]
fn read_approved_map(is_hklm: bool, subkey: &str) -> std::collections::HashMap<String, bool> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let mut map = std::collections::HashMap::new();
    let root = if is_hklm {
        HKEY_LOCAL_MACHINE
    } else {
        HKEY_CURRENT_USER
    };
    if let Ok(key) = RegKey::predef(root).open_subkey(subkey) {
        for (name, val) in key.enum_values().flatten() {
            map.insert(name.to_ascii_lowercase(), is_approved_enabled(&val.bytes));
        }
    }
    map
}

#[cfg(windows)]
fn scan_registry_startup_entries(is_admin: bool) -> Vec<StartupEntry> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let mut out = Vec::new();
    let specs: &[(&str, bool, &str, &str, &str)] = &[
        (
            "hkcu_run",
            false,
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            "HKCU Run",
        ),
        (
            "hklm_run",
            true,
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            "HKLM Run",
        ),
        (
            "hklm_run32",
            true,
            r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
            "HKLM Run32",
        ),
    ];

    for (kind, is_hklm, run_path, approved_path, source_label) in specs {
        let approved = read_approved_map(*is_hklm, approved_path);
        let root = if *is_hklm {
            HKEY_LOCAL_MACHINE
        } else {
            HKEY_CURRENT_USER
        };
        let Ok(key) = RegKey::predef(root).open_subkey(run_path) else {
            continue;
        };
        for (name, val) in key.enum_values().flatten() {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let cmd = val.to_string();
            let enabled = approved
                .get(&trimmed.to_ascii_lowercase())
                .copied()
                .unwrap_or(true);
            let protected = is_protected_entry(trimmed, &cmd, "");
            let (impact, impact_label, hint) = classify_entry(trimmed, &cmd, kind, protected);
            let estimated_boot_ms = estimate_entry_boot_ms(trimmed, &cmd, kind, impact, protected);
            out.push(StartupEntry {
                item_id: make_item_id(kind, trimmed),
                name: trimmed.to_string(),
                kind: (*kind).to_string(),
                source_label: (*source_label).to_string(),
                command: cmd,
                task_path: String::new(),
                enabled,
                impact: impact.to_string(),
                impact_label,
                estimated_boot_ms,
                protected,
                requires_admin: *is_hklm && !is_admin,
                hint,
            });
        }
    }
    out
}

#[cfg(not(windows))]
fn scan_registry_startup_entries(_is_admin: bool) -> Vec<StartupEntry> {
    Vec::new()
}

fn scan_startup_folder_entries() -> Vec<StartupEntry> {
    let mut out = Vec::new();
    let Ok(appdata) = std::env::var("APPDATA") else {
        return out;
    };
    let dir = PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("Startup");
    if !dir.is_dir() {
        return out;
    }

    #[cfg(windows)]
    let approved = read_approved_map(
        false,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
    );
    #[cfg(not(windows))]
    let approved: std::collections::HashMap<String, bool> = std::collections::HashMap::new();

    if let Ok(rd) = fs::read_dir(&dir) {
        for ent in rd.flatten() {
            let fname = ent.file_name().to_string_lossy().to_string();
            let low = fname.to_ascii_lowercase();
            if low == "desktop.ini" || fname.starts_with('.') {
                continue;
            }
            if !ent.file_type().map(|t| t.is_file()).unwrap_or(false) {
                continue;
            }
            let full_path = ent.path().to_string_lossy().to_string();
            let enabled = approved.get(&low).copied().unwrap_or(true);
            let protected = is_protected_entry(&fname, &full_path, "");
            let (impact, impact_label, hint) =
                classify_entry(&fname, &full_path, "startup_folder", protected);
            let estimated_boot_ms =
                estimate_entry_boot_ms(&fname, &full_path, "startup_folder", impact, protected);
            out.push(StartupEntry {
                item_id: make_item_id("startup_folder", &fname),
                name: fname,
                kind: "startup_folder".into(),
                source_label: tr_en("Başlangıç Klasörü", "Startup Folder").into(),
                command: full_path,
                task_path: String::new(),
                enabled,
                impact: impact.to_string(),
                impact_label,
                estimated_boot_ms,
                protected,
                requires_admin: false,
                hint,
            });
        }
    }
    out
}

fn default_true() -> bool {
    true
}

fn is_scheduled_task_enabled(state_str: &str, settings_enabled: bool) -> bool {
    let st = state_str.trim().to_ascii_lowercase();
    settings_enabled && st != "disabled" && st != "1"
}

fn split_task_path(full_tn: &str) -> (String, String) {
    let normalized = if full_tn.starts_with('\\') {
        full_tn.to_string()
    } else {
        format!("\\{full_tn}")
    };
    if let Some(idx) = normalized.rfind('\\') {
        let dir = &normalized[..=idx];
        let name = &normalized[idx + 1..];
        (dir.to_string(), name.to_string())
    } else {
        ("\\".to_string(), normalized)
    }
}

#[derive(Deserialize)]
struct PsScheduledTaskRow {
    #[serde(rename = "TaskName", default)]
    task_name: String,
    #[serde(rename = "TaskPath", default)]
    task_path: String,
    #[serde(rename = "State", default)]
    state: Value,
    #[serde(rename = "Enabled", default = "default_true")]
    enabled: bool,
    #[serde(rename = "Execute", default)]
    execute: String,
}

fn scan_scheduled_tasks(is_admin: bool) -> Vec<StartupEntry> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let ps = r#"[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $OutputEncoding=[System.Text.Encoding]::UTF8;
$tasks = Get-ScheduledTask -ErrorAction SilentlyContinue | Where-Object {
  $_.TaskPath -notlike '\Microsoft\Windows\*' -and
  $_.TaskPath -notlike '\Microsoft\Windows Defender\*' -and
  $_.TaskPath -notlike '\Microsoft\XblGameSave\*' -and
  $_.TaskPath -notlike '\Microsoft\Office\Office ClickToRun*'
} | Select-Object -First 80 | ForEach-Object {
  $act = $_.Actions | Select-Object -First 1
  $exe = if ($act -and $act.Execute) { "$($act.Execute) $($act.Arguments)".Trim() } else { '' }
  $en = $true
  try { if ($null -ne $_.Settings -and $null -ne $_.Settings.Enabled) { $en = [bool]$_.Settings.Enabled } } catch {}
  [PSCustomObject]@{
    TaskName = $_.TaskName
    TaskPath = $_.TaskPath
    State = "$($_.State)"
    Enabled = $en
    Execute = $exe
  }
}
if ($tasks) { $tasks | ConvertTo-Json -Compress -Depth 2 } else { '[]' }"#;

    let (ok, stdout, _) = run_hidden_output(
        &[
            "powershell",
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            ps,
        ],
        10.0,
    );
    if !ok || stdout.trim().is_empty() {
        return Vec::new();
    }

    let trimmed = stdout.trim();
    let rows: Vec<PsScheduledTaskRow> = if trimmed.starts_with('[') {
        serde_json::from_str(trimmed).unwrap_or_default()
    } else if trimmed.starts_with('{') {
        serde_json::from_str::<PsScheduledTaskRow>(trimmed)
            .map(|r| vec![r])
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for r in rows {
        let name = r.task_name.trim().to_string();
        if name.is_empty() {
            continue;
        }
        let path_prefix = if r.task_path.ends_with('\\') {
            r.task_path.clone()
        } else {
            format!("{}\\", r.task_path)
        };
        let full_tn = format!("{path_prefix}{name}");
        if !seen.insert(full_tn.to_ascii_lowercase()) {
            continue;
        }
        let st_str = match &r.state {
            Value::String(s) => s.to_ascii_lowercase(),
            Value::Number(n) => n.to_string(),
            _ => String::new(),
        };
        // Check both Settings.Enabled and State: a task disabled while currently Running
        // keeps State="Running" until stopped, while Settings.Enabled is already False.
        let enabled = is_scheduled_task_enabled(&st_str, r.enabled);
        let protected = is_protected_entry(&name, &r.execute, &full_tn);
        let (impact, impact_label, hint) =
            classify_entry(&name, &r.execute, "scheduled_task", protected);
        let estimated_boot_ms =
            estimate_entry_boot_ms(&name, &r.execute, "scheduled_task", impact, protected);
        out.push(StartupEntry {
            item_id: make_item_id("scheduled_task", &full_tn),
            name,
            kind: "scheduled_task".into(),
            source_label: tr_en("Zamanlanmış Görev", "Scheduled Task").into(),
            command: if r.execute.is_empty() {
                full_tn.clone()
            } else {
                r.execute
            },
            task_path: full_tn,
            enabled,
            impact: impact.to_string(),
            impact_label,
            estimated_boot_ms,
            protected,
            requires_admin: !is_admin,
            hint,
        });
    }
    out
}

pub fn scan_startup_manager() -> StartupManagerReport {
    let is_admin = is_windows_admin();
    let reg_h = thread::spawn(move || scan_registry_startup_entries(is_admin));
    let dir_h = thread::spawn(scan_startup_folder_entries);
    let task_h = thread::spawn(move || scan_scheduled_tasks(is_admin));

    let mut items = Vec::new();
    items.extend(reg_h.join().unwrap_or_default());
    items.extend(dir_h.join().unwrap_or_default());
    let startup_count = items.len();
    let tasks = task_h.join().unwrap_or_default();
    let task_count = tasks.len();
    items.extend(tasks);

    // Sort: enabled first, then high impact -> medium -> low, then non-protected before protected, then name
    let rank_impact = |s: &str| match s {
        "high" => 0u8,
        "medium" => 1u8,
        _ => 2u8,
    };
    items.sort_by(|a, b| {
        b.enabled
            .cmp(&a.enabled)
            .then_with(|| a.protected.cmp(&b.protected))
            .then_with(|| rank_impact(&a.impact).cmp(&rank_impact(&b.impact)))
            .then_with(|| {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
            })
    });

    let total_count = items.len();
    let enabled_count = items.iter().filter(|i| i.enabled).count();
    let disabled_count = total_count.saturating_sub(enabled_count);
    let high_impact_count = items
        .iter()
        .filter(|i| i.enabled && !i.protected && i.impact == "high")
        .count();
    let boot_estimate = compute_boot_estimate(&items, read_bios_post_time_ms());

    StartupManagerReport {
        ok: true,
        scanned_at: Local::now().format("%H:%M:%S").to_string(),
        is_admin,
        total_count,
        enabled_count,
        disabled_count,
        high_impact_count,
        startup_count,
        task_count,
        boot_estimate,
        items,
    }
}

#[cfg(windows)]
fn apply_startup_approved(kind: &str, name: &str, enable: bool) -> (bool, String) {
    use winreg::RegKey;
    use winreg::RegValue;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RegType};

    let (is_hklm, approved_path) = match kind {
        "hkcu_run" => (
            false,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        ),
        "hklm_run" => (
            true,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        ),
        "hklm_run32" => (
            true,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
        ),
        "startup_folder" => (
            false,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
        ),
        _ => {
            return (
                false,
                tr_en("Bilinmeyen başlangıç türü.", "Unknown startup entry kind.").into(),
            );
        }
    };

    let bytes = if enable {
        APPROVED_ENABLED_BYTES.to_vec()
    } else {
        APPROVED_DISABLED_BYTES.to_vec()
    };

    if !is_hklm || is_windows_admin() {
        let root = if is_hklm {
            HKEY_LOCAL_MACHINE
        } else {
            HKEY_CURRENT_USER
        };
        match RegKey::predef(root).create_subkey(approved_path) {
            Ok((key, _)) => {
                let rv = RegValue {
                    bytes,
                    vtype: RegType::REG_BINARY,
                };
                match key.set_raw_value(name, &rv) {
                    Ok(()) => return (true, String::new()),
                    Err(e) => return (false, e.to_string()),
                }
            }
            Err(e) => return (false, e.to_string()),
        }
    }

    // HKLM without admin: use UAC elevated reg.exe add
    let hex_val = if enable {
        "020000000000000000000000"
    } else {
        "030000000000000000000000"
    };
    let safe_name = name.replace('"', "");
    let args =
        format!("add \"HKLM\\{approved_path}\" /v \"{safe_name}\" /t REG_BINARY /d {hex_val} /f");
    if !shell_execute_elevated("reg.exe", &args, 0) {
        return (
            false,
            tr_en(
                "Sistem geneli (HKLM) başlangıç ayarı için yönetici (UAC) onayı iptal edildi.",
                "Administrator (UAC) approval was cancelled for system-wide (HKLM) startup change.",
            )
            .into(),
        );
    }
    for _ in 0..10 {
        thread::sleep(Duration::from_millis(250));
        let map = read_approved_map(true, approved_path);
        if map.get(&name.to_ascii_lowercase()).copied() == Some(enable) {
            return (true, String::new());
        }
    }
    (
        false,
        tr_en(
            "HKLM başlangıç değişikliği doğrulanamadı — UAC onayı reddedilmiş olabilir.",
            "Could not verify HKLM startup change — UAC prompt may have been declined.",
        )
        .into(),
    )
}

#[cfg(not(windows))]
fn apply_startup_approved(_kind: &str, _name: &str, _enable: bool) -> (bool, String) {
    (false, "Windows only.".into())
}

fn query_scheduled_task_enabled(task_path: &str) -> Option<bool> {
    if !cfg!(windows) {
        return None;
    }
    let (dir_path, task_name) = split_task_path(task_path);
    if task_name.is_empty() {
        return None;
    }
    let dir_esc = dir_path.replace('\'', "''");
    let name_esc = task_name.replace('\'', "''");
    let ps = format!(
        "$t = Get-ScheduledTask -TaskPath '{dir_esc}' -TaskName '{name_esc}' -ErrorAction SilentlyContinue; \
         if ($t) {{ $en = [bool]$t.Settings.Enabled; $st = \"$($t.State)\"; Write-Output \"$en|$st\" }}"
    );
    let (ok, stdout, _) = run_hidden_output(
        &[
            "powershell",
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &ps,
        ],
        6.0,
    );
    if !ok {
        return None;
    }
    let line = stdout.trim();
    let (en_part, st_part) = line.split_once('|')?;
    let settings_enabled = en_part.trim().eq_ignore_ascii_case("true");
    Some(is_scheduled_task_enabled(st_part, settings_enabled))
}

fn apply_scheduled_task_state(task_path: &str, enable: bool) -> (bool, String) {
    if !cfg!(windows) {
        return (
            false,
            tr_en("Yalnızca Windows desteklenir.", "Windows only.").into(),
        );
    }
    if task_path.is_empty()
        || !task_path.starts_with('\\')
        || task_path.contains('"')
        || task_path.contains('\n')
        || task_path.contains('\r')
        || task_path.contains('`')
        || task_path
            .to_ascii_lowercase()
            .starts_with(r"\microsoft\windows\")
    {
        return (
            false,
            tr_en(
                "Bu zamanlanmış görev güvenlik nedeniyle değiştirilemez.",
                "This scheduled task is protected and cannot be modified.",
            )
            .into(),
        );
    }

    let flag = if enable { "/ENABLE" } else { "/DISABLE" };
    let (ok, _, err) = run_hidden_command(&["schtasks", "/Change", "/TN", task_path, flag], 8.0);
    if ok {
        if !enable {
            let _ = run_hidden_command(&["schtasks", "/End", "/TN", task_path], 5.0);
        }
        return (true, String::new());
    }

    // Retry with UAC elevation using native Task Scheduler v2 PowerShell cmdlets
    // (handles modern GroupId/Highest/Running tasks cleanly where schtasks.exe can fail),
    // with schtasks.exe fallback inside the same elevated run.
    let (dir_path, task_name) = split_task_path(task_path);
    let dir_esc = dir_path.replace('\'', "''");
    let name_esc = task_name.replace('\'', "''");
    let full_esc = task_path.replace('\'', "''");
    let ps_cmd = if enable {
        format!(
            "try {{ Enable-ScheduledTask -TaskPath '{dir_esc}' -TaskName '{name_esc}' -ErrorAction Stop | Out-Null }} \
             catch {{ & schtasks.exe /Change /TN '{full_esc}' /ENABLE | Out-Null }}"
        )
    } else {
        format!(
            "try {{ Disable-ScheduledTask -TaskPath '{dir_esc}' -TaskName '{name_esc}' -ErrorAction Stop | Out-Null }} \
             catch {{ & schtasks.exe /Change /TN '{full_esc}' /DISABLE | Out-Null }}; \
             Stop-ScheduledTask -TaskPath '{dir_esc}' -TaskName '{name_esc}' -ErrorAction SilentlyContinue"
        )
    };
    let ps_args =
        format!("-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -Command \"{ps_cmd}\"");
    if !shell_execute_elevated("powershell.exe", &ps_args, 0) {
        return (
            false,
            if err.trim().is_empty() {
                tr_en(
                    "Zamanlanmış görev için yönetici (UAC) onayı iptal edildi.",
                    "Administrator (UAC) approval was cancelled for scheduled task.",
                )
                .into()
            } else {
                err
            },
        );
    }

    // Poll until Windows Task Scheduler actually reflects the requested state (up to ~6s)
    for _ in 0..15 {
        thread::sleep(Duration::from_millis(400));
        if query_scheduled_task_enabled(task_path) == Some(enable) {
            return (true, String::new());
        }
    }

    (
        false,
        tr_en(
            "Zamanlanmış görev durumu doğrulanamadı — UAC onayı iptal edilmiş veya Windows bu görevi kilitlemiş olabilir.",
            "Could not verify scheduled task state — UAC prompt may have been cancelled or Windows protected this task.",
        )
        .into(),
    )
}

pub fn toggle_startup_entry(item_id: &str, enable: bool) -> StartupToggleResult {
    let fail = |msg: String| StartupToggleResult {
        ok: false,
        item_id: item_id.to_string(),
        enabled: !enable,
        message: msg,
        snapshot_id: String::new(),
    };

    if item_id.trim().is_empty() {
        return fail(tr_en("Geçersiz başlangıç kimliği.", "Invalid startup item ID.").into());
    }

    let report = scan_startup_manager();
    let Some(entry) = report.items.into_iter().find(|i| i.item_id == item_id) else {
        return fail(
            tr_en(
                "Başlangıç öğesi bulunamadı (zaten kaldırılmış olabilir).",
                "Startup entry not found (may have already been removed).",
            )
            .into(),
        );
    };

    if entry.protected {
        return fail(
            tr_en(
                "Bu öğe sistem/güvenlik koruması altında olduğu için değiştirilemez.",
                "This item is protected for system/security safety and cannot be modified.",
            )
            .into(),
        );
    }

    if entry.enabled == enable {
        return StartupToggleResult {
            ok: true,
            item_id: entry.item_id,
            enabled: enable,
            message: tr_en(
                "Öğe zaten istenen durumda.",
                "Entry is already in the requested state.",
            )
            .into(),
            snapshot_id: String::new(),
        };
    }

    let (ok, err) = if entry.kind == "scheduled_task" {
        apply_scheduled_task_state(&entry.task_path, enable)
    } else {
        apply_startup_approved(&entry.kind, &entry.name, enable)
    };
    if !ok {
        return fail(err);
    }

    let mut snapshot_id = String::new();
    if !enable {
        let mut before_state = Map::new();
        before_state.insert(
            "startup_entry_backup".into(),
            json!({
                "item_id": entry.item_id,
                "kind": entry.kind,
                "name": entry.name,
                "task_path": entry.task_path,
                "was_enabled": true,
            }),
        );
        let snap = create_backup_snapshot(
            &tr_en_string(
                format!("🚀 Başlangıç Kapatıldı: {}", entry.name),
                format!("🚀 Startup Disabled: {}", entry.name),
            ),
            "startup_manager",
            Some(before_state),
            vec![tr_en_string(
                format!(
                    "{} ({}) devre dışı bırakıldı • tek tıkla geri açılabilir",
                    entry.name, entry.source_label
                ),
                format!(
                    "{} ({}) disabled • 1-click reversible",
                    entry.name, entry.source_label
                ),
            )],
        );
        snapshot_id = snap.snapshot_id;
    } else {
        // Mark any active snapshot for this exact startup item as reverted
        for s in list_backup_snapshots() {
            if s.capsule_id == "startup_manager"
                && !s.reverted
                && s.before_state
                    .get("startup_entry_backup")
                    .and_then(|v| v.get("item_id"))
                    .and_then(Value::as_str)
                    == Some(entry.item_id.as_str())
            {
                mark_snapshot_reverted(&s.snapshot_id);
            }
        }
    }

    let msg = if enable {
        tr_en_string(
            format!("{} tekrar etkinleştirildi.", entry.name),
            format!("{} re-enabled.", entry.name),
        )
    } else {
        tr_en_string(
            format!(
                "{} devre dışı bırakıldı (otomatik yedek alındı — tek tıkla geri açabilirsiniz).",
                entry.name
            ),
            format!(
                "{} disabled (auto-snapshot saved — re-enable anytime in 1 click).",
                entry.name
            ),
        )
    };

    StartupToggleResult {
        ok: true,
        item_id: entry.item_id,
        enabled: enable,
        message: msg,
        snapshot_id,
    }
}

pub fn restore_startup_entry_from_backup(backup: &Map<String, Value>) -> (bool, String) {
    let kind = backup.get("kind").and_then(Value::as_str).unwrap_or("");
    let name = backup.get("name").and_then(Value::as_str).unwrap_or("");
    let task_path = backup
        .get("task_path")
        .and_then(Value::as_str)
        .unwrap_or("");
    let was_enabled = backup
        .get("was_enabled")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    if kind == "scheduled_task" {
        apply_scheduled_task_state(task_path, was_enabled)
    } else {
        apply_startup_approved(kind, name, was_enabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_startup_approved_bytes() {
        assert!(is_approved_enabled(&[]));
        assert!(is_approved_enabled(&APPROVED_ENABLED_BYTES));
        assert!(is_approved_enabled(&[0x06, 0, 0, 0]));
        assert!(!is_approved_enabled(&APPROVED_DISABLED_BYTES));
        assert!(!is_approved_enabled(&[0x07, 0, 0, 0]));
    }

    #[test]
    fn protects_critical_security_and_os_entries() {
        assert!(is_protected_entry(
            "SecurityHealth",
            r"C:\Windows\System32\SecurityHealthSystray.exe",
            ""
        ));
        assert!(is_protected_entry(
            "CoreOptimizer",
            r"C:\Apps\CoreOptimizer.exe",
            ""
        ));
        assert!(is_protected_entry(
            "UpdateTask",
            "usoclient.exe",
            r"\Microsoft\Windows\UpdateOrchestrator\Schedule Scan"
        ));
        assert!(is_protected_entry(
            "CreateExplorerShellUnelevatedTask",
            r"C:\Windows\explorer.exe /NoUACCheck",
            r"\CreateExplorerShellUnelevatedTask"
        ));
        assert!(is_protected_entry(
            "EOSv3 Scheduler onLogOn",
            r"C:\Users\u\AppData\Local\ESET\ESETOnlineScanner\ESETOnlineScanner.exe",
            r"\EOSv3 Scheduler onLogOn"
        ));
        assert!(is_protected_entry(
            "NvDriverUpdateCheckDaily",
            r"C:\Program Files\NVIDIA Corporation\NvContainer\nvcontainer.exe",
            r"\NvDriverUpdateCheckDaily"
        ));
        assert!(is_protected_entry(
            "User_Feed_Synchronization",
            r"C:\Windows\system32\msfeedssync.exe sync",
            r"\User_Feed_Synchronization"
        ));
        assert!(!is_protected_entry(
            "Discord",
            r"C:\Users\u\AppData\Local\Discord\Update.exe",
            ""
        ));
        assert!(!is_protected_entry(
            "OneDrive",
            r"C:\Program Files\Microsoft OneDrive\OneDrive.exe /background",
            ""
        ));
    }

    #[test]
    fn classifies_high_impact_boot_apps() {
        let (imp, _, _) = classify_entry("Discord", "Discord.exe", "hkcu_run", false);
        assert_eq!(imp, "high");
        let (imp2, _, _) = classify_entry("Steam", "steam.exe -silent", "hkcu_run", false);
        assert_eq!(imp2, "high");
        let (imp3, _, _) = classify_entry("GoogleUpdater", "updater.exe", "scheduled_task", false);
        assert_eq!(imp3, "medium");
    }

    #[test]
    fn rejects_empty_and_unknown_toggle_targets() {
        let r1 = toggle_startup_entry("", false);
        assert!(!r1.ok);
        let r2 = toggle_startup_entry("hkcu_run:__nonexistent_test_entry_xyz__", false);
        assert!(!r2.ok);
    }

    #[test]
    fn detects_disabled_task_even_while_still_running() {
        assert!(!is_scheduled_task_enabled("Running", false));
        assert!(is_scheduled_task_enabled("Running", true));
        assert!(is_scheduled_task_enabled("Ready", true));
        assert!(!is_scheduled_task_enabled("Disabled", true));
        assert!(!is_scheduled_task_enabled("1", true));
        assert_eq!(
            split_task_path(r"\ASUS\AcPowerNotification"),
            (r"\ASUS\".to_string(), "AcPowerNotification".to_string())
        );
        assert_eq!(
            split_task_path(r"\OneDrive Startup Task"),
            (r"\".to_string(), "OneDrive Startup Task".to_string())
        );
    }

    #[test]
    fn computes_before_and_after_boot_savings_accurately() {
        let mk = |name: &str, enabled: bool, impact: &str, protected: bool, ms: u32| StartupEntry {
            item_id: format!("hkcu_run:{name}"),
            name: name.into(),
            kind: "hkcu_run".into(),
            source_label: "HKCU Run".into(),
            command: name.into(),
            task_path: String::new(),
            enabled,
            impact: impact.into(),
            impact_label: impact.into(),
            estimated_boot_ms: ms,
            protected,
            requires_admin: false,
            hint: String::new(),
        };
        let items = vec![
            mk("Discord", false, "high", false, 1900),
            mk("OneDrive", true, "high", false, 1150),
            mk("SecurityHealth", true, "low", true, 0),
        ];
        let est = compute_boot_estimate(&items, Some(8_500));
        assert_eq!(est.bios_post_ms, Some(8_500));
        assert_eq!(est.before_total_ms, 6_500 + 8_500 + 1900 + 1150);
        assert_eq!(est.after_total_ms, 6_500 + 8_500 + 1150);
        assert_eq!(est.saved_ms, 1900);
        assert_eq!(est.potential_extra_ms, 1150);
        assert!(est.saved_pct >= 10 && est.saved_pct <= 12);
    }
}
