package app.avatype

/**
 * Pure suggestion / spelling engine for the keyboard strip.
 *
 * Bundled wordlists (assets/wordlist_en.txt, wordlist_fa.txt,
 * frequency-ordered, a few KB each) plus the user's personal
 * dictionary. Prefix completion first; when that yields too few
 * candidates, simple bounded edit-distance correction fills the
 * strip. Everything is local: typed text is never stored by the
 * engine, never leaves the device, and the strip is disabled by
 * [EditorPolicies] in password / no-suggestions fields.
 */
class SuggestionEngine(
    private val words: List<String>,
    private val personal: Set<String> = emptySet(),
) {
    // Normalized lookup forms, computed once at load.
    private val normalizedWords: List<Pair<String, String>> =
        words.map { it to normalize(it) }
    private val normalizedPersonal: List<Pair<String, String>> =
        personal.map { it to normalize(it) }

    /**
     * Up to [limit] suggestions for the word being typed.
     * Personal-dictionary matches rank first, then bundled words
     * in frequency order (shorter completions preferred within
     * the same prefix). An exact match is not suggested back.
     */
    fun suggest(typed: String, limit: Int = 3): List<String> {
        if (typed.isBlank() || limit <= 0) return emptyList()
        val needle = normalize(typed)
        if (needle.isEmpty()) return emptyList()
        val out = LinkedHashSet<String>()

        fun collect(source: List<Pair<String, String>>) {
            for ((word, norm) in source) {
                if (out.size >= limit) return
                if (norm.length > needle.length &&
                    norm.startsWith(needle)
                ) {
                    out.add(applyCase(word, typed))
                }
            }
        }
        collect(normalizedPersonal)
        collect(normalizedWords)

        if (out.size < limit && needle.length >= 3) {
            // Spelling correction: edit distance 1, or 2 for
            // longer words. Scan is over a few hundred words, so
            // this stays cheap on every keystroke.
            val maxDistance = if (needle.length >= 6) 2 else 1
            val corrections = ArrayList<Pair<Int, String>>()
            for ((word, norm) in normalizedPersonal + normalizedWords) {
                if (norm == needle) continue
                if (kotlin.math.abs(norm.length - needle.length) >
                    maxDistance
                ) {
                    continue
                }
                val distance = editDistance(needle, norm, maxDistance)
                if (distance in 1..maxDistance) {
                    corrections.add(distance to applyCase(word, typed))
                }
            }
            corrections.sortBy { it.first }
            for ((_, word) in corrections) {
                if (out.size >= limit) break
                out.add(word)
            }
        }
        return out.toList()
    }

    /** True when [word] is already known (bundled or personal). */
    fun knows(word: String): Boolean {
        val needle = normalize(word)
        return normalizedPersonal.any { it.second == needle } ||
            normalizedWords.any { it.second == needle }
    }

    companion object {
        /**
         * Matching normalization: lowercase, Arabic ي/ك/ة folded
         * to Persian ی/ک/ه, ZWNJ and vowel marks dropped so
         * می‌خواهم matches میخواهم-typed prefixes and vice versa.
         */
        fun normalize(word: String): String {
            val sb = StringBuilder(word.length)
            for (ch in word.trim().lowercase()) {
                when (ch) {
                    'ي' -> sb.append('ی')
                    'ك' -> sb.append('ک')
                    'ة' -> sb.append('ه')
                    '‌', 'ً', 'ٌ', 'ٍ', 'َ', 'ُ', 'ِ', 'ّ', 'ْ' -> Unit
                    else -> sb.append(ch)
                }
            }
            return sb.toString()
        }

        /** Keep a typed capital: "Hel" completes to "Hello". */
        fun applyCase(suggestion: String, typed: String): String =
            if (typed.firstOrNull()?.isUpperCase() == true &&
                suggestion.firstOrNull()?.isLowerCase() == true
            ) {
                suggestion.replaceFirstChar { it.uppercaseChar() }
            } else {
                suggestion
            }

        /**
         * Levenshtein distance, bailing out above [maxDistance]
         * (returns maxDistance + 1) to keep the scan cheap.
         */
        fun editDistance(a: String, b: String, maxDistance: Int): Int {
            if (a == b) return 0
            if (kotlin.math.abs(a.length - b.length) > maxDistance) {
                return maxDistance + 1
            }
            var prev = IntArray(b.length + 1) { it }
            var curr = IntArray(b.length + 1)
            for (i in 1..a.length) {
                curr[0] = i
                var rowMin = curr[0]
                for (j in 1..b.length) {
                    val cost = if (a[i - 1] == b[j - 1]) 0 else 1
                    curr[j] = minOf(
                        prev[j] + 1,
                        curr[j - 1] + 1,
                        prev[j - 1] + cost,
                    )
                    rowMin = minOf(rowMin, curr[j])
                }
                if (rowMin > maxDistance) return maxDistance + 1
                val tmp = prev; prev = curr; curr = tmp
            }
            return prev[b.length]
        }
    }
}
