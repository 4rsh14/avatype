package app.avatype

import android.content.Context
import java.io.File

/** Shared engine + model directory for the activity and the IME. */
object EngineHolder {
    @Volatile
    private var handle: Long = 0

    @Volatile
    private var loadedPack: String = ""

    fun modelDir(context: Context): String =
        File(context.filesDir, "models").apply { mkdirs() }.absolutePath

    /** Selected dictation language code, persisted across activity/IME. */
    fun language(context: Context): String =
        context.getSharedPreferences("avatype", Context.MODE_PRIVATE)
            .getString("language", "fa") ?: "fa"

    fun setLanguage(context: Context, code: String) {
        context.getSharedPreferences("avatype", Context.MODE_PRIVATE)
            .edit().putString("language", code).apply()
    }

    fun packFor(context: Context): String =
        Languages.byCode(language(context))?.pack ?: "en-fa"

    fun isModelInstalled(context: Context): Boolean =
        Native.modelInstalled(modelDir(context), packFor(context)) == 1

    /** Blocking download; call from a background thread. */
    fun ensureModel(context: Context): Boolean =
        Native.ensureModel(modelDir(context), packFor(context)) == 0

    @Synchronized
    fun engine(context: Context): Long {
        val pack = packFor(context)
        if (handle != 0L && loadedPack != pack) {
            Native.freeEngine(handle)
            handle = 0
        }
        if (handle == 0L) {
            handle = Native.createEngine(modelDir(context), pack, 4)
            loadedPack = pack
        }
        return handle
    }

    fun transcribe(context: Context, audio: FloatArray, lang: String): String {
        val h = engine(context)
        if (h == 0L) return ""
        return Native.transcribe(h, audio, lang)
    }
}
