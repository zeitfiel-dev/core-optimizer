use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Value, json};
use walkdir::WalkDir;

use crate::ai_qa_library::normalize_tr;
use crate::i18n::{tr_en, tr_en_string};
use crate::scanner::{env_path, format_bytes};

#[derive(Debug, Clone, Serialize)]
pub struct InstalledAppInfo {
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub size_mb: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppCacheReport {
    pub id: &'static str,
    pub display_name: &'static str,
    pub installed: bool,
    pub cache_bytes: u64,
    pub code_gpu_bytes: u64,
    pub total_bytes: u64,
    pub file_count: usize,
}

type AppsCacheEntry = (Instant, Vec<InstalledAppInfo>);

static APPS_CACHE: OnceLock<Mutex<Option<AppsCacheEntry>>> = OnceLock::new();

fn apps_cache() -> &'static Mutex<Option<AppsCacheEntry>> {
    APPS_CACHE.get_or_init(|| Mutex::new(None))
}

/// Normalizes common Turkish/keyboard typos for browser names, cache terms, and installed app queries
/// so "brawe tarayıcı önbelleğimin ne kadar" and "brave tarayıcı önbeleğim ne kadar" resolve identically.
pub fn normalize_app_query(input: &str) -> String {
    let base = normalize_tr(input);
    let mut out = String::with_capacity(base.len() + 16);
    for (idx, tok) in base.split_whitespace().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let mapped = match tok {
            "brawe" | "brav" | "breyv" | "brve" => "brave",
            "chorme" | "chome" | "krome" | "krom" | "crome" => "chrome",
            "fayirfoks" | "firefoks" | "firfox" | "ff" => "firefox",
            "opra" | "oprea" => "opera",
            "edg" | "ej" => "edge",
            "discrod" | "diskord" | "dc" => "discord",
            "spotifi" | "spotfy" => "spotify",
            "uygulamlar" | "uygulamalarim" | "uygulamalarin" | "programlarim" | "programlar" => {
                "uygulamalar"
            }
            other
                if other.starts_with("onbelek")
                    || other.starts_with("onbeleg")
                    || other.starts_with("onbellek")
                    || other.starts_with("onbelleg") =>
            {
                "onbellek"
            }
            other => other,
        };
        out.push_str(mapped);
    }
    out
}

fn dir_size_and_count(root: &Path, max_files: usize) -> (u64, usize) {
    if !root.exists() {
        return (0, 0);
    }
    let mut bytes = 0u64;
    let mut files = 0usize;
    for entry in WalkDir::new(root)
        .follow_links(false)
        .max_depth(8)
        .into_iter()
        .flatten()
    {
        if entry.file_type().is_file() {
            if let Ok(md) = entry.metadata() {
                bytes = bytes.saturating_add(md.len());
            }
            files += 1;
            if files >= max_files {
                break;
            }
        }
    }
    (bytes, files)
}

fn scan_chromium_user_data(user_data_dir: &Path) -> (bool, u64, u64, usize) {
    if !user_data_dir.exists() {
        return (false, 0, 0, 0);
    }
    let mut profile_dirs: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(user_data_dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if !p.is_dir() {
                continue;
            }
            let name = ent.file_name().to_string_lossy().to_string();
            if name == "Default" || name.starts_with("Profile ") || name == "Guest Profile" {
                profile_dirs.push(p);
            }
        }
    }
    if profile_dirs.is_empty() {
        profile_dirs.push(user_data_dir.to_path_buf());
    }

    let mut web_b = 0u64;
    let mut aux_b = 0u64;
    let mut files = 0usize;

    for prof in profile_dirs {
        for rel in [r"Cache\Cache_Data", "Cache", r"Media Cache"] {
            let p = prof.join(rel);
            if p.exists() {
                let (b, f) = dir_size_and_count(&p, 25_000);
                web_b = web_b.saturating_add(b);
                files = files.saturating_add(f);
                if rel == r"Cache\Cache_Data" {
                    // Avoid double-counting Cache\Cache_Data inside Cache
                    break;
                }
            }
        }
        for rel in [
            "Code Cache",
            "GPUCache",
            "DawnCache",
            "DawnGraphiteCache",
            "DawnWebGPUCache",
        ] {
            let p = prof.join(rel);
            if p.exists() {
                let (b, f) = dir_size_and_count(&p, 20_000);
                aux_b = aux_b.saturating_add(b);
                files = files.saturating_add(f);
            }
        }
    }

    (true, web_b, aux_b, files)
}

pub fn measure_app_cache(target_id: &str) -> AppCacheReport {
    let local = env_path("LOCALAPPDATA")
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Local"));
    let roaming =
        env_path("APPDATA").unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Roaming"));

    let (display_name, installed, cache_bytes, code_gpu_bytes, file_count) = match target_id {
        "brave" => {
            let (inst, w, a, f) =
                scan_chromium_user_data(&local.join(r"BraveSoftware\Brave-Browser\User Data"));
            ("Brave", inst, w, a, f)
        }
        "chrome" => {
            let (inst, w, a, f) = scan_chromium_user_data(&local.join(r"Google\Chrome\User Data"));
            ("Google Chrome", inst, w, a, f)
        }
        "edge" => {
            let (inst, w, a, f) = scan_chromium_user_data(&local.join(r"Microsoft\Edge\User Data"));
            ("Microsoft Edge", inst, w, a, f)
        }
        "vivaldi" => {
            let (inst, w, a, f) = scan_chromium_user_data(&local.join(r"Vivaldi\User Data"));
            ("Vivaldi", inst, w, a, f)
        }
        "operagx" => {
            let base_l = local.join(r"Opera Software\Opera GX Stable");
            let base_r = roaming.join(r"Opera Software\Opera GX Stable");
            let inst = base_l.exists() || base_r.exists();
            let (w1, f1) = dir_size_and_count(&base_l.join("Cache"), 25_000);
            let (w2, f2) = dir_size_and_count(&base_r.join("Cache"), 25_000);
            let (a1, f3) = dir_size_and_count(&base_r.join("Code Cache"), 15_000);
            let (a2, f4) = dir_size_and_count(&base_r.join("GPUCache"), 15_000);
            (
                "Opera GX",
                inst,
                w1.saturating_add(w2),
                a1.saturating_add(a2),
                f1 + f2 + f3 + f4,
            )
        }
        "opera" => {
            let base_l = local.join(r"Opera Software\Opera Stable");
            let base_r = roaming.join(r"Opera Software\Opera Stable");
            let inst = base_l.exists() || base_r.exists();
            let (w1, f1) = dir_size_and_count(&base_l.join("Cache"), 25_000);
            let (w2, f2) = dir_size_and_count(&base_r.join("Cache"), 25_000);
            let (a1, f3) = dir_size_and_count(&base_r.join("Code Cache"), 15_000);
            let (a2, f4) = dir_size_and_count(&base_r.join("GPUCache"), 15_000);
            (
                "Opera",
                inst,
                w1.saturating_add(w2),
                a1.saturating_add(a2),
                f1 + f2 + f3 + f4,
            )
        }
        "firefox" => {
            let prof_root = local.join(r"Mozilla\Firefox\Profiles");
            let inst = prof_root.exists();
            let mut w = 0u64;
            let mut f = 0usize;
            if let Ok(rd) = std::fs::read_dir(&prof_root) {
                for ent in rd.flatten() {
                    let c2 = ent.path().join("cache2");
                    if c2.exists() {
                        let (b, cnt) = dir_size_and_count(&c2, 25_000);
                        w = w.saturating_add(b);
                        f = f.saturating_add(cnt);
                    }
                }
            }
            ("Mozilla Firefox", inst, w, 0, f)
        }
        "discord" => {
            let base = roaming.join("discord");
            let inst = base.exists();
            let (w, f1) = dir_size_and_count(&base.join("Cache"), 25_000);
            let (a1, f2) = dir_size_and_count(&base.join("Code Cache"), 15_000);
            let (a2, f3) = dir_size_and_count(&base.join("GPUCache"), 15_000);
            ("Discord", inst, w, a1.saturating_add(a2), f1 + f2 + f3)
        }
        "spotify" => {
            let base = local.join("Spotify");
            let inst = base.exists();
            let (w, f1) = dir_size_and_count(&base.join("Data"), 20_000);
            let (a, f2) = dir_size_and_count(&base.join("Storage"), 20_000);
            ("Spotify", inst, w, a, f1 + f2)
        }
        _ => ("", false, 0, 0, 0),
    };

    let id_static: &'static str = match target_id {
        "brave" => "brave",
        "chrome" => "chrome",
        "edge" => "edge",
        "vivaldi" => "vivaldi",
        "operagx" => "operagx",
        "opera" => "opera",
        "firefox" => "firefox",
        "discord" => "discord",
        "spotify" => "spotify",
        _ => "other",
    };

    AppCacheReport {
        id: id_static,
        display_name,
        installed,
        cache_bytes,
        code_gpu_bytes,
        total_bytes: cache_bytes.saturating_add(code_gpu_bytes),
        file_count,
    }
}

pub fn measure_all_browser_caches() -> Vec<AppCacheReport> {
    [
        "brave", "chrome", "edge", "operagx", "opera", "firefox", "vivaldi",
    ]
    .iter()
    .map(|id| measure_app_cache(id))
    .filter(|r| r.installed)
    .collect()
}

#[cfg(windows)]
fn scan_installed_apps_fresh() -> Vec<InstalledAppInfo> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};

    let roots = [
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
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
    ];

    let mut seen: HashSet<String> = HashSet::new();
    let mut list: Vec<InstalledAppInfo> = Vec::new();

    for (hive, sub) in roots {
        let Ok(key) = RegKey::predef(hive).open_subkey_with_flags(sub, KEY_READ) else {
            continue;
        };
        for name_res in key.enum_keys() {
            let Ok(sub_name) = name_res else { continue };
            let Ok(app_key) = key.open_subkey_with_flags(&sub_name, KEY_READ) else {
                continue;
            };
            let sys_comp: u32 = app_key.get_value("SystemComponent").unwrap_or(0);
            if sys_comp == 1 {
                continue;
            }
            let display: String = app_key.get_value("DisplayName").unwrap_or_default();
            let display_clean = display.trim().to_string();
            if display_clean.is_empty() || display_clean.len() < 2 {
                continue;
            }
            let dedup_key = display_clean.to_ascii_lowercase();
            if !seen.insert(dedup_key) {
                continue;
            }
            let version: String = app_key.get_value("DisplayVersion").unwrap_or_default();
            let publisher: String = app_key.get_value("Publisher").unwrap_or_default();
            let size_kb: u32 = app_key.get_value("EstimatedSize").unwrap_or(0);
            list.push(InstalledAppInfo {
                name: display_clean,
                version: version.trim().to_string(),
                publisher: publisher.trim().to_string(),
                size_mb: (size_kb as u64) / 1024,
            });
        }
    }

    list.sort_by_key(|a| a.name.to_lowercase());
    list
}

#[cfg(not(windows))]
fn scan_installed_apps_fresh() -> Vec<InstalledAppInfo> {
    Vec::new()
}

pub fn get_installed_apps() -> Vec<InstalledAppInfo> {
    if let Ok(guard) = apps_cache().lock()
        && let Some((ts, ref list)) = *guard
        && ts.elapsed() < Duration::from_secs(60)
    {
        return list.clone();
    }
    let fresh = scan_installed_apps_fresh();
    if let Ok(mut guard) = apps_cache().lock() {
        *guard = Some((Instant::now(), fresh.clone()));
    }
    fresh
}

fn detect_named_cache_target(norm: &str) -> Option<&'static str> {
    if norm.contains("brave") {
        Some("brave")
    } else if norm.contains("chrome") {
        Some("chrome")
    } else if norm.contains("edge") {
        Some("edge")
    } else if norm.contains("opera gx") || norm.contains("operagx") {
        Some("operagx")
    } else if norm.contains("opera") {
        Some("opera")
    } else if norm.contains("firefox") {
        Some("firefox")
    } else if norm.contains("vivaldi") {
        Some("vivaldi")
    } else if norm.contains("discord") {
        Some("discord")
    } else if norm.contains("spotify") {
        Some("spotify")
    } else {
        None
    }
}

/// Deterministic, typo-tolerant handler for browser/app cache sizes & installed Windows apps.
pub fn try_answer_apps_or_cache_query(prompt: &str) -> Option<Value> {
    let norm = normalize_app_query(prompt);
    if norm.is_empty() {
        return None;
    }

    // 1) Browser / App Cache Size Questions ("brave tarayıcı önbelleğim ne kadar", "brawe önbellek kaç mb", "tarayıcı önbelleklerim")
    let asks_cache = norm.contains("onbellek") || norm.contains("cache");
    let asks_measurement = [
        "ne kadar", "kac mb", "kac gb", "boyut", "yer kapl", "dolu", "durum", "goster", "bak",
        "how much", "how big", "size", "check",
    ]
    .iter()
    .any(|k| norm.contains(k));
    let asks_conceptual_cache = norm.contains("nedir")
        || norm.contains("silinir mi")
        || norm.contains("zararli mi")
        || norm.contains("what is");

    if asks_cache && !asks_conceptual_cache {
        if let Some(target_id) = detect_named_cache_target(&norm) {
            let rep = measure_app_cache(target_id);
            if !rep.installed {
                return Some(json!({
                    "source": "app_cache",
                    "reply": tr_en_string(
                        format!(
                            "🌐 **{}** için bu bilgisayarda aktif bir kullanıcı profili/önbellek klasörü bulunamadı (kurulu değil veya henüz çalıştırılmamış).",
                            rep.display_name
                        ),
                        format!(
                            "🌐 No active user profile or cache folder was found for **{}** on this PC (not installed or not launched yet).",
                            rep.display_name
                        ),
                    ),
                    "actions": [
                        { "label": tr_en("◫ C: Disk Temizlemeyi Aç", "◫ Open C: Disk Cleanup"), "action": "nav", "payload": "cleanup" }
                    ]
                }));
            }
            let total_s = format_bytes(rep.total_bytes);
            let web_s = format_bytes(rep.cache_bytes);
            let aux_s = format_bytes(rep.code_gpu_bytes);
            let tip = if rep.total_bytes >= 500 * 1024 * 1024 {
                tr_en(
                    "\n\n💡 Önbellek 500 MB üzerinde — Disk Temizle sekmesinden güvenle temizleyip alan açabilirsin (oturumların ve şifrelerin korunur).",
                    "\n\n💡 Cache is over 500 MB — you can safely clean it from Disk Cleanup to reclaim space (logins & passwords stay safe).",
                )
            } else {
                tr_en(
                    "\n\n✓ Önbellek boyutu normal aralıkta; istersen yine de Disk Temizle sekmesinden tek tıkla sıfırlayabilirsin.",
                    "\n\n✓ Cache size is healthy; you can still clear it anytime from Disk Cleanup.",
                )
            };
            return Some(json!({
                "source": "app_cache",
                "reply": tr_en_string(
                    format!(
                        "🌐 **{}** Canlı Önbellek Analizi:\n• **Toplam Önbellek:** {} ({} dosya)\n• **Web / Medya Önbelleği (Cache):** {}\n• **Kod & GPU Önbelleği (Code/GPU Cache):** {}{tip}",
                        rep.display_name, total_s, rep.file_count, web_s, aux_s
                    ),
                    format!(
                        "🌐 **{}** Live Cache Analysis:\n• **Total Cache:** {} ({} files)\n• **Web / Media Cache:** {}\n• **Code & GPU Cache:** {}{tip}",
                        rep.display_name, total_s, rep.file_count, web_s, aux_s
                    ),
                ),
                "actions": [
                    { "label": tr_en("◫ C: Disk Temizlemeyi Aç", "◫ Open C: Disk Cleanup"), "action": "nav", "payload": "cleanup" }
                ]
            }));
        }

        if (norm.contains("tarayici") || norm.contains("browser")) && asks_measurement {
            let browsers = measure_all_browser_caches();
            if browsers.is_empty() {
                return Some(json!({
                    "source": "app_cache",
                    "reply": tr_en(
                        "🌐 Bu bilgisayarda desteklenen tarayıcı önbelleği (Chrome, Brave, Edge, Opera, Firefox, Vivaldi) tespit edilmedi.",
                        "🌐 No supported browser cache (Chrome, Brave, Edge, Opera, Firefox, Vivaldi) was detected on this PC.",
                    ),
                    "actions": [
                        { "label": tr_en("◫ C: Disk Temizlemeyi Aç", "◫ Open C: Disk Cleanup"), "action": "nav", "payload": "cleanup" }
                    ]
                }));
            }
            let sum_b: u64 = browsers.iter().map(|b| b.total_bytes).sum();
            let lines = browsers
                .iter()
                .map(|b| {
                    format!(
                        "  • **{}:** {} ({} dosya)",
                        b.display_name,
                        format_bytes(b.total_bytes),
                        b.file_count
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            return Some(json!({
                "source": "app_cache",
                "reply": tr_en_string(
                    format!(
                        "🌐 Kurulu Tarayıcıların Canlı Önbellek Boyutları (Toplam: **{}**):\n{lines}",
                        format_bytes(sum_b)
                    ),
                    format!(
                        "🌐 Live Browser Cache Sizes (Total: **{}**):\n{lines}",
                        format_bytes(sum_b)
                    ),
                ),
                "actions": [
                    { "label": tr_en("◫ C: Disk Temizlemeyi Aç", "◫ Open C: Disk Cleanup"), "action": "nav", "payload": "cleanup" }
                ]
            }));
        }
    }

    // 2) Installed Applications Inventory ("bilgisayarımda hangi uygulamalar yüklü", "en büyük uygulamalarım", "hangi tarayıcılar kurulu")
    let asks_browser_list = (norm.contains("hangi tarayici") || norm.contains("kurulu tarayici"))
        || (norm.contains("tarayici") && (norm.contains("yuklu") || norm.contains("kurulu")));
    if asks_browser_list {
        let browsers = measure_all_browser_caches();
        let lines = if browsers.is_empty() {
            tr_en(
                "  • Aktif tarayıcı profili bulunamadı.",
                "  • No active browser profile found.",
            )
            .to_string()
        } else {
            browsers
                .iter()
                .map(|b| {
                    format!(
                        "  • **{}** (Önbellek: {})",
                        b.display_name,
                        format_bytes(b.total_bytes)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        return Some(json!({
            "source": "installed_apps",
            "reply": tr_en_string(
                format!("🌐 Bilgisayarında Tespit Edilen Tarayıcılar ({}):\n{lines}", browsers.len()),
                format!("🌐 Browsers Detected on Your PC ({}):\n{lines}", browsers.len()),
            ),
            "actions": [
                { "label": tr_en("◫ C: Disk Temizlemeyi Aç", "◫ Open C: Disk Cleanup"), "action": "nav", "payload": "cleanup" }
            ]
        }));
    }

    let asks_all_apps = [
        "hangi uygulamalar",
        "yuklu uygulamalar",
        "kurulu uygulamalar",
        "yuklu program",
        "kurulu program",
        "en buyuk uygulama",
        "en buyuk program",
        "installed apps",
        "installed programs",
        "list my apps",
    ]
    .iter()
    .any(|p| norm.contains(p));

    if asks_all_apps {
        let apps = get_installed_apps();
        let total = apps.len();
        let mut by_size = apps.clone();
        by_size.sort_by(|a, b| b.size_mb.cmp(&a.size_mb).then_with(|| a.name.cmp(&b.name)));
        let top_lines = by_size
            .iter()
            .take(12)
            .enumerate()
            .map(|(i, a)| {
                let ver = if a.version.is_empty() {
                    String::new()
                } else {
                    format!(" v{}", a.version)
                };
                let sz = if a.size_mb >= 1024 {
                    format!(" • {:.1} GB", a.size_mb as f64 / 1024.0)
                } else if a.size_mb > 0 {
                    format!(" • {} MB", a.size_mb)
                } else {
                    String::new()
                };
                format!("  {}. **{}**{ver}{sz}", i + 1, a.name)
            })
            .collect::<Vec<_>>()
            .join("\n");
        return Some(json!({
            "source": "installed_apps",
            "reply": tr_en_string(
                format!(
                    "📦 Bilgisayarında Yüklü Uygulamalar (Toplam **{total}** kayıt • En büyük 12 tanesi):\n{top_lines}\n\n💡 Belirli bir uygulamayı merak ediyorsan adını yazabilirsin (örn: \"Discord kurulu mu?\", \"Armoury Crate nedir?\")."
                ),
                format!(
                    "📦 Installed Apps on Your PC (Total **{total}** entries • Top 12 by reported size):\n{top_lines}\n\n💡 Ask about any specific app by name (e.g. \"Is Discord installed?\")."
                ),
            ),
            "actions": [
                { "label": tr_en("🚀 Başlangıç Uygulamaları", "🚀 Startup Apps"), "action": "open_tool", "payload": "startup" },
                { "label": tr_en("◫ Disk Radarını Aç", "◫ Open Storage Radar"), "action": "nav", "payload": "cleanup" }
            ]
        }));
    }

    // 3) Specific App Installed Check ("<app> kurulu mu?", "<app> yüklü mü?", "<app> sürümüm ne?")
    let asks_is_installed = [
        "kurulu mu",
        "yuklu mu",
        "var mi",
        "is installed",
        "installed?",
    ]
    .iter()
    .any(|k| norm.contains(k));
    if asks_is_installed {
        let stop: HashSet<&str> = [
            "bilgisayarimda",
            "pc",
            "mde",
            "bende",
            "kurulu",
            "yuklu",
            "mu",
            "mi",
            "var",
            "acaba",
            "uygulamasi",
            "programi",
            "tarayici",
            "tarayicisi",
            "is",
            "installed",
            "on",
            "my",
        ]
        .into_iter()
        .collect();
        let search_terms: Vec<&str> = norm
            .split_whitespace()
            .filter(|w| w.len() >= 2 && !stop.contains(*w))
            .collect();
        if let Some(needle) = search_terms.first() {
            let apps = get_installed_apps();
            let matches: Vec<&InstalledAppInfo> = apps
                .iter()
                .filter(|a| normalize_tr(&a.name).contains(needle))
                .take(6)
                .collect();
            if !matches.is_empty() {
                let lines = matches
                    .iter()
                    .map(|a| {
                        let ver = if a.version.is_empty() {
                            String::new()
                        } else {
                            format!(" • Sürüm: `{}`", a.version)
                        };
                        let pub_s = if a.publisher.is_empty() {
                            String::new()
                        } else {
                            format!(" ({})", a.publisher)
                        };
                        let sz = if a.size_mb >= 1024 {
                            format!(" • {:.1} GB", a.size_mb as f64 / 1024.0)
                        } else if a.size_mb > 0 {
                            format!(" • {} MB", a.size_mb)
                        } else {
                            String::new()
                        };
                        format!("  • **{}**{pub_s}{ver}{sz}", a.name)
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                return Some(json!({
                    "source": "installed_apps",
                    "reply": tr_en_string(
                        format!("✅ Evet, \"{needle}\" ile eşleşen yüklü uygulama(lar) bulundu:\n{lines}"),
                        format!("✅ Yes, installed app(s) matching \"{needle}\" were found:\n{lines}"),
                    ),
                    "actions": [
                        { "label": tr_en("🚀 Başlangıç Uygulamaları", "🚀 Startup Apps"), "action": "open_tool", "payload": "startup" }
                    ]
                }));
            }
        }
    }

    None
}

/// Builds a concise anonymized installed-app & browser-cache snippet for External AI context
/// whenever the user's question mentions apps, browsers, or caches (ZERO PII/usernames).
pub fn format_relevant_app_context(prompt: &str) -> String {
    let norm = normalize_app_query(prompt);
    let mut notes = Vec::new();

    if let Some(target_id) = detect_named_cache_target(&norm) {
        let rep = measure_app_cache(target_id);
        if rep.installed {
            notes.push(format!(
                "{} Cache: {} (Web: {}, Code/GPU: {}, {} files)",
                rep.display_name,
                format_bytes(rep.total_bytes),
                format_bytes(rep.cache_bytes),
                format_bytes(rep.code_gpu_bytes),
                rep.file_count
            ));
        } else {
            notes.push(format!(
                "{}: not detected in local AppData",
                rep.display_name
            ));
        }
    } else if norm.contains("tarayici") || norm.contains("browser") || norm.contains("onbellek") {
        let browsers = measure_all_browser_caches();
        if !browsers.is_empty() {
            let s = browsers
                .iter()
                .map(|b| format!("{} {}", b.display_name, format_bytes(b.total_bytes)))
                .collect::<Vec<_>>()
                .join(", ");
            notes.push(format!("Browser Caches: {s}"));
        }
    }

    // Match any installed app name referenced in the user's prompt so Gemini/Grok/DeepSeek
    // knows whether that app is actually installed on this PC and what version it is.
    let apps = get_installed_apps();
    let tokens: Vec<&str> = norm.split_whitespace().filter(|w| w.len() >= 4).collect();
    if !tokens.is_empty() {
        let mut matched_names = Vec::new();
        for app in &apps {
            let an = normalize_tr(&app.name);
            if tokens.iter().any(|t| an.contains(t)) {
                let ver = if app.version.is_empty() {
                    String::new()
                } else {
                    format!(" v{}", app.version)
                };
                matched_names.push(format!("{}{ver}", app.name));
                if matched_names.len() >= 5 {
                    break;
                }
            }
        }
        if !matched_names.is_empty() {
            notes.push(format!(
                "Matching Installed Apps: {}",
                matched_names.join(", ")
            ));
        }
    }

    notes.join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_browser_and_cache_typos_consistently() {
        let a = normalize_app_query("brawe tarayıcı önbelleğimin ne kadar");
        let b = normalize_app_query("brave tarayıcı önbeleğim ne kadar");
        assert_eq!(a, "brave tarayici onbellek ne kadar");
        assert_eq!(b, "brave tarayici onbellek ne kadar");
        assert_eq!(a, b);
    }

    #[test]
    fn detects_named_cache_targets_after_typo_normalization() {
        assert_eq!(
            detect_named_cache_target(&normalize_app_query("brawe tarayıcı önbelleğim")),
            Some("brave")
        );
        assert_eq!(
            detect_named_cache_target(&normalize_app_query("chorme önbeleği ne kadar")),
            Some("chrome")
        );
        assert_eq!(
            detect_named_cache_target(&normalize_app_query("diskord önbelleği kaç mb")),
            Some("discord")
        );
    }
}
