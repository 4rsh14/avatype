package app.avatype

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.text.TextUtils
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.PopupWindow
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.widget.AppCompatButton

/** Callbacks from [KeyboardView] into the IME service. */
interface KeyboardActions {
    fun onText(text: String)
    fun onBackspace()
    fun onEnter()
    fun onCursorMove(left: Boolean)
    fun onLayoutChanged(layout: KeyboardLayoutId)
    /** Any of the 73 keyboard languages was selected. */
    fun onLayoutCodeChanged(code: String)
    fun enabledLayoutCodes(): List<String>
    fun onEnabledLayoutCodesChanged(codes: List<String>)
    fun onSuggestionPicked(word: String)
    fun onAddPersonalWord(word: String)
    fun onClipboardPaste(text: String)
    fun onClipboardDelete(entry: ClipboardEntry)
    fun onClipboardClearAll()
    fun onEmojiPicked(emoji: String)
    fun onOpenApp()
    /** Mic in the toolbar: start/stop dictation. */
    fun onVoiceToggle()
    /** False in password fields / no model / no mic permission. */
    fun voiceEnabled(): Boolean
    /** Dictation language native name for the toolbar chip. */
    fun voiceLanguageLabel(): String?
    fun onVoiceLanguageCycle()
    fun clipboardEntries(): List<ClipboardEntry>
    fun clipboardEnabled(): Boolean
    fun recentEmoji(): List<String>
}

/**
 * The typing keyboard view (0.5.1 redesign): one smart top
 * strip that shows suggestions while typing and toolbar
 * actions otherwise, key rows rendered from the pure
 * [KeyboardLayouts] definitions with real key surfaces
 * (distinct letter/function fills, elevation, ripple +
 * pressed state, key-preview popup), and clipboard / emoji
 * panels that replace the key rows. All text insertion goes
 * through [KeyboardActions] — this view never touches an
 * InputConnection itself, so the service keeps sole ownership
 * of editor identity and privacy policy.
 *
 * Voice stays primary without eating the screen (0.5.7):
 * the mic is a first-class accent button in the toolbar
 * strip, always visible (also beside suggestions), and the
 * service swaps the key rows for a compact voice panel while
 * recording. Geometry comes from [KeyboardGeometry] —
 * responsive to width, orientation and the user's height
 * scale. Colours come from [AvaTheme] tokens: Material You
 * dynamic colour on Android 12+, AvaType dark (default) /
 * light palettes below that.
 */
class KeyboardView(
    context: Context,
    private val actions: KeyboardActions,
    initialLayout: KeyboardLayoutId,
    private val heightScale: Float,
    private val toolbarConfig: ToolbarConfig = ToolbarConfig(),
    private val hapticsEnabled: Boolean = true,
) : LinearLayout(context) {

    private var metrics: KeyboardMetrics = KeyboardGeometry.metrics(
        widthDp = context.resources.configuration.screenWidthDp.toFloat(),
        heightScale = heightScale,
        landscape = context.resources.configuration.orientation ==
            android.content.res.Configuration.ORIENTATION_LANDSCAPE,
    )

    private enum class Panel { KEYS, CLIPBOARD, EMOJI, LANGUAGE }

    private var layoutId: KeyboardLayoutId = initialLayout

    /** Current keyboard language; fa/en/symbols use [layoutId]. */
    var layoutCode: String =
        if (initialLayout == KeyboardLayoutId.PERSIAN) "fa" else "en"
        private set
    private var lastLetterLayout: KeyboardLayoutId =
        if (initialLayout == KeyboardLayoutId.SYMBOLS) {
            KeyboardLayoutId.ENGLISH
        } else {
            initialLayout
        }
    private val shift = ShiftController()
    private var panel = Panel.KEYS
    private var emojiCategoryId: String? = null

    // Smart-strip state: suggestions win while typing; the
    // toolbar shows otherwise (and always when the field
    // forbids suggestions, e.g. password fields).
    private var suggestionsAllowed = true
    private var stripSuggestions: List<String> = emptyList()
    private var stripTypedWord: String? = null
    private var stripCanAddPersonal = false

    private val strip: LinearLayout
    private val bodyContainer: LinearLayout
    private val handler = Handler(Looper.getMainLooper())
    private var previewPopup: PopupWindow? = null

    val currentLayout: KeyboardLayoutId get() = layoutId

    private fun dp(value: Int): Int = context.dp(value)

    init {
        orientation = VERTICAL
        setBackgroundColor(AvaTheme.keyBackground)
        strip = LinearLayout(context).apply {
            orientation = HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                dp(metrics.stripHeightDp),
            )
            setPadding(dp(6), dp(2), dp(6), dp(2))
        }
        addView(strip)
        bodyContainer = LinearLayout(context).apply {
            orientation = VERTICAL
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            )
        }
        addView(bodyContainer)
        renderBody()
        renderStrip()
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        if (w <= 0 || w == oldw) return
        val density = resources.displayMetrics.density
        val updated = KeyboardGeometry.metrics(
            widthDp = w / density,
            heightScale = heightScale,
            landscape = resources.configuration.orientation ==
                android.content.res.Configuration.ORIENTATION_LANDSCAPE,
        )
        if (updated != metrics) {
            metrics = updated
            strip.layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                dp(metrics.stripHeightDp),
            )
            renderBody()
        }
    }

    /** Re-render the strip (voice availability/language changed). */
    fun refreshVoice() = renderStrip()

    // -- Public state ---------------------------------------------------

    /** Switch layout (e.g. symbols for number fields). */
    /** Switch to any of the 73 keyboard languages. */
    fun setLayoutCode(code: String) {
        layoutCode = code
        layoutId = when (code) {
            "fa" -> KeyboardLayoutId.PERSIAN
            // Generated layouts render from layoutCode; layoutId
            // only needs a non-symbols value so leaving the
            // symbols layer restores the letter layout.
            else -> KeyboardLayoutId.ENGLISH
        }
        if (code == "fa" || code == "en") {
            lastLetterLayout = layoutId
        }
        shift.reset()
        panel = Panel.KEYS
        dismissPreview()
        renderBody()
    }

    fun setLayout(newLayout: KeyboardLayoutId) {
        if (newLayout != KeyboardLayoutId.SYMBOLS) {
            lastLetterLayout = newLayout
        }
        layoutId = newLayout
        if (newLayout == KeyboardLayoutId.PERSIAN) layoutCode = "fa"
        if (newLayout == KeyboardLayoutId.ENGLISH) layoutCode = "en"
        shift.reset()
        panel = Panel.KEYS
        dismissPreview()
        renderBody()
    }

    /**
     * Render the suggestion strip. [typedWord] with
     * [canAddPersonal] shows a "+ word" chip that adds it to
     * the personal dictionary. Empty everything = the strip
     * falls back to toolbar actions.
     */
    fun setSuggestions(
        suggestions: List<String>,
        typedWord: String?,
        canAddPersonal: Boolean,
    ) {
        stripSuggestions = suggestions
        stripTypedWord = typedWord
        stripCanAddPersonal = canAddPersonal
        renderStrip()
    }

    /**
     * Whether suggestions may show at all (password /
     * no-suggestions fields pass false). The strip itself
     * stays: it falls back to toolbar actions, so clipboard /
     * emoji / cursor / settings remain reachable while typing
     * in a password field.
     */
    fun setStripVisible(visible: Boolean) {
        suggestionsAllowed = visible
        renderStrip()
    }

    /** Re-render the open panel (clipboard/emoji data changed). */
    fun refreshPanel() {
        if (panel != Panel.KEYS) renderBody()
    }

    fun showKeys() {
        panel = Panel.KEYS
        renderBody()
    }

    // -- Smart top strip --------------------------------------------------

    private fun renderStrip() {
        strip.removeAllViews()
        val showSuggestions = suggestionsAllowed &&
            panel == Panel.KEYS &&
            (stripSuggestions.isNotEmpty() ||
                (stripCanAddPersonal && !stripTypedWord.isNullOrBlank()))
        if (showSuggestions) {
            renderSuggestionChips()
        } else {
            renderToolbar()
        }
    }

    private fun renderSuggestionChips() {
        var first = true
        fun divider() {
            if (first) return
            strip.addView(View(context).apply {
                setBackgroundColor(AvaTheme.border)
                layoutParams = LayoutParams(dp(1), dp(24))
            })
        }
        val typedWord = stripTypedWord
        if (stripCanAddPersonal && !typedWord.isNullOrBlank()) {
            divider(); first = false
            strip.addView(chip("+ $typedWord") {
                actions.onAddPersonalWord(typedWord)
            }.apply {
                contentDescription = context.getString(
                    R.string.kb_add_personal, typedWord,
                )
            })
        }
        for (word in stripSuggestions) {
            divider(); first = false
            strip.addView(chip(word) {
                actions.onSuggestionPicked(word)
            })
        }
        // Voice never disappears while typing.
        strip.addView(micStripButton())
    }

    /**
     * The mic: accent-filled circle, first in the toolbar and
     * last beside suggestions. Dimmed (but still tappable, so
     * the service can explain why) when voice is unavailable.
     */
    private fun micStripButton(): Button = Button(context).apply {
        isAllCaps = false
        stateListAnimator = null
        elevation = 0f
        minWidth = dp(48)
        minimumWidth = dp(48)
        minHeight = dp(44)
        minimumHeight = dp(44)
        setPadding(0, 0, 0, 0)
        val enabled = actions.voiceEnabled()
        background = AvaTheme.keySurfaceDrawable(
            context,
            fill = if (enabled) {
                AvaTheme.accentContainer
            } else {
                AvaTheme.functionKeySurface
            },
            pressedFill = AvaTheme.keyPressed,
            radiusDp = 22,
        )
        setCompoundDrawables(
            context.tintedIcon(
                R.drawable.ic_kb_mic,
                if (enabled) {
                    AvaTheme.onAccentContainer
                } else {
                    AvaTheme.muted
                },
                sizeDp = metrics.toolbarIconDp,
            ),
            null, null, null,
        )
        contentDescription = context.getString(R.string.ime_speak)
        layoutParams = LayoutParams(dp(50), dp(44)).apply {
            marginStart = dp(1)
            marginEnd = dp(1)
        }
        setOnClickListener { actions.onVoiceToggle() }
    }

    /** Dictation-language chip; tap cycles pack languages. */
    private fun languageChip(): Button? {
        val label = actions.voiceLanguageLabel() ?: return null
        return Button(context).apply {
            text = label
            textSize = 13f
            typeface = Typeface.create(
                "sans-serif-medium", Typeface.NORMAL,
            )
            isAllCaps = false
            stateListAnimator = null
            elevation = 0f
            includeFontPadding = false
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
            background = AvaTheme.keySurfaceDrawable(
                context,
                fill = TRANSPARENT,
                pressedFill = AvaTheme.keyPressed,
                radiusDp = 22,
            )
            setTextColor(AvaTheme.muted)
            minHeight = dp(44)
            minimumHeight = dp(44)
            setPadding(dp(10), 0, dp(10), 0)
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, dp(44),
            )
            contentDescription = context.getString(
                R.string.lang_cycle, label,
            )
            setOnClickListener { actions.onVoiceLanguageCycle() }
        }
    }

    private fun chip(label: String, onClick: () -> Unit): Button =
        Button(context).apply {
            text = label
            textSize = 16f
            typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
            isAllCaps = false
            stateListAnimator = null
            elevation = 0f
            includeFontPadding = false
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
            background = AvaTheme.keySurfaceDrawable(
                context,
                fill = TRANSPARENT,
                pressedFill = AvaTheme.keyPressed,
                radiusDp = 12,
            )
            setTextColor(AvaTheme.text)
            minHeight = dp(44)
            minimumHeight = dp(44)
            layoutParams = LayoutParams(0, dp(44), 1f)
            setOnClickListener { onClick() }
        }

    private fun renderToolbar() {
        strip.addView(micStripButton())
        languageChip()?.let { strip.addView(it) }
        if (panel != Panel.KEYS) {
            strip.addView(stripIconButton(
                R.drawable.ic_kb_keyboard,
                R.string.kb_back_to_keyboard,
                selected = false,
            ) {
                panel = Panel.KEYS
                renderBody()
            })
        }
        if (toolbarConfig.clipboard) {
            strip.addView(stripIconButton(
                R.drawable.ic_kb_clipboard,
                R.string.kb_clipboard,
                selected = panel == Panel.CLIPBOARD,
            ) {
                panel = if (panel == Panel.CLIPBOARD) {
                    Panel.KEYS
                } else {
                    Panel.CLIPBOARD
                }
                renderBody()
            })
        }
        if (toolbarConfig.emoji) {
            strip.addView(stripIconButton(
                R.drawable.ic_kb_emoji,
                R.string.kb_emoji,
                selected = panel == Panel.EMOJI,
            ) {
                panel = if (panel == Panel.EMOJI) {
                    Panel.KEYS
                } else {
                    Panel.EMOJI
                }
                renderBody()
            })
        }
        if (toolbarConfig.cursor) {
            strip.addView(stripIconButton(
                R.drawable.ic_kb_cursor_left,
                R.string.kb_cursor_left,
                selected = false,
            ) { actions.onCursorMove(left = true) })
            strip.addView(stripIconButton(
                R.drawable.ic_kb_cursor_right,
                R.string.kb_cursor_right,
                selected = false,
            ) { actions.onCursorMove(left = false) })
        }
        strip.addView(View(context).apply {
            layoutParams = LayoutParams(0, 1, 1f)
        })
        if (toolbarConfig.settings) {
            strip.addView(stripIconButton(
                R.drawable.ic_kb_settings,
                R.string.kb_open_settings,
                selected = false,
            ) { actions.onOpenApp() })
        }
    }

    private fun stripIconButton(
        iconRes: Int,
        descriptionRes: Int,
        selected: Boolean,
        onClick: () -> Unit,
    ): Button = Button(context).apply {
        isAllCaps = false
        stateListAnimator = null
        elevation = 0f
        minWidth = dp(48)
        minimumWidth = dp(48)
        minHeight = dp(44)
        minimumHeight = dp(44)
        setPadding(0, 0, 0, 0)
        background = AvaTheme.keySurfaceDrawable(
            context,
            fill = if (selected) {
                AvaTheme.accentContainer
            } else {
                TRANSPARENT
            },
            pressedFill = AvaTheme.keyPressed,
            radiusDp = 22,
        )
        val tint = if (selected) {
            AvaTheme.onAccentContainer
        } else {
            AvaTheme.muted
        }
        setCompoundDrawables(
            context.tintedIcon(iconRes, tint, sizeDp = metrics.toolbarIconDp), null, null, null,
        )
        contentDescription = context.getString(descriptionRes)
        layoutParams = LayoutParams(dp(50), dp(44)).apply {
            marginStart = dp(1)
            marginEnd = dp(1)
        }
        setOnClickListener { onClick() }
    }

    // -- Body: keys / clipboard / emoji -----------------------------------

    private fun renderBody() {
        dismissPreview()
        bodyContainer.removeAllViews()
        when (panel) {
            Panel.KEYS -> renderKeys()
            Panel.CLIPBOARD -> renderClipboard()
            Panel.EMOJI -> renderEmoji()
            Panel.LANGUAGE -> renderLanguagePicker()
        }
        renderStrip()
    }

    private fun keyRowHeight(): Int = dp(metrics.rowHeightDp)

    private fun renderKeys() {
        val generic = if (layoutCode == "fa" || layoutCode == "en") {
            null
        } else {
            KeyboardLayouts73.letterRows(layoutCode)
        }
        if (generic != null && layoutId != KeyboardLayoutId.SYMBOLS) {
            renderGenericKeys(generic)
            return
        }
        // Key rows are physical positions and always render
        // left-to-right, even for RTL scripts: ض is the
        // leftmost Persian key (ISIRI/Gboard). Forcing RTL
        // here mirrored every row (0.5.8 fix) — the IME root
        // may be RTL for UI chrome, the keys must not be.
        val container = LinearLayout(context).apply {
            orientation = VERTICAL
            layoutDirection = View.LAYOUT_DIRECTION_LTR
            setPadding(dp(metrics.sidePaddingDp), dp(2), dp(metrics.sidePaddingDp), dp(8))
        }
        for (row in KeyboardLayouts.rows(layoutId)) {
            val rowView = LinearLayout(context).apply {
                orientation = HORIZONTAL
                layoutParams = LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, keyRowHeight(),
                )
            }
            for (key in row) {
                rowView.addView(keyButton(key))
            }
            container.addView(rowView)
        }
        bodyContainer.addView(container)
    }

    /**
     * Letter rows for the other 71 languages: generated data
     * ([KeyboardLayouts73]) plus backspace/bottom-row chrome.
     * Rows always render left-to-right (physical positions),
     * including Arabic-script and Hebrew layouts — see
     * [renderKeys]. A shift key is added only when some key
     * actually has a shifted form (Latin, cased scripts,
     * InScript, Korean tense jamo); caseless layouts such as
     * Arabic/Hebrew/Thai get no dead shift key, as in Gboard.
     */
    private fun renderGenericKeys(letterRows: List<List<KeyDef>>) {
        val container = LinearLayout(context).apply {
            orientation = VERTICAL
            layoutDirection = View.LAYOUT_DIRECTION_LTR
            setPadding(
                dp(metrics.sidePaddingDp), dp(2),
                dp(metrics.sidePaddingDp), dp(8),
            )
        }
        val needsShift = letterRows.flatten().any {
            it.shiftedOutput != null && it.shiftedOutput != it.output
        }
        val rows = letterRows.mapIndexed { index, row ->
            if (index == letterRows.lastIndex) {
                val shiftKey = if (needsShift) {
                    listOf(
                        KeyDef("⇧", type = KeyType.SHIFT, weight = 1.3f),
                    )
                } else {
                    emptyList()
                }
                shiftKey + row + KeyDef(
                    "⌫", type = KeyType.BACKSPACE, weight = 1.3f,
                )
            } else {
                row
            }
        } + listOf(
            listOf(
                KeyDef("123", type = KeyType.SYMBOLS, weight = 1.3f),
                KeyDef("🌐", type = KeyType.LANGUAGE, weight = 1.0f),
                KeyDef("", output = " ", type = KeyType.SPACE, weight = 4.2f),
                KeyDef(",", weight = 0.85f),
                KeyDef(".", weight = 0.85f),
                KeyDef("⏎", type = KeyType.ENTER, weight = 1.3f),
            ),
        )
        for (row in rows) {
            val rowView = LinearLayout(context).apply {
                orientation = HORIZONTAL
                layoutParams = LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, keyRowHeight(),
                )
            }
            for (key in row) rowView.addView(keyButton(key))
            container.addView(rowView)
        }
        bodyContainer.addView(container)
    }

    /**
     * All 73 keyboard languages with native names; tap to
     * type in it (and add it to the globe cycle). Voice
     * language is separate — this only changes typing.
     */
    private fun renderLanguagePicker() {
        val container = LinearLayout(context).apply {
            orientation = VERTICAL
            setPadding(dp(12), dp(4), dp(12), dp(10))
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                keyRowHeight() * 4,
            )
        }
        container.addView(TextView(context).apply {
            text = context.getString(R.string.kb_choose_language)
            textSize = 16f
            typeface = Typeface.create(
                "sans-serif-medium", Typeface.NORMAL,
            )
            setTextColor(AvaTheme.text)
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(44),
            )
            gravity = Gravity.CENTER_VERTICAL
        })
        val list = LinearLayout(context).apply {
            orientation = VERTICAL
        }
        val enabled = actions.enabledLayoutCodes()
        for (language in Languages.all) {
            val selected = language.code == layoutCode
            list.addView(Button(context).apply {
                text = "${language.native} · ${language.english}"
                textSize = 15f
                isAllCaps = false
                stateListAnimator = null
                elevation = 0f
                gravity = Gravity.START or Gravity.CENTER_VERTICAL
                background = AvaTheme.keySurfaceDrawable(
                    context,
                    fill = if (selected) {
                        AvaTheme.accentContainer
                    } else {
                        TRANSPARENT
                    },
                    pressedFill = AvaTheme.keyPressed,
                    radiusDp = 12,
                )
                setTextColor(
                    if (selected) {
                        AvaTheme.onAccentContainer
                    } else {
                        AvaTheme.text
                    },
                )
                setPadding(dp(14), 0, dp(14), 0)
                minHeight = dp(48)
                minimumHeight = dp(48)
                layoutParams = LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, dp(48),
                )
                setOnClickListener {
                    if (language.code !in enabled) {
                        actions.onEnabledLayoutCodesChanged(
                            enabled + language.code,
                        )
                    }
                    setLayoutCode(language.code)
                    actions.onLayoutCodeChanged(language.code)
                }
            })
        }
        container.addView(ScrollView(context).apply {
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f,
            )
            addView(list)
        })
        bodyContainer.addView(container)
    }

    /**
     * A key with an optional small hint in the top-start
     * corner (the long-press shifted form on Persian/symbol
     * keys, where it is not guessable from the main label).
     */
    private class KeyButton(context: Context) : AppCompatButton(context) {
        var hintText: String? = null
        var hintColor: Int = 0
        private val hintPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            textAlign = Paint.Align.CENTER
        }

        override fun onDraw(canvas: Canvas) {
            super.onDraw(canvas)
            val hint = hintText ?: return
            hintPaint.color = hintColor
            hintPaint.textSize = android.util.TypedValue.applyDimension(
                android.util.TypedValue.COMPLEX_UNIT_SP, 9f,
                resources.displayMetrics,
            )
            val rtl = layoutDirection == View.LAYOUT_DIRECTION_RTL
            val x = if (rtl) {
                width - context.dp(9).toFloat()
            } else {
                context.dp(9).toFloat()
            }
            canvas.drawText(hint, x, context.dp(13).toFloat(), hintPaint)
        }
    }

    private fun keyButton(key: KeyDef): Button {
        val letterLayout = if (layoutId == KeyboardLayoutId.SYMBOLS) {
            lastLetterLayout
        } else {
            layoutId
        }
        val isLetterKey = key.type == KeyType.TEXT ||
            key.type == KeyType.ZWNJ || key.type == KeyType.SPACE
        val shiftActive = key.type == KeyType.SHIFT && shift.active
        val accentKey = shiftActive || key.type == KeyType.ENTER
        val button = KeyButton(context).apply {
            text = when (key.type) {
                KeyType.SPACE -> Languages.byCode(layoutCode)?.native
                    ?: if (letterLayout == KeyboardLayoutId.PERSIAN) {
                        "فارسی"
                    } else {
                        "English"
                    }
                // Icon keys carry no text label.
                KeyType.SHIFT, KeyType.BACKSPACE,
                KeyType.ENTER, KeyType.LANGUAGE -> ""
                else -> key.labelFor(shift.active)
            }
            textSize = when (key.type) {
                KeyType.ZWNJ -> metrics.functionTextSp - 2f
                KeyType.SPACE -> metrics.functionTextSp
                KeyType.SYMBOLS, KeyType.LETTERS ->
                    metrics.functionTextSp + 1f
                else -> if (layoutId == KeyboardLayoutId.SYMBOLS) {
                    metrics.letterTextSp - 2f
                } else {
                    metrics.letterTextSp
                }
            }
            gravity = Gravity.CENTER
            typeface = Typeface.create(
                if (isLetterKey && key.type != KeyType.SPACE) {
                    "sans-serif"
                } else {
                    "sans-serif-medium"
                },
                Typeface.NORMAL,
            )
            if (key.type == KeyType.SPACE) letterSpacing = 0.04f
            isAllCaps = false
            stateListAnimator = null
            // Font padding on: Persian glyphs carry tall
            // ascenders/dots; without it they hug the top of
            // the key instead of sitting on the optical centre.
            includeFontPadding = true
            minWidth = 0
            minimumWidth = 0
            minHeight = 0
            minimumHeight = 0
            setPadding(0, 0, 0, 0)
            elevation = if (isLetterKey) dp(1).toFloat() else 0f
            background = AvaTheme.keySurfaceDrawable(
                context,
                fill = when {
                    accentKey -> AvaTheme.accentContainer
                    isLetterKey -> AvaTheme.keySurface
                    else -> AvaTheme.functionKeySurface
                },
                pressedFill = when {
                    accentKey -> AvaTheme.keyPressed
                    isLetterKey -> AvaTheme.keyPressed
                    else -> AvaTheme.functionKeyPressed
                },
                radiusDp = metrics.keyRadiusDp,
            )
            setTextColor(
                when {
                    accentKey -> AvaTheme.onAccentContainer
                    key.type == KeyType.SPACE -> AvaTheme.muted
                    isLetterKey -> AvaTheme.keyText
                    else -> AvaTheme.functionKeyText
                },
            )
            val iconRes = when (key.type) {
                KeyType.SHIFT -> if (shift.state == ShiftState.CAPS) {
                    R.drawable.ic_kb_shift_caps
                } else {
                    R.drawable.ic_kb_shift
                }
                KeyType.BACKSPACE -> R.drawable.ic_kb_backspace
                KeyType.ENTER -> R.drawable.ic_kb_enter
                KeyType.LANGUAGE -> R.drawable.ic_kb_globe
                else -> null
            }
            if (iconRes != null) {
                val tint = if (accentKey) {
                    AvaTheme.onAccentContainer
                } else {
                    AvaTheme.functionKeyText
                }
                setCompoundDrawables(
                    context.tintedIcon(iconRes, tint, sizeDp = metrics.toolbarIconDp),
                    null, null, null,
                )
            }
            // Long-press hint where the shifted form is a
            // different character worth discovering (Persian
            // آ/ژ/ؤ…, Persian digits on the symbols layer).
            val shifted = key.shiftedLabel
            if (!shift.active && key.type == KeyType.TEXT &&
                layoutId != KeyboardLayoutId.ENGLISH &&
                shifted != null && shifted != key.label &&
                shifted.length <= 2 &&
                // Combining vowel marks (ّ ً ٌ …) render as
                // noise at hint size; long-press still works.
                Character.getType(shifted[0]) !=
                Character.NON_SPACING_MARK.toInt()
            ) {
                hintText = shifted
                hintColor = AvaTheme.muted
                // Hint corner follows the script (top-end):
                // right for RTL scripts as in Gboard Persian,
                // even though the rows render left-to-right.
                if (KeyboardLayouts.isRtl(layoutId) ||
                    KeyboardLayouts73.isRtl(layoutCode)
                ) {
                    layoutDirection = View.LAYOUT_DIRECTION_RTL
                }
            }
            contentDescription = when (key.type) {
                KeyType.BACKSPACE ->
                    context.getString(R.string.ime_backspace)
                KeyType.SPACE -> context.getString(R.string.ime_space)
                KeyType.SHIFT -> context.getString(
                    if (shift.state == ShiftState.CAPS) {
                        R.string.kb_caps_lock
                    } else {
                        R.string.kb_shift
                    },
                )
                KeyType.ENTER -> context.getString(R.string.kb_enter)
                KeyType.LANGUAGE ->
                    context.getString(R.string.kb_switch_language)
                KeyType.SYMBOLS -> context.getString(R.string.kb_symbols)
                KeyType.LETTERS -> context.getString(R.string.kb_letters)
                else -> key.labelFor(shift.active)
            }
            layoutParams = LayoutParams(
                0, ViewGroup.LayoutParams.MATCH_PARENT, key.weight,
            ).apply {
                marginStart = dp(metrics.keyGapDp / 2)
                marginEnd = dp(metrics.keyGapDp / 2)
                topMargin = dp(3)
                bottomMargin = dp(3)
            }
        }
        when (key.type) {
            KeyType.BACKSPACE -> attachBackspaceRepeat(button)
            KeyType.SPACE -> attachSpaceGestures(button)
            else -> {
                button.setOnClickListener { onKey(key) }
                // Long-press a text key for its shifted form:
                // Persian digits on the symbols layer, آ/ژ/ؤ on
                // Persian letters, capitals on English.
                val shifted = key.shiftedOutput
                val variant = key.longPressOutput?.firstOrNull()
                    ?.toString()
                if (key.type == KeyType.LANGUAGE) {
                    button.setOnLongClickListener {
                        panel = Panel.LANGUAGE
                        renderBody()
                        true
                    }
                } else if (key.type == KeyType.TEXT &&
                    (variant != null ||
                        (shifted != null && shifted != key.output))
                ) {
                    button.setOnLongClickListener {
                        dismissPreview()
                        actions.onText(
                            variant ?: shifted ?: key.output,
                        )
                        true
                    }
                }
                attachPressFeedback(
                    button,
                    previewLabel = if (
                        key.type == KeyType.TEXT ||
                        key.type == KeyType.ZWNJ
                    ) {
                        button.text.toString()
                    } else {
                        null
                    },
                )
            }
        }
        return button
    }

    /**
     * Pressed feedback beyond the ripple: letter keys get a
     * Gboard-style preview popup above the key; function keys
     * scale down slightly. The touch listener never consumes,
     * so click / long-click / accessibility activation keep
     * working exactly as before.
     */
    private fun attachPressFeedback(button: Button, previewLabel: String?) {
        button.setOnTouchListener { view, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    haptic(view)
                    if (previewLabel != null) {
                        showPreview(view, previewLabel)
                    } else {
                        view.animate().scaleX(0.94f).scaleY(0.94f)
                            .setDuration(60).start()
                    }
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    dismissPreview()
                    view.animate().scaleX(1f).scaleY(1f)
                        .setDuration(80).start()
                }
            }
            false
        }
    }

    private fun haptic(view: View) {
        if (!hapticsEnabled) return
        view.performHapticFeedback(
            android.view.HapticFeedbackConstants.KEYBOARD_TAP,
        )
    }

    private fun showPreview(anchor: View, label: String) {
        dismissPreview()
        if (label.isBlank()) return
        val popupWidth = maxOf(anchor.width, dp(56))
        val popupHeight = dp(68)
        val text = TextView(context).apply {
            text = label
            textSize = if (label.length > 2) 16f else 30f
            gravity = Gravity.CENTER
            includeFontPadding = false
            setTextColor(AvaTheme.keyText)
            background = AvaTheme.card(
                context,
                radiusDp = 12,
                fill = AvaTheme.keyPressed,
                stroke = AvaTheme.border,
            )
            layoutParams = LayoutParams(popupWidth, popupHeight)
        }
        val popup = PopupWindow(
            text, popupWidth, popupHeight, /* focusable = */ false,
        ).apply {
            elevation = dp(8).toFloat()
            isClippingEnabled = false
        }
        // Centre over the key, clamped to the screen edges.
        val location = IntArray(2)
        anchor.getLocationOnScreen(location)
        val screenWidth = resources.displayMetrics.widthPixels
        val desiredX = location[0] + (anchor.width - popupWidth) / 2
        val clampedX = desiredX.coerceIn(
            dp(4), maxOf(dp(4), screenWidth - popupWidth - dp(4)),
        )
        runCatching {
            popup.showAsDropDown(
                anchor,
                clampedX - location[0],
                -(anchor.height + popupHeight + dp(6)),
            )
            previewPopup = popup
        }
    }

    private fun dismissPreview() {
        previewPopup?.dismiss()
        previewPopup = null
    }

    private fun onKey(key: KeyDef) {
        when (key.type) {
            KeyType.TEXT, KeyType.ZWNJ -> {
                actions.onText(key.outputFor(shift.active))
                val wasActive = shift.active
                shift.consumeAfterText()
                if (wasActive && !shift.active) renderBody()
            }
            KeyType.SHIFT -> {
                shift.tap(SystemClock.uptimeMillis())
                renderBody()
            }
            KeyType.BACKSPACE -> actions.onBackspace()
            KeyType.ENTER -> actions.onEnter()
            KeyType.SPACE -> actions.onText(" ")
            KeyType.LANGUAGE -> switchLanguage()
            KeyType.SYMBOLS -> setLayout(KeyboardLayoutId.SYMBOLS)
            KeyType.LETTERS -> setLayoutCode(layoutCode)
            KeyType.CURSOR_LEFT -> actions.onCursorMove(left = true)
            KeyType.CURSOR_RIGHT -> actions.onCursorMove(left = false)
        }
    }

    /** Globe tap cycles the enabled keyboard languages. */
    private fun switchLanguage() {
        val enabled = actions.enabledLayoutCodes()
            .ifEmpty { listOf("fa", "en") }
        val index = enabled.indexOf(layoutCode)
        val next = enabled[(index + 1).mod(enabled.size)]
        setLayoutCode(next)
        actions.onLayoutCodeChanged(next)
        when (next) {
            "fa" -> actions.onLayoutChanged(KeyboardLayoutId.PERSIAN)
            "en" -> actions.onLayoutChanged(KeyboardLayoutId.ENGLISH)
        }
    }

    /**
     * Backspace with long-press repeat: one delete on touch
     * down, then repeat after 400 ms every 50 ms. Click
     * listener stays for accessibility (TalkBack) activation.
     */
    private fun attachBackspaceRepeat(button: Button) {
        button.setOnClickListener { actions.onBackspace() }
        var repeat: Runnable? = null
        button.setOnTouchListener { view, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    haptic(view)
                    view.isPressed = true
                    view.animate().scaleX(0.94f).scaleY(0.94f)
                        .setDuration(60).start()
                    actions.onBackspace()
                    val runnable = object : Runnable {
                        override fun run() {
                            actions.onBackspace()
                            handler.postDelayed(this, BACKSPACE_REPEAT_MS)
                        }
                    }
                    repeat = runnable
                    handler.postDelayed(runnable, BACKSPACE_DELAY_MS)
                    true
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    view.isPressed = false
                    view.animate().scaleX(1f).scaleY(1f)
                        .setDuration(80).start()
                    repeat?.let { handler.removeCallbacks(it) }
                    repeat = null
                    true
                }
                else -> true
            }
        }
    }

    /**
     * Spacebar: tap = space, horizontal drag = cursor
     * movement (one step per 24 dp), long-press = switch
     * fa/en.
     */
    private fun attachSpaceGestures(button: Button) {
        button.setOnClickListener { actions.onText(" ") }
        var downX = 0f
        var lastStepX = 0f
        var dragged = false
        var longPressed = false
        var longPress: Runnable? = null
        button.setOnTouchListener { view, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    haptic(view)
                    view.isPressed = true
                    downX = event.rawX
                    lastStepX = event.rawX
                    dragged = false
                    longPressed = false
                    val runnable = Runnable {
                        if (!dragged) {
                            longPressed = true
                            switchLanguage()
                        }
                    }
                    longPress = runnable
                    handler.postDelayed(runnable, SPACE_LONG_PRESS_MS)
                    true
                }
                MotionEvent.ACTION_MOVE -> {
                    val step = dp(24).toFloat()
                    val dx = event.rawX - lastStepX
                    if (kotlin.math.abs(event.rawX - downX) > step) {
                        dragged = true
                        longPress?.let { handler.removeCallbacks(it) }
                    }
                    if (dragged && kotlin.math.abs(dx) >= step) {
                        actions.onCursorMove(left = dx < 0)
                        lastStepX = event.rawX
                    }
                    true
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    view.isPressed = false
                    longPress?.let { handler.removeCallbacks(it) }
                    longPress = null
                    if (event.actionMasked == MotionEvent.ACTION_UP &&
                        !dragged && !longPressed
                    ) {
                        actions.onText(" ")
                    }
                    true
                }
                else -> true
            }
        }
    }

    // -- Clipboard panel ----------------------------------------------------

    private fun renderClipboard() {
        val container = LinearLayout(context).apply {
            orientation = VERTICAL
            setPadding(dp(12), dp(4), dp(12), dp(10))
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                keyRowHeight() * 4,
            )
        }
        val header = LinearLayout(context).apply {
            orientation = HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        header.addView(TextView(context).apply {
            text = context.getString(R.string.kb_clipboard)
            textSize = 16f
            typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
            setTextColor(AvaTheme.text)
            layoutParams = LayoutParams(0, dp(44), 1f)
            gravity = Gravity.CENTER_VERTICAL
        })
        header.addView(Button(context).apply {
            text = context.getString(R.string.kb_clipboard_clear)
            textSize = 13f
            isAllCaps = false
            stateListAnimator = null
            elevation = 0f
            background = AvaTheme.keySurfaceDrawable(
                context,
                fill = TRANSPARENT,
                pressedFill = AvaTheme.keyPressed,
                radiusDp = 22,
            )
            setTextColor(AvaTheme.error)
            minHeight = dp(40)
            minimumHeight = dp(40)
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, dp(40),
            )
            setOnClickListener {
                actions.onClipboardClearAll()
                renderBody()
            }
        })
        container.addView(header)

        val entries = actions.clipboardEntries()
        if (!actions.clipboardEnabled()) {
            container.addView(panelNote(R.string.kb_clipboard_off))
        } else if (entries.isEmpty()) {
            container.addView(panelNote(R.string.kb_clipboard_empty))
        } else {
            val list = LinearLayout(context).apply {
                orientation = VERTICAL
            }
            for (entry in entries) {
                list.addView(Button(context).apply {
                    text = entry.text
                    textSize = 14f
                    isAllCaps = false
                    stateListAnimator = null
                    elevation = dp(1).toFloat()
                    gravity = Gravity.START or Gravity.CENTER_VERTICAL
                    maxLines = 2
                    ellipsize = TextUtils.TruncateAt.END
                    textDirection = View.TEXT_DIRECTION_FIRST_STRONG
                    background = AvaTheme.keySurfaceDrawable(
                        context,
                        fill = AvaTheme.keySurface,
                        pressedFill = AvaTheme.keyPressed,
                        radiusDp = 14,
                    )
                    setTextColor(AvaTheme.keyText)
                    setPadding(dp(14), dp(8), dp(14), dp(8))
                    minHeight = dp(52)
                    minimumHeight = dp(52)
                    layoutParams = LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        ViewGroup.LayoutParams.WRAP_CONTENT,
                    ).apply { topMargin = dp(8) }
                    setOnClickListener {
                        actions.onClipboardPaste(entry.text)
                        showKeys()
                    }
                    setOnLongClickListener {
                        actions.onClipboardDelete(entry)
                        renderBody()
                        true
                    }
                })
            }
            container.addView(ScrollView(context).apply {
                layoutParams = LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f,
                )
                addView(list)
            })
            container.addView(panelNote(R.string.kb_clipboard_hint))
        }
        bodyContainer.addView(container)
    }

    private fun panelNote(resId: Int): TextView = TextView(context).apply {
        text = context.getString(resId)
        textSize = 13f
        setTextColor(AvaTheme.muted)
        gravity = Gravity.CENTER
        setPadding(dp(8), dp(10), dp(8), dp(4))
    }

    // -- Emoji panel ----------------------------------------------------------

    private fun renderEmoji() {
        val recent = actions.recentEmoji()
        val categories = buildList {
            if (recent.isNotEmpty()) {
                add(EmojiData.Category("recent", "🕘", recent))
            }
            addAll(EmojiData.categories)
        }
        val selected = categories.firstOrNull { it.id == emojiCategoryId }
            ?: categories.first()
        emojiCategoryId = selected.id

        val container = LinearLayout(context).apply {
            orientation = VERTICAL
            setPadding(dp(8), dp(2), dp(8), dp(8))
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                keyRowHeight() * 4,
            )
        }
        val tabs = LinearLayout(context).apply {
            orientation = HORIZONTAL
        }
        for (category in categories) {
            val isSelected = category.id == selected.id
            tabs.addView(Button(context).apply {
                text = category.icon
                textSize = 18f
                isAllCaps = false
                stateListAnimator = null
                elevation = 0f
                includeFontPadding = false
                background = AvaTheme.keySurfaceDrawable(
                    context,
                    fill = if (isSelected) {
                        AvaTheme.accentContainer
                    } else {
                        TRANSPARENT
                    },
                    pressedFill = AvaTheme.keyPressed,
                    radiusDp = 22,
                )
                minWidth = dp(48)
                minimumWidth = dp(48)
                minHeight = dp(44)
                minimumHeight = dp(44)
                setPadding(0, 0, 0, 0)
                layoutParams = LayoutParams(dp(52), dp(44)).apply {
                    marginEnd = dp(2)
                }
                contentDescription = context.getString(
                    R.string.kb_emoji_category, category.id,
                )
                setOnClickListener {
                    emojiCategoryId = category.id
                    renderBody()
                }
            })
        }
        container.addView(HorizontalScrollView(context).apply {
            isHorizontalScrollBarEnabled = false
            addView(tabs)
        })

        val grid = LinearLayout(context).apply {
            orientation = VERTICAL
        }
        for (chunk in selected.emojis.chunked(EMOJI_COLUMNS)) {
            val row = LinearLayout(context).apply {
                orientation = HORIZONTAL
                layoutParams = LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, dp(50),
                )
            }
            for (emoji in chunk) {
                row.addView(Button(context).apply {
                    text = emoji
                    textSize = 22f
                    isAllCaps = false
                    stateListAnimator = null
                    elevation = 0f
                    includeFontPadding = false
                    background = AvaTheme.keySurfaceDrawable(
                        context,
                        fill = TRANSPARENT,
                        pressedFill = AvaTheme.keyPressed,
                        radiusDp = 12,
                    )
                    minWidth = 0
                    minimumWidth = 0
                    minHeight = dp(50)
                    minimumHeight = dp(50)
                    setPadding(0, 0, 0, 0)
                    layoutParams = LayoutParams(0, dp(50), 1f)
                    setOnClickListener { actions.onEmojiPicked(emoji) }
                })
            }
            // Pad a short last row so emoji keep their size.
            repeat(EMOJI_COLUMNS - chunk.size) {
                row.addView(View(context).apply {
                    layoutParams = LayoutParams(0, dp(50), 1f)
                })
            }
            grid.addView(row)
        }
        container.addView(ScrollView(context).apply {
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f,
            )
            addView(grid)
        })
        bodyContainer.addView(container)
    }

    override fun onDetachedFromWindow() {
        // No repeat/long-press runnable or preview popup may
        // outlive the view.
        dismissPreview()
        handler.removeCallbacksAndMessages(null)
        super.onDetachedFromWindow()
    }

    companion object {
        private const val BACKSPACE_DELAY_MS = 400L
        private const val BACKSPACE_REPEAT_MS = 50L
        private const val SPACE_LONG_PRESS_MS = 500L
        private const val EMOJI_COLUMNS = 8
        private const val TRANSPARENT = 0

        // Geometry lives in KeyboardGeometry (responsive);
        // no fixed strip/row/gap constants here any more.
    }
}
