package app.avatype

/** JNI bridge to avatype-ffi (Rust core + TinyASR). */
object Native {
    init {
        System.loadLibrary("avatype_ffi")
    }

    /** Download + verify + install the fa/en model pack. 0 = success. */
    external fun ensureModel(dir: String): Int

    external fun modelInstalled(dir: String): Int

    /** Returns an engine handle, 0 on failure. */
    external fun createEngine(dir: String, threads: Int): Long

    external fun freeEngine(handle: Long)

    /** Transcribe 16 kHz mono float audio. lang: "fa", "en" or "auto". */
    external fun transcribe(handle: Long, audio: FloatArray, lang: String): String
}
