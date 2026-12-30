import Foundation

/// Presentation metadata for the language / model-pack list.
/// Sizes are the total pinned-manifest bytes per pack, copied
/// from models/manifest.json via Android's ModelPacks (display
/// only; the download itself is SHA-256-verified in the core).
/// Descriptions derive from pack composition in `allLanguages`,
/// so they cannot drift from the 73-language registry.
enum ModelPacks {
    static let recommendedPack = "en-fa"

    private static let packBytes: [String: Int64] = [
        "am": 43259806,
        "ar": 37817863,
        "be": 43301608,
        "bg-sr-hr-bs-sl-mk": 43322593,
        "bn": 42364065,
        "el": 42374687,
        "en-es-it-pt": 38731524,
        "en-fa": 36641314,
        "en-km": 36657524,
        "en-ru-uk": 39930618,
        "fa": 42345373,
        "fr-de": 38804276,
        "gu-bn-pa-si-or-as": 44820476,
        "he": 44329246,
        "hi-mr-ur": 38375265,
        "hu-fi-et": 44304449,
        "id-ms": 37837419,
        "ja": 45293835,
        "ka-hy": 43343072,
        "kk-ky": 44296541,
        "ko": 44301329,
        "ku": 43316841,
        "lt-lv": 43337322,
        "mn": 43245154,
        "my": 42368233,
        "nl-sv-no-da-is-af": 44807899,
        "pl-cs-sk": 38343446,
        "ro-sq": 43339073,
        "ta-te-kn-ml": 45279077,
        "tg": 43272077,
        "th-lo": 43334553,
        "tk": 43308042,
        "tr-az": 37843179,
        "tt-ba": 44284364,
        "uz": 40722521,
        "vi": 43323751,
        "yue": 46257810,
        "zh": 43778111,
    ]

    /// Every known pack id (all 38), for installed-pack scans.
    /// Deriving this from the languages' smallest covering packs
    /// would miss packs that are never smallest (e.g. "fa").
    static var allPackIds: [String] { packBytes.keys.sorted() }

    /// All languages a pack recognizes, including languages for
    /// which it is not the smallest covering pack (en-km lists
    /// English as well as Khmer; fa lists Persian).
    static func packLanguages(_ pack: String) -> [DictationLanguage] {
        allLanguages.filter { $0.packs.contains(pack) }
    }

    // MARK: - Multi-pack resolution (pure; no I/O)
    //
    // A language may be covered by several packs (see
    // DictationLanguage.packs). Availability and pack choice must
    // always consider every covering pack, never just the
    // smallest, so an already-installed pack is reused with zero
    // download and deleting one pack leaves the language
    // available while another covering pack remains.

    /// All packs covering `language`, smallest first.
    static func coveringPacks(_ language: DictationLanguage) -> [String] {
        language.packs
    }

    /// True when any covering pack is installed.
    static func isLanguageAvailable(
        _ language: DictationLanguage, installed: Set<String>
    ) -> Bool {
        language.packs.contains { installed.contains($0) }
    }

    /// The pack to use for `language`: the current pack when it
    /// covers the language and is installed, else the smallest
    /// installed covering pack, else the smallest covering pack
    /// (the one to download). Nil only for a language with no
    /// covering pack, which the registry never contains.
    static func resolvePack(
        _ language: DictationLanguage,
        installed: Set<String>,
        currentPack: String? = nil
    ) -> String? {
        if let currentPack, language.packs.contains(currentPack),
           installed.contains(currentPack) {
            return currentPack
        }
        return language.packs.first { installed.contains($0) }
            ?? language.packs.first
    }

    /// "36.6 MB" style label, or nil if the pack size is unknown.
    static func sizeLabel(_ pack: String) -> String? {
        guard let bytes = packBytes[pack] else { return nil }
        return String(format: "%.1f MB", Double(bytes) / 1_000_000)
    }

    /// Bidi-safe title: native name, then English, each wrapped
    /// in a Unicode isolate so RTL names never reorder the row.
    static func title(_ language: DictationLanguage) -> String {
        if language.native == language.english {
            return isolate(language.english, rtl: false)
        }
        return isolate(language.native, rtl: language.rtl)
            + " — " + isolate(language.english, rtl: false)
    }

    /// Coverage of the resolved pack (defaults to the smallest
    /// covering pack); a non-covering pack falls back to that.
    static func coverageLabel(
        _ language: DictationLanguage,
        pack: String? = nil,
        uiLanguage: String
    ) -> String {
        let pack = resolvedPack(language, pack)
        let names = packLanguages(pack)
            .map { isolate($0.native, rtl: $0.rtl) }
            .joined(separator: " + ")
        return Strings.format(
            "pack_coverage", uiLanguage, [pack, names])
    }

    /// Description of the resolved pack (defaults to the
    /// smallest covering pack).
    static func description(
        _ language: DictationLanguage,
        pack: String? = nil,
        uiLanguage: String
    ) -> String {
        let pack = resolvedPack(language, pack)
        let packLangs = packLanguages(pack)
        if pack == recommendedPack {
            return Strings.t("pack_desc_recommended", uiLanguage)
        }
        if packLangs.count == 1 {
            return Strings.format(
                "pack_desc_single", uiLanguage,
                [isolate(language.native, rtl: language.rtl)])
        }
        let others = packLangs.filter { $0.code != language.code }
            .map { isolate($0.native, rtl: $0.rtl) }
            .joined(separator: ", ")
        // No plurals table on iOS; the count is stated plainly.
        return "\(packLangs.count) · \(others)"
    }

    private static func resolvedPack(
        _ language: DictationLanguage, _ pack: String?
    ) -> String {
        if let pack, language.packs.contains(pack) { return pack }
        return language.pack
    }

    static func isolate(_ text: String, rtl: Bool) -> String {
        (rtl ? "\u{2067}" : "\u{2066}") + text + "\u{2069}"
    }
}
