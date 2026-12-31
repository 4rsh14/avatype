package app.avatype

/** Typed error from the Rust core, mirroring the FFI error-code contract. */
class AvaTypeException(
    val code: Int,
    message: String,
) : Exception(if (message.isBlank()) defaultMessage(code) else message) {
    /** Stable machine-readable name, e.g. "model_missing". */
    val kind: String get() = kindName(code)

    override fun toString(): String = "[$code $kind] $message"

    companion object {
        const val OK = 0
        const val INVALID_ARGUMENT = 1
        const val MODEL_MISSING = 2
        const val MODEL_CORRUPT = 3
        const val DOWNLOAD_FAILURE = 4
        const val UNSUPPORTED_LANGUAGE = 5
        const val ENGINE_INIT_FAILURE = 6
        const val INVALID_AUDIO = 7
        const val TRANSCRIPTION_FAILURE = 8
        const val CANCELLED = 9
        const val LANGUAGE_DETECTION_FAILED = 10
        const val UNKNOWN_PACK = 11
        const val INTERNAL = 12

        fun kindName(code: Int): String = when (code) {
            OK -> "ok"
            INVALID_ARGUMENT -> "invalid_argument"
            MODEL_MISSING -> "model_missing"
            MODEL_CORRUPT -> "model_corrupt"
            DOWNLOAD_FAILURE -> "download_failure"
            UNSUPPORTED_LANGUAGE -> "unsupported_language"
            ENGINE_INIT_FAILURE -> "engine_init_failure"
            INVALID_AUDIO -> "invalid_audio"
            TRANSCRIPTION_FAILURE -> "transcription_failure"
            CANCELLED -> "cancelled"
            LANGUAGE_DETECTION_FAILED -> "language_detection_failed"
            UNKNOWN_PACK -> "unknown_pack"
            else -> "internal"
        }

        fun defaultMessage(code: Int): String = when (code) {
            OK -> "ok"
            INVALID_ARGUMENT -> "invalid argument"
            MODEL_MISSING -> "model pack is not installed"
            MODEL_CORRUPT -> "model pack is corrupt or failed integrity check"
            DOWNLOAD_FAILURE -> "model download failed"
            UNSUPPORTED_LANGUAGE -> "unsupported language for the selected pack"
            ENGINE_INIT_FAILURE -> "engine failed to initialise"
            INVALID_AUDIO -> "invalid or empty audio"
            TRANSCRIPTION_FAILURE -> "transcription failed"
            CANCELLED -> "operation cancelled"
            LANGUAGE_DETECTION_FAILED -> "no language selected or detection failed"
            UNKNOWN_PACK -> "unknown model pack"
            else -> "internal error"
        }
    }
}

/** JNI bridge to avatype-ffi (Rust core + TinyASR). */
object Native {
    init {
        System.loadLibrary("avatype_ffi")
    }

    /** Download + verify + install a model pack (any of 38). 0 = success. */
    external fun ensureModel(dir: String, pack: String): Int

    /** Cancellation token for [ensureModelCancellable]; free once. */
    external fun createCancelToken(): Long

    /** Request cancellation; safe from any thread during download. */
    external fun requestCancel(token: Long)

    external fun freeCancelToken(token: Long)

    /**
     * Like [ensureModel] but cancellable via [token] (0 = none).
     * A cancelled download returns -1 with last-error code 9 and
     * keeps partial files for resume.
     */
    external fun ensureModelCancellable(dir: String, pack: String, token: Long): Int

    external fun modelInstalled(dir: String, pack: String): Int

    /** Returns an engine handle for the pack, 0 on failure. */
    external fun createEngine(dir: String, pack: String, threads: Int): Long

    external fun freeEngine(handle: Long)

    /**
     * Batch transcription of a complete recording: 16 kHz mono float
     * audio, transcribed after recording stops. This is the fallback
     * when a live streaming session (below) cannot be opened or
     * fails mid-recording. lang: a pack language code or "auto".
     */
    external fun transcribe(handle: Long, audio: FloatArray, lang: String): String

    /**
     * Parallel batch transcription of several segments (0.5.4,
     * long-dictation final pass): [audio] is the segments
     * concatenated back to back, [segmentLens] their sample
     * counts in order, [workers] the decode parallelism inside
     * the core (shared weights, one decode per worker). Returns
     * a JSON array of per-segment transcript strings in segment
     * order, or "" with the last-error state set on failure.
     */
    external fun transcribeSegments(
        handle: Long,
        audio: FloatArray,
        segmentLens: IntArray,
        lang: String,
        workers: Int,
    ): String

    /**
     * Open a live streaming session on [engine] for one language
     * ([lang] must belong to the engine's pack). Returns a session
     * handle, or 0 when streaming is unavailable for this
     * engine/language — the caller then falls back to batch
     * [transcribe]. Free with [streamFree] exactly once.
     */
    external fun streamCreate(engine: Long, lang: String): Long

    /** Feed one 16 kHz mono float chunk. 0 = success. */
    external fun streamFeed(stream: Long, pcm: FloatArray): Int

    /** Latest partial transcript, or null when none is ready yet. */
    external fun streamPollPartial(stream: Long): String?

    /**
     * Finish the session and return the final transcript, or null
     * on failure (caller falls back to batch). The handle must
     * still be released with [streamFree].
     */
    external fun streamFinish(stream: Long): String?

    /** Cancel the session without a final transcript. 0 = success. */
    external fun streamCancel(stream: Long): Int

    /** Release a session handle from [streamCreate]; call once. */
    external fun streamFree(stream: Long)

    /** FFI error code of the last failed call on this thread (0 = ok). */
    external fun lastErrorCode(): Int

    /** Human-readable message for [lastErrorCode]; may be empty. */
    external fun lastErrorMessage(): String

    /**
     * Build a typed exception from the core's last-error state. Call
     * immediately after the failing FFI call, on the same thread.
     * [fallbackCode] is used when the core recorded no error.
     */
    fun lastError(fallbackCode: Int): AvaTypeException {
        val code = runCatching { lastErrorCode() }.getOrDefault(0)
        val message = runCatching { lastErrorMessage() }.getOrDefault("")
        return if (code != AvaTypeException.OK) {
            AvaTypeException(code, message)
        } else {
            AvaTypeException(fallbackCode, message)
        }
    }
}
