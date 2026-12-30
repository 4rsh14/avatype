package app.avatype

// Generated from crates/avatype-core/src/languages.rs + models/manifest.json.
// All 73 TinyASR languages and every model pack that recognizes each.
//
// A language can be covered by more than one of the 38 packs (e.g.
// English by en-fa, en-km, en-es-it-pt and en-ru-uk; Persian by
// en-fa and fa; Bengali by bn and gu-bn-pa-si-or-as). [packs] lists
// ALL covering packs, smallest first by total pinned-manifest
// bytes, so the first entry is the cheapest download and any
// installed entry makes the language available with no download.
// Never treat one pack as "the" pack for a language: resolve
// against the installed set with ModelPacks.resolvePack.
data class DictationLanguage(
    val code: String,
    val english: String,
    val native: String,
    val packs: List<String>,
    val rtl: Boolean,
) {
    /**
     * The smallest covering pack (cheapest download). Convenience
     * only — NOT the only pack that can dictate this language.
     * Availability/selection must consider all of [packs].
     */
    val pack: String get() = packs.first()
}

object Languages {
    val all: List<DictationLanguage> = listOf(
        DictationLanguage("af", "Afrikaans", "Afrikaans", listOf("nl-sv-no-da-is-af"), false),
        DictationLanguage("am", "Amharic", "አማርኛ", listOf("am"), false),
        DictationLanguage("ar", "Arabic", "العربية", listOf("ar"), true),
        DictationLanguage("as", "Assamese", "অসমীয়া", listOf("gu-bn-pa-si-or-as"), false),
        DictationLanguage("az", "Azerbaijani", "Azərbaycan", listOf("tr-az"), false),
        DictationLanguage("ba", "Bashkir", "Башҡорт", listOf("tt-ba"), false),
        DictationLanguage("be", "Belarusian", "Беларуская", listOf("be"), false),
        DictationLanguage("bg", "Bulgarian", "Български", listOf("bg-sr-hr-bs-sl-mk"), false),
        DictationLanguage("bn", "Bengali", "বাংলা", listOf("bn", "gu-bn-pa-si-or-as"), false),
        DictationLanguage("bs", "Bosnian", "Bosanski", listOf("bg-sr-hr-bs-sl-mk"), false),
        DictationLanguage("cs", "Czech", "Čeština", listOf("pl-cs-sk"), false),
        DictationLanguage("da", "Danish", "Dansk", listOf("nl-sv-no-da-is-af"), false),
        DictationLanguage("de", "German", "Deutsch", listOf("fr-de"), false),
        DictationLanguage("el", "Greek", "Ελληνικά", listOf("el"), false),
        DictationLanguage("en", "English", "English", listOf("en-fa", "en-km", "en-es-it-pt", "en-ru-uk"), false),
        DictationLanguage("es", "Spanish", "Español", listOf("en-es-it-pt"), false),
        DictationLanguage("et", "Estonian", "Eesti", listOf("hu-fi-et"), false),
        DictationLanguage("fa", "Persian", "فارسی", listOf("en-fa", "fa"), true),
        DictationLanguage("fi", "Finnish", "Suomi", listOf("hu-fi-et"), false),
        DictationLanguage("fr", "French", "Français", listOf("fr-de"), false),
        DictationLanguage("gu", "Gujarati", "ગુજરાતી", listOf("gu-bn-pa-si-or-as"), false),
        DictationLanguage("he", "Hebrew", "עברית", listOf("he"), true),
        DictationLanguage("hi", "Hindi", "हिन्दी", listOf("hi-mr-ur"), false),
        DictationLanguage("hr", "Croatian", "Hrvatski", listOf("bg-sr-hr-bs-sl-mk"), false),
        DictationLanguage("hu", "Hungarian", "Magyar", listOf("hu-fi-et"), false),
        DictationLanguage("hy", "Armenian", "Հայերեն", listOf("ka-hy"), false),
        DictationLanguage("id", "Indonesian", "Bahasa Indonesia", listOf("id-ms"), false),
        DictationLanguage("is", "Icelandic", "Íslenska", listOf("nl-sv-no-da-is-af"), false),
        DictationLanguage("it", "Italian", "Italiano", listOf("en-es-it-pt"), false),
        DictationLanguage("ja", "Japanese", "日本語", listOf("ja"), false),
        DictationLanguage("ka", "Georgian", "ქართული", listOf("ka-hy"), false),
        DictationLanguage("kk", "Kazakh", "Қазақша", listOf("kk-ky"), false),
        DictationLanguage("km", "Khmer", "ខ្មែរ", listOf("en-km"), false),
        DictationLanguage("kn", "Kannada", "ಕನ್ನಡ", listOf("ta-te-kn-ml"), false),
        DictationLanguage("ko", "Korean", "한국어", listOf("ko"), false),
        DictationLanguage("ku", "Kurdish", "کوردی", listOf("ku"), true),
        DictationLanguage("ky", "Kyrgyz", "Кыргызча", listOf("kk-ky"), false),
        DictationLanguage("lo", "Lao", "ລາວ", listOf("th-lo"), false),
        DictationLanguage("lt", "Lithuanian", "Lietuvių", listOf("lt-lv"), false),
        DictationLanguage("lv", "Latvian", "Latviešu", listOf("lt-lv"), false),
        DictationLanguage("mk", "Macedonian", "Македонски", listOf("bg-sr-hr-bs-sl-mk"), false),
        DictationLanguage("ml", "Malayalam", "മലയാളം", listOf("ta-te-kn-ml"), false),
        DictationLanguage("mn", "Mongolian", "Монгол", listOf("mn"), false),
        DictationLanguage("mr", "Marathi", "मराठी", listOf("hi-mr-ur"), false),
        DictationLanguage("ms", "Malay", "Bahasa Melayu", listOf("id-ms"), false),
        DictationLanguage("my", "Burmese", "မြန်မာ", listOf("my"), false),
        DictationLanguage("nl", "Dutch", "Nederlands", listOf("nl-sv-no-da-is-af"), false),
        DictationLanguage("no", "Norwegian", "Norsk", listOf("nl-sv-no-da-is-af"), false),
        DictationLanguage("or", "Odia", "ଓଡ଼ିଆ", listOf("gu-bn-pa-si-or-as"), false),
        DictationLanguage("pa", "Punjabi", "ਪੰਜਾਬੀ", listOf("gu-bn-pa-si-or-as"), false),
        DictationLanguage("pl", "Polish", "Polski", listOf("pl-cs-sk"), false),
        DictationLanguage("pt", "Portuguese", "Português", listOf("en-es-it-pt"), false),
        DictationLanguage("ro", "Romanian", "Română", listOf("ro-sq"), false),
        DictationLanguage("ru", "Russian", "Русский", listOf("en-ru-uk"), false),
        DictationLanguage("si", "Sinhala", "සිංහල", listOf("gu-bn-pa-si-or-as"), false),
        DictationLanguage("sk", "Slovak", "Slovenčina", listOf("pl-cs-sk"), false),
        DictationLanguage("sl", "Slovenian", "Slovenščina", listOf("bg-sr-hr-bs-sl-mk"), false),
        DictationLanguage("sq", "Albanian", "Shqip", listOf("ro-sq"), false),
        DictationLanguage("sr", "Serbian", "Српски", listOf("bg-sr-hr-bs-sl-mk"), false),
        DictationLanguage("sv", "Swedish", "Svenska", listOf("nl-sv-no-da-is-af"), false),
        DictationLanguage("ta", "Tamil", "தமிழ்", listOf("ta-te-kn-ml"), false),
        DictationLanguage("te", "Telugu", "తెలుగు", listOf("ta-te-kn-ml"), false),
        DictationLanguage("tg", "Tajik", "Тоҷикӣ", listOf("tg"), false),
        DictationLanguage("th", "Thai", "ไทย", listOf("th-lo"), false),
        DictationLanguage("tk", "Turkmen", "Türkmen", listOf("tk"), false),
        DictationLanguage("tr", "Turkish", "Türkçe", listOf("tr-az"), false),
        DictationLanguage("tt", "Tatar", "Татарча", listOf("tt-ba"), false),
        DictationLanguage("uk", "Ukrainian", "Українська", listOf("en-ru-uk"), false),
        DictationLanguage("ur", "Urdu", "اردو", listOf("hi-mr-ur"), true),
        DictationLanguage("uz", "Uzbek", "Oʻzbek", listOf("uz"), false),
        DictationLanguage("vi", "Vietnamese", "Tiếng Việt", listOf("vi"), false),
        DictationLanguage("yue", "Cantonese", "粵語", listOf("yue"), false),
        DictationLanguage("zh", "Chinese", "中文", listOf("zh"), false),
    )
    fun byCode(code: String): DictationLanguage? = all.firstOrNull { it.code == code }
}
