use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::i18n::{get_lang, tr_en, tr_en_string};
use crate::settings_store::{load_settings, save_settings};

pub const DEFAULT_AI_PROVIDER: &str = "gemini";

#[derive(Debug, Clone, Copy)]
pub struct ProviderSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub short_label: &'static str,
    pub protocol: &'static str, // "gemini" | "openai" | "anthropic"
    pub default_base_url: &'static str,
    pub default_model: &'static str,
    pub suggested_models: &'static [&'static str],
    pub key_url: &'static str,
    pub key_placeholder_tr: &'static str,
    pub key_placeholder_en: &'static str,
    pub requires_key: bool,
    pub allow_custom_url: bool,
}

pub const PROVIDER_SPECS: &[ProviderSpec] = &[
    ProviderSpec {
        id: "gemini",
        label: "Google Gemini (AI Studio / Vertex)",
        short_label: "Gemini",
        protocol: "gemini",
        default_base_url: "https://generativelanguage.googleapis.com/v1beta",
        default_model: "gemini-3.5-flash-lite",
        suggested_models: &[
            "gemini-3.5-flash-lite",
            "gemini-4-hydrogen",
            "gemini-3.6-flash",
            "gemini-3.8-flash",
            "gemini-2.5-flash",
        ],
        key_url: "https://aistudio.google.com/apikey",
        key_placeholder_tr: "AIza... veya AQ.... (Google AI Studio / Vertex API Anahtarı)",
        key_placeholder_en: "AIza... or AQ.... (Google AI Studio / Vertex API Key)",
        requires_key: true,
        allow_custom_url: false,
    },
    ProviderSpec {
        id: "grok",
        label: "xAI Grok",
        short_label: "Grok",
        protocol: "openai",
        default_base_url: "https://api.x.ai/v1",
        default_model: "grok-3-mini",
        suggested_models: &["grok-3-mini", "grok-3", "grok-2-latest"],
        key_url: "https://console.x.ai/",
        key_placeholder_tr: "xai-... (xAI Grok API Anahtarı)",
        key_placeholder_en: "xai-... (xAI Grok API Key)",
        requires_key: true,
        allow_custom_url: false,
    },
    ProviderSpec {
        id: "deepseek",
        label: "DeepSeek",
        short_label: "DeepSeek",
        protocol: "openai",
        default_base_url: "https://api.deepseek.com/v1",
        default_model: "deepseek-chat",
        suggested_models: &["deepseek-chat", "deepseek-reasoner"],
        key_url: "https://platform.deepseek.com/api_keys",
        key_placeholder_tr: "sk-... (DeepSeek API Anahtarı)",
        key_placeholder_en: "sk-... (DeepSeek API Key)",
        requires_key: true,
        allow_custom_url: false,
    },
    ProviderSpec {
        id: "openai",
        label: "OpenAI (ChatGPT)",
        short_label: "OpenAI",
        protocol: "openai",
        default_base_url: "https://api.openai.com/v1",
        default_model: "gpt-4o-mini",
        suggested_models: &["gpt-4o-mini", "gpt-4.1-mini", "gpt-4.1", "gpt-4o"],
        key_url: "https://platform.openai.com/api-keys",
        key_placeholder_tr: "sk-... (OpenAI API Anahtarı)",
        key_placeholder_en: "sk-... (OpenAI API Key)",
        requires_key: true,
        allow_custom_url: false,
    },
    ProviderSpec {
        id: "groq",
        label: "Groq (Ücretsiz & Hızlı)",
        short_label: "Groq",
        protocol: "openai",
        default_base_url: "https://api.groq.com/openai/v1",
        default_model: "llama-3.3-70b-versatile",
        suggested_models: &[
            "llama-3.3-70b-versatile",
            "llama-3.1-8b-instant",
            "qwen/qwen3-32b",
        ],
        key_url: "https://console.groq.com/keys",
        key_placeholder_tr: "gsk_... (Groq API Anahtarı)",
        key_placeholder_en: "gsk_... (Groq API Key)",
        requires_key: true,
        allow_custom_url: false,
    },
    ProviderSpec {
        id: "openrouter",
        label: "OpenRouter (100+ Model)",
        short_label: "OpenRouter",
        protocol: "openai",
        default_base_url: "https://openrouter.ai/api/v1",
        default_model: "google/gemini-2.5-flash",
        suggested_models: &[
            "google/gemini-2.5-flash",
            "deepseek/deepseek-chat",
            "x-ai/grok-3-mini",
            "openai/gpt-4o-mini",
            "anthropic/claude-3.5-haiku",
        ],
        key_url: "https://openrouter.ai/keys",
        key_placeholder_tr: "sk-or-... (OpenRouter API Anahtarı)",
        key_placeholder_en: "sk-or-... (OpenRouter API Key)",
        requires_key: true,
        allow_custom_url: false,
    },
    ProviderSpec {
        id: "anthropic",
        label: "Anthropic Claude",
        short_label: "Claude",
        protocol: "anthropic",
        default_base_url: "https://api.anthropic.com/v1",
        default_model: "claude-3-5-haiku-latest",
        suggested_models: &["claude-3-5-haiku-latest", "claude-sonnet-4-20250514"],
        key_url: "https://console.anthropic.com/settings/keys",
        key_placeholder_tr: "sk-ant-... (Anthropic Claude API Anahtarı)",
        key_placeholder_en: "sk-ant-... (Anthropic Claude API Key)",
        requires_key: true,
        allow_custom_url: false,
    },
    ProviderSpec {
        id: "ollama",
        label: "Ollama (Yerel PC • Anahtar Gereksiz)",
        short_label: "Ollama",
        protocol: "openai",
        default_base_url: "http://127.0.0.1:11434/v1",
        default_model: "llama3.2",
        suggested_models: &["llama3.2", "qwen2.5:7b", "gemma3:4b", "mistral"],
        key_url: "https://ollama.com/",
        key_placeholder_tr: "Opsiyonel — Yerel Ollama için anahtar gerekmez",
        key_placeholder_en: "Optional — no API key required for local Ollama",
        requires_key: false,
        allow_custom_url: true,
    },
    ProviderSpec {
        id: "custom",
        label: "Özel OpenAI-Uyumlu API (LM Studio, Mistral, vb.)",
        short_label: "Özel API",
        protocol: "openai",
        default_base_url: "https://api.openai.com/v1",
        default_model: "gpt-4o-mini",
        suggested_models: &["gpt-4o-mini", "mistral-small-latest", "local-model"],
        key_url: "https://openrouter.ai/keys",
        key_placeholder_tr: "API Anahtarı (yerel sunucuysa boş bırakılabilir)",
        key_placeholder_en: "API Key (leave empty for local servers)",
        requires_key: false,
        allow_custom_url: true,
    },
];

#[derive(Debug, Clone, Serialize)]
pub struct ProviderPresetDto {
    pub id: String,
    pub label: String,
    pub short_label: String,
    pub protocol: String,
    pub default_base_url: String,
    pub default_model: String,
    pub suggested_models: Vec<String>,
    pub key_url: String,
    pub key_placeholder: String,
    pub requires_key: bool,
    pub allow_custom_url: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AiProviderPublicConfig {
    pub ok: bool,
    pub provider: String,
    pub provider_label: String,
    pub provider_short: String,
    pub configured: bool,
    pub enabled: bool,
    pub requires_key: bool,
    pub allow_custom_url: bool,
    pub masked_key: String,
    pub base_url: String,
    pub model: String,
    pub mode: String, // "hybrid" | "always"
    pub share_context: bool,
    pub key_url: String,
    pub available_models: Vec<String>,
    pub providers: Vec<ProviderPresetDto>,
    pub message: String,
}

#[derive(Debug, Clone)]
struct AiRuntimeConfig {
    provider: String,
    api_key: String,
    base_url: String,
    model: String,
    enabled: bool,
    mode: String,
    share_context: bool,
}

struct TempFileGuard(PathBuf);

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn find_provider_spec(id: &str) -> &'static ProviderSpec {
    let norm = id.trim().to_ascii_lowercase();
    PROVIDER_SPECS
        .iter()
        .find(|p| p.id == norm)
        .unwrap_or(&PROVIDER_SPECS[0])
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

pub fn sanitize_model_id(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 128 || trimmed.contains("..") {
        return fallback.to_string();
    }
    let ok = trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | ':'));
    if ok {
        trimmed.to_string()
    } else {
        fallback.to_string()
    }
}

pub fn sanitize_ai_mode(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "always" => "always".to_string(),
        _ => "hybrid".to_string(),
    }
}

pub fn validate_api_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() || trimmed.len() > 300 {
        return Err(tr_en(
            "Geçerli bir API Base URL girin (örn. https://api.x.ai/v1).",
            "Enter a valid API Base URL (e.g. https://api.x.ai/v1).",
        )
        .into());
    }
    if trimmed.chars().any(|c| {
        c.is_whitespace()
            || c.is_control()
            || matches!(c, '"' | '\'' | '`' | '?' | '#' | '@' | '<' | '>')
    }) {
        return Err(tr_en(
            "API Base URL geçersiz karakterler içeriyor.",
            "API Base URL contains invalid characters.",
        )
        .into());
    }
    let low = trimmed.to_ascii_lowercase();
    let is_local_http = low.starts_with("http://127.0.0.1")
        || low.starts_with("http://localhost")
        || low.starts_with("http://[::1]");
    let is_https = low.starts_with("https://");
    if !is_https && !is_local_http {
        return Err(tr_en(
            "Uzak API adresleri https:// ile başlamalıdır (http:// yalnızca localhost/127.0.0.1 için izinlidir).",
            "Remote API endpoints must use https:// (http:// is allowed only for localhost/127.0.0.1).",
        )
        .into());
    }
    if low.contains("169.254.169.254") || low.contains("metadata.google.internal") {
        return Err(tr_en(
            "Bu sunucu adresi güvenlik nedeniyle engellendi.",
            "This host address is blocked for security.",
        )
        .into());
    }
    Ok(trimmed.to_string())
}

fn load_runtime_config() -> AiRuntimeConfig {
    let s = load_settings();

    let raw_provider = s
        .get("ai_provider")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_AI_PROVIDER);
    let spec = find_provider_spec(raw_provider);

    // Backward-compatible fallback to legacy gemini_* keys if unified ai_* keys aren't written yet.
    let api_key = s
        .get("ai_api_key")
        .and_then(Value::as_str)
        .or_else(|| {
            if spec.id == "gemini" {
                s.get("gemini_api_key").and_then(Value::as_str)
            } else {
                None
            }
        })
        .unwrap_or("")
        .trim()
        .to_string();

    let raw_model = s
        .get("ai_model")
        .and_then(Value::as_str)
        .or_else(|| {
            if spec.id == "gemini" {
                s.get("gemini_model").and_then(Value::as_str)
            } else {
                None
            }
        })
        .unwrap_or(spec.default_model);
    let model = sanitize_model_id(raw_model, spec.default_model);

    let raw_base_url = s
        .get("ai_base_url")
        .and_then(Value::as_str)
        .unwrap_or(spec.default_base_url);
    let base_url = if spec.allow_custom_url {
        validate_api_base_url(raw_base_url).unwrap_or_else(|_| spec.default_base_url.to_string())
    } else {
        spec.default_base_url.to_string()
    };

    let configured = !spec.requires_key || !api_key.is_empty();
    let enabled = s
        .get("ai_enabled")
        .and_then(Value::as_bool)
        .or_else(|| s.get("gemini_enabled").and_then(Value::as_bool))
        .unwrap_or(!api_key.is_empty())
        && configured;

    let mode = sanitize_ai_mode(
        s.get("ai_mode")
            .and_then(Value::as_str)
            .or_else(|| s.get("gemini_mode").and_then(Value::as_str))
            .unwrap_or("hybrid"),
    );

    let share_context = s
        .get("ai_share_context")
        .and_then(Value::as_bool)
        .or_else(|| s.get("gemini_share_context").and_then(Value::as_bool))
        .unwrap_or(true);

    AiRuntimeConfig {
        provider: spec.id.to_string(),
        api_key,
        base_url,
        model,
        enabled,
        mode,
        share_context,
    }
}

fn build_provider_presets_dto() -> Vec<ProviderPresetDto> {
    let is_en = get_lang() == "en";
    PROVIDER_SPECS
        .iter()
        .map(|p| ProviderPresetDto {
            id: p.id.to_string(),
            label: p.label.to_string(),
            short_label: p.short_label.to_string(),
            protocol: p.protocol.to_string(),
            default_base_url: p.default_base_url.to_string(),
            default_model: p.default_model.to_string(),
            suggested_models: p
                .suggested_models
                .iter()
                .map(|m| (*m).to_string())
                .collect(),
            key_url: p.key_url.to_string(),
            key_placeholder: if is_en {
                p.key_placeholder_en
            } else {
                p.key_placeholder_tr
            }
            .to_string(),
            requires_key: p.requires_key,
            allow_custom_url: p.allow_custom_url,
        })
        .collect()
}

fn to_public(cfg: &AiRuntimeConfig, ok: bool, message: String) -> AiProviderPublicConfig {
    let spec = find_provider_spec(&cfg.provider);
    let configured = !spec.requires_key || !cfg.api_key.is_empty();
    AiProviderPublicConfig {
        ok,
        provider: spec.id.to_string(),
        provider_label: spec.label.to_string(),
        provider_short: spec.short_label.to_string(),
        configured,
        enabled: cfg.enabled && configured,
        requires_key: spec.requires_key,
        allow_custom_url: spec.allow_custom_url,
        masked_key: mask_api_key(&cfg.api_key),
        base_url: cfg.base_url.clone(),
        model: cfg.model.clone(),
        mode: cfg.mode.clone(),
        share_context: cfg.share_context,
        key_url: spec.key_url.to_string(),
        available_models: spec
            .suggested_models
            .iter()
            .map(|m| (*m).to_string())
            .collect(),
        providers: build_provider_presets_dto(),
        message,
    }
}

pub fn get_ai_config_public() -> AiProviderPublicConfig {
    let cfg = load_runtime_config();
    to_public(&cfg, true, String::new())
}

pub fn is_external_ai_active() -> bool {
    // Never spend the user's real external AI API quota or perform live outbound HTTP during `cargo test`.
    if cfg!(test) {
        return false;
    }
    let cfg = load_runtime_config();
    let spec = find_provider_spec(&cfg.provider);
    cfg.enabled && (!spec.requires_key || !cfg.api_key.is_empty())
}

pub fn get_ai_mode() -> String {
    load_runtime_config().mode
}

pub fn get_active_provider_label() -> String {
    let cfg = load_runtime_config();
    let spec = find_provider_spec(&cfg.provider);
    format!("{} ({})", spec.short_label, cfg.model)
}

pub fn should_share_anon_context() -> bool {
    load_runtime_config().share_context
}

#[allow(clippy::too_many_arguments)]
pub fn save_ai_config(
    provider: Option<&str>,
    api_key: Option<&str>,
    clear_key: bool,
    base_url: Option<&str>,
    enabled: Option<bool>,
    model: Option<&str>,
    mode: Option<&str>,
    share_context: Option<bool>,
) -> AiProviderPublicConfig {
    let current = load_runtime_config();
    let target_spec = provider
        .map(find_provider_spec)
        .unwrap_or_else(|| find_provider_spec(&current.provider));
    let provider_changed = target_spec.id != current.provider;

    let mut updates = Map::new();
    let mut key_changed = false;

    updates.insert("ai_provider".into(), json!(target_spec.id));

    if clear_key {
        updates.insert("ai_api_key".into(), json!(""));
        updates.insert("gemini_api_key".into(), json!(""));
        if target_spec.requires_key {
            updates.insert("ai_enabled".into(), json!(false));
            updates.insert("gemini_enabled".into(), json!(false));
        }
        key_changed = true;
    } else if let Some(raw_key) = api_key {
        let trimmed = raw_key.trim();
        if !trimmed.is_empty() {
            updates.insert("ai_api_key".into(), json!(trimmed));
            if enabled.is_none() {
                updates.insert("ai_enabled".into(), json!(true));
            }
            key_changed = true;
        }
    } else if provider_changed && !current.api_key.is_empty() {
        // Carry existing unified key only if user explicitly stays on same provider; if switching
        // providers without entering a new key, clear old provider's key so we don't accidentally
        // send a Gemini key to Grok/DeepSeek (or vice versa)!
        updates.insert("ai_api_key".into(), json!(""));
        if target_spec.requires_key {
            updates.insert("ai_enabled".into(), json!(false));
        }
    }

    if let Some(raw_url) = base_url {
        if target_spec.allow_custom_url {
            match validate_api_base_url(raw_url) {
                Ok(valid_url) => {
                    updates.insert("ai_base_url".into(), json!(valid_url));
                }
                Err(err) => {
                    let cfg = load_runtime_config();
                    return to_public(&cfg, false, err);
                }
            }
        } else {
            updates.insert("ai_base_url".into(), json!(target_spec.default_base_url));
        }
    } else if provider_changed {
        updates.insert("ai_base_url".into(), json!(target_spec.default_base_url));
    }

    if let Some(m) = model {
        let sanitized = sanitize_model_id(m, target_spec.default_model);
        updates.insert("ai_model".into(), json!(sanitized));
    } else if provider_changed {
        updates.insert("ai_model".into(), json!(target_spec.default_model));
    }

    if let Some(en) = enabled
        && !(clear_key && target_spec.requires_key)
    {
        updates.insert("ai_enabled".into(), json!(en));
    }

    if let Some(md) = mode {
        updates.insert("ai_mode".into(), json!(sanitize_ai_mode(md)));
    }
    if let Some(sc) = share_context {
        updates.insert("ai_share_context".into(), json!(sc));
    }

    if !updates.is_empty() {
        save_settings(updates);
    }

    let cfg = load_runtime_config();
    let msg = if clear_key {
        tr_en(
            "API anahtarı silindi — AI Asistan çevrimdışı modda çalışıyor.",
            "API key removed — AI Assistant is running in offline mode.",
        )
        .into()
    } else if key_changed {
        tr_en_string(
            format!(
                "{} API anahtarı güvenle yerel ayarlara kaydedildi.",
                target_spec.short_label
            ),
            format!(
                "{} API key saved safely to local settings.",
                target_spec.short_label
            ),
        )
    } else if provider_changed {
        tr_en_string(
            format!(
                "AI sağlayıcı {} olarak değiştirildi ({}).",
                target_spec.label, cfg.model
            ),
            format!(
                "AI provider switched to {} ({}).",
                target_spec.label, cfg.model
            ),
        )
    } else {
        tr_en("AI API ayarları güncellendi.", "AI API settings updated.").into()
    };
    to_public(&cfg, true, msg)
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
    const ALLOWED_PREFIXES: &[&str] = &[
        "https://www.google.com/search?q=",
        "https://aistudio.google.com/",
        "https://console.x.ai/",
        "https://platform.deepseek.com/",
        "https://platform.openai.com/",
        "https://console.groq.com/",
        "https://openrouter.ai/",
        "https://console.anthropic.com/",
        "https://ollama.com/",
    ];
    ALLOWED_PREFIXES.iter().any(|p| trimmed.starts_with(p))
}

#[cfg(windows)]
pub fn open_safe_ai_url(url: &str) -> (bool, String) {
    use std::os::windows::ffi::OsStrExt;
    if !is_safe_ai_external_url(url) {
        return (
            false,
            tr_en(
                "Yalnızca onaylı Google Arama veya resmi AI sağlayıcı bağlantıları açılabilir.",
                "Only approved Google Search or official AI provider URLs can be opened.",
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

fn post_json_http(
    url: &str,
    payload: &Value,
    auth_header: Option<(&str, &str)>,
    extra_header: Option<(&str, &str)>,
) -> Result<String, (u16, String)> {
    if !cfg!(windows) {
        return Err((0, "Windows only.".into()));
    }
    let body_bytes = serde_json::to_vec(payload).map_err(|e| (0, e.to_string()))?;
    let temp_path = std::env::temp_dir().join(format!(
        "coreopt_ai_{}_{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::write(&temp_path, &body_bytes).map_err(|e| (0, e.to_string()))?;
    let _cleanup = TempFileGuard(temp_path.clone());

    let ps_script = r#"[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $OutputEncoding=[System.Text.Encoding]::UTF8;
try { [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor 12288 } catch { [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 }
$url = $env:COREOPT_AI_URL;
$bodyPath = $env:COREOPT_AI_BODY;
$hdr = @{ 'Accept' = 'application/json' };
if ($env:COREOPT_AI_AUTH_NAME -and $env:COREOPT_AI_AUTH_VAL) {
  $hdr[$env:COREOPT_AI_AUTH_NAME] = $env:COREOPT_AI_AUTH_VAL;
}
if ($env:COREOPT_AI_EXTRA_NAME -and $env:COREOPT_AI_EXTRA_VAL) {
  $hdr[$env:COREOPT_AI_EXTRA_NAME] = $env:COREOPT_AI_EXTRA_VAL;
}
try {
  $bytes = [System.IO.File]::ReadAllBytes($bodyPath);
  $resp = Invoke-WebRequest -Uri $url -Method Post -Headers $hdr -ContentType 'application/json; charset=utf-8' -Body $bytes -TimeoutSec 22 -UseBasicParsing -ErrorAction Stop;
  if ($resp.RawContentStream) {
    $txt = [System.Text.Encoding]::UTF8.GetString($resp.RawContentStream.ToArray());
    Write-Output $txt;
  } else {
    Write-Output $resp.Content;
  }
} catch {
  $code = 0;
  $detail = $_.Exception.Message;
  if ($_.Exception.Response) {
    try { $code = [int]$_.Exception.Response.StatusCode } catch {}
    try {
      $sr = New-Object System.IO.StreamReader($_.Exception.Response.GetResponseStream(), [System.Text.Encoding]::UTF8);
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
    .env("COREOPT_AI_URL", url)
    .env("COREOPT_AI_BODY", temp_path.to_string_lossy().as_ref())
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    if let Some((k, v)) = auth_header {
        cmd.env("COREOPT_AI_AUTH_NAME", k)
            .env("COREOPT_AI_AUTH_VAL", v);
    }
    if let Some((k, v)) = extra_header {
        cmd.env("COREOPT_AI_EXTRA_NAME", k)
            .env("COREOPT_AI_EXTRA_VAL", v);
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let mut child = cmd.spawn().map_err(|e| (0, e.to_string()))?;
    let deadline = Instant::now() + Duration::from_secs(26);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err((408, "TIMEOUT".into()));
                }
                std::thread::sleep(Duration::from_millis(40));
            }
            Err(e) => return Err((0, e.to_string())),
        }
    }

    let out = child.wait_with_output().map_err(|e| (0, e.to_string()))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();

    if !out.status.success() || stdout.is_empty() {
        let (code, detail) = parse_http_stderr(&stderr);
        return Err((code, detail));
    }
    Ok(stdout)
}

fn parse_http_stderr(stderr: &str) -> (u16, String) {
    if let Some(rest) = stderr.strip_prefix("HTTP_")
        && let Some((code_s, detail)) = rest.split_once('|')
    {
        let code = code_s.trim().parse::<u16>().unwrap_or(0);
        return (code, detail.trim().to_string());
    }
    (0, stderr.trim().to_string())
}

fn extract_provider_error_detail(raw: &str, api_key: &str) -> String {
    let mut extracted = if let Ok(v) = serde_json::from_str::<Value>(raw) {
        v.get("error")
            .and_then(|e| {
                e.get("message")
                    .and_then(Value::as_str)
                    .or_else(|| e.as_str())
            })
            .or_else(|| v.get("message").and_then(Value::as_str))
            .unwrap_or("")
            .to_string()
    } else {
        raw.to_string()
    };

    if !api_key.trim().is_empty() {
        extracted = extracted.replace(api_key.trim(), "[REDACTED]");
    }
    let clean = extracted
        .replace(['\r', '\n'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if clean.chars().count() > 160 {
        let cut: String = clean.chars().take(157).collect();
        format!("{cut}...")
    } else {
        clean
    }
}

fn humanize_provider_error(
    provider_label: &str,
    api_key: &str,
    code: u16,
    raw_detail: &str,
) -> String {
    if code == 408 || raw_detail == "TIMEOUT" {
        return tr_en_string(
            format!(
                "{provider_label} zaman aşımına uğradı (internet veya sunucu bağlantısını kontrol edin)."
            ),
            format!("{provider_label} timed out (check your internet or server connection)."),
        );
    }

    let detail = extract_provider_error_detail(raw_detail, api_key);
    let low = raw_detail.to_ascii_lowercase();
    let suffix = if detail.is_empty() {
        String::new()
    } else {
        format!(" ({detail})")
    };

    if code == 401 || low.contains("invalid_api_key") || low.contains("api_key_invalid") {
        return tr_en_string(
            format!(
                "{provider_label} API anahtarı geçersiz veya yetkisiz (401) — anahtarınızı ve seçili sağlayıcıyı kontrol edin.{suffix}"
            ),
            format!(
                "{provider_label} API key is invalid or unauthorized (401) — check your key and selected provider.{suffix}"
            ),
        );
    }
    if code == 402 || low.contains("insufficient balance") || low.contains("insufficient_quota") {
        return tr_en_string(
            format!("{provider_label} hesap kredisi/bakiyesi yetersiz.{suffix}"),
            format!("{provider_label} account balance/credits are insufficient.{suffix}"),
        );
    }
    if code == 403 {
        return tr_en_string(
            format!(
                "{provider_label} erişimi reddedildi (403) — anahtar yetkisini veya bölge kısıtını kontrol edin.{suffix}"
            ),
            format!(
                "{provider_label} access denied (403) — check key permissions or region limits.{suffix}"
            ),
        );
    }
    if code == 404 || low.contains("not_found") || low.contains("model_not_found") {
        return tr_en_string(
            format!(
                "Seçilen model bu {provider_label} anahtarında/sunucusunda bulunamadı (404) — Model adını kontrol edin.{suffix}"
            ),
            format!(
                "Selected model was not found for this {provider_label} key/endpoint (404) — check the model name.{suffix}"
            ),
        );
    }
    if code == 429 || low.contains("rate_limit") || low.contains("resource_exhausted") {
        return tr_en_string(
            format!(
                "{provider_label} hız/kota sınırına ulaşıldı (429) — biraz sonra tekrar deneyin.{suffix}"
            ),
            format!("{provider_label} rate/quota limit reached (429) — retry shortly.{suffix}"),
        );
    }
    if code == 400 {
        return tr_en_string(
            format!(
                "{provider_label} isteği geçersiz buldu (400) — model adını veya anahtarı kontrol edin.{suffix}"
            ),
            format!(
                "{provider_label} rejected the request (400) — verify model name or API key.{suffix}"
            ),
        );
    }
    tr_en_string(
        format!("{provider_label} bağlantısı başarısız.{suffix}"),
        format!("Could not connect to {provider_label}.{suffix}"),
    )
}

fn call_gemini_protocol(
    cfg: &AiRuntimeConfig,
    system_instruction: &str,
    user_text: &str,
    max_output_tokens: u32,
) -> Result<String, String> {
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
            "maxOutputTokens": max_output_tokens,
            "temperature": 0.2
        }
    });

    let ai_studio_url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
        cfg.model
    );
    let first = post_json_http(
        &ai_studio_url,
        &payload,
        Some(("x-goog-api-key", &cfg.api_key)),
        None,
    );

    let stdout = match first {
        Ok(s) => s,
        Err((code, detail)) => {
            // AQ.* keys can belong to either Google AI Studio Auth Keys OR Vertex AI Express Mode.
            // If AI Studio fails with 400/401/403/404 on an AQ.* key, transparently try Vertex Express!
            if cfg.api_key.starts_with("AQ.") && matches!(code, 400 | 401 | 403 | 404) {
                let vertex_url = format!(
                    "https://aiplatform.googleapis.com/v1/publishers/google/models/{}:generateContent",
                    cfg.model
                );
                match post_json_http(
                    &vertex_url,
                    &payload,
                    Some(("x-goog-api-key", &cfg.api_key)),
                    None,
                ) {
                    Ok(s2) => s2,
                    Err((code2, detail2)) => {
                        return Err(humanize_provider_error(
                            "Google Gemini",
                            &cfg.api_key,
                            if code2 != 0 { code2 } else { code },
                            if !detail2.is_empty() {
                                &detail2
                            } else {
                                &detail
                            },
                        ));
                    }
                }
            } else {
                return Err(humanize_provider_error(
                    "Google Gemini",
                    &cfg.api_key,
                    code,
                    &detail,
                ));
            }
        }
    };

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

fn call_openai_compatible_protocol(
    cfg: &AiRuntimeConfig,
    provider_label: &str,
    system_instruction: &str,
    user_text: &str,
    max_output_tokens: u32,
) -> Result<String, String> {
    let base = validate_api_base_url(&cfg.base_url)?;
    let url = if base.to_ascii_lowercase().ends_with("/chat/completions") {
        base
    } else {
        format!("{base}/chat/completions")
    };

    let payload = json!({
        "model": cfg.model,
        "messages": [
            { "role": "system", "content": system_instruction },
            { "role": "user", "content": user_text }
        ],
        "max_tokens": max_output_tokens,
        "temperature": 0.2
    });

    let bearer = format!("Bearer {}", cfg.api_key);
    let auth_hdr = if cfg.api_key.is_empty() {
        None
    } else {
        Some(("Authorization", bearer.as_str()))
    };
    let extra_hdr = if cfg.provider == "openrouter" {
        Some(("X-Title", "Core Optimizer"))
    } else {
        None
    };

    let stdout =
        post_json_http(&url, &payload, auth_hdr, extra_hdr).map_err(|(code, detail)| {
            humanize_provider_error(provider_label, &cfg.api_key, code, &detail)
        })?;

    let parsed: Value = serde_json::from_str(&stdout).map_err(|_| {
        tr_en_string(
            format!("{provider_label} beklenmeyen yanıt formatı döndürdü."),
            format!("{provider_label} returned an unexpected response format."),
        )
    })?;

    let content = parsed
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"));

    if let Some(s) = content.and_then(Value::as_str) {
        let trimmed = s.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    if let Some(arr) = content.and_then(Value::as_array) {
        let joined = arr
            .iter()
            .filter_map(|p| p.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string();
        if !joined.is_empty() {
            return Ok(joined);
        }
    }

    Err(tr_en_string(
        format!("{provider_label} boş yanıt döndürdü."),
        format!("{provider_label} returned an empty response."),
    ))
}

fn call_anthropic_protocol(
    cfg: &AiRuntimeConfig,
    system_instruction: &str,
    user_text: &str,
    max_output_tokens: u32,
) -> Result<String, String> {
    let url = "https://api.anthropic.com/v1/messages";
    let payload = json!({
        "model": cfg.model,
        "max_tokens": max_output_tokens,
        "system": system_instruction,
        "messages": [
            { "role": "user", "content": user_text }
        ]
    });

    let stdout = post_json_http(
        url,
        &payload,
        Some(("x-api-key", &cfg.api_key)),
        Some(("anthropic-version", "2023-06-01")),
    )
    .map_err(|(code, detail)| {
        humanize_provider_error("Anthropic Claude", &cfg.api_key, code, &detail)
    })?;

    let parsed: Value = serde_json::from_str(&stdout).map_err(|_| {
        tr_en(
            "Anthropic Claude beklenmeyen yanıt formatı döndürdü.",
            "Anthropic Claude returned an unexpected response format.",
        )
        .to_string()
    })?;

    if let Some(arr) = parsed.get("content").and_then(Value::as_array) {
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
        "Anthropic Claude boş yanıt döndürdü.",
        "Anthropic Claude returned an empty response.",
    )
    .into())
}

fn dispatch_provider_call(
    cfg: &AiRuntimeConfig,
    system_instruction: &str,
    user_text: &str,
    max_output_tokens: u32,
) -> Result<String, String> {
    let spec = find_provider_spec(&cfg.provider);
    if spec.requires_key && cfg.api_key.is_empty() {
        return Err(tr_en_string(
            format!(
                "{} için önce geçerli bir API anahtarı girip kaydedin.",
                spec.short_label
            ),
            format!(
                "Enter and save a valid API key for {} first.",
                spec.short_label
            ),
        ));
    }
    match spec.protocol {
        "gemini" => call_gemini_protocol(cfg, system_instruction, user_text, max_output_tokens),
        "anthropic" => {
            call_anthropic_protocol(cfg, system_instruction, user_text, max_output_tokens)
        }
        _ => call_openai_compatible_protocol(
            cfg,
            spec.short_label,
            system_instruction,
            user_text,
            max_output_tokens,
        ),
    }
}

pub fn ask_ai_for_system_question(prompt: &str, anon_context: &str) -> Result<String, String> {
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
    let spec = find_provider_spec(&cfg.provider);
    if !cfg.enabled || (spec.requires_key && cfg.api_key.is_empty()) {
        return Err(tr_en(
            "Harici AI API sağlayıcısı yapılandırılmamış.",
            "External AI API provider is not configured.",
        )
        .into());
    }

    let is_en = get_lang() == "en";
    let sys_inst = if is_en {
        "You are Core Optimizer AI, a focused Windows PC performance, hardware, installed apps, browser cache, gaming FPS, storage, networking, and troubleshooting assistant. \
         Rules: \
         1) Answer ONLY questions related to PCs, Windows, hardware, installed applications/browsers, drivers, games/FPS, networking, storage, and Core Optimizer. \
         2) If the user asks about anything unrelated (weather, recipes, sports, politics, jokes, general trivia), politely reply that you can only answer PC and system optimization questions. \
         3) Use the provided [Anonymized PC Summary] facts accurately when answering questions about the user's PC, hardware, browsers, or installed apps. Be consistent, concise, practical, and use short bullet points. Never recommend destructive commands or disabling antivirus/security without clear warnings. \
         4) Never claim to have directly modified files or registry keys yourself — advise the user on safe steps or Core Optimizer tabs."
    } else {
        "Sen Core Optimizer AI'sın: Windows PC performansı, donanım, yüklü uygulamalar, tarayıcı önbellekleri, oyun FPS, depolama, ağ/ping, sürücü ve hata çözümü üzerine uzmanlaşmış bir asistansın. \
         Kurallar: \
         1) YALNIZCA bilgisayar, Windows, donanım, yüklü uygulamalar/tarayıcılar, sürücü, oyun/FPS, ağ, depolama ve Core Optimizer sistem optimizasyonu ile ilgili sorulara Türkçe, tutarlı, net ve samimi yanıt ver. \
         2) Sistemle ilgisiz konularda (hava durumu, yemek tarifi, spor, şaka, gündem vb.) kibarca yalnızca bilgisayar ve sistem sorularına cevap verebildiğini belirt. \
         3) Sana iletilen [Anonim Sistem Özeti] içindeki gerçek donanım, tarayıcı önbelleği ve yüklü uygulama verilerini tutarlı ve doğru biçimde kullan. Kısa maddeler halinde, pratik ve dürüst cevap ver; riskli/geri alınamaz komutlar veya antivirüs kapatma önerme. \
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

    dispatch_provider_call(&cfg, sys_inst, &user_msg, 850)
        .map(|txt| crate::ai_policy::sanitize_external_ai_reply(&txt))
}

pub fn test_ai_connection() -> Value {
    let cfg = load_runtime_config();
    let spec = find_provider_spec(&cfg.provider);
    if spec.requires_key && cfg.api_key.is_empty() {
        return json!({
            "ok": false,
            "provider": cfg.provider,
            "model": cfg.model,
            "message": tr_en_string(
                format!("Önce {} için geçerli bir API anahtarı girip kaydedin.", spec.short_label),
                format!("Enter and save a valid API key for {} first.", spec.short_label),
            ),
        });
    }
    match dispatch_provider_call(
        &cfg,
        "Reply briefly with OK.",
        "Connection test. Reply with OK.",
        32,
    ) {
        Ok(_) => json!({
            "ok": true,
            "provider": cfg.provider,
            "model": cfg.model,
            "message": tr_en_string(
                format!("✓ Bağlantı başarılı! {} ({}) aktif ve hazır.", spec.short_label, cfg.model),
                format!("✓ Connected! {} ({}) is active and ready.", spec.short_label, cfg.model),
            ),
        }),
        Err(err) => json!({
            "ok": false,
            "provider": cfg.provider,
            "model": cfg.model,
            "message": err,
        }),
    }
}

pub fn browser_search_fallback_reply(prompt: &str, ai_err: Option<&str>) -> Value {
    let search_url = build_google_search_url(prompt);
    let has_ai = is_external_ai_active();
    let provider_label = get_active_provider_label();

    let reply = if let Some(err) = ai_err {
        tr_en_string(
            format!(
                "⚠ Harici AI ({provider_label}) şu an yanıt veremedi: {err}\n\nBu sistem sorusunu tek tıkla tarayıcında Google'da arayabilir veya canlı sistem taraması çalıştırabilirsin."
            ),
            format!(
                "⚠ External AI ({provider_label}) could not respond right now: {err}\n\nYou can search this PC question in Google with 1 click or run a live system scan."
            ),
        )
    } else {
        tr_en_string(
            format!(
                "🔎 \"{}\" sorusu çevrimdışı kütüphanemde birebir eşleşmedi.\n\nİki hızlı seçeneğin var:\n• Aşağıdaki butonla tek tıkla tarayıcında **Google'da Ara**.\n• Ya da **Ayarlar → AI API Bağlantısı** bölümünden istediğin sağlayıcının (Gemini, Grok, DeepSeek, OpenAI, Groq, Claude, OpenRouter, Ollama veya Özel API) anahtarını bağlayarak bu tür soruları doğrudan sohbet içinde yanıtlat!",
                prompt.trim()
            ),
            format!(
                "🔎 I didn't find an exact match for \"{}\" in my offline library.\n\nTwo quick options:\n• Click **Search in Google** below to open it directly in your browser.\n• Or connect any AI provider (Gemini, Grok, DeepSeek, OpenAI, Groq, Claude, OpenRouter, Ollama, or Custom OpenAI-compatible API) in **Settings → AI API Connection**!",
                prompt.trim()
            ),
        )
    };

    let mut actions = vec![json!({
        "label": tr_en("🌐 Tarayıcıda Google'da Ara", "🌐 Search in Google"),
        "action": "open_ai_url",
        "payload": search_url,
    })];
    if !has_ai {
        actions.push(json!({
            "label": tr_en("✦ AI API Bağla (Gemini / Grok / DeepSeek / ...)", "✦ Connect AI API (Gemini / Grok / DeepSeek / ...)"),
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
        assert_eq!(mask_api_key("xai-DummyKeyExample1234"), "xai-••••••••1234");
    }

    #[test]
    fn validates_providers_models_and_base_urls() {
        assert_eq!(
            find_provider_spec("grok").default_base_url,
            "https://api.x.ai/v1"
        );
        assert_eq!(
            find_provider_spec("deepseek").default_model,
            "deepseek-chat"
        );
        assert!(!find_provider_spec("ollama").requires_key);
        assert_eq!(find_provider_spec("unknown").id, "gemini");

        assert_eq!(sanitize_model_id("grok-3-mini", "fallback"), "grok-3-mini");
        assert_eq!(
            sanitize_model_id("qwen/qwen3-32b", "fallback"),
            "qwen/qwen3-32b"
        );
        assert_eq!(
            sanitize_model_id("llama3.2:latest", "fallback"),
            "llama3.2:latest"
        );
        assert_eq!(sanitize_model_id("evil/../model", "fallback"), "fallback");
        assert_eq!(sanitize_model_id("bad model?x=1", "fallback"), "fallback");

        assert!(validate_api_base_url("https://api.x.ai/v1/").is_ok());
        assert!(validate_api_base_url("http://127.0.0.1:11434/v1").is_ok());
        assert!(validate_api_base_url("http://localhost:1234/v1").is_ok());
        assert!(validate_api_base_url("http://evil.example/v1").is_err());
        assert!(validate_api_base_url("https://169.254.169.254/latest").is_err());
        assert!(validate_api_base_url("file:///etc/passwd").is_err());
    }

    #[test]
    fn builds_and_restricts_external_ai_urls() {
        let u = build_google_search_url("Valorant VAN 1067 hatası");
        assert!(u.starts_with("https://www.google.com/search?q="));
        assert!(is_safe_ai_external_url(&u));
        assert!(is_safe_ai_external_url(
            "https://aistudio.google.com/apikey"
        ));
        assert!(is_safe_ai_external_url("https://console.x.ai/"));
        assert!(is_safe_ai_external_url(
            "https://platform.deepseek.com/api_keys"
        ));
        assert!(is_safe_ai_external_url("https://console.groq.com/keys"));
        assert!(!is_safe_ai_external_url("https://evil.example/search?q=1"));
        assert!(!is_safe_ai_external_url("javascript:alert(1)"));
    }

    #[test]
    fn redacts_secret_from_error_details() {
        let msg = humanize_provider_error(
            "DeepSeek",
            "sk-secret-9999",
            401,
            r#"{"error":{"message":"Invalid key sk-secret-9999"}}"#,
        );
        assert!(!msg.contains("sk-secret-9999"));
        assert!(msg.contains("[REDACTED]"));
        assert!(msg.contains("DeepSeek"));
    }

    #[test]
    fn builds_browser_search_fallback_with_action() {
        let r = browser_search_fallback_reply("RTX 4070 vs 5070", None);
        let acts = r["actions"].as_array().expect("actions array");
        assert!(acts.iter().any(|a| a["action"] == "open_ai_url"));
    }
}
