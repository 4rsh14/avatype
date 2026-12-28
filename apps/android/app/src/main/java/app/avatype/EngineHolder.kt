package app.avatype

import android.content.Context
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean

/** A validated language + model-pack selection. */
data class Selection(val language: String, val pack: String)

/**
 * Shared engine + model directory for the activity and the IME.
 *
 * The selected language AND its model pack are persisted together and
 * validated on every read. There is deliberately no silent default
 * language or pack: a missing/invalid selection surfaces as a typed
 * [AvaTypeException] so the UI can ask the user to choose, instead of
 * quietly dictating in the wrong language.
 *
 * Dictation is live when the core offers a streaming session for
 * the selected language ([openStream]); otherwise it falls back
 * to batch transcription of the complete recording ([transcribe]).
 */
object EngineHolder {
    private const val PREFS = "avatype"
    private const val KEY_LANGUAGE = "language"
    private const val KEY_PACK = "pack"

    @Volatile
    private var handle: Long = 0

    @Volatile
    private var loadedPack: String = ""

    /** Serialises model downloads so concurrent callers share one. */
    private val downloadLock = Any()

    @Volatile
    private var downloadingPack: String? = null

    private val cancelRequested = AtomicBoolean(false)

    /** Native cancel token of the in-flight download, 0 when idle. */
    @Volatile
    private var activeCancelToken: Long = 0

    /** Live streaming sessions holding [handle]; guarded by this. */
    private var activeStreams = 0

    fun modelDir(context: Context): String =
        File(context.filesDir, "models").apply { mkdirs() }.absolutePath

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    /** Persisted language code, or null when the user has not chosen. */
    fun language(context: Context): String? =
        prefs(context).getString(KEY_LANGUAGE, null)?.takeIf { it.isNotBlank() }

    /** Persisted model pack, or null when the user has not chosen. */
    fun pack(context: Context): String? =
        prefs(context).getString(KEY_PACK, null)?.takeIf { it.isNotBlank() }

    /**
     * The persisted selection, validated: the language must exist, the
     * pack must be known, and the language must belong to the pack.
     * Legacy installs that persisted only a language are migrated by
     * deriving (and persisting) that language's pack; an unknown
     * legacy language is an error, never a silent fallback.
     *
     * @throws AvaTypeException code 10 when nothing is selected,
     * 5 for an unsupported language, 11 for an unknown pack, and
     * 5 when the language does not belong to the persisted pack.
     */
    fun selection(context: Context): Selection {
        val lang = language(context)
            ?: throw AvaTypeException(
                AvaTypeException.LANGUAGE_DETECTION_FAILED,
                "no dictation language selected yet",
            )
        val entry = Languages.byCode(lang)
            ?: throw AvaTypeException(
                AvaTypeException.UNSUPPORTED_LANGUAGE,
                "unsupported language: $lang",
            )
        val storedPack = pack(context)
        if (storedPack == null) {
            // Migration: language persisted by an older version.
            setSelection(context, lang)
            return Selection(lang, entry.pack)
        }
        if (Languages.all.none { it.pack == storedPack }) {
            throw AvaTypeException(
                AvaTypeException.UNKNOWN_PACK,
                "unknown model pack: $storedPack",
            )
        }
        if (entry.pack != storedPack) {
            throw AvaTypeException(
                AvaTypeException.UNSUPPORTED_LANGUAGE,
                "language $lang does not belong to pack $storedPack",
            )
        }
        return Selection(lang, storedPack)
    }

    /** Selection if one is validly persisted, else null (for UI state). */
    fun selectionOrNull(context: Context): Selection? =
        runCatching { selection(context) }.getOrNull()

    /**
     * Persist [code] together with its model pack.
     * @throws AvaTypeException code 5 for an unsupported language.
     */
    fun setSelection(context: Context, code: String): Selection {
        val entry = Languages.byCode(code)
            ?: throw AvaTypeException(
                AvaTypeException.UNSUPPORTED_LANGUAGE,
                "unsupported language: $code",
            )
        prefs(context).edit()
            .putString(KEY_LANGUAGE, entry.code)
            .putString(KEY_PACK, entry.pack)
            .apply()
        return Selection(entry.code, entry.pack)
    }

    /**
     * Switch language within the already-selected pack (IME cycling).
     * @throws AvaTypeException when [code] is not in the current pack.
     */
    fun setLanguageInCurrentPack(context: Context, code: String): Selection {
        val current = selection(context)
        val entry = Languages.byCode(code)
        if (entry == null || entry.pack != current.pack) {
            throw AvaTypeException(
                AvaTypeException.UNSUPPORTED_LANGUAGE,
                "language $code is not in pack ${current.pack}",
            )
        }
        return setSelection(context, code)
    }

    /** Languages the selected pack can dictate (empty if unselected). */
    fun packLanguages(context: Context): List<DictationLanguage> {
        val pack = selectionOrNull(context)?.pack ?: return emptyList()
        return Languages.all.filter { it.pack == pack }
    }

    /** @throws AvaTypeException when no valid selection is persisted. */
    fun isModelInstalled(context: Context): Boolean {
        val pack = selection(context).pack
        return Native.modelInstalled(modelDir(context), pack) == 1
    }

    /**
     * Whether an arbitrary [pack] is installed, for the language
     * list's Downloaded/size rows. Unlike [isModelInstalled] this
     * needs no selection and never throws: an unknown pack or a
     * native-library failure reads as "not downloaded", so the row
     * shows its size and a Download button instead of crashing.
     */
    fun isPackInstalled(context: Context, pack: String): Boolean =
        runCatching { Native.modelInstalled(modelDir(context), pack) == 1 }
            .getOrDefault(false)

    fun isDownloading(): Boolean = downloadingPack != null

    /**
     * Cancel the in-flight download (cooperative native cancel:
     * stops between chunks/retries, partial files stay for resume,
     * ensureModel throws code 9), or a not-yet-started one.
     * Percentage progress is still unavailable on Android (no JNI
     * progress callback); callers show indeterminate progress.
     */
    fun requestCancelDownload() {
        cancelRequested.set(true)
        val token = activeCancelToken
        if (token != 0L) {
            runCatching { Native.requestCancel(token) }
        }
    }

    /**
     * Blocking download; call from a background thread. Concurrent
     * calls are deduplicated: they serialise on [downloadLock] and
     * re-check installation, so the pack is downloaded at most once.
     *
     * @throws AvaTypeException with the core's last-error code/message
     * on failure (e.g. 4 download failure, 3 corrupt pack), or code 9
     * when cancelled before the native call started.
     */
    fun ensureModel(context: Context) {
        val pack = selection(context).pack
        synchronized(downloadLock) {
            if (Native.modelInstalled(modelDir(context), pack) == 1) return
            if (cancelRequested.getAndSet(false)) {
                throw AvaTypeException(AvaTypeException.CANCELLED, "model download cancelled")
            }
            downloadingPack = pack
            val token = runCatching { Native.createCancelToken() }.getOrDefault(0L)
            activeCancelToken = token
            try {
                if (cancelRequested.get()) {
                    runCatching { Native.requestCancel(token) }
                }
                val rc = Native.ensureModelCancellable(modelDir(context), pack, token)
                if (rc != 0) throw Native.lastError(AvaTypeException.DOWNLOAD_FAILURE)
            } finally {
                activeCancelToken = 0
                if (token != 0L) runCatching { Native.freeCancelToken(token) }
                downloadingPack = null
                cancelRequested.set(false)
            }
        }
    }

    @Synchronized
    private fun engine(context: Context): Long {
        val pack = selection(context).pack
        if (handle != 0L && loadedPack != pack) {
            if (activeStreams > 0) {
                throw AvaTypeException(
                    AvaTypeException.CANCELLED,
                    "cannot switch model pack while a live session is open",
                )
            }
            Native.freeEngine(handle)
            handle = 0
            loadedPack = ""
        }
        if (handle == 0L) {
            handle = Native.createEngine(modelDir(context), pack, 4)
            if (handle == 0L) {
                throw Native.lastError(AvaTypeException.ENGINE_INIT_FAILURE)
            }
            loadedPack = pack
        }
        return handle
    }

    /**
     * Open a live streaming session for [lang] (which must belong
     * to the selected pack; no "auto" — one language per session).
     * Blocking (may load the engine); call off the UI thread.
     *
     * Returns null when the core cannot stream for this
     * engine/language (0 handle, or the streaming symbols are not
     * in this build yet): the caller falls back to batch
     * [transcribe] and says so in the UI. The returned session
     * keeps the engine alive — the pack cannot be switched or the
     * engine freed under it — until it is freed exactly once.
     *
     * @throws AvaTypeException code 5 for a language outside the
     * pack, or the engine-init error when the model cannot load.
     */
    @Synchronized
    fun openStream(context: Context, lang: String): StreamingSession? {
        val selection = selection(context)
        val entry = Languages.byCode(lang)
        if (entry == null || entry.pack != selection.pack) {
            throw AvaTypeException(
                AvaTypeException.UNSUPPORTED_LANGUAGE,
                "language $lang is not in pack ${selection.pack}",
            )
        }
        val h = engine(context)
        val stream = try {
            Native.streamCreate(h, lang)
        } catch (_: Throwable) {
            // UnsatisfiedLinkError: core build without streaming.
            0L
        }
        if (stream == 0L) return null
        activeStreams++
        return StreamingSession(stream) {
            synchronized(this) { activeStreams-- }
        }
    }

    /**
     * Batch-transcribe a complete recording. [lang] must belong to the
     * selected pack, or be "auto" for core-side language detection.
     * Returns "" when nothing was heard.
     *
     * @throws AvaTypeException code 7 for empty audio, 5 for a
     * language outside the pack, otherwise the core's last error.
     */
    @Synchronized
    fun transcribe(context: Context, audio: FloatArray, lang: String): String {
        if (audio.isEmpty()) {
            throw AvaTypeException(AvaTypeException.INVALID_AUDIO, "empty recording")
        }
        val selection = selection(context)
        if (lang != "auto") {
            val entry = Languages.byCode(lang)
            if (entry == null || entry.pack != selection.pack) {
                throw AvaTypeException(
                    AvaTypeException.UNSUPPORTED_LANGUAGE,
                    "language $lang is not in pack ${selection.pack}",
                )
            }
        }
        val h = engine(context)
        val text = Native.transcribe(h, audio, lang)
        if (text.isEmpty()) {
            val code = runCatching { Native.lastErrorCode() }.getOrDefault(0)
            if (code != AvaTypeException.OK) {
                throw Native.lastError(AvaTypeException.TRANSCRIPTION_FAILURE)
            }
        }
        return text
    }
}
