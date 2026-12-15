use std::sync::atomic::{AtomicU8, Ordering};

pub const LANG_AUTO: &str = "auto";
pub const LANG_TR: &str = "tr";
pub const LANG_EN: &str = "en";
pub const LANG_FR: &str = "fr";
pub const LANG_RU: &str = "ru";
pub const LANG_ZH: &str = "zh";
pub const LANG_JA: &str = "ja";
pub const LANG_ES: &str = "es";
pub const LANG_DE: &str = "de";
pub const LANG_PT: &str = "pt";
pub const LANG_KO: &str = "ko";
pub const LANG_IT: &str = "it";

const CODE_TR: u8 = 0;
const CODE_EN: u8 = 1;
const CODE_FR: u8 = 2;
const CODE_RU: u8 = 3;
const CODE_ZH: u8 = 4;
const CODE_JA: u8 = 5;
const CODE_ES: u8 = 6;
const CODE_DE: u8 = 7;
const CODE_PT: u8 = 8;
const CODE_KO: u8 = 9;
const CODE_IT: u8 = 10;

static ACTIVE_LANG: AtomicU8 = AtomicU8::new(CODE_EN);

/// Maps a Win32 LANGID (via PRIMARYLANGID = lang_id & 0x03FF) to a supported app language.
/// Unsupported Windows UI languages cleanly default to English (`en`).
pub fn map_win_lang_id(lang_id: u16) -> &'static str {
    match lang_id & 0x03FF {
        0x1F => LANG_TR, // Turkish
        0x0C => LANG_FR, // French
        0x19 => LANG_RU, // Russian
        0x04 => LANG_ZH, // Chinese (Simplified / Traditional)
        0x11 => LANG_JA, // Japanese
        0x0A => LANG_ES, // Spanish
        0x07 => LANG_DE, // German
        0x16 => LANG_PT, // Portuguese
        0x12 => LANG_KO, // Korean
        0x10 => LANG_IT, // Italian
        0x09 => LANG_EN, // English
        _ => LANG_EN,
    }
}

/// Detects the signed-in user's Windows Display Language (zero subprocess overhead).
pub fn detect_system_lang() -> &'static str {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        // SAFETY: Standard Win32 kernel32 query with no pointer arguments.
        let lgid = unsafe { GetUserDefaultUILanguage() };
        map_win_lang_id(lgid)
    }
    #[cfg(not(windows))]
    {
        let env_lang = std::env::var("LC_ALL")
            .or_else(|_| std::env::var("LANG"))
            .unwrap_or_default()
            .to_ascii_lowercase();
        if env_lang.starts_with("tr") {
            LANG_TR
        } else if env_lang.starts_with("fr") {
            LANG_FR
        } else if env_lang.starts_with("ru") {
            LANG_RU
        } else if env_lang.starts_with("zh") || env_lang.starts_with("cn") {
            LANG_ZH
        } else if env_lang.starts_with("ja") || env_lang.starts_with("jp") {
            LANG_JA
        } else if env_lang.starts_with("es") {
            LANG_ES
        } else if env_lang.starts_with("de") {
            LANG_DE
        } else if env_lang.starts_with("pt") {
            LANG_PT
        } else if env_lang.starts_with("ko") || env_lang.starts_with("kr") {
            LANG_KO
        } else if env_lang.starts_with("it") {
            LANG_IT
        } else {
            LANG_EN
        }
    }
}

/// Normalizes a saved/requested language preference (`auto`, `tr`, `en`, `fr`, `ru`, `zh`, `ja`, `es`, `de`, `pt`, `ko`, `it`).
pub fn normalize_lang_pref(raw: &str) -> &'static str {
    let low = raw.trim().to_ascii_lowercase();
    if low.is_empty() || low == "auto" || low == "system" {
        LANG_AUTO
    } else if low.starts_with("tr") {
        LANG_TR
    } else if low.starts_with("fr") {
        LANG_FR
    } else if low.starts_with("ru") {
        LANG_RU
    } else if low.starts_with("zh") || low.starts_with("cn") {
        LANG_ZH
    } else if low.starts_with("ja") || low.starts_with("jp") {
        LANG_JA
    } else if low.starts_with("es") {
        LANG_ES
    } else if low.starts_with("de") {
        LANG_DE
    } else if low.starts_with("pt") {
        LANG_PT
    } else if low.starts_with("ko") || low.starts_with("kr") {
        LANG_KO
    } else if low.starts_with("it") {
        LANG_IT
    } else {
        LANG_EN
    }
}

pub fn get_lang() -> &'static str {
    match ACTIVE_LANG.load(Ordering::Relaxed) {
        CODE_EN => LANG_EN,
        CODE_FR => LANG_FR,
        CODE_RU => LANG_RU,
        CODE_ZH => LANG_ZH,
        CODE_JA => LANG_JA,
        CODE_ES => LANG_ES,
        CODE_DE => LANG_DE,
        CODE_PT => LANG_PT,
        CODE_KO => LANG_KO,
        CODE_IT => LANG_IT,
        _ => LANG_TR,
    }
}

pub fn set_lang(lang: &str) -> &'static str {
    let low = lang.trim().to_ascii_lowercase();
    if low.is_empty() || low == "auto" || low == "system" {
        return set_lang(detect_system_lang());
    }
    let code = if low.starts_with("fr") {
        CODE_FR
    } else if low.starts_with("ru") {
        CODE_RU
    } else if low.starts_with("zh") || low.starts_with("cn") {
        CODE_ZH
    } else if low.starts_with("ja") || low.starts_with("jp") {
        CODE_JA
    } else if low.starts_with("es") {
        CODE_ES
    } else if low.starts_with("de") {
        CODE_DE
    } else if low.starts_with("pt") {
        CODE_PT
    } else if low.starts_with("ko") || low.starts_with("kr") {
        CODE_KO
    } else if low.starts_with("it") {
        CODE_IT
    } else if low.starts_with("tr") {
        CODE_TR
    } else {
        CODE_EN
    };
    ACTIVE_LANG.store(code, Ordering::Relaxed);
    get_lang()
}

/// Multi-language selector (inline TR / EN / FR / RU / ZH; delegates additional languages to static catalog).
pub fn tr5<'a>(
    tr_text: &'a str,
    en_text: &'a str,
    fr_text: &'a str,
    ru_text: &'a str,
    zh_text: &'a str,
) -> &'a str {
    match get_lang() {
        LANG_TR => tr_text,
        LANG_EN => en_text,
        LANG_FR => fr_text,
        LANG_RU => ru_text,
        LANG_ZH => zh_text,
        lang => crate::i18n_catalog::translate_static(en_text, lang).unwrap_or(en_text),
    }
}

/// Active-language string selector (TR / EN / FR / RU / ZH via static catalog).
pub fn tr_en<'a>(tr_text: &'a str, en_text: &'a str) -> &'a str {
    match get_lang() {
        LANG_TR => tr_text,
        LANG_EN => en_text,
        lang => crate::i18n_catalog::translate_static(en_text, lang).unwrap_or(en_text),
    }
}

/// Owned variant for formatted strings (TR / EN / FR / RU / ZH via dynamic translator).
pub fn tr_en_string(tr_text: String, en_text: String) -> String {
    match get_lang() {
        LANG_TR => tr_text,
        LANG_EN => en_text,
        lang => crate::i18n_catalog::translate_dynamic(&en_text, lang),
    }
}

/// Formats an integer with US comma thousands separators, matching Python's `f"{n:,}"`.
pub fn fmt_thousands(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_switch_works() {
        set_lang("tr");
        assert_eq!(get_lang(), "tr");
        assert_eq!(tr_en("Merhaba", "Hello"), "Merhaba");
        set_lang("en-US");
        assert_eq!(get_lang(), "en");
        assert_eq!(tr_en("Merhaba", "Hello"), "Hello");
        set_lang("fr");
        assert_eq!(get_lang(), "fr");
        assert_eq!(tr5("Merhaba", "Hello", "Bonjour", "Привет", "你好"), "Bonjour");
        set_lang("ru");
        assert_eq!(get_lang(), "ru");
        assert_eq!(tr5("Merhaba", "Hello", "Bonjour", "Привет", "你好"), "Привет");
        set_lang("zh-CN");
        assert_eq!(get_lang(), "zh");
        assert_eq!(tr5("Merhaba", "Hello", "Bonjour", "Привет", "你好"), "你好");
        assert_eq!(map_win_lang_id(0x041F), "tr");
        assert_eq!(map_win_lang_id(0x0409), "en");
        assert_eq!(map_win_lang_id(0x040C), "fr");
        assert_eq!(map_win_lang_id(0x0C0C), "fr");
        assert_eq!(map_win_lang_id(0x0419), "ru");
        assert_eq!(map_win_lang_id(0x0804), "zh");
        assert_eq!(map_win_lang_id(0x0404), "zh");
        assert_eq!(map_win_lang_id(0x0407), "de");
        assert_eq!(map_win_lang_id(0x0411), "ja");
        assert_eq!(map_win_lang_id(0x0C0A), "es");
        assert_eq!(map_win_lang_id(0x0416), "pt");
        assert_eq!(map_win_lang_id(0x0816), "pt");
        assert_eq!(map_win_lang_id(0x0412), "ko");
        assert_eq!(map_win_lang_id(0x0410), "it");
        assert_eq!(map_win_lang_id(0x0415), "en"); // Polish -> fallback EN
        for (inp, exp) in [
            ("ja-JP", "ja"),
            ("es-MX", "es"),
            ("de-DE", "de"),
            ("pt-BR", "pt"),
            ("ko-KR", "ko"),
            ("it-IT", "it"),
        ] {
            assert_eq!(normalize_lang_pref(inp), exp);
            assert_eq!(set_lang(inp), exp);
            assert_eq!(get_lang(), exp);
        }
        assert_eq!(normalize_lang_pref("auto"), "auto");
        assert_eq!(normalize_lang_pref(""), "auto");
        let sys_l = set_lang("auto");
        assert!(["tr", "en", "fr", "ru", "zh", "ja", "es", "de", "pt", "ko", "it"].contains(&sys_l));
        set_lang("tr");
    }

    #[test]
    fn thousands_formatting() {
        assert_eq!(fmt_thousands(0), "0");
        assert_eq!(fmt_thousands(999), "999");
        assert_eq!(fmt_thousands(1000), "1,000");
        assert_eq!(fmt_thousands(1234567), "1,234,567");
    }
}
