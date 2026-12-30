package app.avatype

import android.content.Context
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
import android.widget.ScrollView
import android.widget.TextView

/** Callbacks from [KeyboardView] into the IME service. */
interface KeyboardActions {
    fun onText(text: String)
    fun onBackspace()
    fun onEnter()
    fun onCursorMove(left: Boolean)
    fun onLayoutChanged(layout: KeyboardLayoutId)
    fun onSuggestionPicked(word: String)
    fun onAddPersonalWord(word: String)
    fun onClipboardPaste(text: String)
    fun onClipboardDelete(entry: ClipboardEntry)
    fun onClipboardClearAll()
    fun onEmojiPicked(emoji: String)
    fun onOpenApp()
    fun clipboardEntries(): List<ClipboardEntry>
    fun clipboardEnabled(): Boolean
    fun recentEmoji(): List<String>
}

/**
 * The typing keyboard view: suggestion strip, toolbar
 * (clipboard / emoji / cursor / settings), key rows rendered
 * from the pure [KeyboardLayouts] definitions, and clipboard /
 * emoji panels that replace the key rows. All text insertion
 * goes through [KeyboardActions] — this view never touches an
 * InputConnection itself, so the service keeps sole ownership
 * of editor identity and privacy policy.
 *
 * Voice stays primary: the service renders its big Speak button
 * above this view and collapses the keyboard while recording.
 * Dark theme by default via [AvaTheme] tokens, like the app.
 */
class KeyboardView(
    context: Context,
    private val actions: KeyboardActions,
    initialLayout: KeyboardLayoutId,
    private val heightScale: Float,
) : LinearLayout(context) {

    private enum class Panel { KEYS, CLIPBOARD, EMOJI }

    private var layoutId: KeyboardLayoutId = initialLayout
    private var lastLetterLayout: KeyboardLayoutId =
        if (initialLayout == KeyboardLayoutId.SYMBOLS) {
            KeyboardLayoutId.ENGLISH
        } else {
            initialLayout
        }
    private val shift = ShiftController()
    private var panel = Panel.KEYS
    private var emojiCategoryId: String? = null

    private val suggestionStrip: LinearLayout
    private val bodyContainer: LinearLayout
    private val handler = Handler(Looper.getMainLooper())

    val currentLayout: KeyboardLayoutId get() = layoutId

    private fun dp(value: Int): Int = context.dp(value)

    init {
        orientation = VERTICAL
        setBackgroundColor(AvaTheme.background)
        suggestionStrip = LinearLayout(context).apply {
            orientation = HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(44),
            )
        }
        addView(suggestionStrip)
        addView(toolbar())
        bodyContainer = LinearLayout(context).apply {
            orientation = VERTICAL
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            )
        }
        addView(bodyContainer)
        renderBody()
        setSuggestions(emptyList(), null, canAddPersonal = false)
    }

    // -- Public state ---------------------------------------------------

    /** Switch layout (e.g. symbols for number fields). */
    fun setLayout(newLayout: KeyboardLayoutId) {
        if (newLayout != KeyboardLayoutId.SYMBOLS) {
            lastLetterLayout = newLayout
        }
        layoutId = newLayout
        shift.reset()
        panel = Panel.KEYS
        renderBody()
    }

    /**
     * Render the suggestion strip. [typedWord] with
     * [canAddPersonal] shows a "+ word" chip that adds it to the
     * personal dictionary. Empty everything = quiet strip.
     */
    fun setSuggestions(
        suggestions: List<String>,
        typedWord: String?,
        canAddPersonal: Boolean,
    ) {
        suggestionStrip.removeAllViews()
        if (suggestions.isEmpty() && !canAddPersonal) {
            suggestionStrip.addView(TextView(context).apply {
                text = context.getString(R.string.kb_suggestions_hint)
                textSize = 12f
                setTextColor(AvaTheme.muted)
                gravity = Gravity.CENTER
                layoutParams = LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    ViewGroup.LayoutParams.MATCH_PARENT,
                )
            })
            return
        }
        if (canAddPersonal && !typedWord.isNullOrBlank()) {
            suggestionStrip.addView(chip("+ $typedWord") {
                actions.onAddPersonalWord(typedWord)
            }.apply {
                contentDescription = context.getString(
                    R.string.kb_add_personal, typedWord,
                )
            })
        }
        for (word in suggestions) {
            suggestionStrip.addView(chip(word) {
                actions.onSuggestionPicked(word)
            })
        }
    }

    /** Hide the strip entirely (password / no-suggestions fields). */
    fun setStripVisible(visible: Boolean) {
        suggestionStrip.visibility = if (visible) View.VISIBLE else View.GONE
    }

    /** Re-render the open panel (clipboard/emoji data changed). */
    fun refreshPanel() {
        if (panel != Panel.KEYS) renderBody()
    }

    fun showKeys() {
        panel = Panel.KEYS
        renderBody()
    }

    // -- Toolbar ----------------------------------------------------------

    private fun toolbar(): LinearLayout = LinearLayout(context).apply {
        orientation = HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        layoutParams = LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, dp(44),
        )
        addView(toolButton("📋", R.string.kb_clipboard) {
            panel = if (panel == Panel.CLIPBOARD) {
                Panel.KEYS
            } else {
                Panel.CLIPBOARD
            }
            renderBody()
        })
        addView(toolButton("😀", R.string.kb_emoji) {
            panel = if (panel == Panel.EMOJI) Panel.KEYS else Panel.EMOJI
            renderBody()
        })
        addView(toolButton("◀", R.string.kb_cursor_left) {
            actions.onCursorMove(left = true)
        })
        addView(toolButton("▶", R.string.kb_cursor_right) {
            actions.onCursorMove(left = false)
        })
        addView(View(context).apply {
            layoutParams = LayoutParams(0, 1, 1f)
        })
        addView(toolButton("⚙", R.string.kb_open_settings) {
            actions.onOpenApp()
        })
    }

    private fun toolButton(
        label: String,
        descriptionRes: Int,
        onClick: () -> Unit,
    ): Button = Button(context).apply {
        text = label
        textSize = 17f
        isAllCaps = false
        stateListAnimator = null
        elevation = 0f
        setBackgroundColor(AvaTheme.background)
        setTextColor(AvaTheme.text)
        contentDescription = context.getString(descriptionRes)
        minWidth = dp(48)
        minimumWidth = dp(48)
        minHeight = dp(44)
        minimumHeight = dp(44)
        layoutParams = LayoutParams(dp(52), dp(44))
        setOnClickListener { onClick() }
    }

    private fun chip(label: String, onClick: () -> Unit): Button =
        Button(context).apply {
            text = label
            textSize = 15f
            isAllCaps = false
            stateListAnimator = null
            elevation = 0f
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
            background = AvaTheme.card(context, radiusDp = 12)
            setTextColor(AvaTheme.text)
            minHeight = dp(40)
            minimumHeight = dp(40)
            layoutParams = LayoutParams(0, dp(40), 1f).apply {
                marginStart = dp(3)
                marginEnd = dp(3)
            }
            setOnClickListener { onClick() }
        }

    // -- Body: keys / clipboard / emoji -----------------------------------

    private fun renderBody() {
        bodyContainer.removeAllViews()
        when (panel) {
            Panel.KEYS -> renderKeys()
            Panel.CLIPBOARD -> renderClipboard()
            Panel.EMOJI -> renderEmoji()
        }
    }

    private fun keyRowHeight(): Int = (dp(54) * heightScale).toInt()

    private fun renderKeys() {
        val rtl = KeyboardLayouts.isRtl(layoutId)
        val container = LinearLayout(context).apply {
            orientation = VERTICAL
            layoutDirection = if (rtl) {
                View.LAYOUT_DIRECTION_RTL
            } else {
                View.LAYOUT_DIRECTION_LTR
            }
            setPadding(dp(3), dp(2), dp(3), dp(6))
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

    private fun keyButton(key: KeyDef): Button {
        val special = key.type != KeyType.TEXT && key.type != KeyType.ZWNJ
        val button = Button(context).apply {
            text = when (key.type) {
                KeyType.SPACE -> if (
                    (if (layoutId == KeyboardLayoutId.SYMBOLS) {
                        lastLetterLayout
                    } else {
                        layoutId
                    }) == KeyboardLayoutId.PERSIAN
                ) {
                    "فارسی"
                } else {
                    "English"
                }
                else -> key.labelFor(shift.active)
            }
            textSize = when {
                key.type == KeyType.ZWNJ -> 11f
                key.type == KeyType.SPACE -> 12f
                key.label.length > 2 -> 13f
                else -> 18f
            }
            isAllCaps = false
            stateListAnimator = null
            elevation = 0f
            minWidth = 0
            minimumWidth = 0
            minHeight = 0
            minimumHeight = 0
            setPadding(0, 0, 0, 0)
            val shiftActive = key.type == KeyType.SHIFT && shift.active
            background = AvaTheme.card(
                context,
                radiusDp = 10,
                fill = when {
                    shiftActive -> AvaTheme.accent
                    special -> AvaTheme.background
                    else -> AvaTheme.surface
                },
                stroke = if (special && !shiftActive) {
                    AvaTheme.background
                } else {
                    AvaTheme.border
                },
            )
            setTextColor(
                when {
                    shiftActive -> AvaTheme.onAccent
                    key.type == KeyType.SPACE -> AvaTheme.muted
                    else -> AvaTheme.text
                },
            )
            contentDescription = when (key.type) {
                KeyType.BACKSPACE ->
                    context.getString(R.string.ime_backspace)
                KeyType.SPACE -> context.getString(R.string.ime_space)
                KeyType.SHIFT -> context.getString(R.string.kb_shift)
                KeyType.ENTER -> context.getString(R.string.kb_enter)
                KeyType.LANGUAGE ->
                    context.getString(R.string.kb_switch_language)
                KeyType.SYMBOLS -> context.getString(R.string.kb_symbols)
                KeyType.LETTERS -> context.getString(R.string.kb_letters)
                else -> key.labelFor(shift.active)
            }
            layoutParams = LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, key.weight)
                .apply {
                    marginStart = dp(2)
                    marginEnd = dp(2)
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
                if (key.type == KeyType.TEXT && shifted != null &&
                    shifted != key.output
                ) {
                    button.setOnLongClickListener {
                        actions.onText(shifted)
                        true
                    }
                }
            }
        }
        return button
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
            KeyType.LETTERS -> setLayout(lastLetterLayout)
            KeyType.CURSOR_LEFT -> actions.onCursorMove(left = true)
            KeyType.CURSOR_RIGHT -> actions.onCursorMove(left = false)
        }
    }

    /** fa ⇄ en; from symbols, jump to the other letter layout. */
    private fun switchLanguage() {
        val next = if (lastLetterLayout == KeyboardLayoutId.PERSIAN) {
            KeyboardLayoutId.ENGLISH
        } else {
            KeyboardLayoutId.PERSIAN
        }
        setLayout(next)
        actions.onLayoutChanged(next)
    }

    /**
     * Backspace with long-press repeat: one delete on touch
     * down, then repeat after 400 ms every 50 ms. Click listener
     * stays for accessibility (TalkBack) activation.
     */
    private fun attachBackspaceRepeat(button: Button) {
        button.setOnClickListener { actions.onBackspace() }
        var repeat: Runnable? = null
        button.setOnTouchListener { view, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    view.isPressed = true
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
                    repeat?.let { handler.removeCallbacks(it) }
                    repeat = null
                    true
                }
                else -> true
            }
        }
    }

    /**
     * Spacebar: tap = space, horizontal drag = cursor movement
     * (one step per 24 dp), long-press = switch fa/en.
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
            setPadding(dp(10), dp(4), dp(10), dp(8))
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
            textSize = 15f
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
            background = AvaTheme.card(context, radiusDp = 12)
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
                    elevation = 0f
                    gravity = Gravity.START or Gravity.CENTER_VERTICAL
                    maxLines = 2
                    ellipsize = TextUtils.TruncateAt.END
                    textDirection = View.TEXT_DIRECTION_FIRST_STRONG
                    background = AvaTheme.card(context, radiusDp = 12)
                    setTextColor(AvaTheme.text)
                    setPadding(dp(12), dp(6), dp(12), dp(6))
                    minHeight = dp(48)
                    minimumHeight = dp(48)
                    layoutParams = LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        ViewGroup.LayoutParams.WRAP_CONTENT,
                    ).apply { topMargin = dp(6) }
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
            setPadding(dp(6), dp(2), dp(6), dp(6))
            layoutParams = LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                keyRowHeight() * 4,
            )
        }
        val tabs = LinearLayout(context).apply {
            orientation = HORIZONTAL
        }
        for (category in categories) {
            tabs.addView(Button(context).apply {
                text = category.icon
                textSize = 18f
                isAllCaps = false
                stateListAnimator = null
                elevation = 0f
                background = AvaTheme.card(
                    context,
                    radiusDp = 12,
                    fill = if (category.id == selected.id) {
                        AvaTheme.surface
                    } else {
                        AvaTheme.background
                    },
                    stroke = if (category.id == selected.id) {
                        AvaTheme.accent
                    } else {
                        AvaTheme.background
                    },
                )
                minWidth = dp(48)
                minimumWidth = dp(48)
                minHeight = dp(44)
                minimumHeight = dp(44)
                layoutParams = LayoutParams(dp(52), dp(44))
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
                    ViewGroup.LayoutParams.MATCH_PARENT, dp(48),
                )
            }
            for (emoji in chunk) {
                row.addView(Button(context).apply {
                    text = emoji
                    textSize = 21f
                    isAllCaps = false
                    stateListAnimator = null
                    elevation = 0f
                    setBackgroundColor(AvaTheme.background)
                    minWidth = 0
                    minimumWidth = 0
                    minHeight = dp(48)
                    minimumHeight = dp(48)
                    setPadding(0, 0, 0, 0)
                    layoutParams = LayoutParams(0, dp(48), 1f)
                    setOnClickListener { actions.onEmojiPicked(emoji) }
                })
            }
            // Pad a short last row so emoji keep their size.
            repeat(EMOJI_COLUMNS - chunk.size) {
                row.addView(View(context).apply {
                    layoutParams = LayoutParams(0, dp(48), 1f)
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
        // No repeat/long-press runnable may outlive the view.
        handler.removeCallbacksAndMessages(null)
        super.onDetachedFromWindow()
    }

    companion object {
        private const val BACKSPACE_DELAY_MS = 400L
        private const val BACKSPACE_REPEAT_MS = 50L
        private const val SPACE_LONG_PRESS_MS = 500L
        private const val EMOJI_COLUMNS = 8
    }
}
