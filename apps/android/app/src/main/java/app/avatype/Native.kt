package app.avatype

/** JNI bridge to avatype-ffi (Rust core + TinyASR). */
object Native {
    init {
        System.loadLibrary("avatype_ffi")
    }

    /** Download + verify + install a model pack (any of 38). 0 = success. */
    external fun ensureModel(dir: String, pack: String): Int

    external fun modelInstalled(dir: String, pack: String): Int

    /** Returns an engine handle for the pack, 0 on failure. */
    external fun createEngine(dir: String, pack: String, threads: Int): Long

    external fun freeEngine(handle: Long)

    /** Transcribe 16 kHz mono float audio. lang: a pack language code or "auto". */
    external fun transcribe(handle: Long, audio: FloatArray, lang: String): String
}
