package app.avatype

import java.util.Base64

/** One clipboard-history entry. Local only, never synced. */
data class ClipboardEntry(val text: String, val timestampMillis: Long)

/**
 * Pure clipboard-history logic: caps, dedupe, encode/decode.
 *
 * Privacy contract (enforced by the Android glue, decided here):
 * capture is refused when [captureAllowed] is false — that covers
 * password fields ([EditorPolicy.clipboardCaptureAllowed]),
 * clips the source app marked sensitive
 * (`ClipDescription.EXTRA_IS_SENSITIVE`), and the user turning
 * clipboard history off. History is capped and clearable; it is
 * a convenience panel, not an archive of everything copied.
 */
object ClipboardHistoryLogic {
    const val MAX_ENTRIES = 30
    const val MAX_CHARS = 4_000

    /**
     * Newest-first list with [text] added, or [entries] unchanged
     * when capture is not allowed, the text is blank, or it is
     * already the newest entry.
     */
    fun add(
        entries: List<ClipboardEntry>,
        text: String,
        nowMillis: Long,
        captureAllowed: Boolean,
    ): List<ClipboardEntry> {
        if (!captureAllowed) return entries
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return entries
        val capped = trimmed.take(MAX_CHARS)
        if (entries.firstOrNull()?.text == capped) return entries
        // Re-copying an older entry moves it to the front.
        val rest = entries.filterNot { it.text == capped }
        return (listOf(ClipboardEntry(capped, nowMillis)) + rest)
            .take(MAX_ENTRIES)
    }

    fun remove(
        entries: List<ClipboardEntry>,
        entry: ClipboardEntry,
    ): List<ClipboardEntry> = entries.filterNot {
        it.timestampMillis == entry.timestampMillis && it.text == entry.text
    }

    /** One entry per line: `timestamp \t base64(text)`. */
    fun encode(entries: List<ClipboardEntry>): String =
        entries.take(MAX_ENTRIES).joinToString("\n") { entry ->
            val encoded = Base64.getEncoder().encodeToString(
                entry.text.take(MAX_CHARS).toByteArray(Charsets.UTF_8),
            )
            "${entry.timestampMillis}\t$encoded"
        }

    /** Corrupt lines are skipped, never fatal. */
    fun decode(raw: String?): List<ClipboardEntry> {
        if (raw.isNullOrEmpty()) return emptyList()
        return raw.lineSequence().mapNotNull { line ->
            val parts = line.split("\t")
            if (parts.size != 2) return@mapNotNull null
            val timestamp = parts[0].toLongOrNull()
                ?: return@mapNotNull null
            val text = runCatching {
                String(Base64.getDecoder().decode(parts[1]), Charsets.UTF_8)
            }.getOrNull() ?: return@mapNotNull null
            if (text.isEmpty()) return@mapNotNull null
            ClipboardEntry(text, timestamp)
        }.take(MAX_ENTRIES).toList()
    }
}

/**
 * Bundled static emoji set for the picker: categorized, no
 * network, no downloadable packs. Category ids are string keys
 * resolved by the view; the emoji themselves need no i18n.
 */
object EmojiData {
    data class Category(val id: String, val icon: String, val emojis: List<String>)

    const val MAX_RECENT = 32

    val categories: List<Category> = listOf(
        Category("smileys", "😀", listOf(
            "😀", "😁", "😂", "🤣", "😊", "😍", "😘", "😎", "🤔", "😴",
            "🥳", "😇", "🙃", "😉", "😅", "🥹", "😭", "😱", "🤯", "🥴",
            "😤", "🫡", "🤝", "🙏", "👍", "👎", "👏", "🔥", "💯", "✨",
        )),
        Category("people", "🧑", listOf(
            "🧑", "👩", "👨", "👧", "👦", "👶", "🧕", "👳", "👮", "🧑‍💻",
            "🧑‍🎓", "🧑‍🏫", "🧑‍⚕️", "🧑‍🍳", "🧑‍🎨", "🦸", "🧙", "👋", "✌️", "🤞",
            "🫶", "💪", "🧠", "👀", "👂", "👃", "🗣️", "👤", "👥", "🫂",
        )),
        Category("animals", "🐼", listOf(
            "🐶", "🐱", "🐼", "🦊", "🐻", "🐰", "🦁", "🐯", "🐸", "🐵",
            "🦉", "🦅", "🐢", "🐍", "🦋", "🐝", "🐞", "🐠", "🐳", "🦄",
            "🌸", "🌻", "🌹", "🌲", "🍀", "🌙", "⭐", "☀️", "🌧️", "❄️",
        )),
        Category("food", "🍎", listOf(
            "🍎", "🍐", "🍊", "🍋", "🍉", "🍇", "🍓", "🫐", "🍒", "🍑",
            "🥭", "🍍", "🥥", "🥑", "🍅", "🥕", "🌽", "🍞", "🧀", "🍕",
            "🍔", "🍟", "🌮", "🍜", "🍚", "🍰", "🍫", "🍬", "☕", "🍵",
        )),
        Category("activities", "⚽", listOf(
            "⚽", "🏀", "🏐", "🎾", "🏓", "🎮", "🎲", "🎯", "🎸", "🎹",
            "🎤", "🎧", "🎬", "📸", "🎨", "📚", "✏️", "💻", "📱", "⌨️",
            "🚗", "✈️", "🚲", "🏠", "🏖️", "⛰️", "🎉", "🎁", "🏆", "🥇",
        )),
        Category("objects", "💡", listOf(
            "💡", "🔦", "🔋", "💾", "📷", "⏰", "⌛", "🧲", "🔑", "🔒",
            "✂️", "📌", "📎", "🧷", "💰", "💎", "⚖️", "🧰", "🪑", "🛏️",
            "🚿", "🧼", "🪥", "💊", "🩺", "🌡️", "🧯", "🪜", "🧺", "🪣",
        )),
        Category("symbols", "❤️", listOf(
            "❤️", "🧡", "💛", "💚", "💙", "💜", "🖤", "🤍", "💔", "💕",
            "✅", "❌", "⚠️", "❓", "❗", "💤", "💢", "💬", "♻️", "🔞",
            "▶️", "⏸️", "⏹️", "⏩", "⏪", "🔼", "🔽", "➕", "➖", "✖️",
        )),
        Category("flags", "🏳️", listOf(
            "🏳️", "🏴", "🚩", "🏁", "🇮🇷", "🇦🇫", "🇹🇯", "🇮🇶", "🇸🇦", "🇦🇪",
            "🇹🇷", "🇵🇰", "🇮🇳", "🇨🇳", "🇷🇺", "🇬🇧", "🇺🇸", "🇩🇪", "🇫🇷", "🇪🇸",
            "🇮🇹", "🇯🇵", "🇰🇷", "🇧🇷", "🇨🇦", "🇦🇺", "🇪🇬", "🇶🇦", "🇰🇼", "🇱🇧",
        )),
    )

    /** Newest-first recents with [emoji] moved to the front. */
    fun addRecent(recent: List<String>, emoji: String): List<String> =
        (listOf(emoji) + recent.filterNot { it == emoji })
            .take(MAX_RECENT)
}
