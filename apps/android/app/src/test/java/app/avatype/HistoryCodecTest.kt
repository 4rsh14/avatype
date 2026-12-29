package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** JVM unit tests for the pure history encode/decode/cap logic. */
class HistoryCodecTest {
    private fun entry(text: String, at: Long = 1L) = HistoryEntry(
        text = text,
        language = "fa",
        timestampMillis = at,
        source = HistorySource.DICTATION,
    )

    @Test
    fun roundTripPreservesRtlNewlinesAndTabs() {
        val entries = listOf(
            entry("سلام دنیا\nخط دوم\tبا تب", 2L),
            HistoryEntry("hello 🌍", null, 1L, HistorySource.SHARED),
        )
        assertEquals(entries, HistoryCodec.decode(HistoryCodec.encode(entries)))
    }

    @Test
    fun corruptLinesAreSkipped() {
        val raw = "garbage\n" + HistoryCodec.encode(listOf(entry("ok"))) +
            "\n12\tNOPE\tfa\t!!!"
        assertEquals(listOf(entry("ok")), HistoryCodec.decode(raw))
        assertTrue(HistoryCodec.decode(null).isEmpty())
        assertTrue(HistoryCodec.decode("").isEmpty())
    }

    @Test
    fun prependCapsAndCollapsesDuplicates() {
        var entries = emptyList<HistoryEntry>()
        repeat(HistoryCodec.MAX_ENTRIES + 20) { i ->
            entries = HistoryCodec.prepend(entries, entry("t$i", i.toLong()))
        }
        assertEquals(HistoryCodec.MAX_ENTRIES, entries.size)
        assertEquals("t${HistoryCodec.MAX_ENTRIES + 19}", entries.first().text)
        val same = HistoryCodec.prepend(entries, entry(entries.first().text, 999L))
        assertEquals(entries.size, same.size)
        assertEquals(entries, HistoryCodec.prepend(entries, entry("   ")))
    }
}
