package app.avatype

import android.annotation.SuppressLint
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import java.io.ByteArrayOutputStream
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread
import kotlin.math.sqrt

/**
 * 16 kHz mono microphone capture for short and long dictation.
 *
 * The old fixed 120 s cap is gone (0.5.0). Audio is emitted in
 * fixed-length segments ([SegmentPlanner.SEGMENT_SECONDS], with
 * [SegmentPlanner.OVERLAP_SECONDS] of tail audio repeated into
 * the next segment) via `onSegment`, so memory stays bounded no
 * matter how long the user speaks: at most one segment plus the
 * overlap is ever held here. Each small chunk is also handed to
 * `onChunk` for the live streaming session. [stop] returns the
 * final partial segment (everything since the last emitted
 * segment, overlap included).
 *
 * Limits: a user-chosen max duration (0 = unlimited) and a
 * storage guard on total emitted segment bytes, decided by
 * [RecordingGuard]; hitting either stops capture cleanly and
 * reports `onLimit` once — captured audio is kept for [stop].
 *
 * Pause/resume: while paused, captured audio is discarded and
 * the elapsed clock stops; the microphone stays open (the system
 * mic indicator stays on) so resume is instant and no audio is
 * silently kept from the pause.
 *
 * At most one [Recorder] in the whole process may record at a
 * time, so the activity and the IME cannot capture simultaneously.
 * Callbacks run on the recorder worker thread; post to the UI
 * thread before touching views, and do not call [stop]
 * synchronously from a callback.
 */
class Recorder {
    private val stateLock = Any()

    @Volatile
    private var recording = false

    @Volatile
    private var paused = false

    @Volatile
    private var worker: Thread? = null

    @Volatile
    private var activeRecord: AudioRecord? = null

    /** Current segment buffer (PCM16 bytes, overlap included). */
    private val segment = ByteArrayOutputStream()

    /** Total bytes emitted as segments this recording. */
    @Volatile
    private var emittedBytes: Long = 0

    /** Samples captured while not paused (elapsed clock). */
    @Volatile
    private var capturedSamples: Long = 0

    /** Last capture error, if any; cleared on each [start]. */
    @Volatile
    var lastError: String? = null
        private set

    val isRecording: Boolean get() = recording
    val isPaused: Boolean get() = paused

    /** Elapsed recording time, excluding pauses. */
    val elapsedSeconds: Long get() = capturedSamples / SAMPLE_RATE

    /**
     * Start capturing. [maxDurationSeconds] 0 means unlimited
     * (storage guard still applies). Returns false (and reports
     * via [onError]) when another recorder is already active.
     * [onSegment] receives each full segment as float samples
     * (overlap included) with its index, on the worker thread.
     */
    fun start(
        maxDurationSeconds: Int = 0,
        storageGuardBytes: Long =
            RecordingGuard.DEFAULT_STORAGE_GUARD_BYTES,
        onLimit: (RecordingLimitReason) -> Unit = {},
        onError: (String) -> Unit = {},
        onChunk: (FloatArray) -> Unit = {},
        onSegment: (FloatArray, Int) -> Unit = { _, _ -> },
        onLevel: (Float) -> Unit = {},
    ): Boolean {
        synchronized(stateLock) {
            if (recording) {
                reportError("already recording", onError)
                return false
            }
            if (!ACTIVE.compareAndSet(false, true)) {
                reportError("microphone already in use by AvaType", onError)
                return false
            }
            lastError = null
            synchronized(segment) { segment.reset() }
            emittedBytes = 0
            capturedSamples = 0
            paused = false
            recording = true
            try {
                worker = thread(name = "avatype-recorder") {
                    capture(
                        maxDurationSeconds, storageGuardBytes,
                        onLimit, onError, onChunk, onSegment, onLevel,
                    )
                }
            } catch (e: Throwable) {
                recording = false
                ACTIVE.set(false)
                reportError("could not start recorder: ${e.message}", onError)
                return false
            }
            return true
        }
    }

    /** Pause capture; audio during the pause is discarded. */
    fun pause() {
        if (recording) paused = true
    }

    fun resume() {
        if (recording) paused = false
    }

    private fun reportError(message: String, onError: (String) -> Unit) {
        lastError = message
        runCatching { onError(message) }
    }

    // Callers (MainActivity, AvaTypeImeService) check/request
    // RECORD_AUDIO before start(); capture also fails closed via
    // the state checks below if permission was revoked meanwhile.
    @SuppressLint("MissingPermission")
    private fun capture(
        maxDurationSeconds: Int,
        storageGuardBytes: Long,
        onLimit: (RecordingLimitReason) -> Unit,
        onError: (String) -> Unit,
        onChunk: (FloatArray) -> Unit,
        onSegment: (FloatArray, Int) -> Unit,
        onLevel: (Float) -> Unit,
    ) {
        var record: AudioRecord? = null
        var limitReason: RecordingLimitReason? = null
        var segmentIndex = 0
        try {
            val minBuffer = AudioRecord.getMinBufferSize(
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
            )
            check(minBuffer > 0) {
                "AudioRecord.getMinBufferSize failed: $minBuffer"
            }
            record = AudioRecord(
                MediaRecorder.AudioSource.VOICE_RECOGNITION,
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
                maxOf(minBuffer, SAMPLE_RATE),
            )
            activeRecord = record
            check(record.state == AudioRecord.STATE_INITIALIZED) {
                "AudioRecord failed to initialise (state=${record.state})"
            }
            record.startRecording()
            check(
                record.recordingState ==
                    AudioRecord.RECORDSTATE_RECORDING,
            ) {
                "AudioRecord failed to start " +
                    "(recordingState=${record.recordingState})"
            }
            val buffer = ByteArray(4096)
            while (recording) {
                val read = record.read(buffer, 0, buffer.size)
                when {
                    read > 0 -> {
                        if (paused) continue
                        capturedSamples += read / 2
                        val chunk = pcm16ToFloat(buffer, read)
                        runCatching { onChunk(chunk) }
                        runCatching { onLevel(rms(chunk)) }
                        val emit: ByteArray? = synchronized(segment) {
                            segment.write(buffer, 0, read)
                            if (SegmentPlanner.shouldEmit(segment.size())) {
                                val bytes = segment.toByteArray()
                                segment.reset()
                                val overlap = minOf(
                                    SegmentPlanner.overlapBytes,
                                    bytes.size,
                                )
                                segment.write(
                                    bytes, bytes.size - overlap, overlap,
                                )
                                bytes
                            } else {
                                null
                            }
                        }
                        if (emit != null) {
                            emittedBytes += emit.size
                            val samples = pcm16ToFloat(emit, emit.size)
                            runCatching { onSegment(samples, segmentIndex) }
                            segmentIndex++
                        }
                        val reason = RecordingGuard.limitReached(
                            elapsedSeconds = elapsedSeconds,
                            maxDurationSeconds = maxDurationSeconds,
                            storedBytes = emittedBytes +
                                synchronized(segment) { segment.size() },
                            storageGuardBytes = storageGuardBytes,
                        )
                        if (reason != null) {
                            limitReason = reason
                            recording = false
                        }
                    }
                    read == 0 -> runCatching { Thread.sleep(5) }
                    read < 0 -> {
                        // E.g. a call takes the mic: keep captured
                        // segments, caller finishes with what it has.
                        if (recording) {
                            reportError(
                                "AudioRecord.read failed: $read", onError,
                            )
                        }
                        recording = false
                    }
                }
            }
            if (limitReason != null) {
                runCatching { onLimit(limitReason) }
            }
        } catch (e: Exception) {
            if (recording) {
                reportError("microphone capture failed: ${e.message}", onError)
            }
            recording = false
        } finally {
            recording = false
            paused = false
            activeRecord = null
            if (record != null) {
                runCatching { record.stop() }
                runCatching { record.release() }
            }
            ACTIVE.set(false)
        }
    }

    /**
     * Stop and return the final partial segment as 16 kHz mono
     * float samples in [-1, 1] (overlap included;
     * [TranscriptMerge] removes repeated words). Idempotent.
     */
    fun stop(): FloatArray {
        val threadToJoin: Thread?
        synchronized(stateLock) {
            recording = false
            paused = false
            threadToJoin = worker
            worker = null
        }
        runCatching { activeRecord?.stop() }
        if (threadToJoin != null &&
            threadToJoin !== Thread.currentThread()
        ) {
            var interrupted = false
            while (threadToJoin.isAlive) {
                try {
                    threadToJoin.join()
                } catch (_: InterruptedException) {
                    interrupted = true
                }
            }
            if (interrupted) Thread.currentThread().interrupt()
        }
        val bytes = synchronized(segment) {
            val copy = segment.toByteArray()
            segment.reset()
            copy
        }
        return pcm16ToFloat(bytes, bytes.size)
    }

    private fun pcm16ToFloat(bytes: ByteArray, length: Int): FloatArray {
        val samples = FloatArray(length / 2)
        for (i in samples.indices) {
            val lo = bytes[i * 2].toInt() and 0xFF
            val hi = bytes[i * 2 + 1].toInt()
            samples[i] = ((hi shl 8) or lo).toShort() / 32768f
        }
        return samples
    }

    private fun rms(samples: FloatArray): Float {
        if (samples.isEmpty()) return 0f
        var sum = 0.0
        for (sample in samples) sum += sample.toDouble() * sample
        return sqrt(sum / samples.size).toFloat().coerceIn(0f, 1f)
    }

    /** Stop and discard the captured audio. */
    fun cancel() {
        stop()
    }

    companion object {
        const val SAMPLE_RATE = 16000

        /** Process-wide single-recorder guard (activity + IME). */
        private val ACTIVE = AtomicBoolean(false)
    }
}
