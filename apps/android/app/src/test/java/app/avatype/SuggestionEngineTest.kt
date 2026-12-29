package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** JVM tests for prefix completion + spelling correction. */
class SuggestionEngineTest {
    private val english = SuggestionEngine(
        listOf(
            "hello", "help", "helmet", "world", "word", "work",
            "thanks", "thank", "please", "keyboard",
        ),
    )
    private val persian = SuggestionEngine(
        listOf("سلام", "سلامت", "ممنون", "کتاب", "کتاب‌ها", "می‌خواهم"),
    )

    @Test
    fun prefixCompletionInFrequencyOrder() {
        assertEquals(listOf("hello", "help", "helmet"), english.suggest("hel"))
        assertEquals(listOf("thanks", "thank"), english.suggest("than"))
        // Exact match is not suggested back; completions still are.
        assertEquals(listOf("thanks"), english.suggest("thank"))
        assertTrue(english.suggest("").isEmpty())
        assertTrue(english.suggest("zzz").isEmpty())
    }

    @Test
    fun capitalizationIsPreserved() {
        assertEquals("Hello", english.suggest("Hel").first())
    }

    @Test
    fun spellingCorrectionByEditDistance() {
        assertTrue("hello" in english.suggest("helo"))
        assertTrue("keyboard" in english.suggest("keybord"))
        assertEquals(1, SuggestionEngine.editDistance("helo", "hello", 2))
        assertEquals(0, SuggestionEngine.editDistance("same", "same", 1))
        assertTrue(SuggestionEngine.editDistance("abc", "xyz", 1) > 1)
    }

    @Test
    fun personalDictionaryRanksFirst() {
        val engine = SuggestionEngine(
            listOf("hello", "help"),
            personal = setOf("helikopter"),
        )
        assertEquals("helikopter", engine.suggest("hel").first())
        assertTrue(engine.knows("helikopter"))
        assertTrue(engine.knows("hello"))
        assertFalse(engine.knows("unknownword"))
    }

    @Test
    fun persianPrefixAndNormalization() {
        assertEquals(listOf("سلامت"), persian.suggest("سلام"))
        assertTrue("کتاب‌ها" in persian.suggest("کتاب"))
        // Arabic ي/ك fold to Persian ی/ک; ZWNJ-insensitive.
        assertEquals(
            SuggestionEngine.normalize("می‌خواهم"),
            SuggestionEngine.normalize("ميخواهم"),
        )
        assertTrue(persian.knows("مي‌خواهم"))
    }
}
