package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** JVM tests for clipboard caps/gates and emoji recents. */
class ClipboardHistoryTest {
    @Test
    fun captureGatesRefuse() {
        val entries = listOf(ClipboardEntry("old", 1L))
        // Password field / sensitive clip / toggle off all arrive
        // here as captureAllowed = false.
        assertEquals(
            entries,
            ClipboardHistoryLogic.add(entries, "secret", 2L, false),
        )
        assertEquals(
            entries,
            ClipboardHistoryLogic.add(entries, "   ", 2L, true),
        )
    }

    @Test
    fun addDedupesCapsAndMovesToFront() {
        var entries = emptyList<ClipboardEntry>()
        repeat(ClipboardHistoryLogic.MAX_ENTRIES + 10) { i ->
            entries = ClipboardHistoryLogic.add(
                entries, "clip $i", i.toLong(), true,
            )
        }
        assertEquals(ClipboardHistoryLogic.MAX_ENTRIES, entries.size)
        assertEquals("clip 39", entries.first().text)
        // Re-copying the newest is a no-op; an older one moves up.
        assertEquals(
            entries,
            ClipboardHistoryLogic.add(entries, "clip 39", 100L, true),
        )
        val moved = ClipboardHistoryLogic.add(entries, "clip 20", 101L, true)
        assertEquals("clip 20", moved.first().text)
        assertEquals(1, moved.count { it.text == "clip 20" })
        // Per-entry char cap.
        val huge = ClipboardHistoryLogic.add(
            emptyList(), "x".repeat(10_000), 1L, true,
        )
        assertEquals(
            ClipboardHistoryLogic.MAX_CHARS, huge.first().text.length,
        )
    }

    @Test
    fun encodeDecodeRoundTripAndCorruption() {
        val entries = listOf(
            ClipboardEntry("سلام\nدنیا", 2L),
            ClipboardEntry("hello 🌍", 1L),
        )
        assertEquals(
            entries,
            ClipboardHistoryLogic.decode(
                ClipboardHistoryLogic.encode(entries),
            ),
        )
        assertTrue(ClipboardHistoryLogic.decode(null).isEmpty())
        assertTrue(
            ClipboardHistoryLogic.decode("garbage\n1\t!!!").isEmpty(),
        )
        assertEquals(
            entries.drop(1),
            ClipboardHistoryLogic.remove(entries, entries.first()),
        )
    }

    @Test
    fun emojiCategoriesAndRecents() {
        assertTrue(EmojiData.categories.size >= 6)
        assertTrue(EmojiData.categories.all { it.emojis.isNotEmpty() })
        var recent = emptyList<String>()
        repeat(EmojiData.MAX_RECENT + 5) { recent =
            EmojiData.addRecent(recent, "e$it")
        }
        assertEquals(EmojiData.MAX_RECENT, recent.size)
        assertEquals(
            listOf("🐼", "e36"),
            EmojiData.addRecent(listOf("e36", "🐼"), "🐼").take(2),
        )
    }
}
