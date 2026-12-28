package app.avatype

import android.content.Context
import android.os.Handler
import android.os.Looper
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException

/**
 * One live streaming session in the Rust core (see the stream*
 * functions in [Native]). One language per session, fixed at
 * creation from the selected pack.
 *
 * Lifetime: the native handle is freed exactly once, on whichever
 * of finish / cancel / failure happens first; every later call is
 * a no-op. No audio is fed after finish or cancel. All native
 * calls are serialised on [lock], so feed/poll/finish/cancel can
 * never race inside the core.
 *
 * Failure is sticky: a feed/poll error (or a missing native symbol
 * while the FFI lands) marks the session failed and frees it, and
 * the caller falls back to batch transcription of the recording
 * the [Recorder] kept in parallel.
 */
class StreamingSession internal constructor(
    private var handle: Long,
    private val onFree: () -> Unit,
) {
    private val lock = Any()
    private var freed = false
    private var terminal = false

    /** True once streaming failed; caller must use the batch path. */
    @Volatile
    var failed: Boolean = false
        private set

    /** Human-readable failure detail for honest UI state, if any. */
    @Volatile
    var failure: String? = null
        private set

    /** Feed one 16 kHz mono float chunk. False means: use batch. */
    fun feed(pcm: FloatArray): Boolean = synchronized(lock) {
        if (terminal || failed || freed) return false
        try {
            val rc = Native.streamFeed(handle, pcm)
            if (rc != 0) {
                failLocked("streamFeed rc=$rc ${nativeError()}")
                return false
            }
            true
        } catch (t: Throwable) {
            // UnsatisfiedLinkError included: an older core without
            // the streaming symbols must degrade to batch, not crash.
            failLocked("streamFeed unavailable: ${t.message}")
            false
        }
    }

    /** Latest partial transcript, or null when there is none yet. */
    fun pollPartial(): String? = synchronized(lock) {
        if (terminal || failed || freed) return null
        try {
            Native.streamPollPartial(handle)?.takeIf { it.isNotBlank() }
        } catch (t: Throwable) {
            failLocked("streamPollPartial unavailable: ${t.message}")
            null
        }
    }

    /**
     * Finish and return the final transcript, or null when
     * streaming failed and the caller must batch-transcribe.
     * Frees the session exactly once.
     */
    fun finish(): String? = synchronized(lock) {
        if (terminal || failed) {
            freeLocked()
            return null
        }
        terminal = true
        try {
            val text = Native.streamFinish(handle)
            if (text == null ||
                (text.isEmpty() && nativeErrorCode() != AvaTypeException.OK)
            ) {
                // Null, or empty with a recorded core error, is a
                // failure rather than silence: let batch decide.
                failure = "streamFinish failed ${nativeError()}"
                null
            } else {
                text
            }
        } catch (t: Throwable) {
            failure = "streamFinish unavailable: ${t.message}"
            null
        } finally {
            freeLocked()
        }
    }

    /** Cancel and free; safe to call after finish/failure. */
    fun cancel() {
        synchronized(lock) {
            if (!terminal && !failed && !freed) {
                terminal = true
                runCatching { Native.streamCancel(handle) }
            }
            freeLocked()
        }
    }

    private fun failLocked(reason: String) {
        failed = true
        if (failure == null) failure = reason
        freeLocked()
    }

    private fun freeLocked() {
        if (freed) return
        freed = true
        val h = handle
        handle = 0
        if (h != 0L) runCatching { Native.streamFree(h) }
        runCatching { onFree() }
    }

    private fun nativeError(): String =
        runCatching { Native.lastErrorMessage() }.getOrDefault("")

    private fun nativeErrorCode(): Int =
        runCatching { Native.lastErrorCode() }.getOrDefault(AvaTypeException.OK)
}

/**
 * Coordinates one live dictation: opens a [StreamingSession] for
 * the selected language, feeds recorder chunks to it, polls
 * partials (throttled, off the UI thread) and finishes/cancels.
 *
 * Ordering: every native call for a dictation runs on one
 * single-thread executor, in enqueue order — open, then feeds in
 * capture order, then finish/cancel — so chunks captured while
 * the engine is still loading are buffered by the queue and fed
 * in order, never interleaved. A generation counter makes every
 * queued task and callback of a superseded dictation a no-op.
 *
 * Callbacks ([onPartial], [onFallback], finish result) run on the
 * stream thread; post to the UI thread before touching views or
 * the IME InputConnection. If opening or feeding fails,
 * [onFallback] fires once and [finish] reports null, so the
 * caller batch-transcribes the audio the [Recorder] kept.
 */
class LiveTranscriber(context: Context) {
    private val appContext = context.applicationContext
    private val pollHandler = Handler(Looper.getMainLooper())

    /** Per-dictation state; session touched only on its executor. */
    private class Box(
        val generation: Int,
        val onPartial: (String) -> Unit,
        val onFallback: (String) -> Unit,
    ) {
        var session: StreamingSession? = null
        var failed = false
        var fallbackNotified = false
        var lastPartial: String? = null

        @Volatile
        var done = false
    }

    private val stateLock = Any()
    private var generation = 0
    private var box: Box? = null
    private var executor: java.util.concurrent.ExecutorService? = null

    /** Why live streaming fell back to batch, if it did. */
    @Volatile
    var fallbackReason: String? = null
        private set

    /**
     * Begin a live session for [lang]. Call before starting the
     * recorder so no chunk is missed; engine loading happens on
     * the stream thread while early chunks queue behind it.
     */
    fun start(
        lang: String,
        onPartial: (String) -> Unit,
        onFallback: (String) -> Unit,
    ) {
        val current: Box
        val exec: java.util.concurrent.ExecutorService
        val previousBox: Box?
        val previousExec: java.util.concurrent.ExecutorService?
        synchronized(stateLock) {
            generation++
            fallbackReason = null
            previousBox = box
            previousExec = executor
            current = Box(generation, onPartial, onFallback)
            box = current
            exec = Executors.newSingleThreadExecutor { runnable ->
                Thread(runnable, "avatype-stream")
            }
            executor = exec
        }
        if (previousBox != null && previousExec != null) {
            // Defensive: a superseded dictation's session is
            // cancelled and freed, never leaked.
            previousBox.done = true
            try {
                previousExec.execute { previousBox.session?.cancel() }
            } catch (_: RejectedExecutionException) {
                // Already shut down; its finish freed the session.
            } finally {
                previousExec.shutdown()
            }
        }
        exec.execute {
            if (!isCurrent(current)) return@execute
            val session: StreamingSession? = try {
                EngineHolder.openStream(appContext, lang)
            } catch (t: Throwable) {
                fallbackReason = "live streaming unavailable: ${t.message}"
                null
            }
            if (!isCurrent(current)) {
                session?.cancel()
                return@execute
            }
            current.session = session
            if (session == null) {
                current.failed = true
                // Same thread as the failed streamCreate, so the
                // core's thread-local last error is still valid.
                val detail = fallbackReason
                    ?: runCatching { Native.lastErrorMessage() }
                        .getOrDefault("")
                        .takeIf { it.isNotBlank() }
                        ?.let { "live streaming unavailable: $it" }
                    ?: "live streaming unavailable"
                notifyFallback(current, detail)
            }
        }
        schedulePoll(current, exec)
    }

    /** Queue one recorder chunk (capture order is preserved). */
    fun feed(pcm: FloatArray) {
        val current: Box
        val exec: java.util.concurrent.ExecutorService
        synchronized(stateLock) {
            current = box ?: return
            exec = executor ?: return
            // No chunks after finish/cancel; chunks queued before
            // finish still feed (they precede it on the executor).
            if (current.done) return
        }
        try {
            exec.execute {
                if (!isCurrent(current) || current.failed) return@execute
                val session = current.session ?: return@execute
                if (!session.feed(pcm)) {
                    current.failed = true
                    notifyFallback(
                        current,
                        session.failure ?: "live streaming failed",
                    )
                }
            }
        } catch (_: RejectedExecutionException) {
            // Dictation already finished/cancelled; chunk is dropped
            // for streaming but kept by the Recorder for batch.
        }
    }

    /**
     * Finish after the recorder has stopped (so every chunk is
     * already queued ahead of this task). [onResult] receives the
     * final transcript on the stream thread, or null when the
     * caller must fall back to batch transcription.
     */
    fun finish(onResult: (String?) -> Unit) {
        val current: Box?
        val exec: java.util.concurrent.ExecutorService?
        synchronized(stateLock) {
            current = box
            exec = executor
        }
        if (current == null || exec == null) {
            onResult(null)
            return
        }
        // Deliberately no generation bump and no box clearing yet:
        // open/feed tasks queued ahead of finish must still run so
        // the tail of the audio reaches the session. Cancel (which
        // does bump the generation) is what makes them stale.
        current.done = true
        try {
            exec.execute {
                val session = current.session
                val result = when {
                    current.failed || session == null -> null
                    else -> session.finish()
                }
                if (result == null && session?.failure != null) {
                    fallbackReason = session.failure
                }
                synchronized(stateLock) {
                    if (box === current) {
                        box = null
                        executor = null
                    }
                }
                runCatching { onResult(result) }
            }
        } catch (_: RejectedExecutionException) {
            runCatching { onResult(null) }
        } finally {
            exec.shutdown()
        }
    }

    /** Abandon the session (user cancel, editor gone, pause). */
    fun cancel() {
        val current: Box?
        val exec: java.util.concurrent.ExecutorService?
        synchronized(stateLock) {
            generation++
            current = box
            exec = executor
            box = null
            executor = null
        }
        if (current == null || exec == null) return
        current.done = true
        try {
            exec.execute { current.session?.cancel() }
        } catch (_: RejectedExecutionException) {
            // Executor already shut down by finish; session freed there.
        } finally {
            exec.shutdown()
        }
    }

    private fun isCurrent(candidate: Box): Boolean =
        synchronized(stateLock) { generation == candidate.generation }

    private fun notifyFallback(current: Box, reason: String) {
        if (current.fallbackNotified) return
        current.fallbackNotified = true
        fallbackReason = reason
        runCatching { current.onFallback(reason) }
    }

    /** Poll partials every [POLL_MS] until finish/cancel. */
    private fun schedulePoll(
        current: Box,
        exec: java.util.concurrent.ExecutorService,
    ) {
        pollHandler.postDelayed(
            object : Runnable {
                override fun run() {
                    if (current.done || !isCurrent(current)) return
                    try {
                        exec.execute {
                            if (current.done || current.failed) return@execute
                            val partial = current.session?.pollPartial()
                            if (partial != null && partial != current.lastPartial) {
                                current.lastPartial = partial
                                runCatching { current.onPartial(partial) }
                            } else if (current.session?.failed == true && !current.failed) {
                                current.failed = true
                                notifyFallback(
                                    current,
                                    current.session?.failure
                                        ?: "live streaming failed",
                                )
                            }
                        }
                    } catch (_: RejectedExecutionException) {
                        return
                    }
                    if (!current.done && isCurrent(current)) {
                        pollHandler.postDelayed(this, POLL_MS)
                    }
                }
            },
            POLL_MS,
        )
    }

    companion object {
        /** Partial poll interval; throttles UI/composing updates. */
        private const val POLL_MS = 300L
    }
}
