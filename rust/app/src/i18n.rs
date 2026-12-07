use std::sync::atomic::{AtomicBool, Ordering};

pub const LANG_TR: &str = "tr";
pub const LANG_EN: &str = "en";

static IS_ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn get_lang() -> &'static str {
    if IS_ENGLISH.load(Ordering::Relaxed) {
        LANG_EN
    } else {
        LANG_TR
    }
}

pub fn set_lang(lang: &str) -> &'static str {
    let en = lang.trim().to_ascii_lowercase().starts_with("en");
    IS_ENGLISH.store(en, Ordering::Relaxed);
    if en { LANG_EN } else { LANG_TR }
}

pub fn is_en() -> bool {
    IS_ENGLISH.load(Ordering::Relaxed)
}

/// Active-language string selector mirroring Python's `i18n.L(tr_text, en_text)`.
pub fn tr_en<'a>(tr_text: &'a str, en_text: &'a str) -> &'a str {
    if is_en() { en_text } else { tr_text }
}

/// Owned variant for formatted strings.
pub fn tr_en_string(tr_text: String, en_text: String) -> String {
    if is_en() { en_text } else { tr_text }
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
