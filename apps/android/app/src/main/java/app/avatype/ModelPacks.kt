package app.avatype

import android.content.Context
import java.util.Locale

/**
 * Presentation metadata for the language / model-pack list
 * (Telegram-style rows in [MainActivity]): download sizes and short
 * human descriptions.
 *
 * Sizes are the total pinned-manifest bytes per pack, copied from
 * models/manifest.json (sum of each pack's file `bytes`) so the list
 * can show a size before anything is downloaded. They are display
 * only: the actual download still goes through the pinned manifest
 * with SHA-256 verification in the Rust core. If the manifest pack
 * sizes change, update this map to match.
 *
 * Descriptions are derived from pack composition in [Languages]
 * (which languages the app can dictate with each pack), so they
 * cannot drift from the 73-language registry. [Languages] itself is
 * intentionally untouched: scripts/check-languages.py parses its
 * exact DictationLanguage(...) structure for cross-platform parity.
 */
object ModelPacks {
    /** Pack id -> total download size in bytes (pinned manifest). */
    private val packBytes: Map<String, Long> = mapOf(
        "am" to 43259806L,
        "ar" to 37817863L,
        "be" to 43301608L,
        "bg-sr-hr-bs-sl-mk" to 43322593L,
        "bn" to 42364065L,
        "el" to 42374687L,
        "en-es-it-pt" to 38731524L,
        "en-fa" to 36641314L,
        "en-km" to 36657524L,
        "en-ru-uk" to 39930618L,
        "fa" to 42345373L,
        "fr-de" to 38804276L,
        "gu-bn-pa-si-or-as" to 44820476L,
        "he" to 44329246L,
        "hi-mr-ur" to 38375265L,
        "hu-fi-et" to 44304449L,
        "id-ms" to 37837419L,
        "ja" to 45293835L,
        "ka-hy" to 43343072L,
        "kk-ky" to 44296541L,
        "ko" to 44301329L,
        "ku" to 43316841L,
        "lt-lv" to 43337322L,
        "mn" to 43245154L,
        "my" to 42368233L,
        "nl-sv-no-da-is-af" to 44807899L,
        "pl-cs-sk" to 38343446L,
        "ro-sq" to 43339073L,
        "ta-te-kn-ml" to 45279077L,
        "tg" to 43272077L,
        "th-lo" to 43334553L,
        "tk" to 43308042L,
        "tr-az" to 37843179L,
        "tt-ba" to 44284364L,
        "uz" to 40722521L,
        "vi" to 43323751L,
        "yue" to 46257810L,
        "zh" to 43778111L,
    )

    /** The first-class pack: Persian + English, recommended default. */
    const val RECOMMENDED_PACK = "en-fa"

    /** Languages the app can dictate with [pack], in registry order. */
    fun packLanguages(pack: String): List<DictationLanguage> =
        Languages.all.filter { it.pack == pack }

    /** "36.6 MB" style label, or null if the pack size is unknown. */
    fun sizeLabel(pack: String): String? =
        packBytes[pack]?.let { String.format(Locale.US, "%.1f MB", it / 1_000_000.0) }

    /**
     * Bidi-safe display title: native name first, then English, each
     * wrapped in a Unicode isolate (RLI/LRI … PDI) so RTL names
     * (fa/ar/he/ur/ku) never reorder the surrounding text or break
     * the row layout.
     */
    fun title(language: DictationLanguage): String {
        if (language.native == language.english) return isolate(language.english, rtl = false)
        return isolate(language.native, language.rtl) +
            " — " + isolate(language.english, rtl = false)
    }

    /** Coverage line, e.g. "Model en-fa: فارسی + English". */
    fun coverageLabel(context: Context, language: DictationLanguage): String {
        val names = packLanguages(language.pack)
            .joinToString(" + ") { isolate(it.native, it.rtl) }
        return context.getString(R.string.pack_coverage, language.pack, names)
    }

    /**
     * Short human description of what downloading this row's pack
     * gives the user, in the interface language. Derived from pack
     * composition so it cannot drift from the registry; the honest
     * "quality varies by language" note lives once above the list.
     */
    fun description(context: Context, language: DictationLanguage): String {
        val packLangs = packLanguages(language.pack)
        return when {
            language.pack == RECOMMENDED_PACK ->
                context.getString(R.string.pack_desc_recommended)
            packLangs.size == 1 ->
                context.getString(
                    R.string.pack_desc_single,
                    isolate(language.native, language.rtl),
                )
            else -> {
                val others = packLangs.filter { it.code != language.code }
                    .joinToString(", ") { isolate(it.native, it.rtl) }
                context.resources.getQuantityString(
                    R.plurals.pack_languages,
                    packLangs.size,
                    packLangs.size,
                    others,
                )
            }
        }
    }

    /** Wrap [text] in a Unicode directional isolate (RLI/LRI … PDI). */
    fun isolate(text: String, rtl: Boolean): String =
        (if (rtl) "\u2067" else "\u2066") + text + "\u2069"
}
