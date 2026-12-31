package app.avatype

import android.annotation.SuppressLint
import android.content.Context

/**
 * Backup / migration file (0.5.3): settings, personal
 * dictionary, theme and the installed-model list as one
 * data-only JSON document, so the one-time uninstall a
 * differently-signed old build forces (Android's "App not
 * installed as package conflicts with an existing package")
 * loses nothing except the model re-download.
 *
 * Deliberately NOT included: dictation history and clipboard
 * history (private content, not settings) and the model files
 * themselves (tens of MB each; the pack list tells the new
 * install exactly what to re-download, and the files live in
 * the app-private `models/` folder for manual copy on rooted /
 * adb-accessible setups).
 *
 * Validation mirrors theme import: size cap, strict schema,
 * unknown keys rejected, every value range-checked, and an
 * invalid file changes nothing — [BackupStore.apply] is only
 * called with a fully validated [BackupData] and writes all
 * keys in one SharedPreferences commit.
 */
data class BackupData(
    val uiLanguage: String?,
    val themeMode: String,
    val accent: String,
    val customThemeJson: String?,
    val dictationLanguage: String?,
    val dictationPack: String?,
    val keyboardHeight: String,
    val suggestions: Boolean,
    val clipboardHistory: Boolean,
    val keyboardLayout: String?,
    val maxDurationSeconds: Int,
    val keepHistory: Boolean,
    val personalWords: List<String>,
    val recentEmoji: List<String>,
    val installedPacks: List<String>,
    /**
     * Dictation perf mode id (0.5.4). Null in backups written
     * before the setting existed; applying one leaves the
     * current mode untouched instead of resetting it.
     */
    val dictationPerf: String? = null,
)

const val BACKUP_JSON_MAX_BYTES = 256 * 1024
const val BACKUP_SCHEMA_VERSION = 1

sealed interface BackupParseResult {
    data class Ok(val backup: BackupData) : BackupParseResult
    data class Invalid(val errors: List<String>) : BackupParseResult
}

private fun backupJsonString(value: String): String = buildString {
    append('"')
    for (ch in value) {
        when (ch) {
            '"' -> append("\\\"")
            '\\' -> append("\\\\")
            '\n' -> append("\\n")
            '\r' -> append("\\r")
            '\t' -> append("\\t")
            else -> if (ch < ' ') {
                append("\\u%04x".format(ch.code))
            } else {
                append(ch)
            }
        }
    }
    append('"')
}

private fun backupJsonStringOrNull(value: String?): String =
    value?.let { backupJsonString(it) } ?: "null"

private fun backupJsonArray(values: List<String>): String =
    values.joinToString(", ", "[", "]") { backupJsonString(it) }

/** Serialize a backup as schema-v1 JSON (pretty, stable order). */
fun backupToJson(backup: BackupData): String = """
    {
      "schemaVersion": $BACKUP_SCHEMA_VERSION,
      "kind": "avatype-backup",
      "uiLanguage": ${backupJsonStringOrNull(backup.uiLanguage)},
      "themeMode": ${backupJsonString(backup.themeMode)},
      "accent": ${backupJsonString(backup.accent)},
      "customThemeJson": ${backupJsonStringOrNull(backup.customThemeJson)},
      "dictationLanguage": ${backupJsonStringOrNull(backup.dictationLanguage)},
      "dictationPack": ${backupJsonStringOrNull(backup.dictationPack)},
      "keyboardHeight": ${backupJsonString(backup.keyboardHeight)},
      "suggestions": ${backup.suggestions},
      "clipboardHistory": ${backup.clipboardHistory},
      "keyboardLayout": ${backupJsonStringOrNull(backup.keyboardLayout)},
      "maxDurationSeconds": ${backup.maxDurationSeconds},
      "keepHistory": ${backup.keepHistory},
      "personalWords": ${backupJsonArray(backup.personalWords)},
      "recentEmoji": ${backupJsonArray(backup.recentEmoji)},
      "installedPacks": ${backupJsonArray(backup.installedPacks)},
      "dictationPerf": ${backupJsonStringOrNull(backup.dictationPerf)},
      "modelFilesNote": "Model files are not in this backup. They live in the app-private models/ folder; re-download the packs in installedPacks after reinstall."
    }
""".trimIndent() + "\n"

/**
 * Parse + validate backup JSON v1. Pure (no Android types) so
 * it is JVM unit-testable. Any error rejects the whole file.
 */
fun parseBackupJson(text: String): BackupParseResult {
    if (text.toByteArray(Charsets.UTF_8).size > BACKUP_JSON_MAX_BYTES) {
        return BackupParseResult.Invalid(
            listOf("backup file is larger than 256KiB"),
        )
    }
    val root = try {
        JsonParser(text).parseDocument()
    } catch (e: JsonException) {
        return BackupParseResult.Invalid(
            listOf("invalid JSON: ${e.message}"),
        )
    }
    val obj = root as? JsonValue.Obj
        ?: return BackupParseResult.Invalid(
            listOf("backup must be a JSON object"),
        )
    val errors = mutableListOf<String>()
    val allowedKeys = setOf(
        "schemaVersion", "kind", "uiLanguage", "themeMode",
        "accent", "customThemeJson", "dictationLanguage",
        "dictationPack", "keyboardHeight", "suggestions",
        "clipboardHistory", "keyboardLayout", "maxDurationSeconds",
        "keepHistory", "personalWords", "recentEmoji",
        "installedPacks", "modelFilesNote", "dictationPerf",
    )
    for (key in obj.entries.keys) {
        if (key !in allowedKeys) errors += "unknown key \"$key\""
    }
    val schema = (obj.entries["schemaVersion"] as? JsonValue.Num)?.value
    if (schema != BACKUP_SCHEMA_VERSION.toDouble()) {
        errors += "schemaVersion must be $BACKUP_SCHEMA_VERSION"
    }
    val kind = (obj.entries["kind"] as? JsonValue.Str)?.value
    if (kind != "avatype-backup") {
        errors += "kind must be \"avatype-backup\""
    }

    fun optionalString(
        field: String,
        maxChars: Int,
        allowWhitespaceControls: Boolean = false,
    ): String? {
        val raw = obj.entries[field] ?: return null
        if (raw is JsonValue.Null) return null
        val value = (raw as? JsonValue.Str)?.value
        if (value == null || value.length > maxChars ||
            value.any {
                it.isISOControl() &&
                    !(allowWhitespaceControls && it in "\n\r\t")
            }
        ) {
            errors += "$field must be a string up to $maxChars chars"
            return null
        }
        return value
    }

    fun requiredString(field: String, allowed: Set<String>): String {
        val value = (obj.entries[field] as? JsonValue.Str)?.value
        if (value == null || value !in allowed) {
            errors += "$field must be one of ${allowed.joinToString()}"
            return allowed.first()
        }
        return value
    }

    fun requiredBool(field: String): Boolean {
        val value = (obj.entries[field] as? JsonValue.Bool)?.value
        if (value == null) errors += "$field must be true or false"
        return value ?: false
    }

    fun stringList(
        field: String,
        maxItems: Int,
        maxChars: Int,
        itemOk: (String) -> Boolean,
        itemRule: String,
    ): List<String> {
        val raw = obj.entries[field] as? JsonValue.Arr
        if (raw == null) {
            errors += "$field must be an array of strings"
            return emptyList()
        }
        if (raw.items.size > maxItems) {
            errors += "$field has more than $maxItems entries"
        }
        val values = raw.items.mapNotNull {
            (it as? JsonValue.Str)?.value
        }
        if (values.size != raw.items.size) {
            errors += "$field must contain only strings"
        }
        for (value in values) {
            if (value.isEmpty() || value.length > maxChars ||
                value.any { it.isISOControl() } || !itemOk(value)
            ) {
                errors += "$field entry \"$value\" is invalid: $itemRule"
            }
        }
        return values.distinct()
    }

    val uiLanguage = optionalString("uiLanguage", 8)
    if (uiLanguage != null &&
        LocaleResolver.normalize(uiLanguage) != uiLanguage
    ) {
        errors += "uiLanguage must be fa, en or ar"
    }
    val themeMode = requiredString(
        "themeMode",
        ThemeMode.entries.map { it.id }.toSet(),
    )
    val accentRaw = optionalString("accent", 32)
    val accent = accentRaw?.let { AccentChoice.parse(it).stored() }
    if (accentRaw == null || accent != accentRaw) {
        errors += "accent must be a curated accent id or custom:#RRGGBB"
    }
    // The embedded theme is pretty-printed JSON: newlines are
    // part of the document, not control-character smuggling.
    val customThemeJson = optionalString(
        "customThemeJson", THEME_JSON_MAX_BYTES,
        allowWhitespaceControls = true,
    )
    if (customThemeJson != null &&
        parseThemeJson(customThemeJson) !is ThemeParseResult.Ok
    ) {
        errors += "customThemeJson is not a valid theme"
    }
    if (themeMode == ThemeMode.CUSTOM.id && customThemeJson == null) {
        errors += "themeMode custom needs customThemeJson"
    }
    val dictationLanguage = optionalString("dictationLanguage", 16)
    if (dictationLanguage != null &&
        Languages.byCode(dictationLanguage) == null
    ) {
        errors += "dictationLanguage is not a supported language"
    }
    val dictationPack = optionalString("dictationPack", 64)
    if (dictationPack != null &&
        dictationPack !in ModelPacks.allPackIds
    ) {
        errors += "dictationPack is not a known model pack"
    }
    if (dictationLanguage != null && dictationPack != null &&
        dictationPack !in ModelPacks.coveringPacks(dictationLanguage)
    ) {
        errors += "dictationPack does not cover dictationLanguage"
    }
    val keyboardHeight = requiredString(
        "keyboardHeight", setOf("compact", "normal", "tall"),
    )
    val suggestions = requiredBool("suggestions")
    val clipboardHistory = requiredBool("clipboardHistory")
    val keyboardLayout = optionalString("keyboardLayout", 8)
    if (keyboardLayout != null && keyboardLayout !in setOf("fa", "en")) {
        errors += "keyboardLayout must be fa or en"
    }
    val maxDurationRaw =
        (obj.entries["maxDurationSeconds"] as? JsonValue.Num)?.value
    val maxDuration = maxDurationRaw?.toInt()
    if (maxDurationRaw == null || maxDuration == null ||
        maxDurationRaw % 1.0 != 0.0 ||
        maxDuration !in RecordingGuard.DURATION_CHOICES_SECONDS
    ) {
        errors += "maxDurationSeconds is not a supported choice"
    }
    val keepHistory = requiredBool("keepHistory")
    val personalWords = stringList(
        "personalWords", KeyboardStore.MAX_PERSONAL_WORDS, 64,
        itemOk = { word -> word.none { it.isWhitespace() } },
        itemRule = "single word, no whitespace",
    )
    val recentEmoji = stringList(
        "recentEmoji", EmojiData.MAX_RECENT, 16,
        itemOk = { true },
        itemRule = "short emoji string",
    )
    val installedPacks = stringList(
        "installedPacks", ModelPacks.allPackIds.size, 64,
        itemOk = { pack -> pack in ModelPacks.allPackIds },
        itemRule = "known model pack id",
    )
    optionalString("modelFilesNote", 512)
    // Optional for pre-0.5.4 backups; when present it must be a
    // known mode id exactly (no silent parse fallback here: a
    // backup is validated strictly or rejected whole).
    val dictationPerf = optionalString("dictationPerf", 16)
    if (dictationPerf != null &&
        DictationPerfMode.entries.none { it.id == dictationPerf }
    ) {
        errors += "dictationPerf must be auto, low, balanced or max"
    }

    if (errors.isNotEmpty()) return BackupParseResult.Invalid(errors)
    return BackupParseResult.Ok(
        BackupData(
            uiLanguage = uiLanguage,
            themeMode = themeMode,
            accent = accent!!,
            customThemeJson = customThemeJson,
            dictationLanguage = dictationLanguage,
            dictationPack = dictationPack,
            keyboardHeight = keyboardHeight,
            suggestions = suggestions,
            clipboardHistory = clipboardHistory,
            keyboardLayout = keyboardLayout,
            maxDurationSeconds = maxDuration!!,
            keepHistory = keepHistory,
            personalWords = personalWords,
            recentEmoji = recentEmoji,
            installedPacks = installedPacks,
            dictationPerf = dictationPerf,
        ),
    )
}

/** Collect/apply a backup against the live stores. */
object BackupStore {
    private const val PREFS = "avatype"

    fun collect(context: Context): BackupData {
        val selection = EngineHolder.selectionOrNull(context)
        return BackupData(
            uiLanguage = AppPrefs.explicitUiLanguage(context),
            themeMode = AppPrefs.themeMode(context).id,
            accent = AppPrefs.accentChoice(context).stored(),
            customThemeJson = AppPrefs.customTheme(context)
                ?.let { themeToJson(it) },
            dictationLanguage = selection?.language,
            dictationPack = selection?.pack,
            keyboardHeight = KeyboardStore.height(context)
                .name.lowercase(),
            suggestions = KeyboardStore.suggestionsEnabled(context),
            clipboardHistory =
                KeyboardStore.clipboardHistoryEnabled(context),
            keyboardLayout = when (KeyboardStore.lastLayout(context)) {
                KeyboardLayoutId.PERSIAN -> "fa"
                KeyboardLayoutId.ENGLISH -> "en"
                KeyboardLayoutId.SYMBOLS -> null
            },
            maxDurationSeconds =
                KeyboardStore.maxDurationSeconds(context),
            keepHistory = HistoryStore.keepHistory(context),
            personalWords = KeyboardStore.personalWords(context)
                .sorted(),
            recentEmoji = KeyboardStore.recentEmoji(context),
            installedPacks = EngineHolder.installedPacks(context)
                .sorted(),
            dictationPerf = AppPrefs.dictationPerfMode(context).id,
        )
    }

    /**
     * Write every key in one commit. Call only with a validated
     * backup; a failed commit leaves the previous settings as
     * they were. Returns the packs from the backup that are not
     * installed here yet (the re-download list).
     */
    // commit(), not apply(): the whole backup must land or
    // none of it, and the caller reports failure synchronously.
    @SuppressLint("ApplySharedPref")
    fun apply(context: Context, backup: BackupData): List<String>? {
        val prefs = context.getSharedPreferences(
            PREFS, Context.MODE_PRIVATE,
        )
        val editor = prefs.edit()
        if (backup.uiLanguage == null) {
            editor.remove("ui_language_explicit")
        } else {
            editor.putString("ui_language_explicit", backup.uiLanguage)
        }
        editor.putString("theme_mode", backup.themeMode)
        editor.putString("theme_accent", backup.accent)
        if (backup.customThemeJson == null) {
            editor.remove("custom_theme_json")
            editor.remove("custom_theme_dark")
        } else {
            val theme = (parseThemeJson(backup.customThemeJson)
                as ThemeParseResult.Ok).theme
            editor.putString("custom_theme_json", backup.customThemeJson)
            editor.putBoolean("custom_theme_dark", theme.dark)
        }
        if (backup.dictationLanguage == null ||
            backup.dictationPack == null
        ) {
            editor.remove("language")
            editor.remove("pack")
        } else {
            editor.putString("language", backup.dictationLanguage)
            editor.putString("pack", backup.dictationPack)
        }
        editor.putString("keyboard_height", backup.keyboardHeight)
        editor.putBoolean("keyboard_suggestions", backup.suggestions)
        editor.putBoolean(
            "keyboard_clipboard_history", backup.clipboardHistory,
        )
        if (!backup.clipboardHistory) {
            editor.remove("keyboard_clipboard_entries")
        }
        if (backup.keyboardLayout == null) {
            editor.remove("keyboard_layout")
        } else {
            editor.putString("keyboard_layout", backup.keyboardLayout)
        }
        editor.putInt(
            "recording_max_duration_seconds",
            backup.maxDurationSeconds,
        )
        editor.putBoolean("keep_history", backup.keepHistory)
        if (backup.personalWords.isEmpty()) {
            editor.remove("keyboard_personal_dict")
        } else {
            editor.putString(
                "keyboard_personal_dict",
                backup.personalWords.joinToString("\n"),
            )
        }
        if (backup.recentEmoji.isEmpty()) {
            editor.remove("keyboard_recent_emoji")
        } else {
            editor.putString(
                "keyboard_recent_emoji",
                backup.recentEmoji.joinToString(" "),
            )
        }
        if (backup.dictationPerf != null) {
            editor.putString("dictation_perf", backup.dictationPerf)
        }
        editor.putBoolean("onboarding_done", true)
        if (!editor.commit()) return null
        // Apply the interface language through AppCompat as well
        // (per-app locale on Android 13+); recreates activities.
        AppPrefs.setExplicitUiLanguage(context, backup.uiLanguage)
        val installed = EngineHolder.installedPacks(context)
        return backup.installedPacks.filter { it !in installed }
    }
}
