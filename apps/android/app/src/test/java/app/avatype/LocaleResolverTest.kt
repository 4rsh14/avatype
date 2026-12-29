package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * JVM unit tests for the pure interface-language resolution:
 * explicit > per-app > system > fallback > English, with
 * unsupported entries skipped rather than fatal.
 */
class LocaleResolverTest {
    @Test
    fun explicitWinsOverEverything() {
        val result = LocaleResolver.resolve(
            explicit = "ar",
            perApp = listOf("fa"),
            system = listOf("fa-IR", "en"),
            fallback = "fa",
        )
        assertEquals("ar", result.language)
        assertEquals(LocaleResolver.Source.EXPLICIT, result.source)
        assertTrue(result.isRtl)
    }

    @Test
    fun perAppWinsOverSystem() {
        val result = LocaleResolver.resolve(
            explicit = null,
            perApp = listOf("en-GB"),
            system = listOf("fa-IR"),
        )
        assertEquals("en", result.language)
        assertEquals(LocaleResolver.Source.PER_APP, result.source)
        assertFalse(result.isRtl)
    }

    @Test
    fun systemListOrderIsRespectedAndUnsupportedSkipped() {
        assertEquals(
            "fa",
            LocaleResolver.resolve(
                explicit = null,
                system = listOf("de-DE", "fa-IR", "en"),
            ).language,
        )
        assertEquals(
            "en",
            LocaleResolver.resolve(
                explicit = null,
                system = listOf("en-US", "fa"),
            ).language,
        )
    }

    @Test
    fun fallbackThenEnglish() {
        val withFallback = LocaleResolver.resolve(
            explicit = null,
            system = listOf("de", "fr"),
            fallback = "ar",
        )
        assertEquals("ar", withFallback.language)
        assertEquals(LocaleResolver.Source.FALLBACK, withFallback.source)

        val plain = LocaleResolver.resolve(
            explicit = null,
            system = listOf("de"),
            fallback = "tr", // unsupported dictation language
        )
        assertEquals("en", plain.language)
        assertEquals(LocaleResolver.Source.DEFAULT, plain.source)
    }

    @Test
    fun corruptExplicitIsIgnoredNotHonoured() {
        val result = LocaleResolver.resolve(
            explicit = "xx-YY",
            system = listOf("fa"),
        )
        assertEquals("fa", result.language)
        assertEquals(LocaleResolver.Source.SYSTEM, result.source)
    }

    @Test
    fun normalization() {
        assertEquals("fa", LocaleResolver.normalize("fa-IR"))
        assertEquals("fa", LocaleResolver.normalize("FA_ir"))
        assertEquals("fa", LocaleResolver.normalize("prs"))
        assertEquals("ar", LocaleResolver.normalize("ar-EG"))
        assertEquals("en", LocaleResolver.normalize("en"))
        assertNull(LocaleResolver.normalize("de"))
        assertNull(LocaleResolver.normalize(""))
        assertNull(LocaleResolver.normalize(null))
        // Country alone never decides: a German locale in Iran
        // stays unsupported, a Persian locale anywhere is Persian.
        assertNull(LocaleResolver.normalize("de-IR"))
        assertEquals("fa", LocaleResolver.normalize("fa-DE"))
    }

    @Test
    fun emptyEverythingIsEnglish() {
        val result = LocaleResolver.resolve(explicit = null)
        assertEquals("en", result.language)
        assertEquals(LocaleResolver.Source.DEFAULT, result.source)
    }
}
