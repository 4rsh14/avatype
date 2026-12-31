package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * JVM unit tests for the 0.5.3 backup/migration codec:
 * round-trip, strict validation, and rejection of files that
 * must never touch live settings.
 */
class BackupTest {

    private fun sample() = BackupData(
        uiLanguage = "fa",
        themeMode = "pure-black",
        accent = "mint",
        customThemeJson = null,
        dictationLanguage = "fa",
        dictationPack = "en-fa",
        keyboardHeight = "tall",
        suggestions = true,
        clipboardHistory = false,
        keyboardLayout = "fa",
        maxDurationSeconds = 600,
        keepHistory = true,
        personalWords = listOf("آواتایپ", "AvaType"),
        recentEmoji = listOf("🐼"),
        installedPacks = listOf("en-fa"),
    )

    @Test
    fun roundTripPreservesEverything() {
        val parsed = parseBackupJson(backupToJson(sample()))
        assertTrue(parsed is BackupParseResult.Ok)
        assertEquals(
            sample(),
            (parsed as BackupParseResult.Ok).backup,
        )
    }

    @Test
    fun customThemeRoundTrips() {
        val theme = CustomTheme(
            id = "mine", name = "Mine", dark = true,
            colors = ThemePresets.PURE_BLACK,
        )
        val backup = sample().copy(
            themeMode = "custom",
            customThemeJson = themeToJson(theme),
        )
        val parsed = parseBackupJson(backupToJson(backup))
        assertTrue(parsed is BackupParseResult.Ok)
        assertEquals(
            backup,
            (parsed as BackupParseResult.Ok).backup,
        )
    }

    @Test
    fun rejectsWrongKindAndSchema() {
        val json = backupToJson(sample())
            .replace("\"avatype-backup\"", "\"other\"")
        assertTrue(
            parseBackupJson(json) is BackupParseResult.Invalid,
        )
        val json2 = backupToJson(sample())
            .replace("\"schemaVersion\": 1", "\"schemaVersion\": 2")
        assertTrue(
            parseBackupJson(json2) is BackupParseResult.Invalid,
        )
    }

    @Test
    fun rejectsUnknownKeysAndBadValues() {
        val unknown = backupToJson(sample())
            .replace(
                "\"modelFilesNote\"",
                "\"evil\": true, \"modelFilesNote\"",
            )
        assertTrue(
            parseBackupJson(unknown) is BackupParseResult.Invalid,
        )
        val badPack = sample().copy(installedPacks = listOf("nope"))
        assertTrue(
            parseBackupJson(backupToJson(badPack))
                is BackupParseResult.Invalid,
        )
        val badWord = sample().copy(
            personalWords = listOf("two words"),
        )
        assertTrue(
            parseBackupJson(backupToJson(badWord))
                is BackupParseResult.Invalid,
        )
        val badAccent = sample().copy(accent = "chartreuse")
        assertTrue(
            parseBackupJson(backupToJson(badAccent))
                is BackupParseResult.Invalid,
        )
        val uncovered = sample().copy(
            dictationLanguage = "fa", dictationPack = "en-km",
        )
        assertTrue(
            parseBackupJson(backupToJson(uncovered))
                is BackupParseResult.Invalid,
        )
    }

    @Test
    fun dictationPerfRoundTripsAndOldBackupsStillImport() {
        val withPerf = sample().copy(dictationPerf = "max")
        val parsed = parseBackupJson(backupToJson(withPerf))
        assertTrue(parsed is BackupParseResult.Ok)
        assertEquals(
            withPerf,
            (parsed as BackupParseResult.Ok).backup,
        )
        // Pre-0.5.4 backup: no dictationPerf key at all. It
        // imports with null, so apply leaves the mode untouched.
        val oldJson = backupToJson(withPerf).lines()
            .filterNot { "\"dictationPerf\"" in it }
            .joinToString("\n")
        val oldParsed = parseBackupJson(oldJson)
        assertTrue(oldParsed is BackupParseResult.Ok)
        assertEquals(
            null,
            (oldParsed as BackupParseResult.Ok).backup.dictationPerf,
        )
        // A present-but-unknown mode rejects the whole file.
        val bad = sample().copy(dictationPerf = "turbo")
        assertTrue(
            parseBackupJson(backupToJson(bad))
                is BackupParseResult.Invalid,
        )
    }

    @Test
    fun rejectsOversizedAndGarbage() {
        assertTrue(
            parseBackupJson(" ".repeat(BACKUP_JSON_MAX_BYTES + 1))
                is BackupParseResult.Invalid,
        )
        assertTrue(
            parseBackupJson("{not json")
                is BackupParseResult.Invalid,
        )
        assertTrue(
            parseBackupJson("[]") is BackupParseResult.Invalid,
        )
    }
}
