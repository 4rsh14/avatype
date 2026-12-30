//! Every language TinyASR ships a pack for (73 language codes across
//! 38 packs; some packs contain script variants, e.g. Uzbek Latin and
//! Cyrillic, for 75 recognition variants upstream).

use crate::manifest::Manifest;
use crate::{Error, Result};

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

/// Pack-aware, deterministic language resolution. There is deliberately
/// no hardcoded fallback language: guessing wrong silently transcribes
/// in the wrong language, which is worse than an actionable error.
///
/// - `explicit` (`Some(code)`, not `"auto"`/empty): wins, but must be one
///   of `pack_languages`, else [`Error::UnsupportedLanguage`].
/// - No explicit choice and the pack has exactly one language: that one.
/// - No explicit choice, multilingual pack: `detected` (from TinyLID)
///   must be present and in the pack, else
///   [`Error::LanguageDetectionFailed`] (or `UnsupportedLanguage` when
///   detection returned a language the pack cannot recognize).
/// - Empty pack language list: [`Error::UnsupportedLanguage`].
pub fn resolve_language(
    pack_languages: &[String],
    explicit: Option<&str>,
    detected: Option<&str>,
) -> Result<String> {
    if pack_languages.is_empty() {
        return Err(Error::UnsupportedLanguage(
            "loaded pack declares no languages".into(),
        ));
    }
    let in_pack = |code: &str| pack_languages.iter().any(|l| l == code);
    if let Some(code) = explicit.filter(|c| !c.is_empty() && *c != "auto") {
        if in_pack(code) {
            return Ok(code.to_string());
        }
        return Err(Error::UnsupportedLanguage(format!(
            "language {code:?} is not in the loaded pack (pack languages: {})",
            pack_languages.join(", ")
        )));
    }
    if pack_languages.len() == 1 {
        return Ok(pack_languages[0].clone());
    }
    match detected.filter(|c| !c.is_empty()) {
        Some(code) if in_pack(code) => Ok(code.to_string()),
        Some(code) => Err(Error::UnsupportedLanguage(format!(
            "detected language {code:?} is not in the loaded pack (pack languages: {})",
            pack_languages.join(", ")
        ))),
        None => Err(Error::LanguageDetectionFailed(format!(
            "could not detect the spoken language; pick one of: {}",
            pack_languages.join(", ")
        ))),
    }
}

/// Default minimum TinyLID confidence for accepting an auto-detected
/// language on a multilingual pack. Below it, detection counts as
/// failed (error 10, "pick a language") instead of silently
/// transcribing in a probably-wrong language. 0.40 is a conservative
/// starting point, NOT a calibrated value: synthetic fa/en detection
/// measured p≈0.95, but no labelled multilingual set has been run yet
/// (see benchmarks/ + IMPROVEMENT_ROADMAP A21). Calibrate from real
/// benchmark data before tightening.
pub const DEFAULT_MIN_LID_CONFIDENCE: f32 = 0.40;

/// [`resolve_language`] with a detection-confidence gate: a detected
/// language whose confidence is below `min_confidence` (or non-finite)
/// is treated as no detection. Explicit choices and single-language
/// packs are unaffected.
pub fn resolve_language_confident(
    pack_languages: &[String],
    explicit: Option<&str>,
    detected: Option<(&str, f32)>,
    min_confidence: f32,
) -> Result<String> {
    let accepted = detected.filter(|(_, p)| p.is_finite() && *p >= min_confidence);
    match (detected, accepted) {
        (Some((code, p)), None)
            if explicit.filter(|c| !c.is_empty() && *c != "auto").is_none()
                && pack_languages.len() > 1 =>
        {
            Err(Error::LanguageDetectionFailed(format!(
                "language detection confidence {p:.2} for {code:?} is below \
                 the {min_confidence:.2} threshold; pick a language explicitly"
            )))
        }
        _ => resolve_language(pack_languages, explicit, accepted.map(|(code, _)| code)),
    }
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

    #[test]
    fn manifest_wide_multipack_parity() {
        // 38 packs / 73 unique languages / 20 multi-language packs,
        // generically: covering lists derived from the manifest
        // must match packs_for_language for EVERY language, not
        // just the en-fa example.
        let manifest = Manifest::embedded().unwrap();
        assert_eq!(manifest.packs.len(), 38);
        assert_eq!(
            manifest
                .packs
                .iter()
                .filter(|p| p.languages.len() > 1)
                .count(),
            20,
            "multi-language packs"
        );
        let mut unique: Vec<&str> = manifest
            .packs
            .iter()
            .flat_map(|p| p.languages.iter().map(|l| l.as_str()))
            .collect();
        let covering_entries = unique.len();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), 73);
        assert_eq!(covering_entries, 78, "73 languages + 5 overlap entries");
        for code in &unique {
            // Independent derivation: filter manifest, smallest first
            // (stable, so ties keep manifest order like core).
            let mut expected: Vec<&crate::manifest::Pack> = manifest
                .packs
                .iter()
                .filter(|p| p.languages.iter().any(|l| l == code))
                .collect();
            expected.sort_by_key(|p| p.total_bytes());
            let actual: Vec<&str> = packs_for_language(&manifest, code)
                .iter()
                .map(|p| p.id.as_str())
                .collect();
            assert_eq!(
                actual,
                expected.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
                "covering packs for {code}"
            );
            assert!(!actual.is_empty(), "{code} covered");
            // Smallest-first really is ascending by total bytes.
            let bytes: Vec<u64> = packs_for_language(&manifest, code)
                .iter()
                .map(|p| p.total_bytes())
                .collect();
            assert!(bytes.windows(2).all(|w| w[0] <= w[1]), "{code}: {bytes:?}");
        }
        // The only overlap languages, exact covering lists
        // (smallest download first by total manifest bytes).
        let covering = |code: &str| -> Vec<&str> {
            packs_for_language(&manifest, code)
                .iter()
                .map(|p| p.id.as_str())
                .collect()
        };
        assert_eq!(
            covering("en"),
            vec!["en-fa", "en-km", "en-es-it-pt", "en-ru-uk"]
        );
        assert_eq!(covering("fa"), vec!["en-fa", "fa"]);
        assert_eq!(covering("bn"), vec!["bn", "gu-bn-pa-si-or-as"]);
        let overlaps: Vec<&&str> = unique
            .iter()
            .filter(|code| covering(code).len() > 1)
            .collect();
        assert_eq!(overlaps, vec![&"bn", &"en", &"fa"]);
        // Every multi-language pack serves all of its languages:
        // each appears in that language's covering list.
        for pack in manifest.packs.iter().filter(|p| p.languages.len() > 1) {
            for code in &pack.languages {
                assert!(
                    covering(code).contains(&pack.id.as_str()),
                    "{} must cover {code}",
                    pack.id
                );
            }
        }
    }

    fn langs(codes: &[&str]) -> Vec<String> {
        codes.iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn resolve_explicit_fa_and_en() {
        let pack = langs(&["en", "fa"]);
        assert_eq!(resolve_language(&pack, Some("fa"), None).unwrap(), "fa");
        assert_eq!(resolve_language(&pack, Some("en"), None).unwrap(), "en");
        // Explicit beats detection.
        assert_eq!(
            resolve_language(&pack, Some("fa"), Some("en")).unwrap(),
            "fa"
        );
    }

    #[test]
    fn resolve_single_language_pack_needs_no_detection() {
        let pack = langs(&["de"]);
        assert_eq!(resolve_language(&pack, None, None).unwrap(), "de");
        assert_eq!(resolve_language(&pack, Some("auto"), None).unwrap(), "de");
        assert_eq!(resolve_language(&pack, Some(""), None).unwrap(), "de");
    }

    #[test]
    fn resolve_multilingual_auto_detect_success_and_failure() {
        let pack = langs(&["en", "fa"]);
        assert_eq!(resolve_language(&pack, None, Some("en")).unwrap(), "en");
        assert_eq!(
            resolve_language(&pack, Some("auto"), Some("fa")).unwrap(),
            "fa"
        );
        // Failed detection on a multilingual pack is an error, never "fa".
        let err = resolve_language(&pack, None, None).unwrap_err();
        assert_eq!(err.code(), 10);
        let err = resolve_language(&pack, Some("auto"), Some("")).unwrap_err();
        assert_eq!(err.code(), 10);
    }

    #[test]
    fn resolve_confidence_threshold() {
        let pack = langs(&["en", "fa"]);
        // Confident detection accepted.
        assert_eq!(
            resolve_language_confident(&pack, None, Some(("fa", 0.95)), 0.40).unwrap(),
            "fa"
        );
        // Low-confidence detection is an actionable error, not a guess.
        let err = resolve_language_confident(&pack, None, Some(("fa", 0.20)), 0.40).unwrap_err();
        assert_eq!(err.code(), 10);
        // NaN confidence never passes.
        assert!(resolve_language_confident(&pack, None, Some(("fa", f32::NAN)), 0.40).is_err());
        // Explicit choice bypasses the gate entirely.
        assert_eq!(
            resolve_language_confident(&pack, Some("en"), Some(("fa", 0.01)), 0.40).unwrap(),
            "en"
        );
        // Single-language pack needs no detection confidence.
        assert_eq!(
            resolve_language_confident(&langs(&["de"]), None, Some(("de", 0.01)), 0.40).unwrap(),
            "de"
        );
    }

    #[test]
    fn resolve_invalid_language_is_error() {
        let pack = langs(&["en", "fa"]);
        let err = resolve_language(&pack, Some("de"), None).unwrap_err();
        assert_eq!(err.code(), 5);
        // Detection outside the pack is also unsupported, not a fallback.
        let err = resolve_language(&pack, None, Some("de")).unwrap_err();
        assert_eq!(err.code(), 5);
        // Single-language pack still validates an explicit choice.
        let err = resolve_language(&langs(&["fa"]), Some("en"), None).unwrap_err();
        assert_eq!(err.code(), 5);
        assert!(resolve_language(&[], None, None).is_err());
    }
}
