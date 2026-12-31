package app.avatype

import android.content.Context
import android.os.StatFs
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean
import org.json.JSONArray
import org.json.JSONException

/** A validated language + model-pack selection. */
data class Selection(val language: String, val pack: String)

/**
 * Shared engine + model directory for the activity and the IME.
 *
 * The selected language AND its model pack are persisted together and
 * validated on every read. A language may be covered by several
 * packs (see [DictationLanguage.packs]); the persisted pack is any
 * covering pack, preferring one already installed so selecting a
 * language never downloads a second pack that adds nothing.
 * There is deliberately no silent default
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

    /** Thread budget the loaded engine was created with. */
    @Volatile
    private var loadedThreads: Int = 0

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
     * pack must be a known manifest pack, and the pack must cover
     * the language (any covering pack is valid, not only the
     * smallest — e.g. English persisted with en-es-it-pt, Persian
     * with fa, Bengali with gu-bn-pa-si-or-as).
     * Legacy installs that persisted only a language are migrated by
     * resolving (and persisting) a pack for it, reusing an
     * installed covering pack when there is one; an unknown legacy
     * language is an error, never a silent fallback.
     *
     * @throws AvaTypeException code 10 when nothing is selected,
     * 5 for an unsupported language, 11 for an unknown pack, and
     * 5 when the persisted pack does not cover the language.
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
            return setSelection(context, lang)
        }
        if (storedPack !in ModelPacks.allPackIds) {
            throw AvaTypeException(
                AvaTypeException.UNKNOWN_PACK,
                "unknown model pack: $storedPack",
            )
        }
        if (storedPack !in entry.packs) {
            throw AvaTypeException(
                AvaTypeException.UNSUPPORTED_LANGUAGE,
                "language $lang is not covered by pack $storedPack",
            )
        }
        return Selection(lang, storedPack)
    }

    /** Selection if one is validly persisted, else null (for UI state). */
    fun selectionOrNull(context: Context): Selection? =
        runCatching { selection(context) }.getOrNull()

    private fun persist(context: Context, code: String, pack: String): Selection {
        prefs(context).edit()
            .putString(KEY_LANGUAGE, code)
            .putString(KEY_PACK, pack)
            .apply()
        return Selection(code, pack)
    }

    /**
     * Persist [code] together with the pack resolved by
     * [ModelPacks.resolvePack]: the current pack when it covers
     * [code] and is installed, else the smallest installed
     * covering pack (zero download), else the smallest covering
     * pack as the download to offer. Only the covering packs are
     * probed on disk. A native probe failure reads as "not
     * installed" (see [isPackInstalled]), so the worst case is
     * offering the smallest download, never a wrong language.
     *
     * @throws AvaTypeException code 5 for an unsupported language.
     */
    fun setSelection(context: Context, code: String): Selection {
        val entry = Languages.byCode(code)
            ?: throw AvaTypeException(
                AvaTypeException.UNSUPPORTED_LANGUAGE,
                "unsupported language: $code",
            )
        val installed = entry.packs
            .filter { isPackInstalled(context, it) }
            .toSet()
        val resolved = ModelPacks.resolvePack(
            entry, installed, currentPack = pack(context),
        )
        return persist(context, entry.code, resolved)
    }

    /**
     * Switch language within the already-selected pack (IME cycling).
     * The pack itself never changes here, even when a smaller
     * covering pack for [code] is also installed.
     * @throws AvaTypeException when [code] is not covered by the
     * current pack.
     */
    fun setLanguageInCurrentPack(context: Context, code: String): Selection {
        val current = selection(context)
        val entry = Languages.byCode(code)
        if (entry == null || current.pack !in entry.packs) {
            throw AvaTypeException(
                AvaTypeException.UNSUPPORTED_LANGUAGE,
                "language $code is not in pack ${current.pack}",
            )
        }
        return persist(context, entry.code, current.pack)
    }

    /**
     * Languages the selected pack can dictate, including overlap
     * languages whose smallest pack is a different one (e.g.
     * English under en-es-it-pt). Empty if unselected.
     */
    fun packLanguages(context: Context): List<DictationLanguage> {
        val pack = selectionOrNull(context)?.pack ?: return emptyList()
        return ModelPacks.packLanguages(pack)
    }

    /**
     * Whether the selected language can dictate now. When the
     * persisted pack is gone (deleted) but another covering pack
     * is installed, the selection is re-persisted onto that pack
     * and this returns true — availability follows the installed
     * set, it does not demand re-downloading the deleted pack.
     *
     * @throws AvaTypeException when no valid selection is persisted.
     */
    fun isModelInstalled(context: Context): Boolean {
        val selection = selection(context)
        if (Native.modelInstalled(modelDir(context), selection.pack) == 1) {
            return true
        }
        val entry = Languages.byCode(selection.language) ?: return false
        val installedAlternative = entry.packs.firstOrNull {
            it != selection.pack && isPackInstalled(context, it)
        } ?: return false
        persist(context, selection.language, installedAlternative)
        return true
    }

    /** Every manifest pack currently on disk (38 probes). */
    fun installedPacks(context: Context): Set<String> =
        ModelPacks.allPackIds.filter { isPackInstalled(context, it) }.toSet()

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

    /** Pack currently inside the native download call, if any. */
    fun downloadingPack(): String? = downloadingPack

    /**
     * File names in the models directory (for partial-download
     * detection; see [ModelManagement.packState]). Names only —
     * contents are the core's, verified by SHA-256 at install.
     */
    fun modelFileNames(context: Context): List<String> =
        File(modelDir(context)).listFiles()
            ?.filter { it.isFile }
            ?.map { it.name }
            ?: emptyList()

    /**
     * Actual on-disk model storage (shared VAD/LID/TinyPar files
     * counted once, as stored), installed-pack count, and free
     * space on the app volume (-1 when unknown).
     */
    fun storageSummary(
        context: Context,
        installed: Set<String>,
    ): ModelManagement.StorageSummary {
        val sizes = File(modelDir(context)).listFiles()
            ?.filter { it.isFile }
            ?.map { it.length() }
            ?: emptyList()
        val free = runCatching {
            StatFs(context.filesDir.absolutePath).availableBytes
        }.getOrDefault(-1L)
        return ModelManagement.storageSummary(sizes, installed, free)
    }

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
        // An installed alternative covering pack means there is
        // nothing to download (this also re-persists onto it).
        if (isModelInstalled(context)) return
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

    /**
     * The loaded engine, (re)created when the selected pack or
     * the dictation-perf thread budget changed since load
     * (0.5.4: [DictationPerf.currentEngineThreads] instead of a
     * hardcoded 4). A pack switch under a live streaming
     * session still throws, as before. A thread-budget change
     * under a live session is deferred: the current engine
     * keeps serving until the last stream closes, and the next
     * use after that reloads with the new budget — changing
     * the perf setting never kills a dictation in progress.
     */
    @Synchronized
    private fun engine(context: Context): Long {
        val pack = selection(context).pack
        val threads = DictationPerf.currentEngineThreads(
            AppPrefs.dictationPerfMode(context),
        )
        if (handle != 0L &&
            (loadedPack != pack || loadedThreads != threads)
        ) {
            if (activeStreams > 0) {
                if (loadedPack != pack) {
                    throw AvaTypeException(
                        AvaTypeException.CANCELLED,
                        "cannot switch model pack while a live session is open",
                    )
                }
                return handle
            }
            Native.freeEngine(handle)
            handle = 0
            loadedPack = ""
            loadedThreads = 0
        }
        if (handle == 0L) {
            handle = Native.createEngine(modelDir(context), pack, threads)
            if (handle == 0L) {
                throw Native.lastError(AvaTypeException.ENGINE_INIT_FAILURE)
            }
            loadedPack = pack
            loadedThreads = threads
        }
        return handle
    }

    /** [lang] must belong to the selected pack, or be "auto". */
    private fun validateLang(selection: Selection, lang: String) {
        if (lang == "auto") return
        val entry = Languages.byCode(lang)
        if (entry == null || selection.pack !in entry.packs) {
            throw AvaTypeException(
                AvaTypeException.UNSUPPORTED_LANGUAGE,
                "language $lang is not in pack ${selection.pack}",
            )
        }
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
        if (entry == null || selection.pack !in entry.packs) {
            throw AvaTypeException(
                AvaTypeException.UNSUPPORTED_LANGUAGE,
                "language $lang is not in pack ${selection.pack}",
            )
        }
        val h = engine(context)
        val stream = try {
            // 0.5.5: configured create with the default final beam
            // (finalBeam <= 0 = upstream default 4) so the decode
            // config is explicit at the call site and benchmarkable
            // per device later; behaviour matches streamCreate.
            Native.streamCreateConfigured(h, lang, 0, false)
        } catch (_: Throwable) {
            // UnsatisfiedLinkError: core build without the configured
            // symbol (or without streaming at all). The original
            // streamCreate keeps working on such builds; if that
            // symbol is missing too, streaming is unavailable and
            // the caller falls back to batch.
            try {
                Native.streamCreate(h, lang)
            } catch (_: Throwable) {
                0L
            }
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
        validateLang(selection(context), lang)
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

    /**
     * Batch-transcribe several segments in parallel inside the
     * core (0.5.4 long-dictation final pass), returning one
     * transcript per segment in input order ("" where nothing
     * was heard in that segment). Worker count comes from the
     * dictation-perf mode ([DictationPerf.longFinalWorkers]).
     * Serialised at holder level like [transcribe]; the
     * parallelism is inside the native call, over shared
     * weights. Callers bound memory by batching segments
     * (LongDictation caps a batch at 8 segments / 240 s).
     *
     * @throws AvaTypeException code 7 when every segment is
     * empty, 5 for a language outside the pack, otherwise the
     * core's last error (empty native result) or code 12 when
     * the native result is not a JSON string array of the
     * expected length.
     */
    @Synchronized
    fun transcribeSegments(
        context: Context,
        segments: List<FloatArray>,
        lang: String,
    ): List<String> {
        if (segments.isEmpty()) return emptyList()
        val totalSamples = segments.sumOf { it.size.toLong() }
        if (totalSamples == 0L) {
            throw AvaTypeException(AvaTypeException.INVALID_AUDIO, "empty recording")
        }
        if (totalSamples > Int.MAX_VALUE) {
            throw AvaTypeException(
                AvaTypeException.INVALID_AUDIO,
                "segment batch too large: $totalSamples samples",
            )
        }
        validateLang(selection(context), lang)
        val h = engine(context)
        val audio = FloatArray(totalSamples.toInt())
        val segmentLens = IntArray(segments.size)
        var offset = 0
        segments.forEachIndexed { index, segment ->
            segment.copyInto(audio, offset)
            segmentLens[index] = segment.size
            offset += segment.size
        }
        val workers = DictationPerf.longFinalWorkers(
            AppPrefs.dictationPerfMode(context), segments.size,
        )
        val json = try {
            Native.transcribeSegments(h, audio, segmentLens, lang, workers)
        } catch (_: UnsatisfiedLinkError) {
            // Core build without the segments symbol (must not
            // ship that way; the symbol lands in the same
            // release). Degrade to sequential per-segment
            // transcription instead of breaking long dictation.
            return segments.map { segment ->
                if (segment.isEmpty()) {
                    ""
                } else {
                    transcribe(context, segment, lang)
                }
            }
        }
        if (json.isEmpty()) {
            throw Native.lastError(AvaTypeException.TRANSCRIPTION_FAILURE)
        }
        val array = try {
            JSONArray(json)
        } catch (e: JSONException) {
            throw AvaTypeException(
                AvaTypeException.INTERNAL,
                "segment transcription returned invalid JSON: ${e.message}",
            )
        }
        if (array.length() != segments.size) {
            throw AvaTypeException(
                AvaTypeException.INTERNAL,
                "segment transcription returned ${array.length()} " +
                    "transcripts for ${segments.size} segments",
            )
        }
        return List(segments.size) { index ->
            try {
                array.getString(index)
            } catch (e: JSONException) {
                throw AvaTypeException(
                    AvaTypeException.INTERNAL,
                    "segment transcript $index is not a string: ${e.message}",
                )
            }
        }
    }
}
