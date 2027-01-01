package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** JVM tests for layouts, shift, editor policy, word context. */
class KeyboardCoreTest {
    private fun outputs(id: KeyboardLayoutId): List<String> =
        KeyboardLayouts.rows(id).flatten()
            .filter { it.type == KeyType.TEXT }
            .map { it.output }

    @Test
    fun englishLayoutIsQwertyWithEssentials() {
        val rows = KeyboardLayouts.rows(KeyboardLayoutId.ENGLISH)
        assertEquals("qwertyuiop", rows[0].joinToString("") { it.label })
        assertEquals("asdfghjkl", rows[1].joinToString("") { it.label })
        val types = rows.flatten().map { it.type }
        assertTrue(KeyType.SHIFT in types)
        assertTrue(KeyType.BACKSPACE in types)
        assertTrue(KeyType.SPACE in types)
        assertTrue(KeyType.ENTER in types)
        assertTrue(KeyType.LANGUAGE in types)
        assertTrue(KeyType.SYMBOLS in types)
        // Shifted letters are uppercase.
        assertEquals("Q", rows[0][0].outputFor(shiftActive = true))
        assertFalse(KeyboardLayouts.isRtl(KeyboardLayoutId.ENGLISH))
    }

    @Test
    fun persianLayoutIsStandardWithZwnjAndShiftedForms() {
        val rows = KeyboardLayouts.rows(KeyboardLayoutId.PERSIAN)
        assertEquals("ضصثقفغعهخحج", rows[0].joinToString("") { it.label })
        assertEquals("شسیبلاتنمکگ", rows[1].joinToString("") { it.label })
        assertTrue(KeyboardLayouts.isRtl(KeyboardLayoutId.PERSIAN))
        val all = rows.flatten()
        // ZWNJ key commits U+200C.
        val zwnj = all.first { it.type == KeyType.ZWNJ }
        assertEquals("‌", zwnj.output)
        // Shifted forms: آ ژ ؤ.
        val byLabel = all.associateBy { it.label }
        assertEquals("آ", byLabel.getValue("ا").outputFor(true))
        assertEquals("ژ", byLabel.getValue("ز").outputFor(true))
        assertEquals("ؤ", byLabel.getValue("و").outputFor(true))
        // Persian punctuation on the bottom row.
        assertTrue("،" in outputs(KeyboardLayoutId.PERSIAN))
        assertTrue("؟" in outputs(KeyboardLayoutId.PERSIAN))
    }

    @Test
    fun symbolsCoverBothLanguages() {
        val out = outputs(KeyboardLayoutId.SYMBOLS)
        for (expected in listOf(
            "1", "0", "@", "#", "%", "٪", "!", "?", "؟", "؛",
            "«", "»", "،", ".", ",",
        )) {
            assertTrue("$expected missing", expected in out)
        }
        // Shift on digits gives Persian digits.
        val digits = KeyboardLayouts.rows(KeyboardLayoutId.SYMBOLS)[0]
        assertEquals("۱", digits[0].outputFor(true))
        assertEquals("۰", digits[9].outputFor(true))
    }

    @Test
    fun shiftOneShotCapsAndOff() {
        val shift = ShiftController()
        assertEquals(ShiftState.ON, shift.tap(0))
        shift.consumeAfterText()
        assertEquals(ShiftState.OFF, shift.state)
        // Double-tap = caps lock, survives text, tap = off.
        shift.tap(1000)
        assertEquals(ShiftState.CAPS, shift.tap(1200))
        shift.consumeAfterText()
        assertEquals(ShiftState.CAPS, shift.state)
        assertTrue(shift.active)
        assertEquals(ShiftState.OFF, shift.tap(5000))
        // Slow second tap is just off, not caps.
        shift.tap(6000)
        assertEquals(ShiftState.OFF, shift.tap(7000))
    }

    // InputType / EditorInfo raw values (see EditorPolicies).
    private val text = 1
    private val textPassword = 1 or 0x80
    private val textVisiblePassword = 1 or 0x90
    private val textWebPassword = 1 or 0xe0
    private val numberPassword = 2 or 0x10
    private val textNoSuggestions = 1 or 0x00080000
    private val textMultiline = 1 or 0x00020000
    private val textEmail = 1 or 0x20
    private val number = 2
    private val phone = 3

    @Test
    fun passwordFieldsDisableVoiceSuggestionsClipboard() {
        for (inputType in listOf(
            textPassword, textVisiblePassword, textWebPassword,
            numberPassword,
        )) {
            val policy = EditorPolicies.from(inputType, 0, true)
            assertTrue(policy.isPassword)
            assertFalse(policy.voiceAllowed)
            assertFalse(policy.suggestionsAllowed)
            assertFalse(policy.clipboardCaptureAllowed)
        }
    }

    @Test
    fun noSuggestionsAndNonWordFieldsGetNoStrip() {
        assertFalse(
            EditorPolicies.from(textNoSuggestions, 0, true)
                .suggestionsAllowed,
        )
        assertFalse(
            EditorPolicies.from(textEmail, 0, true).suggestionsAllowed,
        )
        assertFalse(
            EditorPolicies.from(number, 0, true).suggestionsAllowed,
        )
        // User toggle off wins everywhere.
        assertFalse(
            EditorPolicies.from(text, 0, false).suggestionsAllowed,
        )
        // Plain text: everything allowed.
        val plain = EditorPolicies.from(text, 0, true)
        assertTrue(plain.suggestionsAllowed)
        assertTrue(plain.voiceAllowed)
        assertTrue(plain.clipboardCaptureAllowed)
        assertNull(plain.initialLayout)
    }

    @Test
    fun numberAndPhoneOpenSymbols() {
        assertEquals(
            KeyboardLayoutId.SYMBOLS,
            EditorPolicies.from(number, 0, true).initialLayout,
        )
        assertEquals(
            KeyboardLayoutId.SYMBOLS,
            EditorPolicies.from(phone, 0, true).initialLayout,
        )
    }

    @Test
    fun enterBehaviourFollowsEditor() {
        // Multiline always commits newline.
        assertTrue(
            EditorPolicies.from(textMultiline, 6, true)
                .enterCommitsNewline,
        )
        // Single-line with IME_ACTION_DONE (6) performs action.
        val done = EditorPolicies.from(text, 6, true)
        assertFalse(done.enterCommitsNewline)
        assertEquals(6, done.imeAction)
        // No action / IME_ACTION_NONE (1) commits newline.
        assertTrue(EditorPolicies.from(text, 0, true).enterCommitsNewline)
        assertTrue(EditorPolicies.from(text, 1, true).enterCommitsNewline)
        // IME_FLAG_NO_ENTER_ACTION forces newline.
        assertTrue(
            EditorPolicies.from(text, 6 or 0x40000000, true)
                .enterCommitsNewline,
        )
    }

    @Test
    fun currentWordExtraction() {
        assertEquals("hello", WordContext.currentWord("say hello"))
        assertEquals("", WordContext.currentWord("say hello "))
        assertEquals("", WordContext.currentWord(""))
        assertEquals("don't", WordContext.currentWord("I don't"))
        assertEquals("می‌خواهم", WordContext.currentWord("من می‌خواهم"))
        assertEquals("سلام", WordContext.currentWord("گفت: سلام"))
        assertTrue(WordContext.isPersianScript("سلام"))
        assertFalse(WordContext.isPersianScript("hello"))
    }

    @Test
    fun everyVoiceLanguageIsTypeable() {
        // 73 voice languages in the manifest; each must have a
        // keyboard layout (fa/en hand-tuned, the rest generated).
        assertEquals(73, Languages.all.size)
        for (language in Languages.all) {
            assertTrue(
                "no keyboard layout for ${language.code}",
                KeyboardLayouts73.supports(language.code),
            )
            if (language.code != "fa" && language.code != "en") {
                val rows = KeyboardLayouts73.letterRows(language.code)
                assertTrue(
                    "empty layout for ${language.code}",
                    !rows.isNullOrEmpty() &&
                        rows.all { it.isNotEmpty() },
                )
            }
        }
        // RTL scripts mirror; Latin/Cyrillic do not.
        for (code in listOf("fa", "ar", "ur", "ku", "he")) {
            assertTrue(code, KeyboardLayouts73.isRtl(code))
        }
        for (code in listOf("en", "ru", "hi", "ja", "zh")) {
            assertFalse(code, KeyboardLayouts73.isRtl(code))
        }
        // Long-press diacritics exist where the language needs them.
        val german = KeyboardLayouts73.letterRows("de")!!.flatten()
        assertTrue(german.any { it.longPressOutput == "ä" })
    }

    @Test
    fun casedScriptLayoutsShiftToUppercase() {
        // Regression (0.5.8): generated script keys were built
        // as KeyDef(it) with no shifted form, so shift yielded
        // no uppercase in the Cyrillic/Greek/Armenian/Georgian
        // layouts. Every key in these layouts is a cased
        // letter and must shift to a distinct uppercase label
        // and output.
        val cased = listOf(
            // Cyrillic
            "ba", "be", "bg", "kk", "ky", "mk", "mn", "ru",
            "sr", "tg", "tt", "uk",
            // Greek, Armenian, Georgian (Mtavruli capitals)
            "el", "hy", "ka",
        )
        for (code in cased) {
            val keys = KeyboardLayouts73.letterRows(code)!!.flatten()
            assertTrue(code, keys.isNotEmpty())
            for (key in keys) {
                val upper = key.label.uppercase()
                assertTrue(
                    "$code: '${key.label}' should be cased",
                    upper != key.label,
                )
                assertEquals(
                    "$code: shifted label of '${key.label}'",
                    upper, key.labelFor(shiftActive = true),
                )
                assertEquals(
                    "$code: shifted output of '${key.label}'",
                    upper, key.outputFor(shiftActive = true),
                )
                assertEquals(key.label, key.outputFor(false))
            }
        }
        // Spot checks, incl. final sigma and extended Cyrillic.
        fun shifted(code: String, label: String): String =
            KeyboardLayouts73.letterRows(code)!!.flatten()
                .first { it.label == label }.outputFor(true)
        assertEquals("Ф", shifted("ru", "ф"))
        assertEquals("Ї", shifted("uk", "ї"))
        assertEquals("Ґ", shifted("uk", "ґ"))
        assertEquals("Џ", shifted("mk", "џ"))
        assertEquals("Ћ", shifted("sr", "ћ"))
        assertEquals("Ҙ", shifted("ba", "ҙ"))
        assertEquals("Σ", shifted("el", "σ"))
        assertEquals("Σ", shifted("el", "ς"))
        assertEquals("Ա", shifted("hy", "ա"))
        assertEquals("\u1C90", shifted("ka", "ა"))
    }

    @Test
    fun shiftUppercasesEveryCasedKeyInAllLayouts() {
        // Invariant over all 71 generated layouts (Latin and
        // script): a key whose label has an uppercase form
        // shifts to it; a caseless key (Arabic, Indic, Hebrew,
        // kana, jamo, ...) is unchanged by shift.
        for (language in Languages.all) {
            val rows = KeyboardLayouts73.letterRows(language.code)
                ?: continue // fa/en are hand-tuned, tested above
            for (key in rows.flatten()) {
                val upper = key.label.uppercase()
                assertEquals(
                    "${language.code}: '${key.label}' shifted label",
                    upper, key.labelFor(shiftActive = true),
                )
                assertEquals(
                    "${language.code}: '${key.label}' shifted output",
                    upper, key.outputFor(shiftActive = true),
                )
            }
        }
    }

    @Test
    fun keyboardGeometryIsResponsive() {
        val phone = KeyboardGeometry.metrics(392f, 1.0f, false)
        // Compact total height, in line with mature keyboards.
        assertTrue(phone.totalHeightDp in 240..290)
        val small = KeyboardGeometry.metrics(320f, 1.0f, false)
        val large = KeyboardGeometry.metrics(480f, 1.0f, false)
        assertTrue(small.rowHeightDp <= phone.rowHeightDp)
        assertTrue(large.rowHeightDp >= phone.rowHeightDp)
        val landscape = KeyboardGeometry.metrics(800f, 1.0f, true)
        assertTrue(landscape.rowHeightDp < phone.rowHeightDp)
        val tall = KeyboardGeometry.metrics(392f, 1.2f, false)
        assertTrue(tall.rowHeightDp > phone.rowHeightDp)
    }
}
