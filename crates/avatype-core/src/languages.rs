//! Every language TinyASR ships a pack for (73 language codes across
//! 38 packs; some packs contain script variants, e.g. Uzbek Latin and
//! Cyrillic, for 75 recognition variants upstream).

use crate::manifest::Manifest;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Language {
    pub code: &'static str,
    pub english_name: &'static str,
    pub native_name: &'static str,
    pub rtl: bool,
}

const fn lang(code: &'static str, en: &'static str, native: &'static str) -> Language {
    Language {
        code,
        english_name: en,
        native_name: native,
        rtl: false,
    }
}
const fn lang_rtl(code: &'static str, en: &'static str, native: &'static str) -> Language {
    Language {
        code,
        english_name: en,
        native_name: native,
        rtl: true,
    }
}

pub const LANGUAGES: &[Language] = &[
    lang("af", "Afrikaans", "Afrikaans"),
    lang("am", "Amharic", "አማርኛ"),
    lang_rtl("ar", "Arabic", "العربية"),
    lang("as", "Assamese", "অসমীয়া"),
    lang("az", "Azerbaijani", "Azərbaycan"),
    lang("ba", "Bashkir", "Башҡорт"),
    lang("be", "Belarusian", "Беларуская"),
    lang("bg", "Bulgarian", "Български"),
    lang("bn", "Bengali", "বাংলা"),
    lang("bs", "Bosnian", "Bosanski"),
    lang("cs", "Czech", "Čeština"),
    lang("da", "Danish", "Dansk"),
    lang("de", "German", "Deutsch"),
    lang("el", "Greek", "Ελληνικά"),
    lang("en", "English", "English"),
    lang("es", "Spanish", "Español"),
    lang("et", "Estonian", "Eesti"),
    lang_rtl("fa", "Persian", "فارسی"),
    lang("fi", "Finnish", "Suomi"),
    lang("fr", "French", "Français"),
    lang("gu", "Gujarati", "ગુજરાતી"),
    lang_rtl("he", "Hebrew", "עברית"),
    lang("hi", "Hindi", "हिन्दी"),
    lang("hr", "Croatian", "Hrvatski"),
    lang("hu", "Hungarian", "Magyar"),
    lang("hy", "Armenian", "Հայերեն"),
    lang("id", "Indonesian", "Bahasa Indonesia"),
    lang("is", "Icelandic", "Íslenska"),
    lang("it", "Italian", "Italiano"),
    lang("ja", "Japanese", "日本語"),
    lang("ka", "Georgian", "ქართული"),
    lang("kk", "Kazakh", "Қазақша"),
    lang("km", "Khmer", "ខ្មែរ"),
    lang("kn", "Kannada", "ಕನ್ನಡ"),
    lang("ko", "Korean", "한국어"),
    lang_rtl("ku", "Kurdish", "کوردی"),
    lang("ky", "Kyrgyz", "Кыргызча"),
    lang("lo", "Lao", "ລາວ"),
    lang("lt", "Lithuanian", "Lietuvių"),
    lang("lv", "Latvian", "Latviešu"),
    lang("mk", "Macedonian", "Македонски"),
    lang("ml", "Malayalam", "മലയാളം"),
    lang("mn", "Mongolian", "Монгол"),
    lang("mr", "Marathi", "मराठी"),
    lang("ms", "Malay", "Bahasa Melayu"),
    lang("my", "Burmese", "မြန်မာ"),
    lang("nl", "Dutch", "Nederlands"),
    lang("no", "Norwegian", "Norsk"),
    lang("or", "Odia", "ଓଡ଼ିଆ"),
    lang("pa", "Punjabi", "ਪੰਜਾਬੀ"),
    lang("pl", "Polish", "Polski"),
    lang("pt", "Portuguese", "Português"),
    lang("ro", "Romanian", "Română"),
    lang("ru", "Russian", "Русский"),
    lang("si", "Sinhala", "සිංහල"),
    lang("sk", "Slovak", "Slovenčina"),
    lang("sl", "Slovenian", "Slovenščina"),
    lang("sq", "Albanian", "Shqip"),
    lang("sr", "Serbian", "Српски"),
    lang("sv", "Swedish", "Svenska"),
    lang("ta", "Tamil", "தமிழ்"),
    lang("te", "Telugu", "తెలుగు"),
    lang("tg", "Tajik", "Тоҷикӣ"),
    lang("th", "Thai", "ไทย"),
    lang("tk", "Turkmen", "Türkmen"),
    lang("tr", "Turkish", "Türkçe"),
    lang("tt", "Tatar", "Татарча"),
    lang("uk", "Ukrainian", "Українська"),
    lang_rtl("ur", "Urdu", "اردو"),
    lang("uz", "Uzbek", "Oʻzbek"),
    lang("vi", "Vietnamese", "Tiếng Việt"),
    lang("yue", "Cantonese", "粵語"),
    lang("zh", "Chinese", "中文"),
];

pub fn language(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.code == code)
}

/// Pack ids that can recognize `code`, smallest download first.
pub fn packs_for_language<'m>(
    manifest: &'m Manifest,
    code: &str,
) -> Vec<&'m crate::manifest::Pack> {
    let mut packs: Vec<_> = manifest
        .packs
        .iter()
        .filter(|p| p.languages.iter().any(|l| l == code))
        .collect();
    packs.sort_by_key(|p| p.total_bytes());
    packs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_covers_every_manifest_language() {
        let manifest = Manifest::embedded().unwrap();
        assert_eq!(manifest.packs.len(), 38);
        for pack in &manifest.packs {
            for code in &pack.languages {
                assert!(language(code).is_some(), "missing registry entry: {code}");
                assert!(!packs_for_language(&manifest, code).is_empty());
            }
        }
        assert_eq!(LANGUAGES.len(), 73);
        assert!(language("fa").unwrap().rtl);
    }
}
