package app.avatype

import android.content.Context
import java.io.File

/** Shared engine + model directory for the activity and the IME. */
object EngineHolder {
    @Volatile
    private var handle: Long = 0

    fun modelDir(context: Context): String =
        File(context.filesDir, "models").apply { mkdirs() }.absolutePath

    fun isModelInstalled(context: Context): Boolean =
        Native.modelInstalled(modelDir(context)) == 1

    /** Blocking download; call from a background thread. */
    fun ensureModel(context: Context): Boolean =
        Native.ensureModel(modelDir(context)) == 0

    @Synchronized
    fun engine(context: Context): Long {
        if (handle == 0L) {
            handle = Native.createEngine(modelDir(context), 4)
        }
        return handle
    }

    fun transcribe(context: Context, audio: FloatArray, lang: String): String {
        val h = engine(context)
        if (h == 0L) return ""
        return Native.transcribe(h, audio, lang)
    }
}
