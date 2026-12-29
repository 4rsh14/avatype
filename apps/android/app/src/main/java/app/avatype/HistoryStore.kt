package app.avatype

import android.content.Context
import java.util.Base64

/** Where a history entry came from. */
enum class HistorySource { DICTATION, KEYBOARD, SHARED }

/** One saved transcript / shared text. Audio is never stored. */
data class HistoryEntry(
    val text: String,
    val language: String?,
    val timestampMillis: Long,
    val source: HistorySource,
)

/**
 * Pure encode/decode for the history list so it is unit-testable
 * without Android. One entry per line:
 * `timestamp \t source \t language-or-empty \t base64(text)`.
 * Base64 (java.util, API 26+ and plain JVM) keeps arbitrary
 * transcript text — newlines, tabs, RTL, emoji — intact without
 * pulling in a JSON dependency for one small list.
 */
object HistoryCodec {
    /** Hard cap: history is a convenience, not an archive. */
    const val MAX_ENTRIES = 100

    /** Per-entry cap so one huge share cannot bloat the prefs file. */
    const val MAX_TEXT_CHARS = 20_000

    fun encode(entries: List<HistoryEntry>): String =
        entries.take(MAX_ENTRIES).joinToString("\n") { entry ->
            val text = entry.text.take(MAX_TEXT_CHARS)
            val encoded = Base64.getEncoder()
                .encodeToString(text.toByteArray(Charsets.UTF_8))
            "${entry.timestampMillis}\t${entry.source.name}\t" +
                "${entry.language ?: ""}\t$encoded"
        }

    /** Corrupt lines are skipped, never fatal: history is best-effort. */
    fun decode(raw: String?): List<HistoryEntry> {
        if (raw.isNullOrEmpty()) return emptyList()
        return raw.lineSequence().mapNotNull { line ->
            val parts = line.split("\t")
            if (parts.size != 4) return@mapNotNull null
            val timestamp = parts[0].toLongOrNull() ?: return@mapNotNull null
            val source = runCatching { HistorySource.valueOf(parts[1]) }
                .getOrNull() ?: return@mapNotNull null
            val text = runCatching {
                String(Base64.getDecoder().decode(parts[3]), Charsets.UTF_8)
            }.getOrNull() ?: return@mapNotNull null
            if (text.isEmpty()) return@mapNotNull null
            HistoryEntry(
                text = text,
                language = parts[2].ifEmpty { null },
                timestampMillis = timestamp,
                source = source,
            )
        }.take(MAX_ENTRIES).toList()
    }

    /** Newest first, capped; exact consecutive duplicates collapse. */
    fun prepend(
        entries: List<HistoryEntry>,
        entry: HistoryEntry,
    ): List<HistoryEntry> {
        val trimmed = entry.copy(text = entry.text.trim())
        if (trimmed.text.isEmpty()) return entries
        if (entries.firstOrNull()?.text == trimmed.text) return entries
        return (listOf(trimmed) + entries).take(MAX_ENTRIES)
    }
}

/**
 * Local-only transcript history in the existing `avatype`
 * SharedPreferences file (same file as the language/pack
 * selection, so upgrades keep everything together). Nothing here
 * leaves the device; there is no sync and no account.
 */
object HistoryStore {
    private const val PREFS = "avatype"
    private const val KEY_HISTORY = "history_entries"
    private const val KEY_KEEP_HISTORY = "keep_history"

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    /** Mirrors desktop: history keeping defaults on, user can stop it. */
    fun keepHistory(context: Context): Boolean =
        prefs(context).getBoolean(KEY_KEEP_HISTORY, true)

    fun setKeepHistory(context: Context, keep: Boolean) {
        prefs(context).edit().putBoolean(KEY_KEEP_HISTORY, keep).apply()
    }

    fun entries(context: Context): List<HistoryEntry> =
        HistoryCodec.decode(prefs(context).getString(KEY_HISTORY, null))

    /**
     * Save one entry when history keeping is on. Returns true when
     * the entry was actually stored, so callers never claim a save
     * that did not happen.
     */
    fun add(context: Context, entry: HistoryEntry): Boolean {
        if (!keepHistory(context)) return false
        if (entry.text.isBlank()) return false
        val updated = HistoryCodec.prepend(entries(context), entry)
        prefs(context).edit()
            .putString(KEY_HISTORY, HistoryCodec.encode(updated))
            .apply()
        return true
    }

    fun remove(context: Context, entry: HistoryEntry) {
        val updated = entries(context).filterNot {
            it.timestampMillis == entry.timestampMillis && it.text == entry.text
        }
        prefs(context).edit()
            .putString(KEY_HISTORY, HistoryCodec.encode(updated))
            .apply()
    }

    fun clear(context: Context) {
        prefs(context).edit().remove(KEY_HISTORY).apply()
    }
}
