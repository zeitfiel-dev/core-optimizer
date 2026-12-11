//! Geek Uninstaller-style Application Uninstaller & Deep Leftover Cleaner.
//!
//! Features:
//! - Fast native Windows Registry scan (HKLM 64-bit, HKLM WOW6432Node 32-bit, HKCU User)
//!   plus optional Microsoft Store (Appx) listing.
//! - Standard Uninstall: runs the app's official uninstaller (or Remove-AppxPackage), waits
//!   until completion, then immediately scans leftover files, folders, and registry keys.
//! - Force Removal: scans install directory, leftover folders, and registry entries (including
//!   the Uninstall entry), optionally closes processes running from that install folder, and
//!   permanently deletes all selected items (NO Recycle Bin, NO backup clutter).
//! - Strict safety guards prevent accidental deletion of Windows/root directories or critical
//!   registry roots, and lock Force Removal on core OS/driver/runtime components.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use chrono::{DateTime, Local};
use image::{ImageFormat, RgbaImage};
use serde::{Deserialize, Serialize};
use sysinfo::System;
use walkdir::WalkDir;

use crate::i18n::{tr_en, tr_en_string};
use crate::win_helpers::{is_windows_admin, run_hidden_output, shell_execute_elevated};

#[cfg(windows)]
use winreg::RegKey;
#[cfg(windows)]
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY};

// ==================== DATA TYPES ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub size_kb: u64,
    pub size_human: String,
    pub install_date: String,
    pub install_location: String,
    pub uninstall_string: String,
    pub source: String, // "desktop" | "store"
    pub arch: String,   // "64-bit" | "32-bit" | "User" | "Store"
    pub reg_hive: String,
    pub reg_key_path: String,
    pub protected: bool,
    pub protected_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledAppsReport {
    pub ok: bool,
    pub source: String,
    pub is_admin: bool,
    pub desktop_count: usize,
    pub store_count: usize,
    pub total_size_mb: f64,
    pub apps: Vec<InstalledApp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeftoverItem {
    pub kind: String, // "folder" | "file" | "registry"
    pub path: String,
    pub label: String,
    pub size_bytes: u64,
    pub size_human: String,
    pub selected: bool,
    pub confidence: String, // "high" | "medium"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeftoverScanReport {
    pub ok: bool,
    pub app_id: String,
    pub app_name: String,
    pub mode: String, // "post_uninstall" | "force_remove"
    pub still_installed: bool,
    pub install_location: String,
    pub running_processes: Vec<String>,
    pub items: Vec<LeftoverItem>,
    pub total_bytes: u64,
    pub total_human: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UninstallLaunchResult {
    pub ok: bool,
    pub app_id: String,
    pub app_name: String,
    pub exited: bool,
    pub exit_code: Option<i32>,
    pub leftovers: LeftoverScanReport,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurgeLeftoversResult {
    pub ok: bool,
    pub deleted_fs_count: usize,
    pub deleted_reg_count: usize,
    pub killed_procs: usize,
    pub failed_count: usize,
    pub freed_bytes: u64,
    pub freed_human: String,
    pub used_elevation: bool,
    pub errors: Vec<String>,
    pub message: String,
}

// ==================== FORMAT & STRING HELPERS ====================

pub fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "—".to_string();
    }
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

fn format_kb(kb: u64) -> String {
    if kb == 0 {
        return "—".to_string();
    }
    format_bytes(kb.saturating_mul(1024))
}

fn normalize_install_date(raw: &str) -> String {
    let s = raw.trim();
    if s.len() == 8 && s.chars().all(|c| c.is_ascii_digit()) {
        return format!("{}-{}-{}", &s[0..4], &s[4..6], &s[6..8]);
    }
    // Handle YYYY-MM-DD or YYYY/MM/DD
    if s.len() >= 10 {
        let candidate: String = s.chars().take(10).map(|c| if c == '/' { '-' } else { c }).collect();
        let parts: Vec<&str> = candidate.split('-').collect();
        if parts.len() == 3
            && parts[0].len() == 4
            && parts[1].len() == 2
            && parts[2].len() == 2
            && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit()))
        {
            return candidate;
        }
    }
    String::new()
}

fn strip_quotes(s: &str) -> String {
    s.trim().trim_matches('"').trim().to_string()
}

/// Generic / high-risk names that must NEVER be used as standalone leftover match tokens.
const GENERIC_TOKENS: &[&str] = &[
    "microsoft",
    "windows",
    "common",
    "common files",
    "system",
    "system32",
    "syswow64",
    "temp",
    "tmp",
    "cache",
    "caches",
    "drivers",
    "driver",
    "nvidia",
    "nvidia corporation",
    "amd",
    "intel",
    "google",
    "adobe",
    "meta",
    "apple",
    "programs",
    "program files",
    "packages",
    "local",
    "roaming",
    "public",
    "default",
    "users",
    "core",
    "app",
    "apps",
    "software",
    "tools",
    "utils",
    "client",
    "server",
    "update",
    "updater",
    "installer",
    "setup",
    "runtime",
    "redistributable",
    "desktop",
    "documents",
    "downloads",
    "appdata",
    "programdata",
    "start menu",
    "startup",
    "bin",
    "lib",
    "data",
    "config",
    "logs",
    "log",
    "temp",
    "share",
    "shared",
    "games",
    "game",
    "studio",
    "media",
    "audio",
    "video",
    "network",
    "security",
    "service",
    "services",
    "helper",
];

fn is_generic_token(tok: &str) -> bool {
    let low = tok.trim().to_ascii_lowercase();
    if low.len() < 3 {
        return true;
    }
    GENERIC_TOKENS.contains(&low.as_str())
}

/// Clean an app DisplayName into a search-friendly base name (e.g. "7-Zip 24.08 (x64)" -> "7-Zip").
fn clean_app_name(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    // Strip parenthetical architecture/edition tags like (64-bit), (x64), (x86), (en-US)
    while let Some(start) = s.rfind('(') {
        if let Some(end) = s[start..].find(')') {
            let inside = s[start + 1..start + end].to_ascii_lowercase();
            if inside.contains("64")
                || inside.contains("32")
                || inside.contains("x86")
                || inside.contains("x64")
                || inside.contains("arm")
                || inside.contains("user")
                || inside.contains("machine")
                || inside.contains("en-")
                || inside.contains("tr-")
            {
                s.replace_range(start..=start + end, " ");
                continue;
            }
        }
        break;
    }
    // Strip trailing version tokens (e.g., "v1.2.3", "24.08", "2.1.0.4", "2024")
    let mut tokens: Vec<&str> = s.split_whitespace().collect();
    while tokens.len() > 1 {
        let last = tokens.last().copied().unwrap_or("");
        let clean = last.trim_start_matches(['v', 'V', 'r', 'R']);
        let is_ver = !clean.is_empty()
            && clean.chars().next().is_some_and(|c| c.is_ascii_digit())
            && clean
                .chars()
                .all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '_');
        let is_arch = matches!(
            last.to_ascii_lowercase().as_str(),
            "x64" | "x86" | "64-bit" | "32-bit" | "win64" | "win32" | "setup" | "installer"
        );
        if is_ver || is_arch {
            tokens.pop();
        } else {
            break;
        }
    }
    tokens.join(" ").trim().to_string()
}

/// Normalize path for case-insensitive comparison on Windows.
fn norm_win_path(p: &str) -> String {
    p.trim()
        .trim_matches('"')
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

/// Hard safety guard: ensures a filesystem path is an app-specific subfolder, NEVER a root/system directory.
pub fn is_safe_delete_path(raw: &str) -> bool {
    let trimmed = raw.trim().trim_matches('"').trim_end_matches(['\\', '/']);
    if trimmed.len() < 6 {
        return false;
    }
    // Must be an absolute drive path like C:\...
    let bytes = trimmed.as_bytes();
    if !(bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/')) {
        return false;
    }
    let normalized = norm_win_path(trimmed);
    let segments: Vec<&str> = normalized.split('\\').filter(|s| !s.is_empty()).collect();
    // segments[0] is "c:", so need at least 3 segments (e.g. c:\program files\foo or c:\foo\bar)
    // Wait: C:\Games\MyGame -> 3 segments; C:\MyApp -> 2 segments. Let's check exact protected roots carefully!
    if segments.len() < 2 {
        return false;
    }
    // Never touch C:\Windows or anything inside it
    if segments.get(1) == Some(&"windows") {
        return false;
    }
    // Never touch drive root or top-level OS/profile folders themselves
    let blocked_exact: &[&str] = &[
        "program files",
        "program files (x86)",
        "programdata",
        "users",
        "perflogs",
        "recovery",
        "system volume information",
        "$recycle.bin",
        "msocache",
        "intel",
        "amd",
        "nvidia",
    ];
    if segments.len() == 2 && blocked_exact.contains(&segments[1]) {
        return false;
    }
    // Never touch Program Files\Common Files, Program Files\WindowsApps, ProgramData\Microsoft, etc.
    if segments.len() == 3 {
        let s1 = segments[1];
        let s2 = segments[2];
        if (s1 == "program files" || s1 == "program files (x86)")
            && matches!(
                s2,
                "common files"
                    | "windowsapps"
                    | "windows defender"
                    | "windows mail"
                    | "windows media player"
                    | "windows nt"
                    | "windows photo viewer"
                    | "windows portable devices"
                    | "windows security"
                    | "windowspowershell"
                    | "internet explorer"
                    | "microsoft"
                    | "reference assemblies"
                    | "modifiablewindowsapps"
                    | "uninstall information"
            )
        {
            return false;
        }
        if s1 == "programdata"
            && matches!(
                s2,
                "microsoft" | "package cache" | "packages" | "application data" | "desktop" | "documents"
            )
        {
            return false;
        }
        if s1 == "users" {
            // Never delete a user profile root C:\Users\<name>
            return false;
        }
    }
    // Inside C:\Users\<name>\...
    if segments.get(1) == Some(&"users") {
        if segments.len() <= 4 {
            // Never delete C:\Users\<user>\AppData, Desktop, Documents, Downloads, etc.
            return false;
        }
        if segments.len() == 5
            && segments[3] == "appdata"
            && matches!(segments[4], "local" | "locallow" | "roaming")
        {
            return false;
        }
        if segments.len() == 6
            && segments[3] == "appdata"
            && matches!(segments[4], "local" | "locallow" | "roaming")
            && matches!(
                segments[5],
                "microsoft"
                    | "packages"
                    | "temp"
                    | "programs"
                    | "windows"
                    | "connecteddevicesplatform"
                    | "comms"
                    | "publishers"
            )
        {
            return false;
        }
    }
    // Also check live environment roots
    for env_key in ["USERPROFILE", "APPDATA", "LOCALAPPDATA", "PROGRAMDATA", "TEMP", "TMP", "WINDIR"] {
        if let Ok(val) = std::env::var(env_key) {
            let vnorm = norm_win_path(&val);
            if !vnorm.is_empty() && normalized == vnorm {
                return false;
            }
            if env_key == "WINDIR" && !vnorm.is_empty() && normalized.starts_with(&format!("{vnorm}\\")) {
                return false;
            }
        }
    }
    true
}

/// Hard safety guard: ensures a registry key path is strictly under an app-specific subtree.
pub fn is_safe_delete_reg_path(raw: &str) -> bool {
    let trimmed = raw.trim().trim_end_matches('\\');
    let upper = trimmed.to_ascii_uppercase();
    let rest = if let Some(r) = upper.strip_prefix("HKCU\\SOFTWARE\\") {
        r
    } else if let Some(r) = upper.strip_prefix("HKEY_CURRENT_USER\\SOFTWARE\\") {
        r
    } else if let Some(r) = upper.strip_prefix("HKLM\\SOFTWARE\\") {
        r
    } else if let Some(r) = upper.strip_prefix("HKEY_LOCAL_MACHINE\\SOFTWARE\\") {
        r
    } else {
        return false;
    };

    let parts: Vec<&str> = rest.split('\\').filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return false;
    }

    // Explicitly allow specific Uninstall subkeys:
    // MICROSOFT\WINDOWS\CURRENTVERSION\UNINSTALL\<SubKey>
    // WOW6432NODE\MICROSOFT\WINDOWS\CURRENTVERSION\UNINSTALL\<SubKey>
    if parts.len() == 5
        && parts[0] == "MICROSOFT"
        && parts[1] == "WINDOWS"
        && parts[2] == "CURRENTVERSION"
        && parts[3] == "UNINSTALL"
        && !parts[4].is_empty()
    {
        return true;
    }
    if parts.len() == 6
        && parts[0] == "WOW6432NODE"
        && parts[1] == "MICROSOFT"
        && parts[2] == "WINDOWS"
        && parts[3] == "CURRENTVERSION"
        && parts[4] == "UNINSTALL"
        && !parts[5].is_empty()
    {
        return true;
    }

    // Block top-level protected Windows / system registry branches
    let first = parts[0];
    if matches!(
        first,
        "MICROSOFT"
            | "CLASSES"
            | "POLICIES"
            | "CLIENTS"
            | "REGISTEREDAPPLICATIONS"
            | "WINDOWS"
            | "OEM"
            | "ODBC"
            | "SYSTEM"
            | "DEFAULT"
    ) {
        return false;
    }

    // WOW6432NODE\<App> must have at least 2 parts and second part not protected
    if first == "WOW6432NODE" {
        if parts.len() < 2 {
            return false;
        }
        let second = parts[1];
        if matches!(
            second,
            "MICROSOFT" | "CLASSES" | "POLICIES" | "CLIENTS" | "WINDOWS" | "ODBC"
        ) {
            return false;
        }
        if parts.len() == 2 && is_generic_token(second) {
            return false;
        }
        return true;
    }

    // Direct HKCU/HKLM\SOFTWARE\<App> must not be a generic vendor/system key unless it has a subkey
    !(parts.len() == 1 && is_generic_token(first))
}

/// Detect critical Windows/driver/runtime apps where Force Removal should be locked to prevent breakage.
fn classify_protected_app(name: &str, publisher: &str) -> (bool, String) {
    let low = name.to_ascii_lowercase();
    let pub_low = publisher.to_ascii_lowercase();

    if low.contains("core optimizer") {
        return (
            true,
            tr_en(
                "Core Optimizer (kendi kendini zorla kaldıramaz)",
                "Core Optimizer (cannot force-remove itself)",
            )
            .to_string(),
        );
    }
    if low.contains("visual c++")
        || low.contains("microsoft .net")
        || low.contains("windows desktop runtime")
        || low.contains("webview2 runtime")
        || low.contains("windows software development kit")
        || low.contains("windows driver")
    {
        return (
            true,
            tr_en(
                "Sistem Çalışma Zamanı (Runtime)",
                "System Runtime Component",
            )
            .to_string(),
        );
    }
    if (low.contains("driver") || low.contains("sürücü") || low.contains("chipset") || low.contains("physx") || low.contains("graphics"))
        && (pub_low.contains("nvidia")
            || pub_low.contains("amd")
            || pub_low.contains("advanced micro")
            || pub_low.contains("intel")
            || pub_low.contains("realtek")
            || low.contains("nvidia")
            || low.contains("amd")
            || low.contains("realtek"))
    {
        return (
            true,
            tr_en(
                "Donanım Sürücüsü (Zorla kaldırma kilitli)",
                "Hardware Driver (Force removal locked)",
            )
            .to_string(),
        );
    }
    if low.starts_with("windows ") && pub_low.contains("microsoft") {
        return (
            true,
            tr_en("Windows Sistem Bileşeni", "Windows System Component").to_string(),
        );
    }
    (false, String::new())
}

/// Try to infer a valid app install directory from `InstallLocation`, `DisplayIcon`, or `UninstallString`.
fn infer_install_location(install_loc: &str, display_icon: &str, uninstall_str: &str) -> String {
    let direct = strip_quotes(install_loc).trim_end_matches('\\').to_string();
    if !direct.is_empty() && is_safe_delete_path(&direct) && Path::new(&direct).is_dir() {
        return direct;
    }
    // Check DisplayIcon (e.g. `"C:\Program Files\App\app.exe",0`)
    for candidate_raw in [display_icon, uninstall_str] {
        let trimmed = candidate_raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let low = trimmed.to_ascii_lowercase();
        if low.contains("msiexec") || low.contains("rundll32") || low.contains("cmd.exe") || low.contains("powershell") {
            continue;
        }
        let exe_part = extract_exe_from_cmdline(trimmed);
        if exe_part.is_empty() {
            continue;
        }
        let p = Path::new(&exe_part);
        if let Some(parent) = p.parent() {
            let parent_str = parent.to_string_lossy().to_string();
            if is_safe_delete_path(&parent_str) && parent.is_dir() {
                // Avoid pointing to shared Installer/Package Cache folders
                let p_low = parent_str.to_ascii_lowercase();
                if !p_low.contains("\\package cache\\") && !p_low.contains("\\windows\\installer") {
                    return parent_str;
                }
            }
        }
    }
    if !direct.is_empty() && is_safe_delete_path(&direct) {
        return direct;
    }
    String::new()
}

/// Extract the executable path from a Windows command line or DisplayIcon string.
pub fn extract_exe_from_cmdline(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() {
        return String::new();
    }
    if let Some(rest) = s.strip_prefix('"')
        && let Some(end_q) = rest.find('"')
    {
        return rest[..end_q].trim().to_string();
    }
    // Handle DisplayIcon suffix like `C:\Program Files\Foo\app.exe,0`
    let before_comma = s.split(',').next().unwrap_or(s).trim();
    // Look for `.exe` boundary (handles unquoted paths with spaces!)
    let low = before_comma.to_ascii_lowercase();
    if let Some(idx) = low.find(".exe") {
        return before_comma[..idx + 4].trim().to_string();
    }
    before_comma
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_string()
}

/// Split an UninstallString into `(program, raw_args_string)`.
pub fn parse_uninstall_cmdline(raw: &str) -> (String, String) {
    let s = raw.trim();
    if s.is_empty() {
        return (String::new(), String::new());
    }
    if let Some(rest) = s.strip_prefix('"')
        && let Some(end_q) = rest.find('"')
    {
        let prog = rest[..end_q].trim().to_string();
        let args = rest[end_q + 1..].trim().to_string();
        return (prog, args);
    }
    let low = s.to_ascii_lowercase();
    if let Some(idx) = low.find(".exe") {
        let prog = s[..idx + 4].trim().to_string();
        let args = s[idx + 4..].trim().to_string();
        return (prog, args);
    }
    if let Some(sp) = s.find(char::is_whitespace) {
        (s[..sp].trim().to_string(), s[sp..].trim().to_string())
    } else {
        (s.to_string(), String::new())
    }
}

/// Normalize MsiExec commands so `/I` becomes `/X` (uninstall instead of modify/repair).
fn normalize_msi_args(args: &str) -> String {
    let mut out = String::with_capacity(args.len());
    let mut chars = args.chars().peekable();
    while let Some(c) = chars.next() {
        if (c == '/' || c == '-') && chars.peek().is_some_and(|n| *n == 'I' || *n == 'i') {
            chars.next();
            out.push(c);
            out.push('X');
        } else {
            out.push(c);
        }
    }
    out
}

/// Bounded directory size calculation (fast, caps at 15,000 entries so UI stays snappy).
fn calc_dir_size_bounded(path: &Path) -> u64 {
    if path.is_file() {
        return path.metadata().map(|m| m.len()).unwrap_or(0);
    }
    if !path.is_dir() {
        return 0;
    }
    let mut total: u64 = 0;
    for (idx, ent) in WalkDir::new(path).max_depth(8).into_iter().flatten().enumerate() {
        if idx > 15_000 {
            break;
        }
        if ent.file_type().is_file() {
            total = total.saturating_add(ent.metadata().map(|m| m.len()).unwrap_or(0));
        }
    }
    total
}

#[derive(Debug, Clone)]
struct IconSourceMeta {
    display_icon: String,
    install_location: String,
    uninstall_string: String,
    source: String,
}

fn icon_sources_cache() -> &'static Mutex<HashMap<String, IconSourceMeta>> {
    static CELL: OnceLock<Mutex<HashMap<String, IconSourceMeta>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(HashMap::new()))
}

fn icon_png_cache() -> &'static Mutex<HashMap<String, Option<Vec<u8>>>> {
    static CELL: OnceLock<Mutex<HashMap<String, Option<Vec<u8>>>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(HashMap::new()))
}

fn dir_size_kb_cache() -> &'static Mutex<HashMap<String, u64>> {
    static CELL: OnceLock<Mutex<HashMap<String, u64>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(HashMap::new()))
}

fn fallback_date_from_paths(install_location: &str, display_icon: &str, uninstall_str: &str) -> String {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if !install_location.is_empty() {
        candidates.push(PathBuf::from(install_location));
    }
    let icon_exe = extract_exe_from_cmdline(display_icon);
    if !icon_exe.is_empty() {
        candidates.push(PathBuf::from(icon_exe));
    }
    let uninst_exe = extract_exe_from_cmdline(uninstall_str);
    if !uninst_exe.is_empty() {
        candidates.push(PathBuf::from(uninst_exe));
    }
    for p in candidates {
        if let Ok(meta) = fs::metadata(&p)
            && let Ok(ts) = meta.created().or_else(|_| meta.modified())
        {
            let dt: DateTime<Local> = ts.into();
            return dt.format("%Y-%m-%d").to_string();
        }
    }
    String::new()
}

fn estimate_dir_size_kb_fast(dir: &str) -> u64 {
    if dir.is_empty() || !is_safe_delete_path(dir) {
        return 0;
    }
    let norm = norm_win_path(dir);
    if let Ok(g) = dir_size_kb_cache().lock()
        && let Some(&cached) = g.get(&norm)
    {
        return cached;
    }
    let p = Path::new(dir);
    if !p.is_dir() {
        return 0;
    }
    let mut total: u64 = 0;
    for (idx, ent) in WalkDir::new(p).max_depth(5).into_iter().flatten().enumerate() {
        if idx > 3_500 {
            break;
        }
        if ent.file_type().is_file() {
            total = total.saturating_add(ent.metadata().map(|m| m.len()).unwrap_or(0));
        }
    }
    let kb = total / 1024;
    if let Ok(mut g) = dir_size_kb_cache().lock() {
        g.insert(norm, kb);
    }
    kb
}

/// Parse a Windows DisplayIcon string such as `"C:\App\foo.exe",-101` or `C:\App\app.ico` into `(path, icon_index)`.
fn parse_icon_spec(raw: &str) -> (String, i32) {
    let s = raw.trim();
    if s.is_empty() {
        return (String::new(), 0);
    }
    // Check quoted `"path",index`
    if let Some(rest) = s.strip_prefix('"')
        && let Some(end_q) = rest.find('"')
    {
        let path = rest[..end_q].trim().to_string();
        let after = rest[end_q + 1..].trim().trim_start_matches(',').trim();
        let idx = after.parse::<i32>().unwrap_or(0);
        return (path, idx);
    }
    // Check trailing `,index`
    if let Some(comma) = s.rfind(',') {
        let maybe_idx = s[comma + 1..].trim();
        if let Ok(idx) = maybe_idx.parse::<i32>() {
            return (s[..comma].trim().trim_matches('"').to_string(), idx);
        }
    }
    (s.trim_matches('"').to_string(), 0)
}

fn find_first_exe_in_dir(dir: &str) -> Option<String> {
    if dir.is_empty() {
        return None;
    }
    let rd = fs::read_dir(dir).ok()?;
    let mut best: Option<String> = None;
    for ent in rd.flatten() {
        let p = ent.path();
        if !p.is_file() {
            continue;
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !ext.eq_ignore_ascii_case("exe") {
            continue;
        }
        let fname = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if fname.contains("unins") || fname.contains("setup") || fname.contains("update") {
            if best.is_none() {
                best = Some(p.to_string_lossy().to_string());
            }
        } else {
            return Some(p.to_string_lossy().to_string());
        }
    }
    best
}

fn find_store_logo_png(install_location: &str) -> Option<Vec<u8>> {
    if install_location.is_empty() {
        return None;
    }
    let root = Path::new(install_location);
    if !root.is_dir() {
        return None;
    }
    let mut best_path: Option<PathBuf> = None;
    let mut best_score = 0i32;
    let assets_dir = root.join("Assets");
    let scan_root = if assets_dir.is_dir() { assets_dir } else { root.to_path_buf() };
    for (i, ent) in WalkDir::new(&scan_root).max_depth(3).into_iter().flatten().enumerate() {
        if i > 200 {
            break;
        }
        let p = ent.path();
        if !p.is_file() {
            continue;
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !ext.eq_ignore_ascii_case("png") {
            continue;
        }
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let mut score = 1;
        if name.contains("44x44") || name.contains("targetsize-24") || name.contains("targetsize-32") {
            score += 10;
        } else if name.contains("logo") || name.contains("icon") || name.contains("square") {
            score += 5;
        }
        if name.contains("contrast") || name.contains("splash") || name.contains("wide") {
            score -= 6;
        }
        if score > best_score {
            best_score = score;
            best_path = Some(p.to_path_buf());
        }
    }
    let path = best_path?;
    let bytes = fs::read(path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let resized = image::imageops::resize(&img, 20, 20, image::imageops::FilterType::Triangle);
    encode_rgba_to_png(&resized)
}

fn encode_rgba_to_png(img: &RgbaImage) -> Option<Vec<u8>> {
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png).ok()?;
    Some(buf.into_inner())
}

#[cfg(windows)]
fn hicon_to_png(hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON) -> Option<Vec<u8>> {
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS,
        DeleteDC, DeleteObject, GetDIBits, GetObjectW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetIconInfo, ICONINFO};

    if hicon.is_null() {
        return None;
    }
    let mut info: ICONINFO = unsafe { std::mem::zeroed() };
    if unsafe { GetIconInfo(hicon, &mut info) } == 0 {
        return None;
    }

    let result = (|| -> Option<Vec<u8>> {
        let hbm_color = info.hbmColor;
        if hbm_color.is_null() {
            return None;
        }
        let mut bmp: BITMAP = unsafe { std::mem::zeroed() };
        let got = unsafe {
            GetObjectW(
                hbm_color,
                std::mem::size_of::<BITMAP>() as i32,
                (&mut bmp as *mut BITMAP).cast(),
            )
        };
        if got == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
            return None;
        }
        let w = bmp.bmWidth as u32;
        let h = bmp.bmHeight as u32;
        if w > 256 || h > 256 {
            return None;
        }

        let hdc = unsafe { CreateCompatibleDC(std::ptr::null_mut()) };
        if hdc.is_null() {
            return None;
        }

        let mut bi: BITMAPINFO = unsafe { std::mem::zeroed() };
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w as i32;
        bi.bmiHeader.biHeight = -(h as i32); // top-down DIB
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB;

        let mut bgra = vec![0u8; (w * h * 4) as usize];
        let lines = unsafe {
            GetDIBits(
                hdc,
                hbm_color,
                0,
                h,
                bgra.as_mut_ptr().cast(),
                &mut bi,
                DIB_RGB_COLORS,
            )
        };

        let mut has_alpha = bgra.as_chunks::<4>().0.iter().any(|px| px[3] != 0);
        // Legacy 24-bit icons store transparency in hbmMask instead of alpha channel
        if lines > 0 && !has_alpha && !info.hbmMask.is_null() {
            let mut mask_bgra = vec![0u8; (w * h * 4) as usize];
            let m_lines = unsafe {
                GetDIBits(
                    hdc,
                    info.hbmMask,
                    0,
                    h,
                    mask_bgra.as_mut_ptr().cast(),
                    &mut bi,
                    DIB_RGB_COLORS,
                )
            };
            if m_lines > 0 {
                for (px, mpx) in bgra
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .zip(mask_bgra.as_chunks::<4>().0.iter())
                {
                    // White in mask means transparent, black means opaque
                    px[3] = if mpx[0] > 128 { 0 } else { 255 };
                }
                has_alpha = true;
            }
        }
        unsafe {
            DeleteDC(hdc);
        }
        if lines == 0 {
            return None;
        }
        // Convert BGRA -> RGBA
        for px in bgra.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
            if !has_alpha {
                px[3] = 255;
            }
        }
        let img = RgbaImage::from_raw(w, h, bgra)?;
        let out_img = if w != 20 || h != 20 {
            image::imageops::resize(&img, 20, 20, image::imageops::FilterType::Triangle)
        } else {
            img
        };
        encode_rgba_to_png(&out_img)
    })();

    unsafe {
        if !info.hbmColor.is_null() {
            DeleteObject(info.hbmColor);
        }
        if !info.hbmMask.is_null() {
            DeleteObject(info.hbmMask);
        }
    }
    result
}

#[cfg(windows)]
fn extract_win32_file_icon_png(path: &str, icon_index: i32) -> Option<Vec<u8>> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{
        ExtractIconExW, SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGetFileInfoW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};

    let trimmed = path.trim();
    if trimmed.is_empty() || !Path::new(trimmed).exists() {
        return None;
    }

    // Direct .ico / .png files can be decoded directly via `image` crate (fastest & sharpest)
    if let Some(ext) = Path::new(trimmed).extension().and_then(|e| e.to_str())
        && (ext.eq_ignore_ascii_case("ico") || ext.eq_ignore_ascii_case("png"))
        && let Ok(bytes) = fs::read(trimmed)
        && let Ok(decoded) = image::load_from_memory(&bytes)
    {
        let rgba = decoded.to_rgba8();
        let resized = image::imageops::resize(&rgba, 20, 20, image::imageops::FilterType::Triangle);
        if let Some(png) = encode_rgba_to_png(&resized) {
            return Some(png);
        }
    }

    let wide: Vec<u16> = std::ffi::OsStr::new(trimmed)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    // 1. Try ExtractIconExW with exact index (prefer 32x32 large icon downsampled to 20x20 for crispness)
    let mut h_large: HICON = std::ptr::null_mut();
    let mut h_small: HICON = std::ptr::null_mut();
    let count = unsafe { ExtractIconExW(wide.as_ptr(), icon_index, &mut h_large, &mut h_small, 1) };
    if count > 0 {
        let png = if !h_large.is_null() {
            hicon_to_png(h_large)
        } else {
            None
        }
        .or_else(|| {
            if !h_small.is_null() {
                hicon_to_png(h_small)
            } else {
                None
            }
        });
        unsafe {
            if !h_large.is_null() {
                DestroyIcon(h_large);
            }
            if !h_small.is_null() {
                DestroyIcon(h_small);
            }
        }
        if png.is_some() {
            return png;
        }
    }

    // 2. Fallback to SHGetFileInfoW
    let mut shfi: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let ok = unsafe {
        SHGetFileInfoW(
            wide.as_ptr(),
            0,
            &mut shfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_SMALLICON,
        )
    };
    if ok != 0 && !shfi.hIcon.is_null() {
        let png = hicon_to_png(shfi.hIcon);
        unsafe {
            DestroyIcon(shfi.hIcon);
        }
        return png;
    }
    None
}

#[cfg(not(windows))]
fn extract_win32_file_icon_png(_path: &str, _icon_index: i32) -> Option<Vec<u8>> {
    None
}

/// Extract and cache a crisp 20×20 PNG icon for an installed app by its ID.
pub fn get_app_icon_png(app_id: &str) -> Option<Vec<u8>> {
    if app_id.is_empty() {
        return None;
    }
    if let Ok(cache) = icon_png_cache().lock()
        && let Some(entry) = cache.get(app_id)
    {
        return entry.clone();
    }

    let meta = icon_sources_cache()
        .lock()
        .ok()
        .and_then(|m| m.get(app_id).cloned());

    let png = if let Some(m) = meta {
        if m.source == "store" {
            find_store_logo_png(&m.install_location)
        } else {
            let mut found = None;
            // 1. DisplayIcon from Registry
            let (di_path, di_idx) = parse_icon_spec(&m.display_icon);
            if !di_path.is_empty() {
                found = extract_win32_file_icon_png(&di_path, di_idx);
            }
            // 2. Main .exe inside InstallLocation
            if found.is_none()
                && let Some(exe) = find_first_exe_in_dir(&m.install_location)
            {
                found = extract_win32_file_icon_png(&exe, 0);
            }
            // 3. UninstallString exe (excluding generic msiexec/rundll32)
            if found.is_none() {
                let u_exe = extract_exe_from_cmdline(&m.uninstall_string);
                let low = u_exe.to_ascii_lowercase();
                if !u_exe.is_empty()
                    && !low.contains("msiexec")
                    && !low.contains("rundll32")
                    && !low.contains("cmd.exe")
                {
                    found = extract_win32_file_icon_png(&u_exe, 0);
                }
            }
            found
        }
    } else {
        None
    };

    if let Ok(mut cache) = icon_png_cache().lock() {
        cache.insert(app_id.to_string(), png.clone());
    }
    png
}

// ==================== LISTING INSTALLED APPS ====================

#[cfg(windows)]
fn scan_win32_apps() -> Vec<InstalledApp> {
    let roots: [(&str, winreg::HKEY, &str, u32, &str, &str); 3] = [
        (
            "HKLM64",
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            KEY_READ | KEY_WOW64_64KEY,
            "HKLM",
            "64-bit",
        ),
        (
            "HKLM32",
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            KEY_READ | KEY_WOW64_32KEY,
            "HKLM",
            "32-bit",
        ),
        (
            "HKCU",
            HKEY_CURRENT_USER,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            KEY_READ,
            "HKCU",
            "User",
        ),
    ];

    let mut dedup: HashMap<String, InstalledApp> = HashMap::new();

    for (tag, hive_raw, sub_root, flags, hive_name, arch_label) in roots {
        let hive = RegKey::predef(hive_raw);
        let Ok(uninstall_root) = hive.open_subkey_with_flags(sub_root, flags) else {
            continue;
        };

        for subkey_name in uninstall_root.enum_keys().flatten() {
            let Ok(sk) = uninstall_root.open_subkey_with_flags(&subkey_name, flags) else {
                continue;
            };
            let display_name: String = sk.get_value("DisplayName").unwrap_or_default();
            let display_name = display_name.trim().to_string();
            if display_name.is_empty() {
                continue;
            }
            // Skip hidden system components & Windows update patches (just like Geek Uninstaller)
            let sys_comp: u32 = sk.get_value("SystemComponent").unwrap_or(0);
            if sys_comp == 1 {
                continue;
            }
            let parent_key: String = sk.get_value("ParentKeyName").unwrap_or_default();
            if !parent_key.trim().is_empty() {
                continue;
            }
            let release_type: String = sk.get_value("ReleaseType").unwrap_or_default();
            let rt_low = release_type.to_ascii_lowercase();
            if rt_low.contains("update") || rt_low.contains("hotfix") {
                continue;
            }

            let uninstall_str: String = sk.get_value("UninstallString").unwrap_or_default();
            let quiet_uninstall: String = sk.get_value("QuietUninstallString").unwrap_or_default();
            let effective_uninstall = if !uninstall_str.trim().is_empty() {
                uninstall_str.trim().to_string()
            } else {
                quiet_uninstall.trim().to_string()
            };

            let raw_install_loc: String = sk.get_value("InstallLocation").unwrap_or_default();
            let display_icon: String = sk.get_value("DisplayIcon").unwrap_or_default();
            let install_location =
                infer_install_location(&raw_install_loc, &display_icon, &effective_uninstall);

            if effective_uninstall.is_empty() && install_location.is_empty() {
                continue;
            }

            let publisher: String = sk
                .get_value::<String, _>("Publisher")
                .unwrap_or_default()
                .trim()
                .to_string();
            let version: String = sk
                .get_value::<String, _>("DisplayVersion")
                .unwrap_or_default()
                .trim()
                .to_string();
            let mut size_kb: u64 = sk.get_value::<u32, _>("EstimatedSize").unwrap_or(0) as u64;
            if size_kb == 0 && !install_location.is_empty() {
                size_kb = estimate_dir_size_kb_fast(&install_location);
            }
            let raw_date: String = sk.get_value("InstallDate").unwrap_or_default();
            let mut install_date = normalize_install_date(&raw_date);
            if install_date.is_empty() {
                install_date = fallback_date_from_paths(
                    &install_location,
                    &display_icon,
                    &effective_uninstall,
                );
            }

            let (protected, protected_reason) = classify_protected_app(&display_name, &publisher);
            let id = format!("win32:{tag}:{subkey_name}");
            let full_reg_path = format!(r"{sub_root}\{subkey_name}");

            if let Ok(mut ic) = icon_sources_cache().lock() {
                ic.insert(
                    id.clone(),
                    IconSourceMeta {
                        display_icon: display_icon.clone(),
                        install_location: install_location.clone(),
                        uninstall_string: effective_uninstall.clone(),
                        source: "desktop".to_string(),
                    },
                );
            }

            let app = InstalledApp {
                id,
                name: display_name.clone(),
                publisher: if publisher.is_empty() {
                    "—".to_string()
                } else {
                    publisher.clone()
                },
                version,
                size_kb,
                size_human: format_kb(size_kb),
                install_date,
                install_location,
                uninstall_string: effective_uninstall,
                source: "desktop".to_string(),
                arch: if arch_label == "User" {
                    tr_en("Kullanıcı", "User").to_string()
                } else {
                    arch_label.to_string()
                },
                reg_hive: hive_name.to_string(),
                reg_key_path: full_reg_path,
                protected,
                protected_reason,
            };

            let dedup_key = format!(
                "{}|{}",
                display_name.to_ascii_lowercase(),
                publisher.to_ascii_lowercase()
            );
            let replace = match dedup.get(&dedup_key) {
                None => true,
                Some(prev) => {
                    (app.size_kb > prev.size_kb)
                        || (prev.install_location.is_empty() && !app.install_location.is_empty())
                }
            };
            if replace {
                dedup.insert(dedup_key, app);
            }
        }
    }

    let mut apps: Vec<InstalledApp> = dedup.into_values().collect();
    apps.sort_by_key(|a| a.name.to_ascii_lowercase());
    apps
}

#[cfg(not(windows))]
fn scan_win32_apps() -> Vec<InstalledApp> {
    Vec::new()
}

fn scan_store_apps() -> Vec<InstalledApp> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let ps = "Get-AppxPackage | Where-Object { -not $_.IsFramework -and -not $_.IsResourcePackage -and $_.SignatureKind -ne 'System' -and -not $_.NonRemovable } | Select-Object Name, PackageFullName, Publisher, Version, InstallLocation | ConvertTo-Json -Compress";
    let (ok, out, _) = run_hidden_output(
        &["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps],
        10.0,
    );
    if !ok || out.trim().is_empty() {
        return Vec::new();
    }
    let parsed: serde_json::Value = match serde_json::from_str(&out) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let arr: Vec<&serde_json::Value> = match &parsed {
        serde_json::Value::Array(v) => v.iter().collect(),
        serde_json::Value::Object(_) => vec![&parsed],
        _ => Vec::new(),
    };
    let mut apps = Vec::new();
    for item in arr {
        let pkg_full = item
            .get("PackageFullName")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let raw_name = item
            .get("Name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if pkg_full.is_empty() || raw_name.is_empty() {
            continue;
        }
        // Prettify Store package name (e.g. "Microsoft.WindowsCalculator" -> "WindowsCalculator")
        let pretty_name = raw_name
            .split('.')
            .next_back()
            .filter(|s| s.len() >= 3)
            .unwrap_or(&raw_name)
            .to_string();
        let raw_pub = item
            .get("Publisher")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let publisher = raw_pub
            .split(',')
            .find_map(|part| part.trim().strip_prefix("CN="))
            .unwrap_or(raw_pub)
            .trim()
            .to_string();
        let version = item
            .get("Version")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let install_location = item
            .get("InstallLocation")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let (protected, protected_reason) = classify_protected_app(&raw_name, &publisher);
        let id = format!("store:{pkg_full}");
        let install_date = fallback_date_from_paths(&install_location, "", "");
        if let Ok(mut ic) = icon_sources_cache().lock() {
            ic.insert(
                id.clone(),
                IconSourceMeta {
                    display_icon: String::new(),
                    install_location: install_location.clone(),
                    uninstall_string: pkg_full.clone(),
                    source: "store".to_string(),
                },
            );
        }
        apps.push(InstalledApp {
            id,
            name: if pretty_name != raw_name {
                format!("{pretty_name} ({raw_name})")
            } else {
                raw_name
            },
            publisher: if publisher.is_empty() {
                "Microsoft Store".to_string()
            } else {
                publisher
            },
            version,
            size_kb: 0,
            size_human: "—".to_string(),
            install_date,
            install_location,
            uninstall_string: pkg_full.clone(),
            source: "store".to_string(),
            arch: "Store".to_string(),
            reg_hive: String::new(),
            reg_key_path: String::new(),
            protected,
            protected_reason,
        });
    }
    apps.sort_by_key(|a| a.name.to_ascii_lowercase());
    apps
}

pub fn list_installed_apps(source: &str) -> InstalledAppsReport {
    let want_store = source.eq_ignore_ascii_case("store");
    let desktop_apps = scan_win32_apps();
    let desktop_count = desktop_apps.len();
    let (apps, store_count) = if want_store {
        let store_apps = scan_store_apps();
        let sc = store_apps.len();
        (store_apps, sc)
    } else {
        (desktop_apps, 0)
    };
    let total_kb: u64 = apps.iter().map(|a| a.size_kb).sum();
    InstalledAppsReport {
        ok: true,
        source: if want_store { "store" } else { "desktop" }.to_string(),
        is_admin: is_windows_admin(),
        desktop_count,
        store_count,
        total_size_mb: ((total_kb as f64) / 1024.0 * 10.0).round() / 10.0,
        apps,
    }
}

/// Find a specific installed app freshly from the system by its ID.
fn find_app_by_id(app_id: &str) -> Option<InstalledApp> {
    if app_id.starts_with("store:") {
        scan_store_apps().into_iter().find(|a| a.id == app_id)
    } else {
        scan_win32_apps().into_iter().find(|a| a.id == app_id)
    }
}

/// Check if a specific Uninstall registry entry still exists.
#[cfg(windows)]
fn uninstall_reg_key_exists(reg_hive: &str, reg_key_path: &str) -> bool {
    if reg_hive.is_empty() || reg_key_path.is_empty() {
        return false;
    }
    let (hive_raw, flags) = match reg_hive {
        "HKLM" => {
            if reg_key_path.to_ascii_uppercase().contains("WOW6432NODE") {
                (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_32KEY)
            } else {
                (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_64KEY)
            }
        }
        "HKCU" => (HKEY_CURRENT_USER, KEY_READ),
        _ => return false,
    };
    RegKey::predef(hive_raw)
        .open_subkey_with_flags(reg_key_path, flags)
        .is_ok()
}

#[cfg(not(windows))]
fn uninstall_reg_key_exists(_reg_hive: &str, _reg_key_path: &str) -> bool {
    false
}

/// Find running processes whose executable lives inside `install_location`.
fn find_running_processes_in_dir(install_location: &str) -> Vec<String> {
    if install_location.is_empty() || !is_safe_delete_path(install_location) {
        return Vec::new();
    }
    let dir_norm = format!("{}\\", norm_win_path(install_location));
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut names = HashSet::new();
    let self_pid = std::process::id();
    for (pid, proc_) in sys.processes() {
        if pid.as_u32() == self_pid {
            continue;
        }
        if let Some(exe) = proc_.exe() {
            let exe_norm = norm_win_path(&exe.to_string_lossy());
            if exe_norm.starts_with(&dir_norm) {
                names.insert(proc_.name().to_string_lossy().to_string());
            }
        }
    }
    let mut out: Vec<String> = names.into_iter().collect();
    out.sort();
    out
}

/// Terminate non-system processes running strictly inside `install_location`.
fn kill_processes_in_dir(install_location: &str) -> usize {
    if install_location.is_empty() || !is_safe_delete_path(install_location) {
        return 0;
    }
    let dir_norm = format!("{}\\", norm_win_path(install_location));
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut killed = 0usize;
    let self_pid = std::process::id();
    for (pid, proc_) in sys.processes() {
        if pid.as_u32() == self_pid {
            continue;
        }
        if let Some(exe) = proc_.exe() {
            let exe_norm = norm_win_path(&exe.to_string_lossy());
            if exe_norm.starts_with(&dir_norm) && proc_.kill() {
                killed += 1;
            }
        }
    }
    if killed > 0 {
        thread::sleep(Duration::from_millis(400));
    }
    killed
}

// ==================== LEFTOVER SCANNER ====================

/// Build a set of high-confidence candidate names for matching leftover folders & registry keys.
fn derive_match_candidates(app_name: &str, install_location: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    let mut push = |raw: &str| {
        let trimmed = raw.trim();
        if trimmed.len() >= 3 && !is_generic_token(trimmed) {
            let low = trimmed.to_ascii_lowercase();
            if seen.insert(low) {
                out.push(trimmed.to_string());
            }
        }
    };

    // 1. Cleaned display name (e.g. "7-Zip", "Discord", "Notepad++")
    let cleaned = clean_app_name(app_name);
    push(&cleaned);
    push(app_name);

    // Compact variant without spaces if cleaned has 2+ words (e.g. "Geek Uninstaller" -> "GeekUninstaller")
    if cleaned.contains(' ') {
        let compact: String = cleaned.chars().filter(|c| !c.is_whitespace()).collect();
        if compact.len() >= 5 {
            push(&compact);
        }
    }

    // 2. InstallLocation folder basename (often the exact folder name used in AppData/Registry!)
    if !install_location.is_empty()
        && is_safe_delete_path(install_location)
        && let Some(base) = Path::new(install_location).file_name().and_then(|s| s.to_str())
    {
        push(base);
    }

    out
}

fn dir_entry_matches(entry_name: &str, candidates: &[String]) -> bool {
    let low = entry_name.trim().to_ascii_lowercase();
    if low.len() < 3 || is_generic_token(&low) {
        return false;
    }
    for c in candidates {
        let clow = c.to_ascii_lowercase();
        if low == clow {
            return true;
        }
        // Allow compact match (ignoring spaces, hyphens, underscores) when >= 5 chars
        let low_alnum: String = low.chars().filter(|ch| ch.is_ascii_alphanumeric()).collect();
        let c_alnum: String = clow.chars().filter(|ch| ch.is_ascii_alphanumeric()).collect();
        if low_alnum.len() >= 5 && low_alnum == c_alnum {
            return true;
        }
    }
    false
}

/// Scan leftover folders, Start Menu shortcuts, and Registry keys for an app.
pub fn scan_app_leftovers(app: &InstalledApp, mode: &str) -> LeftoverScanReport {
    let mut items: Vec<LeftoverItem> = Vec::new();
    let mut seen_fs: HashSet<String> = HashSet::new();
    let mut seen_reg: HashSet<String> = HashSet::new();

    let candidates = derive_match_candidates(&app.name, &app.install_location);
    let clean_pub = if app.publisher != "—" && !is_generic_token(&app.publisher) {
        Some(app.publisher.trim().to_string())
    } else {
        None
    };

    let mut add_fs = |path: PathBuf, label: &str, confidence: &str| {
        let p_str = path.to_string_lossy().to_string();
        if !is_safe_delete_path(&p_str) || !path.exists() {
            return;
        }
        let norm = norm_win_path(&p_str);
        if !seen_fs.insert(norm) {
            return;
        }
        let sz = calc_dir_size_bounded(&path);
        items.push(LeftoverItem {
            kind: if path.is_dir() { "folder" } else { "file" }.to_string(),
            path: p_str,
            label: label.to_string(),
            size_bytes: sz,
            size_human: format_bytes(sz),
            selected: true,
            confidence: confidence.to_string(),
        });
    };

    // 1. Install Location (if still exists on disk)
    if !app.install_location.is_empty() && app.source == "desktop" {
        let p = PathBuf::from(&app.install_location);
        if p.exists() {
            add_fs(
                p,
                tr_en("Kurulum Klasörü", "Install Folder"),
                "high",
            );
        }
    }

    // 2. Standard Windows data & Start Menu locations
    let mut scan_roots: Vec<(PathBuf, &str)> = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        scan_roots.push((PathBuf::from(&local), "AppData (Local)"));
        scan_roots.push((PathBuf::from(&local).join("Programs"), "AppData\\Programs"));
    }
    if let Ok(roaming) = std::env::var("APPDATA") {
        scan_roots.push((PathBuf::from(&roaming), "AppData (Roaming)"));
        scan_roots.push((
            PathBuf::from(&roaming).join(r"Microsoft\Windows\Start Menu\Programs"),
            tr_en("Başlat Menüsü", "Start Menu"),
        ));
    }
    if let Ok(pdata) = std::env::var("PROGRAMDATA") {
        scan_roots.push((PathBuf::from(&pdata), "ProgramData"));
        scan_roots.push((
            PathBuf::from(&pdata).join(r"Microsoft\Windows\Start Menu\Programs"),
            tr_en("Başlat Menüsü (Ortak)", "Start Menu (All Users)"),
        ));
    }

    // For Store apps, also check %LOCALAPPDATA%\Packages\<PackageName>*
    if app.source == "store" {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let pkg_root = PathBuf::from(local).join("Packages");
            let pkg_prefix = app
                .uninstall_string
                .split('_')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if pkg_prefix.len() >= 5 && let Ok(rd) = fs::read_dir(&pkg_root) {
                for ent in rd.flatten() {
                    let ename = ent.file_name().to_string_lossy().to_string();
                    if ename.to_ascii_lowercase().starts_with(&format!("{pkg_prefix}_")) {
                        add_fs(ent.path(), "Store AppData", "high");
                    }
                }
            }
        }
    } else {
        for (root_dir, label) in &scan_roots {
            let Ok(rd) = fs::read_dir(root_dir) else {
                continue;
            };
            for ent in rd.flatten() {
                let ename = ent.file_name().to_string_lossy().to_string();
                let stem = Path::new(&ename)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&ename);
                if dir_entry_matches(&ename, &candidates) || dir_entry_matches(stem, &candidates) {
                    add_fs(ent.path(), label, "high");
                    continue;
                }
                // Check one level deeper inside Publisher folder (e.g. AppData\Roaming\Publisher\AppName)
                if let Some(ref pub_name) = clean_pub
                    && ename.eq_ignore_ascii_case(pub_name)
                    && ent.path().is_dir()
                    && let Ok(sub_rd) = fs::read_dir(ent.path())
                {
                    for sub_ent in sub_rd.flatten() {
                        let sname = sub_ent.file_name().to_string_lossy().to_string();
                        if dir_entry_matches(&sname, &candidates) {
                            add_fs(sub_ent.path(), label, "high");
                        }
                    }
                }
            }
        }
    }

    // 3. Registry leftovers (Uninstall key + HKCU/HKLM\SOFTWARE matches)
    #[cfg(windows)]
    {
        let mut add_reg = |full_path: String, label: &str, confidence: &str| {
            if !is_safe_delete_reg_path(&full_path) {
                return;
            }
            let norm = full_path.to_ascii_uppercase();
            if !seen_reg.insert(norm) {
                return;
            }
            items.push(LeftoverItem {
                kind: "registry".to_string(),
                path: full_path,
                label: label.to_string(),
                size_bytes: 0,
                size_human: tr_en("Kayıt Anahtarı", "Registry Key").to_string(),
                selected: true,
                confidence: confidence.to_string(),
            });
        };

        // 3a. App's own Uninstall entry (if still present — important for Force Removal or broken uninstallers)
        if !app.reg_hive.is_empty()
            && !app.reg_key_path.is_empty()
            && uninstall_reg_key_exists(&app.reg_hive, &app.reg_key_path)
        {
            add_reg(
                format!(r"{}\{}", app.reg_hive, app.reg_key_path),
                tr_en("Kaldırma Kaydı (Uninstall)", "Uninstall Registry Entry"),
                "high",
            );
        }

        // 3b. Scan HKCU\SOFTWARE, HKLM\SOFTWARE, HKLM\SOFTWARE\WOW6432Node
        let reg_scopes: [(&str, winreg::HKEY, &str, u32, &str); 3] = [
            (
                "HKCU",
                HKEY_CURRENT_USER,
                "SOFTWARE",
                KEY_READ,
                tr_en("Kayıt Defteri (HKCU)", "Registry (HKCU)"),
            ),
            (
                "HKLM",
                HKEY_LOCAL_MACHINE,
                "SOFTWARE",
                KEY_READ | KEY_WOW64_64KEY,
                tr_en("Kayıt Defteri (HKLM)", "Registry (HKLM)"),
            ),
            (
                "HKLM",
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\WOW6432Node",
                KEY_READ | KEY_WOW64_32KEY,
                tr_en("Kayıt Defteri (HKLM 32-bit)", "Registry (HKLM 32-bit)"),
            ),
        ];

        for (hive_str, hive_raw, base_sub, flags, label) in reg_scopes {
            let hive = RegKey::predef(hive_raw);
            let Ok(base_key) = hive.open_subkey_with_flags(base_sub, flags) else {
                continue;
            };
            for sub_name in base_key.enum_keys().flatten() {
                if dir_entry_matches(&sub_name, &candidates) {
                    add_reg(format!(r"{hive_str}\{base_sub}\{sub_name}"), label, "high");
                    continue;
                }
                // Check Publisher\AppName nested registry key
                if let Some(ref pub_name) = clean_pub
                    && sub_name.eq_ignore_ascii_case(pub_name)
                    && let Ok(pub_key) = base_key.open_subkey_with_flags(&sub_name, flags)
                {
                    for nested in pub_key.enum_keys().flatten() {
                        if dir_entry_matches(&nested, &candidates) {
                            add_reg(
                                format!(r"{hive_str}\{base_sub}\{sub_name}\{nested}"),
                                label,
                                "high",
                            );
                        }
                    }
                }
            }
        }
    }

    let still_installed = uninstall_reg_key_exists(&app.reg_hive, &app.reg_key_path);
    let running_processes = find_running_processes_in_dir(&app.install_location);
    let total_bytes: u64 = items.iter().map(|i| i.size_bytes).sum();

    let message = if items.is_empty() {
        tr_en(
            "Bu uygulamaya ait dosya veya kayıt defteri kalıntısı bulunamadı — sistem tertemiz!",
            "No leftover files or registry entries found — completely clean!",
        )
        .to_string()
    } else {
        let fs_cnt = items.iter().filter(|i| i.kind != "registry").count();
        let reg_cnt = items.iter().filter(|i| i.kind == "registry").count();
        tr_en_string(
            format!("{fs_cnt} dosya/klasör ve {reg_cnt} kayıt defteri girdisi bulundu."),
            format!("Found {fs_cnt} file/folder item(s) and {reg_cnt} registry key(s)."),
        )
    };

    LeftoverScanReport {
        ok: true,
        app_id: app.id.clone(),
        app_name: app.name.clone(),
        mode: mode.to_string(),
        still_installed,
        install_location: app.install_location.clone(),
        running_processes,
        items,
        total_bytes,
        total_human: format_bytes(total_bytes),
        message,
    }
}

pub fn scan_leftovers_with_fallback(
    app_id: &str,
    fallback_name: &str,
    fallback_publisher: &str,
    fallback_install_loc: &str,
    fallback_source: &str,
    mode: &str,
) -> LeftoverScanReport {
    if let Some(app) = find_app_by_id(app_id) {
        return scan_app_leftovers(&app, mode);
    }
    if !fallback_name.trim().is_empty() {
        let synthetic = InstalledApp {
            id: app_id.to_string(),
            name: fallback_name.trim().to_string(),
            publisher: fallback_publisher.trim().to_string(),
            version: String::new(),
            size_kb: 0,
            size_human: "—".to_string(),
            install_date: String::new(),
            install_location: fallback_install_loc.trim().to_string(),
            uninstall_string: String::new(),
            source: if fallback_source.eq_ignore_ascii_case("store") {
                "store".to_string()
            } else {
                "desktop".to_string()
            },
            arch: String::new(),
            reg_hive: String::new(),
            reg_key_path: String::new(),
            protected: false,
            protected_reason: String::new(),
        };
        return scan_app_leftovers(&synthetic, mode);
    }
    LeftoverScanReport {
        ok: false,
        app_id: app_id.to_string(),
        app_name: String::new(),
        mode: mode.to_string(),
        still_installed: false,
        install_location: String::new(),
        running_processes: Vec::new(),
        items: Vec::new(),
        total_bytes: 0,
        total_human: "—".to_string(),
        message: tr_en(
            "Uygulama listede bulunamadı (zaten kaldırılmış olabilir).",
            "Application not found in the installed list (may already be removed).",
        )
        .to_string(),
    }
}

// ==================== LAUNCHING OFFICIAL UNINSTALLER ====================

#[cfg(windows)]
fn shell_execute_wait(file: &str, params: &str, elevated: bool, show_cmd: i32, timeout_ms: u32) -> (bool, Option<i32>) {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
    use windows_sys::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};

    let to_wide = |s: &str| -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    };
    let verb_w = to_wide(if elevated { "runas" } else { "open" });
    let file_w = to_wide(file);
    let params_w = to_wide(params);

    let mut sei: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    sei.fMask = SEE_MASK_NOCLOSEPROCESS;
    sei.lpVerb = verb_w.as_ptr();
    sei.lpFile = file_w.as_ptr();
    sei.lpParameters = if params.is_empty() {
        std::ptr::null()
    } else {
        params_w.as_ptr()
    };
    sei.nShow = show_cmd;

    // SAFETY: All UTF-16 buffers stay alive for the duration of ShellExecuteExW.
    let ok = unsafe { ShellExecuteExW(&mut sei) != 0 };
    if !ok {
        return (false, None);
    }
    let mut exit_code: Option<i32> = None;
    if !sei.hProcess.is_null() {
        unsafe {
            WaitForSingleObject(sei.hProcess, timeout_ms);
            let mut raw_code: u32 = 0;
            if GetExitCodeProcess(sei.hProcess, &mut raw_code) != 0 {
                exit_code = Some(raw_code as i32);
            }
            CloseHandle(sei.hProcess);
        }
    }
    (true, exit_code)
}

#[cfg(not(windows))]
fn shell_execute_wait(_file: &str, _params: &str, _elevated: bool, _show_cmd: i32, _timeout_ms: u32) -> (bool, Option<i32>) {
    (false, None)
}

/// Launch the official uninstaller for `app_id`, wait until it completes, then scan leftovers.
pub fn run_standard_uninstall(app_id: &str) -> UninstallLaunchResult {
    let Some(app) = find_app_by_id(app_id) else {
        return UninstallLaunchResult {
            ok: false,
            app_id: app_id.to_string(),
            app_name: String::new(),
            exited: false,
            exit_code: None,
            leftovers: LeftoverScanReport {
                ok: false,
                app_id: app_id.to_string(),
                app_name: String::new(),
                mode: "post_uninstall".to_string(),
                still_installed: false,
                install_location: String::new(),
                running_processes: Vec::new(),
                items: Vec::new(),
                total_bytes: 0,
                total_human: "—".to_string(),
                message: String::new(),
            },
            message: tr_en("Uygulama bulunamadı.", "Application not found.").to_string(),
        };
    };

    if app.name.to_ascii_lowercase().contains("core optimizer") {
        let lo = scan_app_leftovers(&app, "post_uninstall");
        return UninstallLaunchResult {
            ok: false,
            app_id: app.id,
            app_name: app.name,
            exited: false,
            exit_code: None,
            leftovers: lo,
            message: tr_en(
                "Core Optimizer çalışırken kendi kendini kaldıramaz.",
                "Core Optimizer cannot uninstall itself while running.",
            )
            .to_string(),
        };
    }

    // Store (Appx) uninstall
    if app.source == "store" {
        let pkg = app.uninstall_string.trim();
        let valid_pkg = !pkg.is_empty()
            && pkg
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+' | '~'));
        if !valid_pkg {
            let lo = scan_app_leftovers(&app, "post_uninstall");
            return UninstallLaunchResult {
                ok: false,
                app_id: app.id,
                app_name: app.name,
                exited: false,
                exit_code: None,
                leftovers: lo,
                message: tr_en("Geçersiz Store paket adı.", "Invalid Store package name.").to_string(),
            };
        }
        let ps = format!("Remove-AppxPackage -Package '{pkg}'");
        let (ok, _, err) = run_hidden_output(
            &["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps],
            60.0,
        );
        thread::sleep(Duration::from_millis(600));
        let leftovers = scan_app_leftovers(&app, "post_uninstall");
        return UninstallLaunchResult {
            ok,
            app_id: app.id,
            app_name: app.name.clone(),
            exited: true,
            exit_code: Some(if ok { 0 } else { 1 }),
            leftovers,
            message: if ok {
                tr_en_string(
                    format!("'{}' kaldırıldı. Kalıntılar tarandı.", app.name),
                    format!("'{}' removed. Leftovers scanned.", app.name),
                )
            } else {
                tr_en_string(
                    format!("Store uygulaması kaldırılamadı: {err}"),
                    format!("Could not remove Store app: {err}"),
                )
            },
        };
    }

    // Win32 Desktop uninstall
    let (mut prog, mut args) = parse_uninstall_cmdline(&app.uninstall_string);
    if prog.is_empty() {
        let leftovers = scan_app_leftovers(&app, "force_remove");
        return UninstallLaunchResult {
            ok: false,
            app_id: app.id,
            app_name: app.name,
            exited: false,
            exit_code: None,
            leftovers,
            message: tr_en(
                "Bu uygulamanın kaldırma komutu bulunamadı. 'Zorla Kaldır' seçeneğini kullanabilirsiniz.",
                "No uninstaller command found for this app. You can use 'Force Remove'.",
            )
            .to_string(),
        };
    }

    if prog.to_ascii_lowercase().contains("msiexec") {
        prog = "msiexec.exe".to_string();
        args = normalize_msi_args(&args);
    }

    // Launch with ShellExecuteExW so Windows handles quotes, GUI window, and UAC cleanly,
    // and wait up to 5 minutes for the uninstaller wizard to finish.
    let (mut launched, mut exit_code) = shell_execute_wait(&prog, &args, false, 1, 300_000);
    if !launched {
        // Retry with explicit runas if elevation was required
        let (ok2, code2) = shell_execute_wait(&prog, &args, true, 1, 300_000);
        launched = ok2;
        exit_code = code2;
    }

    if !launched {
        // Last fallback: try raw cmd /C start /wait if uninstall_string had complex shell syntax
        let mut c = Command::new("cmd.exe");
        c.args(["/C", &app.uninstall_string]);
        if let Ok(mut child) = c.spawn() {
            launched = true;
            exit_code = child.wait().ok().and_then(|s| s.code());
        }
    }

    // Give Inno/NSIS child stub uninstallers a brief settle window before leftover scan
    thread::sleep(Duration::from_millis(900));
    let leftovers = scan_app_leftovers(&app, "post_uninstall");

    let msg = if !launched {
        tr_en(
            "Kaldırıcı başlatılamadı (iptal edilmiş veya bozuk olabilir). 'Zorla Kaldır' kullanabilirsiniz.",
            "Could not start uninstaller (may be canceled or broken). You can use 'Force Remove'.",
        )
        .to_string()
    } else if leftovers.still_installed {
        tr_en(
            "Kaldırma işlemi tamamlandı veya iptal edildi. Kalan öğeler aşağıda listelendi.",
            "Uninstaller finished or was canceled. Remaining items are listed below.",
        )
        .to_string()
    } else {
        tr_en(
            "Uygulama kaldırıldı! Tespit edilen kalıntılar aşağıda listelendi.",
            "App uninstalled! Detected leftovers are listed below.",
        )
        .to_string()
    };

    UninstallLaunchResult {
        ok: launched,
        app_id: app.id,
        app_name: app.name,
        exited: launched,
        exit_code,
        leftovers,
        message: msg,
    }
}

// ==================== PERMANENT DELETION ENGINE (NO RECYCLE BIN, NO BACKUP) ====================

#[cfg(windows)]
#[allow(clippy::permissions_set_readonly_false)]
fn clear_readonly_recursive(path: &Path) {
    if let Ok(meta) = fs::metadata(path) {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = fs::set_permissions(path, perms);
        }
    }
    if path.is_dir() {
        for ent in WalkDir::new(path).into_iter().flatten() {
            if let Ok(meta) = ent.metadata() {
                let mut perms = meta.permissions();
                if perms.readonly() {
                    perms.set_readonly(false);
                    let _ = fs::set_permissions(ent.path(), perms);
                }
            }
        }
    }
}

#[cfg(not(windows))]
fn clear_readonly_recursive(_path: &Path) {}

fn delete_fs_permanent(path_str: &str) -> Result<u64, String> {
    if !is_safe_delete_path(path_str) {
        return Err(format!("Blocked unsafe path: {path_str}"));
    }
    let p = Path::new(path_str);
    if !p.exists() {
        return Ok(0);
    }
    let bytes = calc_dir_size_bounded(p);
    clear_readonly_recursive(p);
    let res = if p.is_dir() {
        fs::remove_dir_all(p)
    } else {
        fs::remove_file(p)
    };
    match res {
        Ok(()) => Ok(bytes),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(windows)]
fn delete_reg_permanent(full_path: &str) -> Result<(), String> {
    if !is_safe_delete_reg_path(full_path) {
        return Err(format!("Blocked unsafe registry path: {full_path}"));
    }
    let trimmed = full_path.trim().trim_end_matches('\\');
    let (hive_raw, subkey) = if let Some(rest) = trimmed
        .strip_prefix("HKCU\\")
        .or_else(|| trimmed.strip_prefix("HKEY_CURRENT_USER\\"))
    {
        (HKEY_CURRENT_USER, rest)
    } else if let Some(rest) = trimmed
        .strip_prefix("HKLM\\")
        .or_else(|| trimmed.strip_prefix("HKEY_LOCAL_MACHINE\\"))
    {
        (HKEY_LOCAL_MACHINE, rest)
    } else {
        return Err("Unsupported registry hive".to_string());
    };

    let hive = RegKey::predef(hive_raw);
    match hive.delete_subkey_all(subkey) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(not(windows))]
fn delete_reg_permanent(_full_path: &str) -> Result<(), String> {
    Err("Registry deletion is Windows-only".to_string())
}

#[cfg(windows)]
fn reg_path_exists(full_path: &str) -> bool {
    let trimmed = full_path.trim().trim_end_matches('\\');
    let (hive_raw, subkey) = if let Some(rest) = trimmed
        .strip_prefix("HKCU\\")
        .or_else(|| trimmed.strip_prefix("HKEY_CURRENT_USER\\"))
    {
        (HKEY_CURRENT_USER, rest)
    } else if let Some(rest) = trimmed
        .strip_prefix("HKLM\\")
        .or_else(|| trimmed.strip_prefix("HKEY_LOCAL_MACHINE\\"))
    {
        (HKEY_LOCAL_MACHINE, rest)
    } else {
        return false;
    };
    RegKey::predef(hive_raw).open_subkey(subkey).is_ok()
}

#[cfg(not(windows))]
fn reg_path_exists(_full_path: &str) -> bool {
    false
}

fn to_ps_registry_path(full_path: &str) -> String {
    let trimmed = full_path.trim().trim_end_matches('\\');
    if let Some(rest) = trimmed.strip_prefix("HKCU\\") {
        format!("Registry::HKEY_CURRENT_USER\\{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("HKLM\\") {
        format!("Registry::HKEY_LOCAL_MACHINE\\{rest}")
    } else if trimmed.starts_with("HKEY_") {
        format!("Registry::{trimmed}")
    } else {
        trimmed.to_string()
    }
}

/// Run a single elevated PowerShell batch to permanently delete remaining locked/HKLM/Program Files items.
fn purge_elevated_batch(fs_paths: &[String], reg_paths: &[String]) -> bool {
    if !cfg!(windows) || (fs_paths.is_empty() && reg_paths.is_empty()) {
        return false;
    }
    let mut lines: Vec<String> = Vec::new();
    for p in fs_paths {
        if is_safe_delete_path(p) {
            let esc = p.replace('\'', "''");
            lines.push(format!(
                "if (Test-Path -LiteralPath '{esc}') {{ Remove-Item -LiteralPath '{esc}' -Recurse -Force -ErrorAction SilentlyContinue }}"
            ));
        }
    }
    for r in reg_paths {
        if is_safe_delete_reg_path(r) {
            let ps_r = to_ps_registry_path(r).replace('\'', "''");
            lines.push(format!(
                "if (Test-Path -LiteralPath '{ps_r}') {{ Remove-Item -LiteralPath '{ps_r}' -Recurse -Force -ErrorAction SilentlyContinue }}"
            ));
        }
    }
    if lines.is_empty() {
        return false;
    }
    let script = lines.join("; ");
    let params = format!("-NoProfile -WindowStyle Hidden -Command \"{script}\"");
    let (ok, _) = shell_execute_wait("powershell.exe", &params, true, 0, 25_000);
    if !ok {
        // Fallback to fire-and-poll shell_execute_elevated if ShellExecuteExW failed
        if !shell_execute_elevated("powershell.exe", &params, 0) {
            return false;
        }
        thread::sleep(Duration::from_millis(1800));
    }
    true
}

/// Permanently delete selected leftover files, folders, and registry keys (NO Recycle Bin, NO Backup).
pub fn purge_leftovers_permanent(
    fs_paths: &[String],
    reg_paths: &[String],
    kill_install_dir: Option<&str>,
) -> PurgeLeftoversResult {
    let mut killed_procs = 0usize;
    if let Some(dir) = kill_install_dir
        && !dir.trim().is_empty()
    {
        killed_procs = kill_processes_in_dir(dir);
    }

    let mut deleted_fs_count = 0usize;
    let mut deleted_reg_count = 0usize;
    let mut freed_bytes: u64 = 0;
    let mut pending_fs: Vec<(String, u64)> = Vec::new();
    let mut pending_reg: Vec<String> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    // Pass 1: Direct Rust deletion (instant for HKCU / AppData / user installs)
    for raw in fs_paths {
        let p = raw.trim().to_string();
        if p.is_empty() {
            continue;
        }
        if !is_safe_delete_path(&p) {
            errors.push(format!("Güvenlik engeli (sistem yolu): {p}"));
            continue;
        }
        let est_bytes = calc_dir_size_bounded(Path::new(&p));
        match delete_fs_permanent(&p) {
            Ok(b) => {
                deleted_fs_count += 1;
                freed_bytes = freed_bytes.saturating_add(b);
            }
            Err(_) => {
                pending_fs.push((p, est_bytes));
            }
        }
    }

    for raw in reg_paths {
        let r = raw.trim().to_string();
        if r.is_empty() {
            continue;
        }
        if !is_safe_delete_reg_path(&r) {
            errors.push(format!("Güvenlik engeli (sistem kayıt anahtarı): {r}"));
            continue;
        }
        match delete_reg_permanent(&r) {
            Ok(()) => {
                deleted_reg_count += 1;
            }
            Err(_) => {
                pending_reg.push(r);
            }
        }
    }

    // Pass 2: Single UAC-elevated batch if Program Files / HKLM items needed Admin permission
    let mut used_elevation = false;
    if (!pending_fs.is_empty() || !pending_reg.is_empty()) && !is_windows_admin() {
        let fs_only: Vec<String> = pending_fs.iter().map(|(p, _)| p.clone()).collect();
        used_elevation = purge_elevated_batch(&fs_only, &pending_reg);
    }

    let mut failed_count = 0usize;
    for (p, est_bytes) in pending_fs {
        if !Path::new(&p).exists() {
            deleted_fs_count += 1;
            freed_bytes = freed_bytes.saturating_add(est_bytes);
        } else {
            failed_count += 1;
            errors.push(tr_en_string(
                format!("Silinemedi (kullanımda veya izin reddedildi): {p}"),
                format!("Could not delete (in use or permission denied): {p}"),
            ));
        }
    }
    for r in pending_reg {
        if !reg_path_exists(&r) {
            deleted_reg_count += 1;
        } else {
            failed_count += 1;
            errors.push(tr_en_string(
                format!("Kayıt anahtarı silinemedi: {r}"),
                format!("Could not delete registry key: {r}"),
            ));
        }
    }

    let ok = (deleted_fs_count + deleted_reg_count) > 0 || failed_count == 0;
    let freed_human = format_bytes(freed_bytes);
    let message = if failed_count == 0 {
        tr_en_string(
            format!(
                "Kalıcı olarak silindi: {deleted_fs_count} klasör/dosya, {deleted_reg_count} kayıt anahtarı ({freed_human})."
            ),
            format!(
                "Permanently deleted: {deleted_fs_count} file/folder(s), {deleted_reg_count} registry key(s) ({freed_human})."
            ),
        )
    } else if deleted_fs_count + deleted_reg_count > 0 {
        tr_en_string(
            format!(
                "{deleted_fs_count} klasör/dosya ve {deleted_reg_count} kayıt anahtarı silindi; {failed_count} öğe kullanımda olduğu için atlandı."
            ),
            format!(
                "Deleted {deleted_fs_count} file/folder(s) and {deleted_reg_count} registry key(s); {failed_count} item(s) could not be removed."
            ),
        )
    } else {
        tr_en(
            "Seçili öğeler silinemedi (yönetici izni reddedildi veya dosyalar kullanımda).",
            "Selected items could not be deleted (admin prompt canceled or files in use).",
        )
        .to_string()
    };

    PurgeLeftoversResult {
        ok,
        deleted_fs_count,
        deleted_reg_count,
        killed_procs,
        failed_count,
        freed_bytes,
        freed_human,
        used_elevation,
        errors,
        message,
    }
}

// ==================== UNIT TESTS ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_delete_path_blocks_system_roots() {
        assert!(!is_safe_delete_path(r"C:\"));
        assert!(!is_safe_delete_path(r"C:\Windows"));
        assert!(!is_safe_delete_path(r"C:\Windows\System32"));
        assert!(!is_safe_delete_path(r"C:\Program Files"));
        assert!(!is_safe_delete_path(r"C:\Program Files (x86)"));
        assert!(!is_safe_delete_path(r"C:\Program Files\Common Files"));
        assert!(!is_safe_delete_path(r"C:\Program Files\WindowsApps"));
        assert!(!is_safe_delete_path(r"C:\ProgramData"));
        assert!(!is_safe_delete_path(r"C:\ProgramData\Microsoft"));
        assert!(!is_safe_delete_path(r"C:\Users"));
        assert!(!is_safe_delete_path(r"C:\Users\user"));
        assert!(!is_safe_delete_path(r"C:\Users\user\AppData"));
        assert!(!is_safe_delete_path(r"C:\Users\user\AppData\Local"));
        assert!(!is_safe_delete_path(r"C:\Users\user\AppData\Roaming\Microsoft"));
    }

    #[test]
    fn test_safe_delete_path_allows_specific_app_dirs() {
        assert!(is_safe_delete_path(r"C:\Program Files\7-Zip"));
        assert!(is_safe_delete_path(r"C:\Users\user\AppData\Local\Discord"));
        assert!(is_safe_delete_path(r"C:\Users\user\AppData\Roaming\Spotify"));
        assert!(is_safe_delete_path(r"C:\ProgramData\SomeVendor\SomeApp"));
    }

    #[test]
    fn test_safe_delete_reg_path_guards() {
        assert!(!is_safe_delete_reg_path(r"HKLM\SOFTWARE"));
        assert!(!is_safe_delete_reg_path(r"HKLM\SOFTWARE\Microsoft"));
        assert!(!is_safe_delete_reg_path(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"));
        assert!(!is_safe_delete_reg_path(r"HKCU\SOFTWARE\Microsoft"));
        assert!(!is_safe_delete_reg_path(r"HKLM\SYSTEM\CurrentControlSet"));
        assert!(!is_safe_delete_reg_path(r"HKCU\SOFTWARE\Google"));
        assert!(is_safe_delete_reg_path(r"HKCU\SOFTWARE\Discord"));
        assert!(is_safe_delete_reg_path(r"HKLM\SOFTWARE\7-Zip"));
        assert!(is_safe_delete_reg_path(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\7-Zip"));
        assert!(is_safe_delete_reg_path(r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\MyApp"));
    }

    #[test]
    fn test_parse_uninstall_cmdline_and_msi() {
        let (p, a) = parse_uninstall_cmdline(r#""C:\Program Files\Foo Bar\unins000.exe" /SILENT"#);
        assert_eq!(p, r"C:\Program Files\Foo Bar\unins000.exe");
        assert_eq!(a, "/SILENT");

        let (p2, a2) = parse_uninstall_cmdline(r"C:\Program Files\App\uninstall.exe /S");
        assert_eq!(p2, r"C:\Program Files\App\uninstall.exe");
        assert_eq!(a2, "/S");

        assert_eq!(normalize_msi_args("/I{1234-5678}"), "/X{1234-5678}");
    }

    #[test]
    fn test_clean_app_name_and_date() {
        assert_eq!(clean_app_name("7-Zip 24.08 (x64)"), "7-Zip");
        assert_eq!(clean_app_name("Discord 1.0.9163"), "Discord");
        assert_eq!(normalize_install_date("20261211"), "2026-12-11");
    }
}
