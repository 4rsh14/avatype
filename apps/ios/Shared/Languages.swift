import Foundation

// Generated from crates/avatype-core/src/languages.rs + models/manifest.json.
// All 73 TinyASR languages and every model pack that recognizes
// each. Most languages have exactly one covering pack; a few are
// covered by several of the 38 packs (20 of which are
// multi-language): English by en-fa/en-km/en-es-it-pt/en-ru-uk,
// Persian by en-fa/fa, Bengali by bn/gu-bn-pa-si-or-as. `packs`
// lists ALL covering packs, smallest first by total manifest
// bytes, so any already-installed covering pack can be reused
// with no extra download.
struct DictationLanguage: Identifiable {
    let code: String
    let english: String
    let native: String
    /// All packs covering this language, smallest first.
    let packs: [String]
    let rtl: Bool
    var id: String { code }
    /// Smallest covering pack (the download choice when no
    /// covering pack is installed). Never assume it is the only
    /// pack that can serve this language; see `packs`.
    var pack: String { packs[0] }
}

let allLanguages: [DictationLanguage] = [
    DictationLanguage(code: "af", english: "Afrikaans", native: "Afrikaans", packs: ["nl-sv-no-da-is-af"], rtl: false),
    DictationLanguage(code: "am", english: "Amharic", native: "አማርኛ", packs: ["am"], rtl: false),
    DictationLanguage(code: "ar", english: "Arabic", native: "العربية", packs: ["ar"], rtl: true),
    DictationLanguage(code: "as", english: "Assamese", native: "অসমীয়া", packs: ["gu-bn-pa-si-or-as"], rtl: false),
    DictationLanguage(code: "az", english: "Azerbaijani", native: "Azərbaycan", packs: ["tr-az"], rtl: false),
    DictationLanguage(code: "ba", english: "Bashkir", native: "Башҡорт", packs: ["tt-ba"], rtl: false),
    DictationLanguage(code: "be", english: "Belarusian", native: "Беларуская", packs: ["be"], rtl: false),
    DictationLanguage(code: "bg", english: "Bulgarian", native: "Български", packs: ["bg-sr-hr-bs-sl-mk"], rtl: false),
    DictationLanguage(code: "bn", english: "Bengali", native: "বাংলা", packs: ["bn", "gu-bn-pa-si-or-as"], rtl: false),
    DictationLanguage(code: "bs", english: "Bosnian", native: "Bosanski", packs: ["bg-sr-hr-bs-sl-mk"], rtl: false),
    DictationLanguage(code: "cs", english: "Czech", native: "Čeština", packs: ["pl-cs-sk"], rtl: false),
    DictationLanguage(code: "da", english: "Danish", native: "Dansk", packs: ["nl-sv-no-da-is-af"], rtl: false),
    DictationLanguage(code: "de", english: "German", native: "Deutsch", packs: ["fr-de"], rtl: false),
    DictationLanguage(code: "el", english: "Greek", native: "Ελληνικά", packs: ["el"], rtl: false),
    DictationLanguage(code: "en", english: "English", native: "English", packs: ["en-fa", "en-km", "en-es-it-pt", "en-ru-uk"], rtl: false),
    DictationLanguage(code: "es", english: "Spanish", native: "Español", packs: ["en-es-it-pt"], rtl: false),
    DictationLanguage(code: "et", english: "Estonian", native: "Eesti", packs: ["hu-fi-et"], rtl: false),
    DictationLanguage(code: "fa", english: "Persian", native: "فارسی", packs: ["en-fa", "fa"], rtl: true),
    DictationLanguage(code: "fi", english: "Finnish", native: "Suomi", packs: ["hu-fi-et"], rtl: false),
    DictationLanguage(code: "fr", english: "French", native: "Français", packs: ["fr-de"], rtl: false),
    DictationLanguage(code: "gu", english: "Gujarati", native: "ગુજરાતી", packs: ["gu-bn-pa-si-or-as"], rtl: false),
    DictationLanguage(code: "he", english: "Hebrew", native: "עברית", packs: ["he"], rtl: true),
    DictationLanguage(code: "hi", english: "Hindi", native: "हिन्दी", packs: ["hi-mr-ur"], rtl: false),
    DictationLanguage(code: "hr", english: "Croatian", native: "Hrvatski", packs: ["bg-sr-hr-bs-sl-mk"], rtl: false),
    DictationLanguage(code: "hu", english: "Hungarian", native: "Magyar", packs: ["hu-fi-et"], rtl: false),
    DictationLanguage(code: "hy", english: "Armenian", native: "Հայերեն", packs: ["ka-hy"], rtl: false),
    DictationLanguage(code: "id", english: "Indonesian", native: "Bahasa Indonesia", packs: ["id-ms"], rtl: false),
    DictationLanguage(code: "is", english: "Icelandic", native: "Íslenska", packs: ["nl-sv-no-da-is-af"], rtl: false),
    DictationLanguage(code: "it", english: "Italian", native: "Italiano", packs: ["en-es-it-pt"], rtl: false),
    DictationLanguage(code: "ja", english: "Japanese", native: "日本語", packs: ["ja"], rtl: false),
    DictationLanguage(code: "ka", english: "Georgian", native: "ქართული", packs: ["ka-hy"], rtl: false),
    DictationLanguage(code: "kk", english: "Kazakh", native: "Қазақша", packs: ["kk-ky"], rtl: false),
    DictationLanguage(code: "km", english: "Khmer", native: "ខ្មែរ", packs: ["en-km"], rtl: false),
    DictationLanguage(code: "kn", english: "Kannada", native: "ಕನ್ನಡ", packs: ["ta-te-kn-ml"], rtl: false),
    DictationLanguage(code: "ko", english: "Korean", native: "한국어", packs: ["ko"], rtl: false),
    DictationLanguage(code: "ku", english: "Kurdish", native: "کوردی", packs: ["ku"], rtl: true),
    DictationLanguage(code: "ky", english: "Kyrgyz", native: "Кыргызча", packs: ["kk-ky"], rtl: false),
    DictationLanguage(code: "lo", english: "Lao", native: "ລາວ", packs: ["th-lo"], rtl: false),
    DictationLanguage(code: "lt", english: "Lithuanian", native: "Lietuvių", packs: ["lt-lv"], rtl: false),
    DictationLanguage(code: "lv", english: "Latvian", native: "Latviešu", packs: ["lt-lv"], rtl: false),
    DictationLanguage(code: "mk", english: "Macedonian", native: "Македонски", packs: ["bg-sr-hr-bs-sl-mk"], rtl: false),
    DictationLanguage(code: "ml", english: "Malayalam", native: "മലയാളം", packs: ["ta-te-kn-ml"], rtl: false),
    DictationLanguage(code: "mn", english: "Mongolian", native: "Монгол", packs: ["mn"], rtl: false),
    DictationLanguage(code: "mr", english: "Marathi", native: "मराठी", packs: ["hi-mr-ur"], rtl: false),
    DictationLanguage(code: "ms", english: "Malay", native: "Bahasa Melayu", packs: ["id-ms"], rtl: false),
    DictationLanguage(code: "my", english: "Burmese", native: "မြန်မာ", packs: ["my"], rtl: false),
    DictationLanguage(code: "nl", english: "Dutch", native: "Nederlands", packs: ["nl-sv-no-da-is-af"], rtl: false),
    DictationLanguage(code: "no", english: "Norwegian", native: "Norsk", packs: ["nl-sv-no-da-is-af"], rtl: false),
    DictationLanguage(code: "or", english: "Odia", native: "ଓଡ଼ିଆ", packs: ["gu-bn-pa-si-or-as"], rtl: false),
    DictationLanguage(code: "pa", english: "Punjabi", native: "ਪੰਜਾਬੀ", packs: ["gu-bn-pa-si-or-as"], rtl: false),
    DictationLanguage(code: "pl", english: "Polish", native: "Polski", packs: ["pl-cs-sk"], rtl: false),
    DictationLanguage(code: "pt", english: "Portuguese", native: "Português", packs: ["en-es-it-pt"], rtl: false),
    DictationLanguage(code: "ro", english: "Romanian", native: "Română", packs: ["ro-sq"], rtl: false),
    DictationLanguage(code: "ru", english: "Russian", native: "Русский", packs: ["en-ru-uk"], rtl: false),
    DictationLanguage(code: "si", english: "Sinhala", native: "සිංහල", packs: ["gu-bn-pa-si-or-as"], rtl: false),
    DictationLanguage(code: "sk", english: "Slovak", native: "Slovenčina", packs: ["pl-cs-sk"], rtl: false),
    DictationLanguage(code: "sl", english: "Slovenian", native: "Slovenščina", packs: ["bg-sr-hr-bs-sl-mk"], rtl: false),
    DictationLanguage(code: "sq", english: "Albanian", native: "Shqip", packs: ["ro-sq"], rtl: false),
    DictationLanguage(code: "sr", english: "Serbian", native: "Српски", packs: ["bg-sr-hr-bs-sl-mk"], rtl: false),
    DictationLanguage(code: "sv", english: "Swedish", native: "Svenska", packs: ["nl-sv-no-da-is-af"], rtl: false),
    DictationLanguage(code: "ta", english: "Tamil", native: "தமிழ்", packs: ["ta-te-kn-ml"], rtl: false),
    DictationLanguage(code: "te", english: "Telugu", native: "తెలుగు", packs: ["ta-te-kn-ml"], rtl: false),
    DictationLanguage(code: "tg", english: "Tajik", native: "Тоҷикӣ", packs: ["tg"], rtl: false),
    DictationLanguage(code: "th", english: "Thai", native: "ไทย", packs: ["th-lo"], rtl: false),
    DictationLanguage(code: "tk", english: "Turkmen", native: "Türkmen", packs: ["tk"], rtl: false),
    DictationLanguage(code: "tr", english: "Turkish", native: "Türkçe", packs: ["tr-az"], rtl: false),
    DictationLanguage(code: "tt", english: "Tatar", native: "Татарча", packs: ["tt-ba"], rtl: false),
    DictationLanguage(code: "uk", english: "Ukrainian", native: "Українська", packs: ["en-ru-uk"], rtl: false),
    DictationLanguage(code: "ur", english: "Urdu", native: "اردو", packs: ["hi-mr-ur"], rtl: true),
    DictationLanguage(code: "uz", english: "Uzbek", native: "Oʻzbek", packs: ["uz"], rtl: false),
    DictationLanguage(code: "vi", english: "Vietnamese", native: "Tiếng Việt", packs: ["vi"], rtl: false),
    DictationLanguage(code: "yue", english: "Cantonese", native: "粵語", packs: ["yue"], rtl: false),
    DictationLanguage(code: "zh", english: "Chinese", native: "中文", packs: ["zh"], rtl: false),
]
