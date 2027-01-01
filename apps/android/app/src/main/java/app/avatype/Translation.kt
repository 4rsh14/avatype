package app.avatype

import android.content.Context
import org.json.JSONObject

/**
 * Offline speech translation (0.5.9): speak the source language,
 * type the target language, with Mozilla's Bergamot paired
 * models running on-device in the Rust core.
 *
 * Contract (same as desktop/core): streaming partials stay
 * provisional source-language composing text and are never
 * translated; only the finalized segment is translated, exactly
 * once, before commit. A recognized-language mismatch or any
 * failure commits the original text and reports the reason —
 * committed text is never silently corrupted or swallowed.
 * Models are optional downloads with explicit user consent
 * (~15 MB per direction, SHA-256 pinned in the core manifest);
 * nothing is bundled and nothing leaves the device.
 */
object TranslationPrefs {
    private const val PREFS = "avatype"
    private const val KEY_ENABLED = "translation_enabled"
    private const val KEY_SOURCE = "translation_source"
    private const val KEY_TARGET = "translation_target"

    /** Pinned directions in this release (fa <-> en). */
    val PINNED: List<Pair<String, String>> =
        listOf("fa" to "en", "en" to "fa")

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun enabled(context: Context): Boolean =
        prefs(context).getBoolean(KEY_ENABLED, false)

    fun source(context: Context): String =
        prefs(context).getString(KEY_SOURCE, "fa") ?: "fa"

    fun target(context: Context): String =
        prefs(context).getString(KEY_TARGET, "en") ?: "en"

    fun setEnabled(context: Context, value: Boolean) {
        prefs(context).edit().putBoolean(KEY_ENABLED, value).apply()
    }

    fun setPair(context: Context, source: String, target: String) {
        prefs(context).edit()
            .putString(KEY_SOURCE, source)
            .putString(KEY_TARGET, target)
            .apply()
    }

    /** True when [recognizedLanguage] should be translated. */
    fun appliesTo(context: Context, recognizedLanguage: String?): Boolean =
        enabled(context) &&
            recognizedLanguage != null &&
            source(context) != target(context) &&
            recognizedLanguage.equals(source(context), ignoreCase = true)
}

/** One pinned pair's install state, from the core status JSON. */
data class TranslationPairStatus(
    val source: String,
    val target: String,
    val downloadBytes: Long,
    val installed: Boolean,
    val onDiskBytes: Long,
)

data class TranslationStatus(
    val pairs: List<TranslationPairStatus>,
    val upstreamDirections: Int,
    val upstreamLanguages: Int,
)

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
            TranslationStatus(
                pairs = pairs,
                upstreamDirections = json.optInt("upstream_directions", 0),
                upstreamLanguages = json.optInt("upstream_languages", 0),
            )
        }.getOrNull()
    }

    /** Blocking download after explicit user consent. */
    fun download(context: Context, source: String, target: String): Boolean =
        runCatching {
            Native.ensureTranslation(
                EngineHolder.modelDir(context), source, target,
            ) == 0
        }.getOrDefault(false)

    /** Blocking; returns bytes freed (0 when nothing installed). */
    fun delete(context: Context, source: String, target: String): Long =
        runCatching {
            Native.deleteTranslation(
                EngineHolder.modelDir(context), source, target,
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
            Native.translateText(
                EngineHolder.modelDir(context), finalText, source, target,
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
