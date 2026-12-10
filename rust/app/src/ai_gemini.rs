use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::i18n::{get_lang, tr_en, tr_en_string};
use crate::settings_store::{load_settings, save_settings};

pub const DEFAULT_GEMINI_MODEL: &str = "gemini-2.5-flash";
pub const AVAILABLE_GEMINI_MODELS: &[&str] = &[
    "gemini-2.5-flash",
    "gemini-2.5-flash-lite",
    "gemini-3.5-flash-lite",
    "gemini-3.6-flash",
    "gemini-3.8-flash",
];

#[derive(Debug, Clone, Serialize)]
pub struct GeminiPublicConfig {
    pub ok: bool,
    pub configured: bool,
    pub enabled: bool,
    pub masked_key: String,
    pub model: String,
    pub mode: String, // "hybrid" | "always"
    pub share_context: bool,
    pub available_models: Vec<String>,
    pub message: String,
}

#[derive(Debug, Clone)]
struct GeminiRuntimeConfig {
    api_key: String,
    enabled: bool,
    model: String,
    mode: String,
    share_context: bool,
}

struct TempFileGuard(PathBuf);

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn mask_api_key(key: &str) -> String {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 8 {
        return "••••••••".to_string();
    }
    let head: String = chars.iter().take(4).collect();
    let tail: String = chars.iter().skip(chars.len() - 4).collect();
    format!("{head}••••••••{tail}")
}

pub fn sanitize_gemini_model(raw: &str) -> String {
    let trimmed = raw.trim();
    if AVAILABLE_GEMINI_MODELS.contains(&trimmed) {
        trimmed.to_string()
    } else {
        DEFAULT_GEMINI_MODEL.to_string()
    }
}

pub fn sanitize_gemini_mode(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "always" => "always".to_string(),
        _ => "hybrid".to_string(),
    }
}

fn load_runtime_config() -> GeminiRuntimeConfig {
    let s = load_settings();
    let api_key = s
        .get("gemini_api_key")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let enabled = s
        .get("gemini_enabled")
        .and_then(Value::as_bool)
        .unwrap_or(!api_key.is_empty());
    let model = sanitize_gemini_model(
        s.get("gemini_model")
            .and_then(Value::as_str)
            .unwrap_or(DEFAULT_GEMINI_MODEL),
    );
    let mode = sanitize_gemini_mode(
        s.get("gemini_mode")
            .and_then(Value::as_str)
            .unwrap_or("hybrid"),
    );
    let share_context = s
        .get("gemini_share_context")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    GeminiRuntimeConfig {
        api_key,
        enabled,
        model,
        mode,
        share_context,
    }
}

fn to_public(cfg: &GeminiRuntimeConfig, message: String) -> GeminiPublicConfig {
    GeminiPublicConfig {
        ok: true,
        configured: !cfg.api_key.is_empty(),
        enabled: cfg.enabled && !cfg.api_key.is_empty(),
        masked_key: mask_api_key(&cfg.api_key),
        model: cfg.model.clone(),
        mode: cfg.mode.clone(),
        share_context: cfg.share_context,
        available_models: AVAILABLE_GEMINI_MODELS
            .iter()
            .map(|m| (*m).to_string())
            .collect(),
        message,
    }
}

pub fn get_gemini_config_public() -> GeminiPublicConfig {
    let cfg = load_runtime_config();
    to_public(&cfg, String::new())
}

pub fn is_gemini_active() -> bool {
    let cfg = load_runtime_config();
    cfg.enabled && !cfg.api_key.is_empty()
}

pub fn get_gemini_mode() -> String {
    load_runtime_config().mode
}

pub fn should_share_anon_context() -> bool {
    load_runtime_config().share_context
}

pub fn save_gemini_config(
    api_key: Option<&str>,
    clear_key: bool,
    enabled: Option<bool>,
    model: Option<&str>,
    mode: Option<&str>,
    share_context: Option<bool>,
) -> GeminiPublicConfig {
    let mut updates = Map::new();
    let mut key_changed = false;

    if clear_key {
        updates.insert("gemini_api_key".into(), json!(""));
        updates.insert("gemini_enabled".into(), json!(false));
        key_changed = true;
    } else if let Some(raw_key) = api_key {
        let trimmed = raw_key.trim();
        if !trimmed.is_empty() {
            updates.insert("gemini_api_key".into(), json!(trimmed));
            if enabled.is_none() {
                updates.insert("gemini_enabled".into(), json!(true));
            }
            key_changed = true;
        }
    }

    if let Some(en) = enabled
        && !clear_key
    {
        updates.insert("gemini_enabled".into(), json!(en));
    }
    if let Some(m) = model {
        updates.insert("gemini_model".into(), json!(sanitize_gemini_model(m)));
    }
    if let Some(md) = mode {
        updates.insert("gemini_mode".into(), json!(sanitize_gemini_mode(md)));
    }
    if let Some(sc) = share_context {
        updates.insert("gemini_share_context".into(), json!(sc));
    }

    if !updates.is_empty() {
        save_settings(updates);
    }

    let cfg = load_runtime_config();
    let msg = if clear_key {
        tr_en(
            "Gemini API anahtarı silindi — AI Asistan çevrimdışı modda çalışıyor.",
            "Gemini API key removed — AI Assistant is running in offline mode.",
        )
        .into()
    } else if key_changed {
        tr_en(
            "Gemini API anahtarı güvenle yerel ayarlara kaydedildi.",
            "Gemini API key saved safely to local settings.",
        )
        .into()
    } else {
        tr_en(
            "Gemini AI ayarları güncellendi.",
            "Gemini AI settings updated.",
        )
        .into()
    };
    to_public(&cfg, msg)
}

pub fn build_google_search_url(query: &str) -> String {
    let cleaned = query.trim();
    let q = if cleaned.is_empty() {
        "Windows PC performance optimization"
    } else {
        cleaned
    };
    let encoded: String = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("q", q)
        .finish();
    format!("https://www.google.com/search?{encoded}")
}

pub fn is_safe_ai_external_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 2048
        || trimmed
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '"' || c == '\'')
    {
        return false;
    }
    trimmed.starts_with("https://www.google.com/search?q=")
        || trimmed.starts_with("https://aistudio.google.com/")
}

#[cfg(windows)]
pub fn open_safe_ai_url(url: &str) -> (bool, String) {
    use std::os::windows::ffi::OsStrExt;
    if !is_safe_ai_external_url(url) {
        return (
            false,
            tr_en(
                "Yalnızca güvenli Google Arama veya Google AI Studio bağlantıları açılabilir.",
                "Only safe Google Search or Google AI Studio URLs can be opened.",
            )
            .into(),
        );
    }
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
            1, // SW_SHOWNORMAL
        )
    };
    if (rc as isize) > 32 {
        (
            true,
            tr_en("Tarayıcıda açıldı.", "Opened in browser.").into(),
        )
    } else {
        (
            false,
            tr_en("Tarayıcı başlatılamadı.", "Could not launch browser.").into(),
        )
    }
}

#[cfg(not(windows))]
pub fn open_safe_ai_url(url: &str) -> (bool, String) {
    if !is_safe_ai_external_url(url) {
        return (false, "Unsafe URL rejected.".into());
    }
    (false, "Windows only.".into())
}

fn call_gemini_rest(
    api_key: &str,
    model: &str,
    system_instruction: &str,
    user_text: &str,
    max_output_tokens: u32,
) -> Result<String, String> {
    if !cfg!(windows) {
        return Err("Windows only.".into());
    }
    let clean_model = sanitize_gemini_model(model);
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{clean_model}:generateContent"
    );

    let payload = json!({
        "systemInstruction": {
            "parts": [{ "text": system_instruction }]
        },
        "contents": [
            {
                "role": "user",
                "parts": [{ "text": user_text }]
            }
        ],
        "generationConfig": {
            "maxOutputTokens": max_output_tokens
        }
    });

    let body_bytes = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;
    let temp_path = std::env::temp_dir().join(format!(
        "coreopt_gemini_{}_{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::write(&temp_path, &body_bytes).map_err(|e| e.to_string())?;
    let _cleanup = TempFileGuard(temp_path.clone());

    let ps_script = r#"[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $OutputEncoding=[System.Text.Encoding]::UTF8;
$key = $env:COREOPT_GEMINI_KEY;
$url = $env:COREOPT_GEMINI_URL;
$bodyPath = $env:COREOPT_GEMINI_BODY;
try {
  $bytes = [System.IO.File]::ReadAllBytes($bodyPath);
  $hdr = @{ 'x-goog-api-key' = $key };
  $resp = Invoke-WebRequest -Uri $url -Method Post -Headers $hdr -ContentType 'application/json; charset=utf-8' -Body $bytes -TimeoutSec 18 -UseBasicParsing -ErrorAction Stop;
  Write-Output $resp.Content;
} catch {
  $code = 0;
  $detail = $_.Exception.Message;
  if ($_.Exception.Response) {
    try { $code = [int]$_.Exception.Response.StatusCode } catch {}
    try {
      $sr = New-Object System.IO.StreamReader($_.Exception.Response.GetResponseStream());
      $raw = $sr.ReadToEnd();
      if ($raw) { $detail = $raw }
    } catch {}
  }
  [Console]::Error.WriteLine("HTTP_$code|$detail");
  exit 1;
}"#;

    let mut cmd = Command::new("powershell");
    cmd.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        ps_script,
    ])
    .env("COREOPT_GEMINI_KEY", api_key)
    .env("COREOPT_GEMINI_URL", &url)
    .env("COREOPT_GEMINI_BODY", temp_path.to_string_lossy().as_ref())
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let deadline = Instant::now() + Duration::from_secs(22);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(tr_en(
                        "Gemini API zaman aşımına uğradı (internet bağlantınızı kontrol edin).",
                        "Gemini API request timed out (check your internet connection).",
                    )
                    .into());
                }
                std::thread::sleep(Duration::from_millis(40));
            }
            Err(e) => return Err(e.to_string()),
        }
    }

    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();

    if !out.status.success() || stdout.is_empty() {
        return Err(humanize_gemini_error(&stderr));
    }

    let parsed: Value = serde_json::from_str(&stdout).map_err(|_| {
        tr_en(
            "Gemini API beklenmeyen yanıt formatı döndürdü.",
            "Gemini API returned an unexpected response format.",
        )
        .to_string()
    })?;

    let parts = parsed
        .get("candidates")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
        .and_then(|c| c.get("content"))
        .and_then(|c| c.get("parts"))
        .and_then(Value::as_array);

    if let Some(arr) = parts {
        let text = arr
            .iter()
            .filter_map(|p| p.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string();
        if !text.is_empty() {
            return Ok(text);
        }
    }

    Err(tr_en(
        "Gemini API boş yanıt döndürdü.",
        "Gemini API returned an empty response.",
    )
    .into())
}

fn humanize_gemini_error(stderr: &str) -> String {
    let low = stderr.to_ascii_lowercase();
    if low.contains("http_400")
        || low.contains("api_key_invalid")
        || low.contains("api key not valid")
    {
        return tr_en(
            "Gemini API anahtarı geçersiz görünüyor — Ayarlar'dan anahtarı kontrol edin.",
            "Gemini API key appears invalid — please verify your key in Settings.",
        )
        .into();
    }
    if low.contains("http_401") || low.contains("http_403") {
        return tr_en(
            "Gemini API erişimi reddedildi (401/403) — anahtar yetkisini veya bölge ayarını kontrol edin.",
            "Gemini API access denied (401/403) — check your API key permissions.",
        )
        .into();
    }
    if low.contains("http_404") || low.contains("not_found") {
        return tr_en(
            "Seçilen Gemini modeli bu API anahtarında bulunamadı — Ayarlar'dan başka bir model (örn. gemini-2.5-flash) seçin.",
            "Selected Gemini model was not found for this key — pick another model (e.g. gemini-2.5-flash) in Settings.",
        )
        .into();
    }
    if low.contains("http_429") || low.contains("resource_exhausted") || low.contains("quota") {
        return tr_en(
            "Gemini API ücretsiz kota sınırına ulaşıldı (429) — biraz sonra tekrar deneyin veya çevrimdışı modu kullanın.",
            "Gemini API rate/quota limit reached (429) — retry shortly or use offline mode.",
        )
        .into();
    }
    tr_en(
        "Gemini API'ye bağlanılamadı (internet bağlantınızı veya API anahtarınızı kontrol edin).",
        "Could not reach Gemini API (check your internet connection or API key).",
    )
    .into()
}

pub fn ask_gemini_for_system_question(prompt: &str, anon_context: &str) -> Result<String, String> {
    if crate::ai_policy::evaluate_prompt_policy(prompt).is_some() {
        return Err(tr_en(
            "Güvenlik politikası gereği bu istek harici AI'ya iletilmedi.",
            "This request was blocked by safety policy before reaching external AI.",
        )
        .into());
    }
    if !crate::ai_policy::allow_external_ai_rate() {
        return Err(tr_en(
            "Harici AI hız sınırına ulaşıldı (maks. 10 istek/dk) — lütfen biraz bekleyin.",
            "External AI rate limit reached (max 10 req/min) — please wait a moment.",
        )
        .into());
    }

    let cfg = load_runtime_config();
    if !cfg.enabled || cfg.api_key.is_empty() {
        return Err(tr_en(
            "Gemini API anahtarı yapılandırılmamış.",
            "Gemini API key is not configured.",
        )
        .into());
    }

    let is_en = get_lang() == "en";
    let sys_inst = if is_en {
        "You are Core Optimizer AI, a focused Windows PC performance, hardware, gaming FPS, storage, networking, and troubleshooting assistant. \
         Rules: \
         1) Answer ONLY questions related to PCs, Windows, hardware, drivers, games/FPS, networking, storage, and Core Optimizer. \
         2) If the user asks about anything unrelated (weather, recipes, sports, politics, jokes, general trivia), politely reply that you can only answer PC and system optimization questions. \
         3) Be concise, practical, accurate, and use short bullet points. Never recommend destructive commands or disabling antivirus/security without clear warnings. \
         4) Never claim to have directly modified files or registry keys yourself — advise the user on safe steps or Core Optimizer tabs."
    } else {
        "Sen Core Optimizer AI'sın: Windows PC performansı, donanım, oyun FPS, depolama, ağ/ping, sürücü ve hata çözümü üzerine uzmanlaşmış bir asistansın. \
         Kurallar: \
         1) YALNIZCA bilgisayar, Windows, donanım, sürücü, oyun/FPS, ağ, depolama ve Core Optimizer sistem optimizasyonu ile ilgili sorulara Türkçe, net ve samimi yanıt ver. \
         2) Sistemle ilgisiz konularda (hava durumu, yemek tarifi, spor, şaka, gündem vb.) kibarca yalnızca bilgisayar ve sistem sorularına cevap verebildiğini belirt. \
         3) Kısa maddeler halinde, pratik ve dürüst cevap ver; riskli/geri alınamaz komutlar veya antivirüs kapatma önerme. \
         4) Kendin doğrudan dosya/kayıt defteri değiştirdiğini iddia etme; kullanıcıya güvenli adımları veya ilgili Core Optimizer sekmesini öner."
    };

    let user_msg = if cfg.share_context && !anon_context.trim().is_empty() {
        format!(
            "[Anonim Sistem Özeti / Anonymized PC Summary]\n{}\n\n[Kullanıcı Sorusu / User Question]\n{}",
            anon_context.trim(),
            prompt.trim()
        )
    } else {
        prompt.trim().to_string()
    };

    call_gemini_rest(&cfg.api_key, &cfg.model, sys_inst, &user_msg, 850)
        .map(|txt| crate::ai_policy::sanitize_external_ai_reply(&txt))
}

pub fn test_gemini_connection() -> Value {
    let cfg = load_runtime_config();
    if cfg.api_key.is_empty() {
        return json!({
            "ok": false,
            "model": cfg.model,
            "message": tr_en(
                "Önce geçerli bir Gemini API anahtarı girip kaydedin.",
                "Enter and save a valid Gemini API key first.",
            ),
        });
    }
    match call_gemini_rest(
        &cfg.api_key,
        &cfg.model,
        "Reply briefly with OK.",
        "Connection test. Reply with OK.",
        32,
    ) {
        Ok(_) => json!({
            "ok": true,
            "model": cfg.model,
            "message": tr_en_string(
                format!("✓ Bağlantı başarılı! Gemini ({}) aktif ve hazır.", cfg.model),
                format!("✓ Connected! Gemini ({}) is active and ready.", cfg.model),
            ),
        }),
        Err(err) => json!({
            "ok": false,
            "model": cfg.model,
            "message": err,
        }),
    }
}

pub fn browser_search_fallback_reply(prompt: &str, gemini_err: Option<&str>) -> Value {
    let search_url = build_google_search_url(prompt);
    let has_key = is_gemini_active();

    let reply = if let Some(err) = gemini_err {
        tr_en_string(
            format!(
                "⚠ Gemini API şu an yanıt veremedi ({err}).\n\nBu sistem sorusunu tek tıkla tarayıcında Google'da arayabilir veya canlı sistem taraması çalıştırabilirsin."
            ),
            format!(
                "⚠ Gemini API could not respond right now ({err}).\n\nYou can search this PC question in Google with 1 click or run a live system scan."
            ),
        )
    } else {
        tr_en_string(
            format!(
                "🔎 \"{}\" sorusu çevrimdışı kütüphanemde birebir eşleşmedi.\n\nİki hızlı seçeneğin var:\n• Aşağıdaki butonla tek tıkla tarayıcında **Google'da Ara**.\n• Ya da **Ayarlar → Gemini AI** bölümünden ücretsiz Google AI Studio API anahtarını bağlayarak bu tür detaylı soruları doğrudan sohbet içinde yanıtlat!",
                prompt.trim()
            ),
            format!(
                "🔎 I didn't find an exact match for \"{}\" in my offline library.\n\nTwo quick options:\n• Click **Search in Google** below to open it directly in your browser.\n• Or connect a free Google AI Studio API key in **Settings → Gemini AI** to get live AI answers right inside this chat!",
                prompt.trim()
            ),
        )
    };

    let mut actions = vec![json!({
        "label": tr_en("🌐 Tarayıcıda Google'da Ara", "🌐 Search in Google"),
        "action": "open_ai_url",
        "payload": search_url,
    })];
    if !has_key {
        actions.push(json!({
            "label": tr_en("✦ Ücretsiz Gemini API Bağla", "✦ Connect Free Gemini API"),
            "action": "open_settings",
            "payload": "gemini",
        }));
    }
    actions.push(json!({
        "label": tr_en("✦ Canlı Sistem Raporu", "✦ Live System Report"),
        "action": "send_prompt",
        "payload": tr_en("Bana özel AI öneri raporu çıkar", "Give me a personalized AI report"),
    }));

    json!({
        "reply": reply,
        "actions": actions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_api_keys_safely() {
        assert_eq!(mask_api_key(""), "");
        assert_eq!(mask_api_key("short"), "••••••••");
        assert_eq!(
            mask_api_key("AIzaSyDummyKeyExample1234"),
            "AIza••••••••1234"
        );
    }

    #[test]
    fn validates_models_and_modes() {
        assert_eq!(
            sanitize_gemini_model("gemini-2.5-flash"),
            "gemini-2.5-flash"
        );
        assert_eq!(
            sanitize_gemini_model("gemini-3.6-flash"),
            "gemini-3.6-flash"
        );
        assert_eq!(sanitize_gemini_model("evil/../model"), DEFAULT_GEMINI_MODEL);
        assert_eq!(sanitize_gemini_mode("always"), "always");
        assert_eq!(sanitize_gemini_mode("anything"), "hybrid");
    }

    #[test]
    fn builds_and_restricts_external_ai_urls() {
        let u = build_google_search_url("Valorant VAN 1067 hatası");
        assert!(u.starts_with("https://www.google.com/search?q="));
        assert!(is_safe_ai_external_url(&u));
        assert!(is_safe_ai_external_url(
            "https://aistudio.google.com/apikey"
        ));
        assert!(!is_safe_ai_external_url("https://evil.example/search?q=1"));
        assert!(!is_safe_ai_external_url("javascript:alert(1)"));
        assert!(!is_safe_ai_external_url(
            "https://www.google.com/search?q=a\"b"
        ));
    }

    #[test]
    fn builds_browser_search_fallback_with_action() {
        let r = browser_search_fallback_reply("RTX 4070 vs 5070", None);
        let acts = r["actions"].as_array().expect("actions array");
        assert!(acts.iter().any(|a| a["action"] == "open_ai_url"));
    }
}
