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
        // Visual left-to-right rows, ISIRI/Gboard Persian
        // (Arshia's screenshots): ض leftmost, top row ends ج,
        // third row ظ ط ژ ز ر ذ د پ و چ with ژ as its own key
        // and no shift key. Rows must never be RTL-mirrored.
        val rows = KeyboardLayouts.rows(KeyboardLayoutId.PERSIAN)
        assertEquals("ضصثقفغعهخحج", rows[0].joinToString("") { it.label })
        assertEquals("شسیبلاتنمکگ", rows[1].joinToString("") { it.label })
        assertEquals(
            "ظطژزرذدپوچ",
            rows[2].filter { it.type == KeyType.TEXT }
                .joinToString("") { it.label },
        )
        assertEquals(KeyType.BACKSPACE, rows[2].last().type)
        assertTrue(rows.flatten().none { it.type == KeyType.SHIFT })
        assertTrue(KeyboardLayouts.isRtl(KeyboardLayoutId.PERSIAN))
        // All 32 Persian letters are base keys, exactly once.
        val letters = rows.take(3).flatten()
            .filter { it.type == KeyType.TEXT }.map { it.label }
        assertEquals(32, letters.size)
        assertEquals(32, letters.toSet().size)
        val all = rows.flatten()
        // ZWNJ key commits U+200C.
        val zwnj = all.first { it.type == KeyType.ZWNJ }
        assertEquals("‌", zwnj.output)
        // Long-press (shifted) forms: آ ؤ, and ژ is a base key.
        val byLabel = all.associateBy { it.label }
        assertEquals("آ", byLabel.getValue("ا").outputFor(true))
        assertEquals("ؤ", byLabel.getValue("و").outputFor(true))
        assertEquals("ژ", byLabel.getValue("ژ").output)
        // Persian punctuation on the bottom row.
        assertTrue("،" in outputs(KeyboardLayoutId.PERSIAN))
        assertTrue("؟" in outputs(KeyboardLayoutId.PERSIAN))
    }

    @Test
    fun standardNationalLayoutsSpotChecks() {
        fun rowLabels(code: String, row: Int): String =
            KeyboardLayouts73.letterRows(code)!![row]
                .joinToString(" ") { it.label }
        // German QWERTZ with ü/ö/ä base keys, ß long-press.
        assertEquals("q w e r t z u i o p ü", rowLabels("de", 0))
        assertEquals("a s d f g h j k l ö ä", rowLabels("de", 1))
        assertEquals("y x c v b n m", rowLabels("de", 2))
        // French AZERTY.
        assertEquals("a z e r t y u i o p", rowLabels("fr", 0))
        assertEquals("q s d f g h j k l m", rowLabels("fr", 1))
        assertEquals("w x c v b n", rowLabels("fr", 2))
        // Turkish Q: ı/ğ top, ş/i home, ö/ç bottom, İ shift.
        assertEquals("q w e r t y u ı o p ğ", rowLabels("tr", 0))
        assertEquals("a s d f g h j k l ş i", rowLabels("tr", 1))
        assertEquals("z x c v b n m ö ç", rowLabels("tr", 2))
        val turkish = KeyboardLayouts73.letterRows("tr")!!.flatten()
        assertEquals(
            "İ",
            turkish.first { it.label == "i" }.outputFor(true),
        )
        assertEquals(
            "I",
            turkish.first { it.label == "ı" }.outputFor(true),
        )
        // Spanish ñ, Portuguese ç, Scandinavian å/æ/ø, ö/ä.
        assertTrue(rowLabels("es", 1).endsWith("ñ"))
        assertTrue(rowLabels("pt", 1).endsWith("ç"))
        assertEquals("q w e r t y u i o p å", rowLabels("da", 0))
        assertTrue(rowLabels("da", 1).endsWith("æ ø"))
        assertTrue(rowLabels("sv", 1).endsWith("ö ä"))
        assertTrue(rowLabels("no", 1).endsWith("æ ø"))
        // Czech/Hungarian QWERTZ.
        assertTrue(rowLabels("cs", 0).startsWith("q w e r t z"))
        assertTrue(rowLabels("hu", 0).endsWith("ő"))
        assertTrue(rowLabels("hu", 1).endsWith("é á"))
        // Russian ЙЦУКЕН, Ukrainian, Arabic, Hebrew, Greek,
        // Armenian, Georgian, Korean dubeolsik — visual
        // left-to-right, RTL scripts not mirrored.
        assertEquals("й ц у к е н г ш щ з х ъ", rowLabels("ru", 0))
        assertEquals("ф ы в а п р о л д ж э", rowLabels("ru", 1))
        assertEquals("я ч с м и т ь б ю", rowLabels("ru", 2))
        assertTrue(rowLabels("uk", 0).endsWith("ї"))
        assertTrue(rowLabels("uk", 1).contains("і"))
        assertEquals("ض ص ث ق ف غ ع ه خ ح ج د", rowLabels("ar", 0))
        assertEquals("ش س ي ب ل ا ت ن م ك ط", rowLabels("ar", 1))
        assertEquals("ק ר א ט ו ן ם פ", rowLabels("he", 0))
        assertEquals("ς ε ρ τ υ θ ι ο π", rowLabels("el", 0))
        assertEquals("ქ წ ე რ ტ ყ უ ი ო პ", rowLabels("ka", 0))
        assertEquals("ㅂ ㅈ ㄷ ㄱ ㅅ ㅛ ㅕ ㅑ ㅐ ㅔ", rowLabels("ko", 0))
        assertEquals("ㅁ ㄴ ㅇ ㄹ ㅎ ㅗ ㅓ ㅏ ㅣ", rowLabels("ko", 1))
        // Korean shifted tense consonants, Hindi InScript.
        val korean = KeyboardLayouts73.letterRows("ko")!!.flatten()
        assertEquals(
            "ㅃ",
            korean.first { it.label == "ㅂ" }.outputFor(true),
        )
        assertEquals("ौ ै ा ी ू ब ह ग द ज ड ़", rowLabels("hi", 0))
        val hindi = KeyboardLayouts73.letterRows("hi")!!.flatten()
        assertEquals(
            "औ",
            hindi.first { it.label == "ौ" }.outputFor(true),
        )
        assertEquals(
            "अ",
            hindi.first { it.label == "्" }.outputFor(true),
        )
        // Kazakh keeps the full ЙЦУКЕН rows plus its extra
        // letters; Urdu/Kurdish have no duplicate keys and
        // include the letters the old rows dropped.
        assertEquals("й ц у к е н г ш щ з х", rowLabels("kk", 1))
        for (code in listOf("ur", "ku", "kk", "ba", "tg", "bg")) {
            val labels = KeyboardLayouts73.letterRows(code)!!
                .flatten().map { it.label }
            assertEquals(
                "$code duplicate keys",
                labels.size, labels.toSet().size,
            )
        }
        val urdu = KeyboardLayouts73.letterRows("ur")!!.flatten()
            .map { it.label }
        for (letter in listOf("ا", "ب", "پ", "ت", "ج", "چ", "م", "ن")) {
            assertTrue("ur missing $letter", letter in urdu)
        }
        // Georgian/Bulgarian/Macedonian/Serbian shift-layer
        // letters are reachable by long-press.
        fun variant(code: String, label: String): String? =
            KeyboardLayouts73.letterRows(code)!!.flatten()
                .first { it.label == label }.longPressOutput
        assertEquals("თ", variant("ka", "ტ"))
        assertEquals("щ", variant("bg", "ш"))
        assertEquals("ѓ", variant("mk", "г"))
        assertEquals("ђ", variant("sr", "д"))
        assertEquals("غ", variant("ur", "ع"))
        assertEquals("ß", variant("de", "s"))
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
        // RTL scripts are flagged as such (script direction,
        // not key order — rows never mirror).
        for (code in listOf("fa", "ar", "ur", "ku", "he")) {
            assertTrue(code, KeyboardLayouts73.isRtl(code))
        }
        for (code in listOf("en", "ru", "hi", "ja", "zh")) {
            assertFalse(code, KeyboardLayouts73.isRtl(code))
        }
        // German ä/ö/ü are base keys; ß is long-press on s.
        val german = KeyboardLayouts73.letterRows("de")!!.flatten()
        assertTrue(german.any { it.label == "ä" })
        assertTrue(german.any { it.longPressOutput == "ß" })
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
        // shifts to it. Exceptions with an explicit shifted
        // form in the data: Turkish/Azerbaijani i -> İ,
        // Hindi/Marathi InScript pairs, Korean tense jamo.
        // Other caseless keys (Arabic, Hebrew, kana, ...)
        // are unchanged by shift.
        for (language in Languages.all) {
            val rows = KeyboardLayouts73.letterRows(language.code)
                ?: continue // fa/en are hand-tuned, tested above
            for (key in rows.flatten()) {
                val upper = key.label.uppercase()
                if (upper != key.label) {
                    val expected = if (
                        key.label == "i" &&
                        language.code in listOf("tr", "az")
                    ) {
                        "İ"
                    } else {
                        upper
                    }
                    assertEquals(
                        "${language.code}: '${key.label}' shifted",
                        expected, key.outputFor(shiftActive = true),
                    )
                } else if (language.code !in listOf("hi", "mr", "ko")) {
                    assertEquals(
                        "${language.code}: '${key.label}' caseless",
                        key.label, key.outputFor(shiftActive = true),
                    )
                }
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
