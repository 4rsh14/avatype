package app.avatype

import android.content.Context
import org.json.JSONObject

/**
 * Offline speech translation: speak the source language, type
 * the target language. TinyTranslate is the primary engine
 * (direct any-to-any among all 73 speech languages, 82 with
 * packs); Bergamot fa<->en stays as the light/fast fallback.
 * Both run on-device in the Rust core.
 *
 * Contract (same as desktop/core): streaming partials stay
 * provisional source-language composing text and are never
 * translated; only the finalized segment is translated, exactly
 * once, before commit. A recognized-language mismatch or any
 * failure commits the original text and reports the reason —
 * committed text is never silently corrupted or swallowed.
 * Models are optional downloads with explicit user consent
 * (SHA-256 pinned in the core manifests; TinyTranslate shared
 * files are fetched once and reference-counted on delete);
 * nothing is bundled and nothing leaves the device.
 */
object TranslationPrefs {
    private const val PREFS = "avatype"
    private const val KEY_ENABLED = "translation_enabled"
    private const val KEY_SOURCE = "translation_source"
    private const val KEY_TARGET = "translation_target"
    private const val KEY_ENGINE = "translation_engine"
    private const val KEY_BEAM = "translation_beam"

    /** Engine choices stored in prefs / passed to the core. */
    val ENGINES: List<String> = listOf("auto", "tinytranslate", "bergamot")

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun enabled(context: Context): Boolean =
        prefs(context).getBoolean(KEY_ENABLED, false)

    fun source(context: Context): String =
        prefs(context).getString(KEY_SOURCE, "fa") ?: "fa"

    fun target(context: Context): String =
        prefs(context).getString(KEY_TARGET, "en") ?: "en"

    /** "auto" (TinyTranslate primary) unless explicitly chosen. */
    fun engine(context: Context): String =
        prefs(context).getString(KEY_ENGINE, "auto")
            ?.takeIf { it in ENGINES } ?: "auto"

    /** TinyTranslate beam width 1..4; 1 = greedy/fastest. */
    fun beam(context: Context): Int =
        prefs(context).getInt(KEY_BEAM, 1).coerceIn(1, 4)

    fun setEnabled(context: Context, value: Boolean) {
        prefs(context).edit().putBoolean(KEY_ENABLED, value).apply()
    }

    fun setPair(context: Context, source: String, target: String) {
        prefs(context).edit()
            .putString(KEY_SOURCE, source)
            .putString(KEY_TARGET, target)
            .apply()
    }

    fun setEngine(context: Context, engine: String) {
        if (engine in ENGINES) {
            prefs(context).edit().putString(KEY_ENGINE, engine).apply()
        }
    }

    fun setBeam(context: Context, beam: Int) {
        prefs(context).edit().putInt(KEY_BEAM, beam.coerceIn(1, 4)).apply()
    }

    /** True when [recognizedLanguage] should be translated. */
    fun appliesTo(context: Context, recognizedLanguage: String?): Boolean =
        enabled(context) &&
            recognizedLanguage != null &&
            source(context) != target(context) &&
            recognizedLanguage.equals(source(context), ignoreCase = true)
}

/** One pinned Bergamot pair's install state, from core status JSON. */
data class TranslationPairStatus(
    val source: String,
    val target: String,
    val downloadBytes: Long,
    val installed: Boolean,
    val onDiskBytes: Long,
)

/** One TinyTranslate language's pack state (emb/in/out). */
data class TinyTranslateLanguageStatus(
    val language: String,
    val speechLanguage: Boolean,
    val embInstalled: Boolean,
    val inInstalled: Boolean,
    val outInstalled: Boolean,
    val onDiskBytes: Long,
    val embDownloadBytes: Long,
    val inDownloadBytes: Long,
    val outDownloadBytes: Long,
)

data class TranslationStatus(
    val pairs: List<TranslationPairStatus>,
    val upstreamDirections: Int,
    val upstreamLanguages: Int,
    val speechLanguages: Int,
    val ttLanguages: List<TinyTranslateLanguageStatus>,
    val ttCoreInstalled: Boolean,
    val ttCoreDownloadBytes: Long,
    val ttCoreOnDiskBytes: Long,
    val ttDownloadedDirections: List<Pair<String, String>>,
) {
    private fun ttLanguage(code: String): TinyTranslateLanguageStatus? =
        ttLanguages.firstOrNull { it.language == code }

    /** True when all five shared files for the direction exist. */
    fun ttDirectionInstalled(source: String, target: String): Boolean {
        val src = ttLanguage(source) ?: return false
        val tgt = ttLanguage(target) ?: return false
        return ttCoreInstalled && src.embInstalled && src.inInstalled &&
            tgt.embInstalled && tgt.outInstalled
    }

    /** Bytes still to download for one TinyTranslate direction. */
    fun ttDirectionDownloadBytes(source: String, target: String): Long {
        val src = ttLanguage(source)
        val tgt = ttLanguage(target)
        var total = if (ttCoreInstalled) 0L else ttCoreDownloadBytes
        if (src != null && !src.embInstalled) total += src.embDownloadBytes
        if (src != null && !src.inInstalled) total += src.inDownloadBytes
        if (tgt != null && !tgt.embInstalled) total += tgt.embDownloadBytes
        if (tgt != null && !tgt.outInstalled) total += tgt.outDownloadBytes
        return total
    }

    fun ttLanguageOnDisk(code: String): Long = ttLanguage(code)?.onDiskBytes ?: 0L
}

object Translation {
    /** Blocking; call off the main thread. Null on failure. */
    fun status(context: Context): TranslationStatus? {
        val raw = runCatching {
            Native.translationStatus(EngineHolder.modelDir(context))
        }.getOrDefault("")
        if (raw.isBlank()) return null
        return runCatching {
            val json = JSONObject(raw)
            val pairsJson = json.getJSONArray("pairs")
            val pairs = (0 until pairsJson.length()).map { i ->
                val p = pairsJson.getJSONObject(i)
                TranslationPairStatus(
                    source = p.getString("source"),
                    target = p.getString("target"),
                    downloadBytes = p.getLong("download_bytes"),
                    installed = p.getBoolean("installed"),
                    onDiskBytes = p.getLong("on_disk_bytes"),
                )
            }
            val tt = json.optJSONObject("tinytranslate") ?: JSONObject()
            val langsJson = tt.optJSONArray("languages")
            val languages = if (langsJson == null) {
                emptyList()
            } else {
                (0 until langsJson.length()).map { i ->
                    val l = langsJson.getJSONObject(i)
                    TinyTranslateLanguageStatus(
                        language = l.getString("language"),
                        speechLanguage = l.optBoolean("speech_language", false),
                        embInstalled = l.optBoolean("emb_installed", false),
                        inInstalled = l.optBoolean("in_installed", false),
                        outInstalled = l.optBoolean("out_installed", false),
                        onDiskBytes = l.optLong("on_disk_bytes", 0),
                        embDownloadBytes = l.optLong("emb_download_bytes", 0),
                        inDownloadBytes = l.optLong("in_download_bytes", 0),
                        outDownloadBytes = l.optLong("out_download_bytes", 0),
                    )
                }
            }
            val dirsJson = tt.optJSONArray("downloaded_directions")
            val directions = if (dirsJson == null) {
                emptyList()
            } else {
                (0 until dirsJson.length()).map { i ->
                    val d = dirsJson.getJSONObject(i)
                    d.getString("source") to d.getString("target")
                }
            }
            TranslationStatus(
                pairs = pairs,
                upstreamDirections = json.optInt("upstream_directions", 0),
                upstreamLanguages = json.optInt("upstream_languages", 0),
                speechLanguages = json.optInt("speech_languages", 73),
                ttLanguages = languages,
                ttCoreInstalled = tt.optBoolean("core_installed", false),
                ttCoreDownloadBytes = tt.optLong("core_download_bytes", 0),
                ttCoreOnDiskBytes = tt.optLong("core_on_disk_bytes", 0),
                ttDownloadedDirections = directions,
            )
        }.getOrNull()
    }

    /** Blocking download after explicit user consent. */
    fun download(
        context: Context,
        source: String,
        target: String,
        engine: String = "auto",
    ): Boolean = runCatching {
        Native.ensureTranslationEngine(
            EngineHolder.modelDir(context), engine, source, target,
        ) == 0
    }.getOrDefault(false)

    /** Blocking; returns bytes freed (0 when nothing installed). */
    fun delete(
        context: Context,
        source: String,
        target: String,
        engine: String = "auto",
    ): Long = runCatching {
        Native.deleteTranslationEngine(
            EngineHolder.modelDir(context), engine, source, target,
        ).coerceAtLeast(0)
    }.getOrDefault(0)

    /** Delete all TinyTranslate directions involving [language]. */
    fun deleteLanguage(context: Context, language: String): Long =
        runCatching {
            Native.deleteTranslationLanguage(
                EngineHolder.modelDir(context), language,
            ).coerceAtLeast(0)
        }.getOrDefault(0)

    sealed interface Outcome {
        /** Commit this text; [translated] says whether it changed. */
        data class Commit(val text: String, val translated: Boolean) : Outcome

        /** Commit the original; surface [reason] to the user. */
        data class Fallback(val original: String, val reason: String) : Outcome
    }

    /**
     * Translate one finalized segment when the preference applies
     * to [recognizedLanguage]; otherwise return it untouched.
     * Blocking (model load + inference); call off the main thread.
     */
    fun maybeTranslateFinal(
        context: Context,
        recognizedLanguage: String?,
        finalText: String,
    ): Outcome {
        if (finalText.isBlank() ||
            !TranslationPrefs.appliesTo(context, recognizedLanguage)
        ) {
            return Outcome.Commit(finalText, translated = false)
        }
        val source = TranslationPrefs.source(context)
        val target = TranslationPrefs.target(context)
        val translated = runCatching {
            Native.translateTextEngine(
                EngineHolder.modelDir(context),
                finalText,
                source,
                target,
                TranslationPrefs.engine(context),
                TranslationPrefs.beam(context),
            )
        }.getOrDefault("")
        return if (translated.isNotBlank()) {
            Outcome.Commit(translated, translated = true)
        } else {
            val error = runCatching { Native.lastError(12) }.getOrNull()
            Outcome.Fallback(
                original = finalText,
                reason = error?.message?.takeIf { it.isNotBlank() }
                    ?: "translation unavailable",
            )
        }
    }
}
