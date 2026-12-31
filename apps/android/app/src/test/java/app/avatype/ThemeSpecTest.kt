package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/**
 * JVM unit tests for the 0.5.2 theme system: shipped presets,
 * contrast rules, accent/recording distinguishability, legacy
 * preference migration, and theme JSON v1 parse/validate/export.
 */
class ThemeSpecTest {

    @Test
    fun presetsMatchSharedContract() {
        assertEquals("#000000", colorToHex(ThemePresets.PURE_BLACK.bg))
        assertEquals("#0A0A0A", colorToHex(ThemePresets.PURE_BLACK.surface))
        assertEquals(
            "#141414",
            colorToHex(ThemePresets.PURE_BLACK.surfaceRaised),
        )
        assertEquals("#FFFFFF", colorToHex(ThemePresets.PURE_BLACK.text))
        assertEquals("#A78BFA", colorToHex(ThemePresets.PURE_BLACK.accent))
        assertEquals("#2DD4BF", colorToHex(ThemePresets.PURE_BLACK.recording))
        assertEquals("#121212", colorToHex(ThemePresets.SOFT_DARK.bg))
        assertEquals("#FAFAFA", colorToHex(ThemePresets.LIGHT.bg))
        assertEquals("#6D4AC8", colorToHex(ThemePresets.LIGHT.accent))
        assertEquals("#0F766E", colorToHex(ThemePresets.LIGHT.recording))
    }

    @Test
    fun presetsPassValidation() {
        for (preset in listOf(
            ThemePresets.PURE_BLACK,
            ThemePresets.SOFT_DARK,
            ThemePresets.LIGHT,
        )) {
            assertEquals(emptyList<String>(), validateThemeColors(preset))
        }
    }

    @Test
    fun contrastMathIsSane() {
        val black = parseHexColor("#000000")!!
        val white = parseHexColor("#FFFFFF")!!
        assertEquals(21.0, contrastRatio(black, white), 0.01)
        assertEquals(1.0, contrastRatio(white, white), 0.001)
        assertNull(parseHexColor("FFFFFF"))
        assertNull(parseHexColor("#FFF"))
        assertNull(parseHexColor("#GGGGGG"))
        assertNotNull(parseHexColor("#a78bfa"))
    }

    @Test
    fun everyCuratedAccentKeepsRecordingDistinguishable() {
        for (dark in listOf(true, false)) {
            val base = if (dark) {
                ThemePresets.PURE_BLACK
            } else {
                ThemePresets.LIGHT
            }
            for (accent in CURATED_ACCENTS) {
                val resolved = resolveTheme(
                    if (dark) ThemeMode.PURE_BLACK else ThemeMode.LIGHT,
                    systemDark = dark,
                    accent = AccentChoice.Curated(accent.id),
                )
                assertTrue(
                    "${accent.id} dark=$dark",
                    recordingDistinguishable(resolved.colors),
                )
                assertEquals(
                    "${accent.id} dark=$dark validation",
                    emptyList<String>(),
                    validateThemeColors(resolved.colors),
                )
                assertEquals(base.bg, resolved.colors.bg)
            }
        }
    }

    @Test
    fun mintAccentMovesRecordingToFallback() {
        val resolved = resolveTheme(
            ThemeMode.PURE_BLACK, systemDark = true,
            accent = AccentChoice.Curated("mint"),
        )
        assertEquals("#2DD4BF", colorToHex(resolved.colors.accent))
        assertFalse(
            colorToHex(resolved.colors.recording) == "#2DD4BF",
        )
        assertTrue(recordingDistinguishable(resolved.colors))
    }

    @Test
    fun defaultAccentLeavesPresetExact() {
        val resolved = resolveTheme(
            ThemeMode.PURE_BLACK, systemDark = true,
            accent = AccentChoice.parse(null),
        )
        assertEquals(ThemePresets.PURE_BLACK, resolved.colors)
        assertTrue(resolved.dark)
    }

    @Test
    fun customAccentContrastChecked() {
        assertNull(
            validateCustomAccent("#FF8800", ThemePresets.PURE_BLACK),
        )
        // Near-black on pure black is invisible.
        assertNotNull(
            validateCustomAccent("#111111", ThemePresets.PURE_BLACK),
        )
        assertNotNull(
            validateCustomAccent("orange", ThemePresets.PURE_BLACK),
        )
        // White accent on the light preset is invisible too.
        assertNotNull(
            validateCustomAccent("#FFFFFF", ThemePresets.LIGHT),
        )
    }

    @Test
    fun migrationRespectsExplicitChoices() {
        assertEquals(ThemeMode.PURE_BLACK, migrateThemeMode(null))
        assertEquals(ThemeMode.PURE_BLACK, migrateThemeMode("dark"))
        assertEquals(ThemeMode.PURE_BLACK, migrateThemeMode("pure-black"))
        assertEquals(ThemeMode.LIGHT, migrateThemeMode("light"))
        assertEquals(ThemeMode.SYSTEM, migrateThemeMode("system"))
        assertEquals(ThemeMode.SOFT_DARK, migrateThemeMode("soft-dark"))
        assertEquals(ThemeMode.DYNAMIC, migrateThemeMode("dynamic"))
        assertEquals(ThemeMode.CUSTOM, migrateThemeMode("custom"))
        assertEquals(ThemeMode.PURE_BLACK, migrateThemeMode("junk"))
    }

    @Test
    fun systemAndFallbackResolution() {
        val dark = resolveTheme(
            ThemeMode.SYSTEM, systemDark = true,
            accent = AccentChoice.Curated("violet"),
        )
        assertEquals(ThemePresets.PURE_BLACK, dark.colors)
        val light = resolveTheme(
            ThemeMode.SYSTEM, systemDark = false,
            accent = AccentChoice.Curated("violet"),
        )
        assertEquals(ThemePresets.LIGHT, light.colors)
        // Dynamic without platform colours falls back to system;
        // custom without an imported theme falls back to pure black.
        val dynamic = resolveTheme(
            ThemeMode.DYNAMIC, systemDark = true,
            accent = AccentChoice.Curated("violet"), dynamic = null,
        )
        assertEquals(ThemePresets.PURE_BLACK, dynamic.colors)
        val custom = resolveTheme(
            ThemeMode.CUSTOM, systemDark = false,
            accent = AccentChoice.Curated("violet"), custom = null,
        )
        assertEquals(ThemePresets.PURE_BLACK, custom.colors)
    }

    @Test
    fun accentChoiceStorageRoundTrips() {
        assertEquals(
            AccentChoice.Curated("mint"),
            AccentChoice.parse(AccentChoice.Curated("mint").stored()),
        )
        assertEquals(
            AccentChoice.Custom("#FF8800"),
            AccentChoice.parse("custom:#ff8800"),
        )
        assertEquals(
            AccentChoice.Curated(DEFAULT_ACCENT_ID),
            AccentChoice.parse("nope"),
        )
        assertEquals(
            AccentChoice.Curated(DEFAULT_ACCENT_ID),
            AccentChoice.parse("custom:nothex"),
        )
    }

    private fun validThemeJson(): String = themeToJson(
        CustomTheme(
            id = "midnight-test", name = "Midnight Test", dark = true,
            colors = ThemePresets.SOFT_DARK,
            radius = ThemeRadius(6, 14, 24), spacingUnit = 5,
        ),
    )

    @Test
    fun themeJsonRoundTrips() {
        val result = parseThemeJson(validThemeJson())
        val theme = (result as ThemeParseResult.Ok).theme
        assertEquals("midnight-test", theme.id)
        assertEquals("Midnight Test", theme.name)
        assertTrue(theme.dark)
        assertEquals(ThemePresets.SOFT_DARK, theme.colors)
        assertEquals(ThemeRadius(6, 14, 24), theme.radius)
        assertEquals(5, theme.spacingUnit)
    }

    @Test
    fun themeJsonRejectsBadInput() {
        fun invalid(json: String) {
            assertTrue(
                json.take(60),
                parseThemeJson(json) is ThemeParseResult.Invalid,
            )
        }
        invalid("")
        invalid("not json")
        invalid("{}")
        invalid(validThemeJson().replace("\"schemaVersion\": 1",
            "\"schemaVersion\": 2"))
        invalid(validThemeJson().replace("\"mode\": \"dark\"",
            "\"mode\": \"sepia\""))
        invalid(validThemeJson().replace("#121212", "red"))
        invalid(validThemeJson().replace("\"bg\":", "\"background\":"))
        invalid(validThemeJson().replace(
            "\"spacing\": { \"unit\": 5 }",
            "\"spacing\": { \"unit\": 5 }, \"script\": \"evil()\"",
        ))
        invalid(validThemeJson() + "{}")
        invalid(" ".repeat(THEME_JSON_MAX_BYTES + 1))
        // Duplicate keys are rejected, not last-one-wins.
        invalid(validThemeJson().replace(
            "\"name\": \"Midnight Test\"",
            "\"name\": \"A\", \"name\": \"B\"",
        ))
    }

    @Test
    fun themeJsonRejectsLowContrastAndHiddenRecording() {
        // text == bg: unreadable.
        val unreadable = themeToJson(
            CustomTheme(
                id = "bad", name = "Bad", dark = true,
                colors = ThemePresets.PURE_BLACK.copy(
                    text = ThemePresets.PURE_BLACK.bg,
                ),
            ),
        )
        assertTrue(parseThemeJson(unreadable) is ThemeParseResult.Invalid)
        // recording == accent: recording state would look idle.
        val hidden = themeToJson(
            CustomTheme(
                id = "bad2", name = "Bad 2", dark = true,
                colors = ThemePresets.PURE_BLACK.copy(
                    recording = ThemePresets.PURE_BLACK.accent,
                ),
            ),
        )
        val result = parseThemeJson(hidden)
        assertTrue(result is ThemeParseResult.Invalid)
        assertTrue(
            (result as ThemeParseResult.Invalid).errors
                .any { it.contains("recording") },
        )
    }

    @Test
    fun shippedExampleThemesImportThroughAndroidPath() {
        // Regression (Codex review on PR #26): brand/themes/*.json
        // carry optional author/description, which the core
        // validator accepts; Android must import them unchanged
        // and preserve the metadata on export.
        var dir: File? = File(System.getProperty("user.dir"))
        var themesDir: File? = null
        while (dir != null && themesDir == null) {
            val candidate = File(dir, "brand/themes")
            if (candidate.isDirectory) themesDir = candidate
            dir = dir.parentFile
        }
        val files = themesDir!!.listFiles { f ->
            f.name.endsWith(".json")
        }!!.sortedBy { it.name }
        assertEquals(
            listOf("deep-ocean.json", "graphite.json", "warm-paper.json"),
            files.map { it.name },
        )
        for (file in files) {
            val result = parseThemeJson(file.readText())
            assertTrue(
                "${file.name}: $result",
                result is ThemeParseResult.Ok,
            )
            val theme = (result as ThemeParseResult.Ok).theme
            assertEquals("AvaType", theme.author)
            assertTrue(!theme.description.isNullOrBlank())
            val reparsed = parseThemeJson(themeToJson(theme))
            assertTrue(
                "${file.name} export re-import: $reparsed",
                reparsed is ThemeParseResult.Ok,
            )
            assertEquals(
                theme,
                (reparsed as ThemeParseResult.Ok).theme,
            )
        }
        // Metadata limits match avatype-core.
        val base = files.first().readText()
        assertTrue(
            parseThemeJson(
                base.replace(
                    "\"author\": \"AvaType\"",
                    "\"author\": \"" + "x".repeat(81) + "\"",
                ),
            ) is ThemeParseResult.Invalid,
        )
    }

    @Test
    fun themeIsDarkByMode() {
        assertTrue(themeIsDark(ThemeMode.PURE_BLACK, false, null))
        assertTrue(themeIsDark(ThemeMode.SOFT_DARK, false, null))
        assertFalse(themeIsDark(ThemeMode.LIGHT, true, null))
        assertTrue(themeIsDark(ThemeMode.SYSTEM, true, null))
        assertFalse(themeIsDark(ThemeMode.DYNAMIC, false, null))
        assertFalse(themeIsDark(ThemeMode.CUSTOM, true, false))
        assertTrue(themeIsDark(ThemeMode.CUSTOM, false, null))
    }
}
