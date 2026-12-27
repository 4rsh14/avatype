package app.avatype

import android.annotation.SuppressLint
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import java.io.ByteArrayOutputStream
import kotlin.concurrent.thread

/** 16 kHz mono microphone capture into memory (never persisted). */
class Recorder {
    @Volatile
    private var recording = false
    private var worker: Thread? = null
    private val pcm = ByteArrayOutputStream()

    val isRecording: Boolean get() = recording

    @SuppressLint("MissingPermission")
    fun start() {
        if (recording) return
        pcm.reset()
        recording = true
        worker = thread(name = "avatype-recorder") {
            val minBuffer = AudioRecord.getMinBufferSize(
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
            )
            val record = AudioRecord(
                MediaRecorder.AudioSource.VOICE_RECOGNITION,
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
                maxOf(minBuffer, SAMPLE_RATE),
            )
            try {
                record.startRecording()
                val buffer = ByteArray(4096)
                while (recording) {
                    val read = record.read(buffer, 0, buffer.size)
                    if (read > 0) {
                        synchronized(pcm) { pcm.write(buffer, 0, read) }
                    }
                }
            } finally {
                runCatching { record.stop() }
                record.release()
            }
        }
    }

    /** Stop and return 16 kHz mono float samples in [-1, 1]. */
    fun stop(): FloatArray {
        recording = false
        worker?.join(2000)
        worker = null
        val bytes = synchronized(pcm) { pcm.toByteArray() }
        val samples = FloatArray(bytes.size / 2)
        for (i in samples.indices) {
            val lo = bytes[i * 2].toInt() and 0xFF
            val hi = bytes[i * 2 + 1].toInt()
            samples[i] = ((hi shl 8) or lo).toShort() / 32768f
        }
        return samples
    }

    companion object {
        const val SAMPLE_RATE = 16000
    }
}
