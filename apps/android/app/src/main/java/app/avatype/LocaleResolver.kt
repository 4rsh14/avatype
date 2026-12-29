package app.avatype

/**
 * Pure interface-language resolution for AvaType 0.4.0.
 *
 * Supported interface languages are Persian, English and Arabic.
 * Priority, highest first:
 *
 * 1. an explicit in-app choice persisted by the user,
 * 2. the per-app language (Android 13+ system setting, surfaced
 *    through AppCompat's application locales),
 * 3. the system locale list, in the user's order,
 * 4. a caller-supplied fallback (the dictation language, when it
 *    is one of the supported interface languages),
 * 5. English.
 *
 * Only language tags are consulted — never country, SIM, IP
 * address or timezone. Region/script subtags are ignored except
 * that they never change the result: `fa-IR`, `fa-AF` and `prs`
 * (Dari) all resolve to Persian, `ar-EG` to Arabic, `en-GB` to
 * English. Unsupported entries are skipped and the next entry in
 * the same list is tried, so a system list of `[de, fa]` resolves
 * to Persian instead of giving up at German.
 *
 * This file has no Android imports so the logic is unit-testable
 * on the JVM (see LocaleResolverTest).
 */
object LocaleResolver {
    /** Interface languages AvaType ships strings for, in UI order. */
    val SUPPORTED: List<String> = listOf("fa", "en", "ar")

    const val FALLBACK: String = "en"

    /** Where the resolved language came from (for honest UI copy). */
    enum class Source { EXPLICIT, PER_APP, SYSTEM, FALLBACK, DEFAULT }

    data class Resolution(val language: String, val source: Source) {
        /** True when [language] renders right-to-left. */
        val isRtl: Boolean get() = language == "fa" || language == "ar"
    }

    /**
     * Normalise one BCP-47-ish tag to a supported language, or
     * null when it is blank/unsupported. Accepts `-` or `_`
     * separators and any case.
     */
    fun normalize(tag: String?): String? {
        if (tag.isNullOrBlank()) return null
        val primary = tag.trim().replace('_', '-')
            .substringBefore('-').lowercase()
        val mapped = when (primary) {
            // Dari / Eastern Persian are Persian for interface
            // purposes; the dictation registry keeps its own codes.
            "prs", "pes" -> "fa"
            else -> primary
        }
        return mapped.takeIf { it in SUPPORTED }
    }

    private fun firstSupported(tags: List<String>): String? =
        tags.firstNotNullOfOrNull { normalize(it) }

    /**
     * Resolve the interface language.
     *
     * @param explicit persisted in-app choice, or null for
     *   "automatic". An unsupported/corrupt value is ignored
     *   rather than honoured, so a bad pref can never wedge the UI.
     * @param perApp per-app locale tags (Android 13+ / AppCompat),
     *   in order; empty when the user never set one.
     * @param system system locale tags, in the user's order.
     * @param fallback last resort before English (dictation
     *   language); ignored when unsupported.
     */
    fun resolve(
        explicit: String?,
        perApp: List<String> = emptyList(),
        system: List<String> = emptyList(),
        fallback: String? = null,
    ): Resolution {
        normalize(explicit)?.let { return Resolution(it, Source.EXPLICIT) }
        firstSupported(perApp)?.let { return Resolution(it, Source.PER_APP) }
        firstSupported(system)?.let { return Resolution(it, Source.SYSTEM) }
        normalize(fallback)?.let { return Resolution(it, Source.FALLBACK) }
        return Resolution(FALLBACK, Source.DEFAULT)
    }
}
