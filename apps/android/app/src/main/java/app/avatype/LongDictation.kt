package app.avatype

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException

/**
 * Segment bookkeeping for one long dictation (0.5.0).
 *
 * Live streaming stays the primary path. In parallel, the
 * [Recorder] emits 30 s segments; each is written to a temp
 * file in the app cache (PCM16, deleted on finish/cancel, and
 * stale leftovers from a crash are swept on the next start).
 * If streaming is unavailable or fails — at the start or an
 * hour in — [enableFallback] switches this session to batch
 * mode: queued segments transcribe chunk-wise on a background
 * thread while recording continues, and [finish] merges the
 * per-segment transcripts with [TranscriptMerge] so overlap
 * words are neither duplicated nor lost. If streaming succeeds,
 * the temp files are deleted untranscribed: no wasted compute,
 * no audio kept.
 *
 * Memory stays bounded (one segment in RAM at a time); disk use
 * is bounded by [RecordingGuard]'s storage guard, enforced by
 * the recorder. Transcribed text accumulates as plain strings.
 *
 * All callbacks run on the session thread; post to the UI thread
 * before touching views or the InputConnection.
 */
class LongDictation(
    context: Context,
    private val lang: String,
    private val onProgress: (transcribed: Int, total: Int) -> Unit = { _, _ -> },
) {
    private val appContext = context.applicationContext
    private val dir = File(
        appContext.cacheDir,
        "avatype-segments/${System.nanoTime()}",
    )
    private val executor = Executors.newSingleThreadExecutor { runnable ->
        Thread(runnable, "avatype-long-dictation")
    }
    private val lock = Any()
    private val segmentFiles = mutableListOf<File?>()
    private val transcripts = mutableListOf<String?>()
    private val queued = mutableSetOf<Int>()

    @Volatile
    private var fallbackMode = false

    @Volatile
    private var cancelled = false

    @Volatile
    private var firstError: AvaTypeException? = null

    init {
        sweepStaleSegments()
        runCatching { dir.mkdirs() }
    }

    val isFallbackMode: Boolean get() = fallbackMode

    /** Number of full segments captured so far. */
    val segmentCount: Int get() = synchronized(lock) { segmentFiles.size }

    /** Recorder callback (worker thread): persist one segment. */
    fun onSegment(samples: FloatArray, index: Int) {
        if (cancelled) return
        val file = File(dir, "seg-$index.pcm")
        val written = runCatching {
            file.outputStream().use { out ->
                val bytes = ByteArray(samples.size * 2)
                for (i in samples.indices) {
                    val value = (samples[i] * 32767f)
                        .toInt().coerceIn(-32768, 32767)
                    bytes[i * 2] = (value and 0xFF).toByte()
                    bytes[i * 2 + 1] = ((value shr 8) and 0xFF).toByte()
                }
                out.write(bytes)
            }
        }.isSuccess
        synchronized(lock) {
            while (segmentFiles.size <= index) {
                segmentFiles.add(null)
                transcripts.add(null)
            }
            segmentFiles[index] = if (written) file else null
            if (!written && firstError == null) {
                // Disk trouble: keep going; finish reports it if
                // the batch path ends up needed and empty.
                firstError = AvaTypeException(
                    AvaTypeException.INTERNAL,
                    "segment temp file write failed",
                )
            }
        }
        if (fallbackMode) queueTranscription(index)
    }

    /**
     * Streaming failed: transcribe everything captured so far
     * and every later segment as it arrives. Idempotent.
     */
    fun enableFallback() {
        val indexes: List<Int>
        synchronized(lock) {
            if (fallbackMode) return
            fallbackMode = true
            indexes = segmentFiles.indices.toList()
        }
        indexes.forEach { queueTranscription(it) }
    }

    private fun queueTranscription(index: Int) {
        synchronized(lock) {
            if (cancelled || index in queued ||
                transcripts.getOrNull(index) != null
            ) {
                return
            }
            queued.add(index)
        }
        try {
            executor.execute {
                val file = synchronized(lock) {
                    segmentFiles.getOrNull(index)
                }
                val text = if (file == null) {
                    ""
                } else {
                    transcribeFile(file)
                }
                val progress = synchronized(lock) {
                    if (index < transcripts.size) transcripts[index] = text
                    transcripts.count { it != null } to transcripts.size
                }
                if (!cancelled) {
                    runCatching { onProgress(progress.first, progress.second) }
                }
            }
        } catch (_: RejectedExecutionException) {
            // Cancelled/finished already; nothing to queue.
        }
    }

    private fun transcribeFile(file: File): String {
        val samples = runCatching {
            val bytes = file.readBytes()
            FloatArray(bytes.size / 2) { i ->
                val lo = bytes[i * 2].toInt() and 0xFF
                val hi = bytes[i * 2 + 1].toInt()
                ((hi shl 8) or lo).toShort() / 32768f
            }
        }.getOrNull() ?: return ""
        return transcribeSamples(samples)
    }

    private fun transcribeSamples(samples: FloatArray): String =
        try {
            EngineHolder.transcribe(appContext, samples, lang)
        } catch (e: AvaTypeException) {
            if (firstError == null) firstError = e
            ""
        }

    /**
     * Finish after the recorder stopped. [finalPartial] is the
     * recorder's tail segment. When streaming succeeded
     * (fallback never enabled) the result is null and the caller
     * uses the streaming transcript; temp files are deleted.
     * In fallback mode the result is the merged transcript of
     * all segments plus the tail, or an error when nothing could
     * be transcribed at all.
     */
    fun finish(
        finalPartial: FloatArray,
        onResult: (String?, AvaTypeException?) -> Unit,
    ) {
        try {
            executor.execute {
                try {
                    if (cancelled || !fallbackMode) {
                        onResult(null, null)
                        return@execute
                    }
                    // Any segment not yet queued (race with the
                    // recorder's last emission) transcribes now,
                    // in order, on this thread.
                    val pending = synchronized(lock) {
                        segmentFiles.indices.filter {
                            transcripts.getOrNull(it) == null
                        }
                    }
                    for (index in pending) {
                        val file = synchronized(lock) {
                            segmentFiles.getOrNull(index)
                        }
                        val text = if (file == null) {
                            ""
                        } else {
                            transcribeFile(file)
                        }
                        synchronized(lock) {
                            if (index < transcripts.size) {
                                transcripts[index] = text
                            }
                        }
                    }
                    val parts = synchronized(lock) {
                        transcripts.map { it ?: "" }.toMutableList()
                    }
                    // Tail: skip a pure-overlap tail with almost
                    // no new audio (stopped right at a boundary);
                    // merge would dedupe it, but transcribing 2 s
                    // of already-covered audio wastes time.
                    val overlapSamples =
                        SegmentPlanner.OVERLAP_SECONDS * Recorder.SAMPLE_RATE
                    val hasSegments = parts.isNotEmpty()
                    if (finalPartial.size > overlapSamples / 2 ||
                        !hasSegments
                    ) {
                        if (finalPartial.isNotEmpty()) {
                            parts.add(transcribeSamples(finalPartial))
                        }
                    }
                    val merged = TranscriptMerge.mergeAll(parts)
                    if (merged.isEmpty() && firstError != null) {
                        onResult(null, firstError)
                    } else {
                        onResult(merged, null)
                    }
                } finally {
                    cleanup()
                }
            }
        } catch (_: RejectedExecutionException) {
            cleanup()
            onResult(null, firstError)
        } finally {
            executor.shutdown()
        }
    }

    /** Discard everything: no transcription, temp files deleted. */
    fun cancel() {
        cancelled = true
        executor.shutdownNow()
        cleanup()
    }

    private fun cleanup() {
        runCatching { dir.deleteRecursively() }
    }

    /** Delete segment dirs a crash left behind (>1 h old). */
    private fun sweepStaleSegments() {
        runCatching {
            val root = File(appContext.cacheDir, "avatype-segments")
            val cutoff = System.currentTimeMillis() - 60 * 60 * 1000L
            root.listFiles()?.forEach { child ->
                if (child.lastModified() < cutoff) {
                    child.deleteRecursively()
                }
            }
        }
    }
}

/**
 * Audio-focus guard for dictation: request transient focus
 * before recording; if another app/call takes it
 * (AUDIOFOCUS_LOSS / LOSS_TRANSIENT), [onLoss] fires so the
 * caller can stop cleanly and keep the transcript so far
 * instead of recording a phone call or silence. Ducking is
 * ignored (dictation is not music playback).
 */
class AudioFocusGuard(
    context: Context,
    private val onLoss: () -> Unit,
) {
    private val audioManager = context.applicationContext
        .getSystemService(Context.AUDIO_SERVICE) as? AudioManager
    private var request: AudioFocusRequest? = null

    /** True when focus was granted (or no AudioManager exists). */
    fun request(): Boolean {
        val manager = audioManager ?: return true
        val focusRequest = AudioFocusRequest.Builder(
            AudioManager.AUDIOFOCUS_GAIN_TRANSIENT,
        )
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_ASSISTANCE_ACCESSIBILITY)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                    .build(),
            )
            .setOnAudioFocusChangeListener { change ->
                if (change == AudioManager.AUDIOFOCUS_LOSS ||
                    change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT
                ) {
                    onLoss()
                }
            }
            .build()
        request = focusRequest
        return manager.requestAudioFocus(focusRequest) ==
            AudioManager.AUDIOFOCUS_REQUEST_GRANTED
    }

    fun abandon() {
        val focusRequest = request ?: return
        request = null
        runCatching { audioManager?.abandonAudioFocusRequest(focusRequest) }
    }
}
