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
 * cannot drift from the 73-language registry.
 *
 * Multi-pack rule (all 20 multi-language packs, not just en-fa):
 * a language is available when ANY pack covering it is installed,
 * and selection reuses an installed covering pack instead of
 * downloading the smallest one. [resolvePack] is the single place
 * that decision is made; rows, onboarding and EngineHolder all go
 * through it so they cannot disagree.
 */
object ModelPacks {
    /** Pack id -> total download size in bytes (pinned manifest). */
    val packBytes: Map<String, Long> = mapOf(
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

    /** Every pack id in the pinned manifest (38), manifest order. */
    val allPackIds: Set<String> get() = packBytes.keys

    /**
     * Canonical pack -> language codes for all 38 packs, derived
     * from each language's covering-pack list so overlaps are
     * exact (en-es-it-pt includes "en", fa includes "fa",
     * gu-bn-pa-si-or-as includes "bn", …) and cannot drift from
     * the registry.
     */
    val PACK_LANGUAGES: Map<String, List<String>> =
        packBytes.keys.associateWith { pack ->
            Languages.all.filter { pack in it.packs }.map { it.code }
        }

    /** Languages the app can dictate with [pack], in registry order. */
    fun packLanguages(pack: String): List<DictationLanguage> =
        Languages.all.filter { pack in it.packs }

    /** All packs covering [language], smallest download first. */
    fun coveringPacks(language: DictationLanguage): List<String> =
        language.packs

    /** All packs covering [code], smallest first; empty if unknown. */
    fun coveringPacks(code: String): List<String> =
        Languages.byCode(code)?.packs ?: emptyList()

    /**
     * True when [code] can be dictated right now: at least one
     * covering pack is in [installed]. Recomputed from the set on
     * every call, so removing a pack syncs automatically (delete
     * en-fa while en-km remains: "en" stays available, "fa" does
     * not unless the fa pack is also installed).
     */
    fun isLanguageAvailable(code: String, installed: Set<String>): Boolean =
        coveringPacks(code).any { it in installed }

    /** [isLanguageAvailable] for a registry entry. */
    fun isLanguageAvailable(
        language: DictationLanguage,
        installed: Set<String>,
    ): Boolean = language.packs.any { it in installed }

    /**
     * Which pack to use for [code] given what is [installed]:
     *
     * 1. [currentPack] when it covers the language and is
     *    installed (no pack switch, no download);
     * 2. else the smallest installed covering pack (zero
     *    download — e.g. English with only en-es-it-pt on disk
     *    resolves to en-es-it-pt, never to a fresh en-fa);
     * 3. else the smallest covering pack, i.e. the cheapest
     *    download to offer.
     *
     * Null only for an unknown language code.
     */
    fun resolvePack(
        code: String,
        installed: Set<String>,
        currentPack: String? = null,
    ): String? {
        val covering = coveringPacks(code)
        if (covering.isEmpty()) return null
        if (currentPack != null && currentPack in covering &&
            currentPack in installed
        ) {
            return currentPack
        }
        return covering.firstOrNull { it in installed } ?: covering.first()
    }

    /** [resolvePack] for a registry entry; never null. */
    fun resolvePack(
        language: DictationLanguage,
        installed: Set<String>,
        currentPack: String? = null,
    ): String = resolvePack(language.code, installed, currentPack)
        ?: language.pack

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

    /**
     * Coverage line for the resolved [pack], e.g.
     * "Model en-es-it-pt: English + Español + …". Pass the pack
     * from [resolvePack] so an installed alternative pack is what
     * the row describes, not the smallest covering pack.
     */
    fun coverageLabel(
        context: Context,
        language: DictationLanguage,
        pack: String = language.pack,
    ): String {
        val names = packLanguages(pack)
            .joinToString(" + ") { isolate(it.native, it.rtl) }
        return context.getString(R.string.pack_coverage, pack, names)
    }

    /**
     * Short human description of what downloading this row's pack
     * gives the user, in the interface language. Derived from pack
     * composition so it cannot drift from the registry; the honest
     * "quality varies by language" note lives once above the list.
     */
    fun description(
        context: Context,
        language: DictationLanguage,
        pack: String = language.pack,
    ): String {
        val packLangs = packLanguages(pack)
        return when {
            pack == RECOMMENDED_PACK ->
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
