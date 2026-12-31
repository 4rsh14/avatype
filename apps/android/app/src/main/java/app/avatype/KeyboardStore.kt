package app.avatype

import android.content.Context

/** Keyboard height choices; scale applies to key-row height. */
enum class KeyboardHeight(val scale: Float) {
    COMPACT(0.85f), NORMAL(1.0f), TALL(1.2f),
}

/**
 * Local-only keyboard preferences and stores (0.5.0), in the
 * existing `avatype` SharedPreferences file: height, suggestion
 * and clipboard toggles, last layout, personal dictionary,
 * recent emoji, clipboard history and the max recording
 * duration. Nothing here leaves the device; there is no sync,
 * no account and no telemetry. Clipboard history and the
 * personal dictionary are clearable from Settings and from the
 * keyboard panel itself.
 */
object KeyboardStore {
    private const val PREFS = "avatype"
    private const val KEY_HEIGHT = "keyboard_height"
    private const val KEY_SUGGESTIONS = "keyboard_suggestions"
    private const val KEY_CLIPBOARD = "keyboard_clipboard_history"
    private const val KEY_LAYOUT = "keyboard_layout"
    private const val KEY_PERSONAL = "keyboard_personal_dict"
    private const val KEY_RECENT_EMOJI = "keyboard_recent_emoji"
    private const val KEY_CLIPBOARD_ENTRIES = "keyboard_clipboard_entries"
    private const val KEY_MAX_DURATION = "recording_max_duration_seconds"
    private const val KEY_TOOLBAR_CLIPBOARD = "toolbar_clipboard"
    private const val KEY_TOOLBAR_EMOJI = "toolbar_emoji"
    private const val KEY_TOOLBAR_CURSOR = "toolbar_cursor"
    private const val KEY_TOOLBAR_SETTINGS = "toolbar_settings"
    private const val KEY_HAPTICS = "keyboard_haptics"
    private const val KEY_LAYOUT_CODE = "keyboard_layout_code"
    private const val KEY_ENABLED_CODES = "keyboard_enabled_codes"

    /** Personal dictionary cap: a word list, not an archive. */
    const val MAX_PERSONAL_WORDS = 500

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    // -- Height / toggles / layout ------------------------------------

    fun height(context: Context): KeyboardHeight =
        when (prefs(context).getString(KEY_HEIGHT, null)) {
            "compact" -> KeyboardHeight.COMPACT
            "tall" -> KeyboardHeight.TALL
            else -> KeyboardHeight.NORMAL
        }

    fun setHeight(context: Context, height: KeyboardHeight) {
        prefs(context).edit()
            .putString(KEY_HEIGHT, height.name.lowercase()).apply()
    }

    fun suggestionsEnabled(context: Context): Boolean =
        prefs(context).getBoolean(KEY_SUGGESTIONS, true)

    fun setSuggestionsEnabled(context: Context, enabled: Boolean) {
        prefs(context).edit().putBoolean(KEY_SUGGESTIONS, enabled).apply()
    }

    fun clipboardHistoryEnabled(context: Context): Boolean =
        prefs(context).getBoolean(KEY_CLIPBOARD, true)

    fun setClipboardHistoryEnabled(context: Context, enabled: Boolean) {
        val editor = prefs(context).edit()
            .putBoolean(KEY_CLIPBOARD, enabled)
        // Turning it off also erases what was captured: off means off.
        if (!enabled) editor.remove(KEY_CLIPBOARD_ENTRIES)
        editor.apply()
    }

    /** Last letter layout the user typed with (fa/en). */
    fun lastLayout(context: Context): KeyboardLayoutId =
        when (prefs(context).getString(KEY_LAYOUT, null)) {
            "fa" -> KeyboardLayoutId.PERSIAN
            "en" -> KeyboardLayoutId.ENGLISH
            // First run: follow the interface language.
            else -> if (AppPrefs.resolveUiLanguage(context).language == "fa") {
                KeyboardLayoutId.PERSIAN
            } else {
                KeyboardLayoutId.ENGLISH
            }
        }

    fun setLastLayout(context: Context, layout: KeyboardLayoutId) {
        val value = when (layout) {
            KeyboardLayoutId.PERSIAN -> "fa"
            KeyboardLayoutId.ENGLISH -> "en"
            KeyboardLayoutId.SYMBOLS -> return
        }
        prefs(context).edit().putString(KEY_LAYOUT, value).apply()
    }

    /** Which toolbar actions show; voice always stays. */
    fun toolbarConfig(context: Context): ToolbarConfig {
        val p = prefs(context)
        return ToolbarConfig(
            clipboard = p.getBoolean(KEY_TOOLBAR_CLIPBOARD, true),
            emoji = p.getBoolean(KEY_TOOLBAR_EMOJI, true),
            cursor = p.getBoolean(KEY_TOOLBAR_CURSOR, true),
            settings = p.getBoolean(KEY_TOOLBAR_SETTINGS, true),
        )
    }

    fun setToolbarAction(
        context: Context,
        action: ToolbarAction,
        visible: Boolean,
    ) {
        val key = when (action) {
            ToolbarAction.CLIPBOARD -> KEY_TOOLBAR_CLIPBOARD
            ToolbarAction.EMOJI -> KEY_TOOLBAR_EMOJI
            ToolbarAction.CURSOR -> KEY_TOOLBAR_CURSOR
            ToolbarAction.SETTINGS -> KEY_TOOLBAR_SETTINGS
        }
        prefs(context).edit().putBoolean(key, visible).apply()
    }

    fun hapticsEnabled(context: Context): Boolean =
        prefs(context).getBoolean(KEY_HAPTICS, true)

    fun setHapticsEnabled(context: Context, enabled: Boolean) {
        prefs(context).edit().putBoolean(KEY_HAPTICS, enabled).apply()
    }

    /** Last keyboard language code (any of the 73). */
    fun lastLayoutCode(context: Context): String =
        prefs(context).getString(KEY_LAYOUT_CODE, null)
            ?: when (lastLayout(context)) {
                KeyboardLayoutId.PERSIAN -> "fa"
                else -> "en"
            }

    fun setLastLayoutCode(context: Context, code: String) {
        prefs(context).edit().putString(KEY_LAYOUT_CODE, code).apply()
        when (code) {
            "fa" -> setLastLayout(context, KeyboardLayoutId.PERSIAN)
            "en" -> setLastLayout(context, KeyboardLayoutId.ENGLISH)
        }
    }

    /** Languages the globe key cycles through; fa/en by default. */
    fun enabledLayoutCodes(context: Context): List<String> {
        val stored = prefs(context).getString(KEY_ENABLED_CODES, null)
            ?.split(",")?.filter { it.isNotBlank() }
        return if (stored.isNullOrEmpty()) {
            listOf("fa", "en")
        } else {
            stored
        }
    }

    fun setEnabledLayoutCodes(context: Context, codes: List<String>) {
        prefs(context).edit()
            .putString(KEY_ENABLED_CODES, codes.joinToString(","))
            .apply()
    }

    // -- Personal dictionary -------------------------------------------

    fun personalWords(context: Context): Set<String> =
        prefs(context).getString(KEY_PERSONAL, null)
            ?.lineSequence()
            ?.map { it.trim() }
            ?.filter { it.isNotEmpty() }
            ?.toSet()
            ?: emptySet()

    /** Add a word; returns false when blank or already present. */
    fun addPersonalWord(context: Context, word: String): Boolean {
        val trimmed = word.trim()
        if (trimmed.isEmpty() || trimmed.any { it.isWhitespace() }) {
            return false
        }
        val words = personalWords(context)
        if (words.any {
                SuggestionEngine.normalize(it) ==
                    SuggestionEngine.normalize(trimmed)
            }
        ) {
            return false
        }
        val updated = (listOf(trimmed) + words).take(MAX_PERSONAL_WORDS)
        prefs(context).edit()
            .putString(KEY_PERSONAL, updated.joinToString("\n")).apply()
        return true
    }

    fun clearPersonalWords(context: Context) {
        prefs(context).edit().remove(KEY_PERSONAL).apply()
    }

    // -- Recent emoji ----------------------------------------------------

    fun recentEmoji(context: Context): List<String> =
        prefs(context).getString(KEY_RECENT_EMOJI, null)
            ?.split(" ")
            ?.filter { it.isNotEmpty() }
            ?.take(EmojiData.MAX_RECENT)
            ?: emptyList()

    fun addRecentEmoji(context: Context, emoji: String) {
        val updated = EmojiData.addRecent(recentEmoji(context), emoji)
        prefs(context).edit()
            .putString(KEY_RECENT_EMOJI, updated.joinToString(" "))
            .apply()
    }

    // -- Clipboard history ----------------------------------------------

    fun clipboardEntries(context: Context): List<ClipboardEntry> =
        ClipboardHistoryLogic.decode(
            prefs(context).getString(KEY_CLIPBOARD_ENTRIES, null),
        )

    /**
     * Capture [text] if every gate allows it. [fieldAllowsCapture]
     * is the current editor's policy (false in password fields);
     * [clipSensitive] is the source app's sensitive marking.
     */
    fun captureClipboard(
        context: Context,
        text: String,
        fieldAllowsCapture: Boolean,
        clipSensitive: Boolean,
    ): Boolean {
        val allowed = clipboardHistoryEnabled(context) &&
            fieldAllowsCapture && !clipSensitive
        val before = clipboardEntries(context)
        val after = ClipboardHistoryLogic.add(
            before, text, System.currentTimeMillis(), allowed,
        )
        if (after == before) return false
        prefs(context).edit()
            .putString(
                KEY_CLIPBOARD_ENTRIES,
                ClipboardHistoryLogic.encode(after),
            )
            .apply()
        return true
    }

    fun removeClipboardEntry(context: Context, entry: ClipboardEntry) {
        val updated = ClipboardHistoryLogic.remove(
            clipboardEntries(context), entry,
        )
        prefs(context).edit()
            .putString(
                KEY_CLIPBOARD_ENTRIES,
                ClipboardHistoryLogic.encode(updated),
            )
            .apply()
    }

    fun clearClipboardHistory(context: Context) {
        prefs(context).edit().remove(KEY_CLIPBOARD_ENTRIES).apply()
    }

    // -- Long recording ---------------------------------------------------

    /**
     * Max dictation duration in seconds; 0 = unlimited (the
     * storage guard in [RecordingGuard] still applies). Default
     * is unlimited: the old fixed 120 s cap is gone.
     */
    fun maxDurationSeconds(context: Context): Int {
        val stored = prefs(context).getInt(KEY_MAX_DURATION, 0)
        return if (stored in RecordingGuard.DURATION_CHOICES_SECONDS) {
            stored
        } else {
            0
        }
    }

    fun setMaxDurationSeconds(context: Context, seconds: Int) {
        if (seconds !in RecordingGuard.DURATION_CHOICES_SECONDS) return
        prefs(context).edit().putInt(KEY_MAX_DURATION, seconds).apply()
    }
}

/**
 * Lazily loaded bundled wordlists + suggestion engines. Loaded
 * once per process from assets (a few KB); personal words are
 * re-read when the IME starts input so additions apply at once.
 */
object Wordlists {
    @Volatile
    private var englishWords: List<String>? = null

    @Volatile
    private var persianWords: List<String>? = null

    private fun load(context: Context, asset: String): List<String> =
        runCatching {
            context.assets.open(asset).bufferedReader().useLines { lines ->
                lines.map { it.trim() }.filter { it.isNotEmpty() }.toList()
            }
        }.getOrDefault(emptyList())

    // Cached engines; rebuilt only when the personal set changes.
    @Volatile
    private var cachedEn: Pair<Set<String>, SuggestionEngine>? = null

    @Volatile
    private var cachedFa: Pair<Set<String>, SuggestionEngine>? = null

    fun engineFor(context: Context, persianScript: Boolean): SuggestionEngine {
        val personal = KeyboardStore.personalWords(context)
            .filter { WordContext.isPersianScript(it) == persianScript }
            .toSet()
        val cached = if (persianScript) cachedFa else cachedEn
        if (cached != null && cached.first == personal) return cached.second
        val words = if (persianScript) {
            persianWords
                ?: load(context, "wordlist_fa.txt").also { persianWords = it }
        } else {
            englishWords
                ?: load(context, "wordlist_en.txt").also { englishWords = it }
        }
        val engine = SuggestionEngine(words, personal)
        if (persianScript) {
            cachedFa = personal to engine
        } else {
            cachedEn = personal to engine
        }
        return engine
    }
}
