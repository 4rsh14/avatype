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
 * Bounded 16 kHz mono microphone capture into memory (never persisted).
 *
 * Audio is accumulated (at most [MAX_SECONDS]) for batch
 * transcription after [stop], and each chunk is also handed to
 * [start]'s onChunk callback as it is captured so a live
 * streaming session can transcribe while the user speaks; the
 * accumulated copy remains the batch fallback if streaming
 * fails. At most one [Recorder] in the whole process may record at a
 * time, so the activity and the IME cannot capture simultaneously.
 *
 * Callbacks run on the recorder worker thread; post to the UI thread
 * before touching views, and do not call [stop] synchronously from a
 * callback.
 */
class Recorder {
    private val stateLock = Any()

    @Volatile
    private var recording = false

    @Volatile
    private var worker: Thread? = null

    @Volatile
    private var activeRecord: AudioRecord? = null

    private val pcm = ByteArrayOutputStream()

    /** Last capture error, if any; cleared on each [start]. */
    @Volatile
    var lastError: String? = null
        private set

    val isRecording: Boolean get() = recording

    /**
     * Start capturing. Returns false (and reports via [onError]) when
     * another recorder is already active or this one is recording.
     * [onTimeout] fires once when the [MAX_SECONDS] cap is reached;
     * the captured audio is kept for [stop] to return. [onChunk]
     * receives each captured chunk as float samples and [onLevel]
     * its RMS level, both on the worker thread.
     */
    fun start(
        onTimeout: () -> Unit = {},
        onError: (String) -> Unit = {},
        onChunk: (FloatArray) -> Unit = {},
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
            synchronized(pcm) { pcm.reset() }
            recording = true
            try {
                worker = thread(name = "avatype-recorder") {
                    capture(onTimeout, onError, onChunk, onLevel)
                }
            } catch (e: Throwable) {
                // Thread creation failed: do not leak the
                // process-wide recorder slot or the recording flag.
                recording = false
                ACTIVE.set(false)
                reportError("could not start recorder: ${e.message}", onError)
                return false
            }
            return true
        }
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
        onTimeout: () -> Unit,
        onError: (String) -> Unit,
        onChunk: (FloatArray) -> Unit,
        onLevel: (Float) -> Unit,
    ) {
        var record: AudioRecord? = null
        try {
            val minBuffer = AudioRecord.getMinBufferSize(
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
            )
            check(minBuffer > 0) { "AudioRecord.getMinBufferSize failed: $minBuffer" }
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
            check(record.recordingState == AudioRecord.RECORDSTATE_RECORDING) {
                "AudioRecord failed to start (recordingState=${record.recordingState})"
            }
            val buffer = ByteArray(4096)
            var timedOut = false
            while (recording) {
                val read = record.read(buffer, 0, buffer.size)
                when {
                    read > 0 -> {
                        // Live chunk + RMS level for the streaming
                        // session and recording bar. A misbehaving
                        // callback must never kill capture: the
                        // accumulated audio stays the batch fallback.
                        val chunk = pcm16ToFloat(buffer, read)
                        runCatching { onChunk(chunk) }
                        runCatching { onLevel(rms(chunk)) }
                        val full = synchronized(pcm) {
                            val room = MAX_BYTES - pcm.size()
                            if (room > 0) pcm.write(buffer, 0, minOf(read, room))
                            pcm.size() >= MAX_BYTES
                        }
                        if (full) {
                            timedOut = true
                            recording = false
                        }
                    }
                    // 0 can occur transiently; avoid a busy-spin if
                    // it persists. Negative values are errors
                    // (ERROR_INVALID_OPERATION, ERROR_BAD_VALUE, ...).
                    read == 0 -> runCatching { Thread.sleep(5) }
                    read < 0 -> {
                        if (recording) {
                            reportError("AudioRecord.read failed: $read", onError)
                        }
                        recording = false
                    }
                }
            }
            if (timedOut) runCatching { onTimeout() }
        } catch (e: Exception) {
            if (recording) {
                reportError("microphone capture failed: ${e.message}", onError)
            }
            recording = false
        } finally {
            recording = false
            activeRecord = null
            if (record != null) {
                runCatching { record.stop() }
                runCatching { record.release() }
            }
            ACTIVE.set(false)
        }
    }

    /**
     * Stop and return 16 kHz mono float samples in [-1, 1].
     *
     * Idempotent: stopping when not recording returns an empty array.
     * The worker is joined before samples are read, so no thread can
     * still be writing into the buffer when it is converted/cleared.
     */
    fun stop(): FloatArray {
        val threadToJoin: Thread?
        synchronized(stateLock) {
            recording = false
            threadToJoin = worker
            worker = null
        }
        // Unblock a pending read so the worker can finish promptly.
        runCatching { activeRecord?.stop() }
        if (threadToJoin != null && threadToJoin !== Thread.currentThread()) {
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
        val bytes = synchronized(pcm) {
            val copy = pcm.toByteArray()
            pcm.reset()
            copy
        }
        return pcm16ToFloat(bytes, bytes.size)
    }

    /** Little-endian PCM16 bytes to float samples in [-1, 1]. */
    private fun pcm16ToFloat(bytes: ByteArray, length: Int): FloatArray {
        val samples = FloatArray(length / 2)
        for (i in samples.indices) {
            val lo = bytes[i * 2].toInt() and 0xFF
            val hi = bytes[i * 2 + 1].toInt()
            samples[i] = ((hi shl 8) or lo).toShort() / 32768f
        }
        return samples
    }

    /** Root-mean-square level of one chunk, 0..1. */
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

        /** Hard cap per dictation; audio beyond this is not captured. */
        const val MAX_SECONDS = 120
        const val MAX_BYTES = SAMPLE_RATE * 2 * MAX_SECONDS

        /** Process-wide single-recorder guard (activity + IME). */
        private val ACTIVE = AtomicBoolean(false)
    }
}
