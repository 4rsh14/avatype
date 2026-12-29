package app.avatype

/**
 * Pure logic for long recording (0.5.0): segment planning,
 * recording limits, duration formatting and — critically —
 * merging per-segment transcripts without duplicated or missing
 * words at segment boundaries.
 *
 * How boundaries work: the recorder emits fixed-length segments
 * (default [SegmentPlanner.SEGMENT_SECONDS]) with the last
 * [SegmentPlanner.OVERLAP_SECONDS] of audio repeated at the
 * start of the next segment, so a word straddling a boundary is
 * fully present in at least one segment. The repeated audio
 * means the tail words of one transcript usually reappear at the
 * head of the next; [TranscriptMerge] removes that overlap.
 * This is the Kotlin-side equivalent of the core merger; no FFI
 * merger is exposed to Android yet, so Android merges locally
 * and the merge is unit-tested here.
 */
object SegmentPlanner {
    /** Audio per transcription segment. */
    const val SEGMENT_SECONDS = 30

    /** Audio repeated from the previous segment's tail. */
    const val OVERLAP_SECONDS = 2

    /** PCM16 mono bytes for [seconds] at 16 kHz. */
    fun bytesForSeconds(seconds: Int): Int = seconds * 16_000 * 2

    val segmentBytes: Int get() = bytesForSeconds(SEGMENT_SECONDS)
    val overlapBytes: Int get() = bytesForSeconds(OVERLAP_SECONDS)

    /** True when the buffered audio should be emitted as a segment. */
    fun shouldEmit(bufferedBytes: Int): Boolean =
        bufferedBytes >= segmentBytes
}

enum class RecordingLimitReason { MAX_DURATION, STORAGE_GUARD }

/**
 * When a long recording must stop cleanly. The old fixed 120 s
 * cap is gone: the user picks a max duration (including
 * effectively unlimited) and a storage guard always applies so
 * an unlimited recording cannot fill the phone — segment audio
 * waiting for batch fallback lives in temp files (see
 * LongDictation), so the guard is on stored bytes.
 */
object RecordingGuard {
    /** Default temp-audio guard: ~4.5 hours of 16 kHz PCM16. */
    const val DEFAULT_STORAGE_GUARD_BYTES: Long = 512L * 1024 * 1024

    /** Max-duration choices in seconds; 0 = unlimited. */
    val DURATION_CHOICES_SECONDS = listOf(120, 300, 600, 1800, 0)

    fun limitReached(
        elapsedSeconds: Long,
        maxDurationSeconds: Int,
        storedBytes: Long,
        storageGuardBytes: Long = DEFAULT_STORAGE_GUARD_BYTES,
    ): RecordingLimitReason? = when {
        maxDurationSeconds > 0 && elapsedSeconds >= maxDurationSeconds ->
            RecordingLimitReason.MAX_DURATION
        storedBytes >= storageGuardBytes ->
            RecordingLimitReason.STORAGE_GUARD
        else -> null
    }

    /** "0:07", "12:34", "1:02:03" for the recording status line. */
    fun formatDuration(totalSeconds: Long): String {
        val s = totalSeconds.coerceAtLeast(0)
        val h = s / 3600
        val m = (s % 3600) / 60
        val sec = s % 60
        return if (h > 0) {
            "%d:%02d:%02d".format(h, m, sec)
        } else {
            "%d:%02d".format(m, sec)
        }
    }
}

/** Merging segment transcripts across overlap boundaries. */
object TranscriptMerge {
    /** Most words of overlap we will look for at a boundary. */
    const val MAX_OVERLAP_WORDS = 12

    private val TRAILING_PUNCT = charArrayOf(
        '.', ',', '!', '?', ';', ':', '،', '؟', '؛', '…', '"', '»',
    )
    private val LEADING_PUNCT = charArrayOf('"', '«', '(')

    /**
     * Append [next] to [previous], dropping the longest run of
     * words at the start of [next] that repeats the end of
     * [previous] (comparison ignores case and edge punctuation,
     * so "…می‌روم." + "می‌روم و …" merges cleanly). When there
     * is no overlap the parts join with one space, except before
     * closing punctuation. Empty parts are identity.
     */
    fun merge(previous: String, next: String): String {
        val prev = previous.trim()
        val nxt = next.trim()
        if (prev.isEmpty()) return nxt
        if (nxt.isEmpty()) return prev
        val prevWords = prev.split(Regex("\\s+"))
        val nextWords = nxt.split(Regex("\\s+"))
        val maxOverlap = minOf(
            MAX_OVERLAP_WORDS, prevWords.size, nextWords.size,
        )
        var overlap = 0
        for (k in maxOverlap downTo 1) {
            val tail = prevWords.takeLast(k).map { normalizeWord(it) }
            val head = nextWords.take(k).map { normalizeWord(it) }
            if (tail == head && tail.none { it.isEmpty() }) {
                overlap = k
                break
            }
        }
        val rest = nextWords.drop(overlap)
        if (rest.isEmpty()) return prev
        val joined = rest.joinToString(" ")
        val noSpaceBefore = joined.firstOrNull() in TRAILING_PUNCT
        return if (noSpaceBefore) prev + joined else "$prev $joined"
    }

    /** Fold segment transcripts in order into one text. */
    fun mergeAll(segments: List<String>): String =
        segments.fold("") { acc, segment -> merge(acc, segment) }

    /** Comparison form: lowercase, edge punctuation stripped. */
    fun normalizeWord(word: String): String =
        word.trim(*LEADING_PUNCT, *TRAILING_PUNCT).lowercase()
}
