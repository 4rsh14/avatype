package app.avatype

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException
import java.util.concurrent.TimeUnit
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.withLock

/**
 * Segment bookkeeping for one long dictation (0.5.0, parallel
 * final pass 0.5.4).
 *
 * Live streaming stays the primary path. In parallel, the
 * [Recorder] emits 30 s segments; each is written to a temp
 * file in the app cache (PCM16, deleted on finish/cancel, and
 * stale leftovers from a crash are swept on the next start).
 * If streaming is unavailable or fails — at the start or an
 * hour in — [enableFallback] switches this session to batch
 * mode: queued segments transcribe while recording continues,
 * and [finish] merges the per-segment transcripts with
 * [TranscriptMerge] so overlap words are neither duplicated
 * nor lost. If streaming succeeds, the temp files are deleted
 * untranscribed: no wasted compute, no audio kept.
 *
 * Parallelism (0.5.4): segment transcription runs as batches
 * through [EngineHolder.transcribeSegments], which decodes
 * segments concurrently inside the core (workers from the
 * dictation-perf mode: low 1, auto/balanced 2, max 3). A
 * single drainer claims batches of pending segments — at most
 * [MAX_BATCH_SEGMENTS] segments or [MAX_BATCH_SECONDS] of
 * audio per native call, bounding RAM for very long dictation
 * (240 s of float audio is ~15 MB, plus the holder's
 * concatenated copy) — so during recording a lone 30 s segment
 * still transcribes immediately, while a late fallback with
 * many queued segments, and the final pass at [finish],
 * parallelise. Transcripts stay indexed by segment, so the
 * merge order is deterministic regardless of completion order.
 * The recorder's tail joins the final batch as a pseudo-segment
 * instead of transcribing alone after everything else.
 *
 * Races: [finish] waits for in-flight batches rather than
 * racing them; segments arriving after [finish] are ignored
 * (the recorder has stopped by contract); [cancel] during
 * [finish] deletes the temp files and the result is delivered
 * at most once — if cancel lands before the finish task
 * starts, it may not be delivered at all, which callers
 * already tolerate via their generation guard.
 *
 * Memory stays bounded (one batch in RAM at a time); disk use
 * is bounded by [RecordingGuard]'s storage guard, enforced by
 * the recorder. Transcribed text accumulates as plain strings.
 *
 * All callbacks run on a session pool thread; post to the UI
 * thread before touching views or the InputConnection.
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

    /**
     * Bounded pool sized by the perf mode's final-pass workers.
     * At most two tasks do real work at once (the drainer and
     * the finish task, which also claims batches); the pool
     * bound keeps thread count honest if that ever changes.
     */
    private val executor = Executors.newFixedThreadPool(
        DictationPerf.longFinalWorkers(
            AppPrefs.dictationPerfMode(appContext), Int.MAX_VALUE,
        ),
    ) { runnable -> Thread(runnable, "avatype-long-dictation") }

    /** Guards all mutable state below. */
    private val lock = ReentrantLock()

    /** Signalled whenever transcripts/pending/drainer state moves. */
    private val stateChanged = lock.newCondition()
    private val segmentFiles = mutableListOf<File?>()
    private val transcripts = mutableListOf<String?>()

    /** Segment indexes waiting for transcription (guarded by [lock]). */
    private val pending = mutableSetOf<Int>()

    /** A drain task is claiming/transcribing batches (guarded). */
    private var drainRunning = false

    /** [finish] was called; no new segments are accepted (guarded). */
    private var finishing = false

    /** The finish result was delivered; exactly once (guarded). */
    private var resultDelivered = false

    /** Tail pseudo-segment index, or -1 (guarded by [lock]). */
    private var tailIndex = -1

    /** Tail samples until transcribed, then freed (guarded). */
    private var tailSamples: FloatArray? = null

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
    val segmentCount: Int get() = lock.withLock { segmentFiles.size }

    /** Recorder callback (worker thread): persist one segment. */
    fun onSegment(samples: FloatArray, index: Int) {
        lock.withLock {
            // After finish/cancel the session is sealed; a late
            // emission (recorder race) must not resurrect it.
            if (cancelled || finishing) return
        }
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
        lock.withLock {
            if (cancelled || finishing) return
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
     * and every later segment as it arrives. Idempotent. Must
     * be called before [finish] (the stop path does exactly
     * that); after [finish] it is a no-op.
     */
    fun enableFallback() {
        lock.withLock {
            if (fallbackMode || finishing) return
            fallbackMode = true
            for (index in segmentFiles.indices) {
                if (transcripts[index] == null) pending.add(index)
            }
        }
        ensureDrainer()
    }

    private fun queueTranscription(index: Int) {
        lock.withLock {
            if (cancelled || finishing ||
                transcripts.getOrNull(index) != null
            ) {
                return
            }
            pending.add(index)
        }
        ensureDrainer()
    }

    /** Start the single drainer if work is waiting and none runs. */
    private fun ensureDrainer() {
        lock.withLock {
            if (drainRunning || pending.isEmpty() || cancelled) return
            drainRunning = true
        }
        try {
            executor.execute { drainLoop() }
        } catch (_: RejectedExecutionException) {
            // Cancelled/finished already; nothing to drain.
            lock.withLock {
                drainRunning = false
                stateChanged.signalAll()
            }
        }
    }

    private fun drainLoop() {
        try {
            while (true) {
                val batch = claimBatch() ?: return
                transcribeBatch(batch)
            }
        } catch (e: Throwable) {
            // Unexpected (native link failure, OOM): record it
            // and stop draining. Remaining pending segments are
            // still claimed by finishTask, so finish cannot
            // wait forever on a dead drainer.
            if (firstError == null) {
                firstError = AvaTypeException(
                    AvaTypeException.INTERNAL,
                    "segment transcription failed: ${e.message}",
                )
            }
        } finally {
            lock.withLock {
                drainRunning = false
                stateChanged.signalAll()
            }
        }
    }

    /**
     * Claim the next batch of pending segment indexes (lowest
     * first), bounded by [MAX_BATCH_SEGMENTS] and
     * [MAX_BATCH_SECONDS] of audio; always at least one segment
     * so an oversized single segment still progresses. Null
     * when nothing is pending or the session was cancelled.
     */
    private fun claimBatch(): List<Int>? = lock.withLock {
        if (cancelled || pending.isEmpty()) return null
        val batch = mutableListOf<Int>()
        var batchSeconds = 0.0
        for (index in pending.sorted()) {
            val seconds = segmentSecondsLocked(index)
            if (batch.isNotEmpty() &&
                (batch.size >= MAX_BATCH_SEGMENTS ||
                    batchSeconds + seconds > MAX_BATCH_SECONDS)
            ) {
                break
            }
            batch.add(index)
            batchSeconds += seconds
        }
        pending.removeAll(batch.toSet())
        batch
    }

    /** Audio length of a segment; caller holds [lock]. */
    private fun segmentSecondsLocked(index: Int): Double {
        if (index == tailIndex) {
            return (tailSamples?.size ?: 0).toDouble() /
                Recorder.SAMPLE_RATE
        }
        val bytes = segmentFiles.getOrNull(index)?.length() ?: 0L
        return bytes / 2.0 / Recorder.SAMPLE_RATE
    }

    /**
     * Transcribe one claimed batch and store the indexed
     * results. Missing/unreadable segment files read as ""
     * (existing behaviour); the rest go through one parallel
     * native call. If that call fails, segments retry
     * individually so one bad segment cannot blank the batch.
     */
    private fun transcribeBatch(batch: List<Int>) {
        val results = HashMap<Int, String>()
        val toTranscribe = mutableListOf<Pair<Int, FloatArray>>()
        for (index in batch) {
            val samples = readSegment(index)
            if (samples == null || samples.isEmpty()) {
                results[index] = ""
            } else {
                toTranscribe.add(index to samples)
            }
        }
        if (toTranscribe.isNotEmpty() && !cancelled) {
            val texts = try {
                EngineHolder.transcribeSegments(
                    appContext,
                    toTranscribe.map { it.second },
                    lang,
                )
            } catch (e: AvaTypeException) {
                // Isolate the failure per segment; the batch
                // error is only reported if a segment also
                // fails on its own (transcribeSamples records
                // firstError then).
                toTranscribe.map { (_, samples) ->
                    transcribeSamples(samples)
                }
            }
            toTranscribe.forEachIndexed { position, (index, _) ->
                results[index] = texts[position]
            }
        } else {
            for ((index, _) in toTranscribe) results[index] = ""
        }
        val progress = lock.withLock {
            for ((index, text) in results) {
                if (index < transcripts.size) transcripts[index] = text
                if (index == tailIndex) tailSamples = null
            }
            stateChanged.signalAll()
            transcripts.count { it != null } to transcripts.size
        }
        if (!cancelled) {
            runCatching { onProgress(progress.first, progress.second) }
        }
    }

    /** Segment samples from its temp file (or the tail), else null. */
    private fun readSegment(index: Int): FloatArray? {
        val tail = lock.withLock {
            if (index == tailIndex) tailSamples else null
        }
        if (tail != null) return tail
        val file = lock.withLock { segmentFiles.getOrNull(index) }
            ?: return null
        return runCatching {
            val bytes = file.readBytes()
            FloatArray(bytes.size / 2) { i ->
                val lo = bytes[i * 2].toInt() and 0xFF
                val hi = bytes[i * 2 + 1].toInt()
                ((hi shl 8) or lo).toShort() / 32768f
            }
        }.getOrNull()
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
     * be transcribed at all. Waits for in-flight batches; the
     * tail transcribes in parallel with any remaining segments.
     * At most one [onResult] call, on a pool thread (or the
     * caller thread if the pool is already shut down); none if
     * [cancel] lands before the finish task starts.
     */
    fun finish(
        finalPartial: FloatArray,
        onResult: (String?, AvaTypeException?) -> Unit,
    ) {
        lock.withLock {
            if (finishing) {
                // Second finish: the first call owns the result.
                return
            }
            finishing = true
            if (!cancelled && fallbackMode) {
                // Tail as a pseudo-segment so it joins the final
                // parallel batch. Skip a pure-overlap tail with
                // almost no new audio (stopped right at a
                // boundary); merge would dedupe it, but
                // transcribing 2 s of already-covered audio
                // wastes time.
                val overlapSamples =
                    SegmentPlanner.OVERLAP_SECONDS * Recorder.SAMPLE_RATE
                val hasSegments = segmentFiles.isNotEmpty()
                if (finalPartial.isNotEmpty() &&
                    (finalPartial.size > overlapSamples / 2 ||
                        !hasSegments)
                ) {
                    tailIndex = segmentFiles.size
                    segmentFiles.add(null)
                    transcripts.add(null)
                    tailSamples = finalPartial
                    pending.add(tailIndex)
                }
            }
        }
        try {
            executor.execute { finishTask(onResult) }
        } catch (_: RejectedExecutionException) {
            // Pool shut down by cancel(): deliver on this thread.
            deliver(onResult, null, null)
            cleanup()
        }
    }

    private fun finishTask(
        onResult: (String?, AvaTypeException?) -> Unit,
    ) {
        try {
            if (cancelled || !fallbackMode) {
                deliver(onResult, null, null)
                return
            }
            // Claim batches alongside the drainer until nothing
            // is pending and no batch is in flight.
            while (true) {
                if (cancelled) {
                    deliver(onResult, null, null)
                    return
                }
                val batch = claimBatch()
                if (batch != null) {
                    transcribeBatch(batch)
                    continue
                }
                val waiting = lock.withLock {
                    if (pending.isEmpty() && !drainRunning) {
                        false
                    } else {
                        try {
                            stateChanged.await(WAIT_POLL_MS, TimeUnit.MILLISECONDS)
                        } catch (_: InterruptedException) {
                            // cancel() interrupts via shutdownNow;
                            // the cancelled check above decides.
                        }
                        true
                    }
                }
                if (!waiting) break
            }
            val parts = lock.withLock {
                transcripts.map { it ?: "" }
            }
            val merged = TranscriptMerge.mergeAll(parts)
            if (merged.isEmpty() && firstError != null) {
                deliver(onResult, null, firstError)
            } else {
                deliver(onResult, merged, null)
            }
        } catch (e: Throwable) {
            deliver(
                onResult, null,
                firstError ?: AvaTypeException(
                    AvaTypeException.INTERNAL,
                    "long dictation finish failed: ${e.message}",
                ),
            )
        } finally {
            cleanup()
            executor.shutdown()
        }
    }

    /** Deliver the finish result exactly once. */
    private fun deliver(
        onResult: (String?, AvaTypeException?) -> Unit,
        text: String?,
        error: AvaTypeException?,
    ) {
        lock.withLock {
            if (resultDelivered) return
            resultDelivered = true
        }
        runCatching { onResult(text, error) }
    }

    /** Discard everything: no transcription, temp files deleted. */
    fun cancel() {
        cancelled = true
        executor.shutdownNow()
        lock.withLock { stateChanged.signalAll() }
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

    companion object {
        /** Batch bounds for one native segments call (RAM cap). */
        const val MAX_BATCH_SEGMENTS = 8
        const val MAX_BATCH_SECONDS = 240.0

        /** Finish wait poll; notifyAll normally wakes it sooner. */
        private const val WAIT_POLL_MS = 250L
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
