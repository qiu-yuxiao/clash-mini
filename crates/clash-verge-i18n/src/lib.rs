//! 纯语言码解析与系统语言检测 crate。
//! 前端 `src/locales/` 为唯一多语种翻译词条源；后端仅两处原生 Win32 弹窗
//! （`core/tray/mod.rs` 托盘气泡、`utils/resolve/scheme.rs` 深链确认框）内置硬编码多语种文案。

const DEFAULT_LANGUAGE: &str = "zh";

pub const SUPPORTED_LOCALES: &[&str] = &[
    "ar", "de", "en", "es", "fa", "id", "jp", "ko", "ru", "tr", "tt", "zh", "zhtw",
];

#[inline]
fn locale_alias(locale: &str) -> Option<&'static str> {
    match locale {
        "ja" | "ja-jp" | "jp" => Some("jp"),
        "zh" | "zh-cn" | "zh-hans" | "zh-sg" | "zh-my" | "zh-chs" => Some("zh"),
        "zh-tw" | "zh-hk" | "zh-hant" | "zh-mo" | "zh-cht" => Some("zhtw"),
        _ => None,
    }
}

#[inline]
fn resolve_supported_language(language: &str) -> Option<&'static str> {
    if language.is_empty() {
        return None;
    }
    let normalized = language.to_lowercase().replace('_', "-");
    let segments: Vec<&str> = normalized.split('-').collect();
    for i in (1..=segments.len()).rev() {
        let prefix = segments[..i].join("-");
        if let Some(alias) = locale_alias(&prefix)
            && let Some(&found) = SUPPORTED_LOCALES.iter().find(|l| l.eq_ignore_ascii_case(alias))
        {
            return Some(found);
        }
        if let Some(&found) = SUPPORTED_LOCALES.iter().find(|l| l.eq_ignore_ascii_case(&prefix)) {
            return Some(found);
        }
    }
    None
}

#[inline]
pub fn system_language() -> &'static str {
    sys_locale::get_locale()
        .as_deref()
        .and_then(resolve_supported_language)
        .unwrap_or(DEFAULT_LANGUAGE)
}

#[cfg(test)]
mod test {
    use super::{SUPPORTED_LOCALES, resolve_supported_language};

    #[test]
    fn test_supported_locales_count() {
        assert_eq!(SUPPORTED_LOCALES.len(), 13);
    }

    #[test]
    fn test_resolve_supported_language() {
        assert_eq!(resolve_supported_language("en"), Some("en"));
        assert_eq!(resolve_supported_language("en-US"), Some("en"));
        assert_eq!(resolve_supported_language("zh"), Some("zh"));
        assert_eq!(resolve_supported_language("zh-CN"), Some("zh"));
        assert_eq!(resolve_supported_language("zh-Hant"), Some("zhtw"));
        assert_eq!(resolve_supported_language("jp"), Some("jp"));
        assert_eq!(resolve_supported_language("ja-JP"), Some("jp"));
        assert_eq!(resolve_supported_language("fr"), None);
    }
}
