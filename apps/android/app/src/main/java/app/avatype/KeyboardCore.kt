package app.avatype

/**
 * Pure keyboard logic for the AvaType IME (0.5.0): layout
 * definitions, shift state, editor-field policy and current-word
 * extraction. No Android imports on purpose — everything here is
 * JVM unit-testable, and the Android glue ([KeyboardView],
 * [AvaTypeImeService]) only renders these definitions and feeds
 * raw `EditorInfo` integers in.
 *
 * Voice stays primary in the IME; this keyboard is the typing
 * fallback so users no longer have to switch keyboards to edit.
 */

/** What a key does when tapped. [TEXT] commits [KeyDef.output]. */
enum class KeyType {
    TEXT, SHIFT, BACKSPACE, ENTER, SPACE, LANGUAGE, SYMBOLS,
    LETTERS, ZWNJ, CURSOR_LEFT, CURSOR_RIGHT,
}

/**
 * One key. [shiftedLabel]/[shiftedOutput] apply while shift or
 * caps-lock is active; when absent the unshifted value is used
 * (Persian letters mostly have no case, only a few shifted forms).
 * [weight] is the relative width inside its row.
 */
data class KeyDef(
    val label: String,
    val output: String = label,
    val type: KeyType = KeyType.TEXT,
    val weight: Float = 1f,
    val shiftedLabel: String? = null,
    val shiftedOutput: String? = null,
    /** Long-press variants (diacritics); first char is used. */
    val longPressOutput: String? = null,
) {
    fun labelFor(shiftActive: Boolean): String =
        if (shiftActive) shiftedLabel ?: label else label

    fun outputFor(shiftActive: Boolean): String =
        if (shiftActive) shiftedOutput ?: output else output
}

enum class KeyboardLayoutId { ENGLISH, PERSIAN, SYMBOLS }

/**
 * Static layout definitions: English QWERTY, Persian, symbols.
 * Bottom rows follow modern-keyboard proportions: a wide
 * spacebar (about a third to 43% of the row), 1.4–1.5-weight
 * 123/enter keys, and a dedicated 1.8-weight ZWNJ key next to
 * the Persian spacebar so نیم‌فاصله stays one tap away
 * without squeezing the spacebar.
 */
object KeyboardLayouts {
    /**
     * True for RTL-script layouts. This describes the script
     * (for UI chrome/text), NOT key order: key rows are
     * physical positions and always render left-to-right.
     */
    fun isRtl(id: KeyboardLayoutId): Boolean =
        id == KeyboardLayoutId.PERSIAN

    fun rows(id: KeyboardLayoutId): List<List<KeyDef>> = when (id) {
        KeyboardLayoutId.ENGLISH -> english()
        KeyboardLayoutId.PERSIAN -> persian()
        KeyboardLayoutId.SYMBOLS -> symbols()
    }

    private fun letters(row: String): List<KeyDef> =
        row.map { ch ->
            KeyDef(
                label = ch.toString(),
                shiftedLabel = ch.uppercaseChar().toString(),
                shiftedOutput = ch.uppercaseChar().toString(),
            )
        }

    private fun english(): List<List<KeyDef>> = listOf(
        letters("qwertyuiop"),
        letters("asdfghjkl"),
        listOf(KeyDef("⇧", type = KeyType.SHIFT, weight = 1.5f)) +
            letters("zxcvbnm") +
            KeyDef("⌫", type = KeyType.BACKSPACE, weight = 1.5f),
        listOf(
            KeyDef("123", type = KeyType.SYMBOLS, weight = 1.5f),
            KeyDef("🌐", type = KeyType.LANGUAGE, weight = 1.0f),
            KeyDef(","),
            KeyDef("", output = " ", type = KeyType.SPACE, weight = 4.6f),
            KeyDef("."),
            KeyDef("⏎", type = KeyType.ENTER, weight = 1.5f),
        ),
    )

    /**
     * Standard Persian arrangement (ISIRI / Gboard Persian),
     * rows in VISUAL left-to-right order — physical key
     * positions, ض leftmost, exactly as Arshia's Gboard
     * screenshots show. The keyboard must never be mirrored
     * for RTL: [KeyboardView] forces LTR layout direction
     * for the key rows (0.5.8 fix; before that the RTL
     * container reversed every row, so the top row appeared
     * to start چ ح خ ه ع from the left).
     *
     * All 32 Persian letters are base keys: top row ends ج,
     * third row is ظ ط ژ ز ر ذ د پ و چ — ژ is its own key
     * (third from the left, its physical C position), not a
     * shifted ز, and there is no shift key, as in Gboard.
     * The shifted forms below are the long-press layer:
     * آ ؤ ئ ة ي ك ى ء إ أ « » and the common vowel marks.
     * ZWNJ (نیم‌فاصله, U+200C) gets its own key: it is
     * essential for correct Persian (می‌خواهم، کتاب‌ها) and
     * must not hide behind a long-press.
     */
    private fun persian(): List<List<KeyDef>> {
        fun fa(label: String, shifted: String? = null) = KeyDef(
            label = label,
            shiftedLabel = shifted,
            shiftedOutput = shifted,
        )
        return listOf(
            listOf(
                fa("ض", "ّ"), fa("ص", "ً"), fa("ث", "ٌ"), fa("ق", "ٍ"),
                fa("ف", "َ"), fa("غ", "ُ"), fa("ع", "ِ"), fa("ه", "ة"),
                fa("خ"), fa("ح"), fa("ج", "»"),
            ),
            listOf(
                fa("ش"), fa("س", "ئ"), fa("ی", "ي"), fa("ب", "إ"),
                fa("ل", "أ"), fa("ا", "آ"), fa("ت", "ـ"), fa("ن", "ى"),
                fa("م", "ء"), fa("ک", "ك"), fa("گ"),
            ),
            listOf(
                fa("ظ"), fa("ط"), fa("ژ"), fa("ز"), fa("ر"),
                fa("ذ"), fa("د"), fa("پ"), fa("و", "ؤ"), fa("چ", "«"),
            ) + KeyDef("⌫", type = KeyType.BACKSPACE, weight = 1.3f),
            listOf(
                KeyDef("۱۲۳", type = KeyType.SYMBOLS, weight = 1.3f),
                KeyDef("🌐", type = KeyType.LANGUAGE, weight = 1.0f),
                KeyDef(
                    "نیم‌فاصله", output = "‌", type = KeyType.ZWNJ,
                    weight = 1.5f,
                ),
                KeyDef("", output = " ", type = KeyType.SPACE, weight = 3.6f),
                KeyDef("،", weight = 0.85f),
                KeyDef("؟", weight = 0.85f),
                KeyDef("⏎", type = KeyType.ENTER, weight = 1.3f),
            ),
        )
    }

    /**
     * Digits and punctuation for both languages. Shift on the
     * digit row gives Persian digits ۱–۰; Persian punctuation
     * (، ؟ ؛ « » ٪) sits next to its Latin counterparts so mixed
     * fa/en text never needs a layout round-trip for punctuation.
     */
    private fun symbols(): List<List<KeyDef>> {
        val persianDigits = listOf("۱", "۲", "۳", "۴", "۵", "۶", "۷", "۸", "۹", "۰")
        val digits = (1..9).map { it.toString() } + "0"
        fun plain(row: List<String>) = row.map { KeyDef(it) }
        return listOf(
            digits.mapIndexed { i, d ->
                KeyDef(d, shiftedLabel = persianDigits[i],
                    shiftedOutput = persianDigits[i])
            },
            plain(listOf("@", "#", "$", "%", "٪", "&", "-", "+", "(", ")")),
            plain(listOf("*", "\"", "'", ":", ";", "؛", "!", "?", "؟", "/")),
            listOf(
                KeyDef("ABC", type = KeyType.LETTERS, weight = 1.5f),
                KeyDef("🌐", type = KeyType.LANGUAGE, weight = 1.0f),
                KeyDef("«", weight = 0.9f), KeyDef("»", weight = 0.9f),
                KeyDef("،", weight = 0.9f),
                KeyDef("", output = " ", type = KeyType.SPACE, weight = 2.8f),
                KeyDef(".", weight = 0.9f), KeyDef(",", weight = 0.9f),
                KeyDef("⌫", type = KeyType.BACKSPACE, weight = 1.3f),
                KeyDef("⏎", type = KeyType.ENTER, weight = 1.3f),
            ),
        )
    }
}

enum class ShiftState { OFF, ON, CAPS }

/**
 * Shift behaviour: tap = one-shot shift, double-tap (within
 * [DOUBLE_TAP_MS]) = caps lock, tap while caps-locked = off.
 * One-shot shift is consumed by the next text key.
 */
class ShiftController {
    var state: ShiftState = ShiftState.OFF
        private set

    private var lastTapMs: Long = -DOUBLE_TAP_MS - 1

    val active: Boolean get() = state != ShiftState.OFF

    fun tap(nowMs: Long): ShiftState {
        state = when (state) {
            ShiftState.CAPS -> ShiftState.OFF
            ShiftState.ON ->
                if (nowMs - lastTapMs <= DOUBLE_TAP_MS) {
                    ShiftState.CAPS
                } else {
                    ShiftState.OFF
                }
            ShiftState.OFF -> ShiftState.ON
        }
        lastTapMs = nowMs
        return state
    }

    /** Call after a text key commits; only one-shot shift clears. */
    fun consumeAfterText() {
        if (state == ShiftState.ON) state = ShiftState.OFF
    }

    fun reset() {
        state = ShiftState.OFF
    }

    companion object {
        const val DOUBLE_TAP_MS = 350L
    }
}

/**
 * What the IME may do in the currently focused field, derived
 * from `EditorInfo.inputType` / `imeOptions` raw values.
 *
 * Privacy rules (hard, not settings):
 * - Password fields (text/number/web password variations): no
 *   suggestions, no clipboard-history capture, and voice
 *   dictation is disabled — a spoken password must never land in
 *   composing text, history, or a transcript. Typing still works.
 * - `TYPE_TEXT_FLAG_NO_SUGGESTIONS`, email/URI/number/phone/date
 *   fields: no suggestion strip (the field asked, or word
 *   suggestions make no sense there).
 */
data class EditorPolicy(
    val isPassword: Boolean,
    val suggestionsAllowed: Boolean,
    val clipboardCaptureAllowed: Boolean,
    val voiceAllowed: Boolean,
    val multiline: Boolean,
    /** Editor action id (IME_ACTION_*), 0/1 = none. */
    val imeAction: Int,
    /** Enter commits "\n" instead of performing [imeAction]. */
    val enterCommitsNewline: Boolean,
    /** Layout to open with, or null to keep the user's layout. */
    val initialLayout: KeyboardLayoutId?,
)

object EditorPolicies {
    // android.text.InputType constants, spelled out so this file
    // stays Android-free and unit-testable on a plain JVM.
    private const val TYPE_MASK_CLASS = 0x0000000f
    private const val TYPE_MASK_VARIATION = 0x00000ff0
    private const val TYPE_CLASS_TEXT = 1
    private const val TYPE_CLASS_NUMBER = 2
    private const val TYPE_CLASS_PHONE = 3
    private const val TYPE_CLASS_DATETIME = 4
    private const val TEXT_VARIATION_PASSWORD = 0x80
    private const val TEXT_VARIATION_VISIBLE_PASSWORD = 0x90
    private const val TEXT_VARIATION_WEB_PASSWORD = 0xe0
    private const val TEXT_VARIATION_EMAIL = 0x20
    private const val TEXT_VARIATION_WEB_EMAIL = 0xd0
    private const val TEXT_VARIATION_URI = 0x10
    private const val NUMBER_VARIATION_PASSWORD = 0x10
    private const val FLAG_MULTI_LINE = 0x00020000
    private const val FLAG_NO_SUGGESTIONS = 0x00080000

    // android.view.inputmethod.EditorInfo constants.
    private const val IME_MASK_ACTION = 0x000000ff
    private const val IME_ACTION_NONE = 1
    private const val IME_FLAG_NO_ENTER_ACTION = 0x40000000

    fun from(
        inputType: Int,
        imeOptions: Int,
        suggestionsEnabledByUser: Boolean,
    ): EditorPolicy {
        val cls = inputType and TYPE_MASK_CLASS
        val variation = inputType and TYPE_MASK_VARIATION
        val isPassword = when (cls) {
            TYPE_CLASS_TEXT -> variation == TEXT_VARIATION_PASSWORD ||
                variation == TEXT_VARIATION_VISIBLE_PASSWORD ||
                variation == TEXT_VARIATION_WEB_PASSWORD
            TYPE_CLASS_NUMBER -> variation == NUMBER_VARIATION_PASSWORD
            else -> false
        }
        val wordField = cls == TYPE_CLASS_TEXT &&
            variation != TEXT_VARIATION_EMAIL &&
            variation != TEXT_VARIATION_WEB_EMAIL &&
            variation != TEXT_VARIATION_URI
        val suggestions = suggestionsEnabledByUser && !isPassword &&
            wordField && (inputType and FLAG_NO_SUGGESTIONS) == 0
        val multiline = cls == TYPE_CLASS_TEXT &&
            (inputType and FLAG_MULTI_LINE) != 0
        val action = imeOptions and IME_MASK_ACTION
        val noEnterAction = (imeOptions and IME_FLAG_NO_ENTER_ACTION) != 0
        return EditorPolicy(
            isPassword = isPassword,
            suggestionsAllowed = suggestions,
            clipboardCaptureAllowed = !isPassword,
            voiceAllowed = !isPassword,
            multiline = multiline,
            imeAction = action,
            enterCommitsNewline = multiline || noEnterAction ||
                action == 0 || action == IME_ACTION_NONE,
            initialLayout = when (cls) {
                TYPE_CLASS_NUMBER, TYPE_CLASS_PHONE,
                TYPE_CLASS_DATETIME -> KeyboardLayoutId.SYMBOLS
                else -> null
            },
        )
    }
}

/** Extracting the word being typed, for the suggestion strip. */
object WordContext {
    /**
     * The trailing word in [textBeforeCursor]: letters, ZWNJ
     * (inside Persian words) and an internal apostrophe. Empty
     * when the cursor is not right after a word. Only ever called
     * when [EditorPolicy.suggestionsAllowed] — never on password
     * or no-suggestions fields.
     */
    fun currentWord(textBeforeCursor: String): String {
        var i = textBeforeCursor.length
        while (i > 0) {
            val ch = textBeforeCursor[i - 1]
            val wordChar = ch.isLetter() || ch == '‌' ||
                (ch == '\'' && i > 1 && textBeforeCursor[i - 2].isLetter())
            if (!wordChar) break
            i--
        }
        return textBeforeCursor.substring(i).trim('‌', '\'')
    }

    /** True when [word] is Persian/Arabic-script (for wordlists). */
    fun isPersianScript(word: String): Boolean =
        word.any { it in '؀'..'ۿ' }
}

/**
 * Responsive keyboard geometry (0.5.7 redesign). Every size is
 * derived from the available width in dp plus the user's height
 * scale — no fixed pixel dimensions, so small phones, large
 * phones, landscape and display scaling all keep the same
 * proportions. Pure and unit-tested; [KeyboardView] only renders.
 *
 * Portrait rhythm at a typical 392 dp phone: 46 dp toolbar
 * strip + four ~54 dp rows ≈ 262 dp total, in line with mature
 * keyboards instead of the pre-0.5.7 voice-bar stack that took
 * nearly twice the height. Landscape rows shrink so the editor
 * stays visible.
 */
data class KeyboardMetrics(
    val stripHeightDp: Int,
    val rowHeightDp: Int,
    val keyGapDp: Int,
    val keyRadiusDp: Int,
    val sidePaddingDp: Int,
    val letterTextSp: Float,
    val functionTextSp: Float,
    val hintTextSp: Float,
    val toolbarIconDp: Int,
) {
    /** Total keyboard height: strip + four key rows + paddings. */
    val totalHeightDp: Int get() = stripHeightDp + rowHeightDp * 4 + 10
}

object KeyboardGeometry {
    fun metrics(
        widthDp: Float,
        heightScale: Float,
        landscape: Boolean,
    ): KeyboardMetrics {
        val w = widthDp.coerceIn(280f, 900f)
        val baseRow = when {
            landscape -> (w * 0.062f).coerceIn(40f, 50f)
            else -> (w * 0.138f).coerceIn(48f, 60f)
        }
        val row = (baseRow * heightScale.coerceIn(0.8f, 1.3f))
            .toInt().coerceIn(38, 72)
        return KeyboardMetrics(
            stripHeightDp = if (landscape) 42 else 46,
            rowHeightDp = row,
            keyGapDp = if (w < 340f) 4 else 6,
            keyRadiusDp = 8,
            sidePaddingDp = if (w < 340f) 3 else 5,
            letterTextSp = (w * 0.056f).coerceIn(18f, 23f),
            functionTextSp = (w * 0.040f).coerceIn(13f, 16f),
            hintTextSp = 9f,
            toolbarIconDp = 23,
        )
    }
}

/** Toolbar actions the user can show or hide (voice always stays). */
enum class ToolbarAction { CLIPBOARD, EMOJI, CURSOR, SETTINGS }

data class ToolbarConfig(
    val clipboard: Boolean = true,
    val emoji: Boolean = true,
    val cursor: Boolean = true,
    val settings: Boolean = true,
) {
    fun visible(action: ToolbarAction): Boolean = when (action) {
        ToolbarAction.CLIPBOARD -> clipboard
        ToolbarAction.EMOJI -> emoji
        ToolbarAction.CURSOR -> cursor
        ToolbarAction.SETTINGS -> settings
    }
}
