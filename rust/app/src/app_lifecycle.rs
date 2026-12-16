use std::cmp::Ordering;

use chrono::Local;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::i18n::{tr_en, tr_en_string};
use crate::settings_store::{load_settings, save_setting};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_UPDATE_REPO: &str = "zeitfiel-dev/core-optimizer";
const RUN_VALUE_NAME: &str = "CoreOptimizer";
const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_SUBKEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

#[derive(Debug, Clone, Serialize)]
pub struct AutostartStatus {
    pub enabled: bool,
    pub command: String,
    pub current_exe: String,
    pub starts_minimized: bool,
    pub path_matches_current: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub ok: bool,
    pub status: String, // "up_to_date" | "update_available" | "not_configured" | "error"
    pub current_version: String,
    pub latest_version: String,
    pub repo: String,
    pub release_url: String,
    pub release_notes: String,
    pub checked_at: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppLifecycleStatus {
    pub ok: bool,
    pub version: String,
    pub autostart: AutostartStatus,
    pub update_repo: String,
}

pub fn format_autostart_command(exe_path: &str) -> String {
    let trimmed = exe_path.trim().trim_matches('"');
    format!("\"{trimmed}\" --minimized")
}

pub fn validate_github_repo(raw: &str) -> Option<String> {
    let s = raw
        .trim()
        .trim_start_matches("https://github.com/")
        .trim_start_matches("http://github.com/")
        .trim_end_matches('/')
        .trim_end_matches(".git");
    let mut parts = s.split('/');
    let owner = parts.next()?.trim();
    let repo = parts.next()?.trim();
    if parts.next().is_some() || owner.is_empty() || repo.is_empty() {
        return None;
    }
    let valid_part = |p: &str| {
        p.len() <= 100
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    if valid_part(owner) && valid_part(repo) {
        Some(format!("{owner}/{repo}"))
    } else {
        None
    }
}

pub fn is_safe_github_release_url(url: &str) -> bool {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://github.com/") {
        return false;
    }
    !trimmed
        .chars()
        .any(|c| c.is_whitespace() || c == '"' || c == '\'')
}

pub fn parse_semver_tuple(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let main_part = clean.split(['-', '+']).next().unwrap_or("");
    let mut nums = main_part.split('.').map(|s| s.parse::<u64>().ok());
    let major = nums.next()??;
    let minor = nums.next().flatten().unwrap_or(0);
    let patch = nums.next().flatten().unwrap_or(0);
    Some((major, minor, patch))
}

pub fn compare_semver(current: &str, latest: &str) -> Ordering {
    match (parse_semver_tuple(current), parse_semver_tuple(latest)) {
        (Some(a), Some(b)) => a.cmp(&b),
        _ => current.trim().cmp(latest.trim()),
    }
}

pub fn get_saved_update_repo() -> String {
    let saved = load_settings();
    match saved.get("update_repo").and_then(Value::as_str) {
        Some(raw) => raw.trim().to_string(),
        None => DEFAULT_UPDATE_REPO.to_string(),
    }
}

pub fn get_autostart_status() -> AutostartStatus {
    let current_exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;

        let cmd = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(RUN_SUBKEY)
            .ok()
            .and_then(|k| k.get_value::<String, _>(RUN_VALUE_NAME).ok())
            .unwrap_or_default();

        let approved_enabled = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(APPROVED_SUBKEY)
            .ok()
            .and_then(|k| k.get_raw_value(RUN_VALUE_NAME).ok())
            .map(|v| v.bytes.first().map(|b| (b & 1) == 0).unwrap_or(true))
            .unwrap_or(true);

        let has_cmd = !cmd.trim().is_empty();
        let enabled = has_cmd && approved_enabled;
        let starts_minimized = cmd.to_ascii_lowercase().contains("--minimized")
            || cmd.to_ascii_lowercase().contains("--tray");
        let path_matches_current = !current_exe.is_empty()
            && cmd
                .to_ascii_lowercase()
                .contains(&current_exe.to_ascii_lowercase());

        AutostartStatus {
            enabled,
            command: cmd,
            current_exe,
            starts_minimized,
            path_matches_current,
        }
    }

    #[cfg(not(windows))]
    {
        AutostartStatus {
            enabled: false,
            command: String::new(),
            current_exe,
            starts_minimized: false,
            path_matches_current: false,
        }
    }
}

pub fn set_autostart(enable: bool) -> (bool, String, AutostartStatus) {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE, RegType};
        use winreg::{RegKey, RegValue};

        if enable {
            let Ok(exe) = std::env::current_exe() else {
                return (
                    false,
                    tr_en(
                        "Uygulama yürütülebilir dosya yolu okunamadı.",
                        "Could not resolve current executable path.",
                    )
                    .into(),
                    get_autostart_status(),
                );
            };
            let cmd = format_autostart_command(&exe.to_string_lossy());
            let write_res = RegKey::predef(HKEY_CURRENT_USER)
                .create_subkey(RUN_SUBKEY)
                .and_then(|(k, _)| k.set_value(RUN_VALUE_NAME, &cmd));
            if let Err(e) = write_res {
                return (false, e.to_string(), get_autostart_status());
            }
            // Ensure Windows StartupApproved allows CoreOptimizer to start
            if let Ok((ak, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(APPROVED_SUBKEY) {
                let rv = RegValue {
                    bytes: vec![0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                    vtype: RegType::REG_BINARY,
                };
                let _ = ak.set_raw_value(RUN_VALUE_NAME, &rv);
            }
            save_setting("start_with_windows", json!(true));
            let st = get_autostart_status();
            (
                true,
                tr_en(
                    "Windows ile simge durumunda başlatma etkinleştirildi (HKCU\\Run).",
                    "Silent start with Windows (tray mode) enabled (HKCU\\Run).",
                )
                .into(),
                st,
            )
        } else {
            if let Ok(k) =
                RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN_SUBKEY, KEY_SET_VALUE)
            {
                let _ = k.delete_value(RUN_VALUE_NAME);
            }
            save_setting("start_with_windows", json!(false));
            let st = get_autostart_status();
            (
                true,
                tr_en(
                    "Windows ile otomatik başlatma kapatıldı.",
                    "Start with Windows disabled.",
                )
                .into(),
                st,
            )
        }
    }

    #[cfg(not(windows))]
    {
        let _ = enable;
        (
            false,
            tr_en("Yalnızca Windows desteklenir.", "Windows only.").into(),
            get_autostart_status(),
        )
    }
}

pub fn get_app_lifecycle_status() -> AppLifecycleStatus {
    AppLifecycleStatus {
        ok: true,
        version: APP_VERSION.to_string(),
        autostart: get_autostart_status(),
        update_repo: get_saved_update_repo(),
    }
}

#[derive(Deserialize)]
struct GhReleasePayload {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: String,
}

pub fn check_for_updates(override_repo: Option<&str>) -> UpdateCheckResult {
    let checked_at = Local::now().format("%H:%M:%S").to_string();
    let repo_raw = match override_repo {
        Some(r) => {
            let trimmed = r.trim();
            if trimmed.is_empty() {
                save_setting("update_repo", json!(""));
                String::new()
            } else if let Some(clean) = validate_github_repo(trimmed) {
                save_setting("update_repo", json!(clean));
                clean
            } else {
                return UpdateCheckResult {
                    ok: false,
                    status: "error".into(),
                    current_version: APP_VERSION.into(),
                    latest_version: String::new(),
                    repo: trimmed.to_string(),
                    release_url: String::new(),
                    release_notes: String::new(),
                    checked_at,
                    message: tr_en(
                        "Geçersiz GitHub depo formatı — örn: kullanici/core-optimizer",
                        "Invalid GitHub repository format — e.g. owner/core-optimizer",
                    )
                    .into(),
                };
            }
        }
        None => get_saved_update_repo(),
    };

    if repo_raw.is_empty() {
        return UpdateCheckResult {
            ok: true,
            status: "not_configured".into(),
            current_version: APP_VERSION.into(),
            latest_version: String::new(),
            repo: String::new(),
            release_url: String::new(),
            release_notes: String::new(),
            checked_at,
            message: tr_en(
                "Güncelleme deposu henüz tanımlı değil — GitHub 'kullanici/repo' adresinizi kaydedip tek tıkla sürüm kontrolü yapabilirsiniz.",
                "Update repository not configured yet — enter your GitHub 'owner/repo' to check latest releases in 1 click.",
            )
            .into(),
        };
    }

    let api_url = format!("https://api.github.com/repos/{repo_raw}/releases/latest");
    let ua = format!("CoreOptimizer/{APP_VERSION}");
    let headers = [
        ("User-Agent", ua.as_str()),
        ("Accept", "application/vnd.github+json"),
    ];
    let http_res = crate::win_http::http_request("GET", &api_url, &headers, None, 10_000);
    let stdout = match http_res {
        Ok(resp) if (200..300).contains(&resp.status) && !resp.body.is_empty() => resp.body,
        Ok(resp) => {
            return UpdateCheckResult {
                ok: false,
                status: "error".into(),
                current_version: APP_VERSION.into(),
                latest_version: String::new(),
                repo: repo_raw,
                release_url: String::new(),
                release_notes: String::new(),
                checked_at,
                message: tr_en_string(
                    format!(
                        "GitHub sürüm bilgisine ulaşılamadı (HTTP {}) — depo adını veya sürüm yayınını kontrol edin.",
                        resp.status
                    ),
                    format!(
                        "Could not reach GitHub releases (HTTP {}) — check repository name or published release.",
                        resp.status
                    ),
                ),
            };
        }
        Err((_, detail)) => {
            return UpdateCheckResult {
                ok: false,
                status: "error".into(),
                current_version: APP_VERSION.into(),
                latest_version: String::new(),
                repo: repo_raw,
                release_url: String::new(),
                release_notes: String::new(),
                checked_at,
                message: if detail.is_empty() {
                    tr_en(
                        "GitHub sürüm bilgisine ulaşılamadı (internet bağlantısı veya depo adını kontrol edin).",
                        "Could not reach GitHub releases (check internet connection or repo name).",
                    )
                    .into()
                } else {
                    tr_en_string(
                        format!("Sürüm kontrolü başarısız: {detail}"),
                        format!("Update check failed: {detail}"),
                    )
                },
            };
        }
    };

    let parsed: Result<GhReleasePayload, _> = serde_json::from_str(stdout.trim());
    let Ok(rel) = parsed else {
        return UpdateCheckResult {
            ok: false,
            status: "error".into(),
            current_version: APP_VERSION.into(),
            latest_version: String::new(),
            repo: repo_raw,
            release_url: String::new(),
            release_notes: String::new(),
            checked_at,
            message: tr_en(
                "GitHub yanıtı çözümlenemedi.",
                "Could not parse GitHub release response.",
            )
            .into(),
        };
    };

    let latest = rel
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    let release_url = if is_safe_github_release_url(&rel.html_url) {
        rel.html_url
    } else {
        format!("https://github.com/{repo_raw}/releases/latest")
    };
    let notes_preview: String = rel.body.trim().chars().take(420).collect();

    if latest.is_empty() {
        return UpdateCheckResult {
            ok: true,
            status: "up_to_date".into(),
            current_version: APP_VERSION.into(),
            latest_version: APP_VERSION.into(),
            repo: repo_raw,
            release_url,
            release_notes: notes_preview,
            checked_at,
            message: tr_en(
                "Depoda yayınlanmış sürüm etiketi bulunamadı.",
                "No published release tag found in repository.",
            )
            .into(),
        };
    }

    let cmp = compare_semver(APP_VERSION, &latest);
    if cmp == Ordering::Less {
        UpdateCheckResult {
            ok: true,
            status: "update_available".into(),
            current_version: APP_VERSION.into(),
            latest_version: latest.clone(),
            repo: repo_raw,
            release_url,
            release_notes: notes_preview,
            checked_at,
            message: tr_en_string(
                format!("Yeni sürüm mevcut: v{latest} (mevcut: v{APP_VERSION})"),
                format!("New version available: v{latest} (current: v{APP_VERSION})"),
            ),
        }
    } else {
        UpdateCheckResult {
            ok: true,
            status: "up_to_date".into(),
            current_version: APP_VERSION.into(),
            latest_version: latest.clone(),
            repo: repo_raw,
            release_url,
            release_notes: notes_preview,
            checked_at,
            message: tr_en_string(
                format!("Core Optimizer güncel (v{APP_VERSION})."),
                format!("Core Optimizer is up to date (v{APP_VERSION})."),
            ),
        }
    }
}

pub fn open_github_release_url(url: &str) -> (bool, String) {
    if !is_safe_github_release_url(url) {
        return (
            false,
            tr_en(
                "Yalnızca güvenli https://github.com/ sürüm bağlantıları açılabilir.",
                "Only verified https://github.com/ release URLs can be opened.",
            )
            .into(),
        );
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let to_wide = |s: &str| -> Vec<u16> {
            std::ffi::OsStr::new(s)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        };
        let verb = to_wide("open");
        let target = to_wide(url.trim());
        // SAFETY: Null-terminated UTF-16 strings live across ShellExecuteW.
        let rc = unsafe {
            windows_sys::Win32::UI::Shell::ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            )
        };
        if (rc as isize) > 32 {
            (
                true,
                tr_en(
                    "Sürüm sayfası tarayıcıda açıldı.",
                    "Opened release page in browser.",
                )
                .into(),
            )
        } else {
            (
                false,
                tr_en("Tarayıcı başlatılamadı.", "Could not launch browser.").into(),
            )
        }
    }
    #[cfg(not(windows))]
    {
        (false, "Windows only.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_github_repo_slugs_safely() {
        assert_eq!(
            validate_github_repo("myuser/core-optimizer"),
            Some("myuser/core-optimizer".into())
        );
        assert_eq!(
            validate_github_repo("https://github.com/myuser/core-optimizer.git"),
            Some("myuser/core-optimizer".into())
        );
        assert_eq!(validate_github_repo("bad;rm -rf /"), None);
        assert_eq!(validate_github_repo("onlyonepart"), None);
        assert_eq!(validate_github_repo("a/b/c"), None);
    }

    #[test]
    fn compares_semantic_versions_accurately() {
        assert_eq!(compare_semver("0.1.0", "v0.2.0"), Ordering::Less);
        assert_eq!(compare_semver("0.1.0", "v0.1.0"), Ordering::Equal);
        assert_eq!(compare_semver("1.0.2", "v0.9.9"), Ordering::Greater);
        assert_eq!(compare_semver("0.1.0", "0.1.1-beta"), Ordering::Less);
    }

    #[test]
    fn formats_autostart_command_with_minimized_flag() {
        assert_eq!(
            format_autostart_command(r"C:\Apps\Core Optimizer\CoreOptimizer.exe"),
            r#""C:\Apps\Core Optimizer\CoreOptimizer.exe" --minimized"#
        );
    }

    #[test]
    fn restricts_release_urls_to_https_github() {
        assert!(is_safe_github_release_url(
            "https://github.com/owner/repo/releases/tag/v1.0.0"
        ));
        assert!(!is_safe_github_release_url(
            "http://evil.example/malware.exe"
        ));
        assert!(!is_safe_github_release_url(
            "https://github.com/a/b && calc"
        ));
    }
}
