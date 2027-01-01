package app.avatype

import android.Manifest
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.inputmethodservice.InputMethodService
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.content.ContextCompat
import kotlin.concurrent.thread

/**
 * AvaType keyboard: voice dictation stays primary — the mic
 * lives in the keyboard toolbar (0.5.7 redesign; the old
 * oversized Speak/open-app bars are gone) above a full typing
 * keyboard (English
 * QWERTY + Persian, symbols, suggestions, clipboard history,
 * emoji) so editing no longer means switching keyboards. While
 * recording, the typing keyboard collapses and Pause/Cancel
 * take its place.
 *
 * Dictation is long-form: no fixed cap (user max duration +
 * storage guard, see [RecordingGuard]), live streaming partials
 * as composing text, and 30 s segment batch fallback merged by
 * [TranscriptMerge] if streaming fails at any point. Audio-focus
 * loss (a call, another recorder) stops cleanly and keeps the
 * transcript so far. Pause/resume discards paused audio.
 *
 * Privacy by field ([EditorPolicies]): password fields disable
 * voice, suggestions and clipboard capture (typing still works);
 * no-suggestions / email / number fields get no suggestion
 * strip. Clipboard history is local, capped, clearable, and
 * refuses clips marked sensitive by the source app.
 *
 * Lifecycle (no foreground service): recording only happens
 * while this IME is visible. Finishing input or hiding the
 * window stops capture but keeps the provisional text in the
 * field and saves the best partial to history; switching editor
 * saves it to history only — text never commits into a
 * different field (editor identity is checked on every partial
 * and on commit by [TextEditorAdapter]). Rotating recreates the
 * input view but not the service, so dictation continues and
 * the new view re-renders the recording/transcribing state.
 *
 * Provisional sync (0.5.5): partials update only the changed
 * range of the composing span ([TextEditorAdapter]); if the
 * user moves the cursor or edits the span, sync detaches and
 * later text goes to the preview/history instead of overwriting
 * their edit. A failed final decode keeps the best partial.
 */
class AvaTypeImeService : InputMethodService(), KeyboardActions {
    private val recorder = Recorder()
    private lateinit var live: LiveTranscriber
    private var lang: String? = null

    /** Localized context for strings/direction; rebuilt per view. */
    private lateinit var ui: Context
    private lateinit var status: TextView
    private lateinit var noticeBar: LinearLayout
    private lateinit var noticeAction: Button
    private lateinit var voicePanel: LinearLayout
    private lateinit var finishButton: Button
    private lateinit var pauseButton: Button
    private lateinit var cancelButton: Button
    private lateinit var recordingBar: RecordingBar
    private var keyboardView: KeyboardView? = null

    /** Policy for the focused field; permissive until one starts. */
    private var policy: EditorPolicy = EditorPolicies.from(
        inputType = 1, imeOptions = 0, suggestionsEnabledByUser = true,
    )

    private var longDictation: LongDictation? = null
    private var segmentProgress: Pair<Int, Int>? = null
    private var focusGuard: AudioFocusGuard? = null
    private var clipboardManager: ClipboardManager? = null
    private val clipboardListener =
        ClipboardManager.OnPrimaryClipChangedListener {
            capturePrimaryClip()
        }

    private val uiHandler = Handler(Looper.getMainLooper())
    private var elapsedTicker: Runnable? = null

    /** Guards against double-finish (tap + limit racing). */
    @Volatile
    private var finishingRecording = false

    /** Bumped per dictation so stale partials/results are ignored. */
    private var dictationGeneration = 0

    /**
     * Provisional-text sync for the current dictation: minimal
     * range updates, editor-identity checks, user-edit detach,
     * and best-partial recovery (see [TextEditorAdapter]).
     */
    private val editorAdapter = TextEditorAdapter(
        connection = { currentInputConnection },
        editorKey = { editorKey() },
    )

    override fun onCreate() {
        super.onCreate()
        live = LiveTranscriber(this)
        clipboardManager = getSystemService(Context.CLIPBOARD_SERVICE)
            as? ClipboardManager
        runCatching {
            clipboardManager?.addPrimaryClipChangedListener(
                clipboardListener,
            )
        }
    }

    private fun s(resId: Int): String = ui.getString(resId)

    override fun onCreateInputView(): View {
        AvaTheme.apply(this)
        ui = AppPrefs.localizedContext(this)
        val resolution = AppPrefs.resolveUiLanguage(this)
        val root = LinearLayout(ui).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(dp(2), dp(2), dp(2), dp(4))
            setBackgroundColor(AvaTheme.keyBackground)
            layoutDirection = if (resolution.isRtl) {
                View.LAYOUT_DIRECTION_RTL
            } else {
                View.LAYOUT_DIRECTION_LTR
            }
        }
        // Compact notice banner (setup problems, terminal
        // messages). One slim row, hidden when all is well —
        // never the old full-width Speak/open-app stack.
        status = TextView(ui).apply {
            gravity = Gravity.CENTER_VERTICAL
            textSize = 13f
            maxLines = 2
            setTextColor(AvaTheme.text)
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
            layoutParams = LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f,
            )
        }
        noticeAction = Button(ui).apply {
            text = s(R.string.ime_open_app)
            textSize = 13f
            minHeight = dp(40)
            minimumHeight = dp(40)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, dp(40),
            ).apply { marginStart = dp(8) }
            AvaTheme.stylePillButton(this, filled = false)
            visibility = View.GONE
            setOnClickListener { openContainingApp() }
        }
        noticeBar = LinearLayout(ui).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(10), dp(2), dp(6), dp(2))
            visibility = View.GONE
            addView(status)
            addView(noticeAction)
        }
        root.addView(noticeBar)

        // Voice panel: replaces the key rows while recording,
        // at roughly keyboard height so the editor does not jump.
        recordingBar = RecordingBar(ui).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            )
        }
        val controlRow = LinearLayout(ui).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(8) }
        }
        pauseButton = Button(ui).apply {
            text = s(R.string.ime_pause)
            textSize = 15f
            minHeight = dp(48)
            minimumHeight = dp(48)
            layoutParams = LinearLayout.LayoutParams(0, dp(48), 1f)
            AvaTheme.stylePillButton(this, filled = false)
            setOnClickListener { togglePause() }
        }
        controlRow.addView(pauseButton)
        cancelButton = Button(ui).apply {
            text = s(R.string.ime_cancel)
            textSize = 15f
            minHeight = dp(48)
            minimumHeight = dp(48)
            layoutParams = LinearLayout.LayoutParams(0, dp(48), 1f)
                .apply { marginStart = dp(8) }
            AvaTheme.stylePillButton(this, filled = false)
            setOnClickListener { cancelDictation(userInitiated = true) }
        }
        controlRow.addView(cancelButton)
        finishButton = Button(ui).apply {
            text = s(R.string.ime_stop)
            textSize = 15f
            minHeight = dp(48)
            minimumHeight = dp(48)
            layoutParams = LinearLayout.LayoutParams(0, dp(48), 1.2f)
                .apply { marginStart = dp(8) }
            AvaTheme.stylePillButton(
                this, filled = true, fillColor = AvaTheme.recording,
            )
            setOnClickListener { toggleRecording() }
        }
        controlRow.addView(finishButton)
        voicePanel = LinearLayout(ui).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(6), dp(6), dp(6), dp(6))
            visibility = View.GONE
            addView(recordingBar)
            addView(controlRow)
        }
        root.addView(voicePanel)

        val keyboard = KeyboardView(
            context = ui,
            actions = this,
            initialLayout = policy.initialLayout
                ?: KeyboardStore.lastLayout(this),
            heightScale = KeyboardStore.height(this).scale,
            toolbarConfig = KeyboardStore.toolbarConfig(this),
            hapticsEnabled = KeyboardStore.hapticsEnabled(this),
        ).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            )
        }
        keyboardView = keyboard
        if (policy.initialLayout == null) {
            keyboard.setLayoutCode(KeyboardStore.lastLayoutCode(this))
        }
        root.addView(keyboard)
        keyboard.setStripVisible(policy.suggestionsAllowed)

        // targetSdk 37 edge-to-edge: keep the keyboard (now the
        // bottom element) above the navigation bar in gesture and
        // 3-button modes.
        root.applySystemBarInsets(top = false)
        refreshState()
        if (recorder.isRecording || finishingRecording) {
            // Input view recreated mid-dictation (e.g. rotation):
            // keep showing the true state on the new views.
            keyboard.visibility = View.GONE
            voicePanel.visibility = View.VISIBLE
            if (recorder.isRecording) {
                recordingBar.showRecording()
                recordingBar.setPreview(editorAdapter.bestPartial)
                finishButton.text = s(R.string.ime_stop)
                finishButton.isEnabled = true
                pauseButton.text = s(
                    if (recorder.isPaused) {
                        R.string.ime_resume
                    } else {
                        R.string.ime_pause
                    },
                )
                updateListeningStatus()
            } else {
                recordingBar.showTranscribing()
                recordingBar.setPreview(editorAdapter.bestPartial)
                finishButton.text = s(R.string.ime_transcribing)
                finishButton.isEnabled = false
                showNotice(s(R.string.ime_transcribing))
            }
        } else {
            updateSuggestions()
        }
        return root
    }

    private fun cycleDictationLanguage() {
        if (recorder.isRecording || finishingRecording) return
        val packLanguages = EngineHolder.packLanguages(this)
        if (packLanguages.isEmpty()) return
        val idx = packLanguages.indexOfFirst { it.code == lang }
        val next = packLanguages[(idx + 1) % packLanguages.size]
        try {
            EngineHolder.setLanguageInCurrentPack(this, next.code)
            lang = next.code
            refreshState()
        } catch (e: AvaTypeException) {
            showNotice(ui.getString(R.string.status_error, e.toString()))
        }
        keyboardView?.refreshVoice()
    }

    override fun onStartInputView(info: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        policy = EditorPolicies.from(
            inputType = info?.inputType ?: 0,
            imeOptions = info?.imeOptions ?: 0,
            suggestionsEnabledByUser =
                KeyboardStore.suggestionsEnabled(this),
        )
        // Editor changed under an active dictation: stop capture
        // and save the best partial to history rather than risk
        // composing/committing into the wrong field.
        if ((recorder.isRecording || finishingRecording) &&
            editorAdapter.sync.editorKey != null &&
            editorKey(info) != editorAdapter.sync.editorKey
        ) {
            cancelDictation(
                userInitiated = false, keepText = true,
                editorGone = true,
            )
        }
        keyboardView?.let { keyboard ->
            keyboard.setStripVisible(policy.suggestionsAllowed)
            val initial = policy.initialLayout
            if (initial != null) {
                keyboard.setLayout(initial)
            } else if (keyboard.currentLayout ==
                KeyboardLayoutId.SYMBOLS
            ) {
                keyboard.setLayoutCode(
                    KeyboardStore.lastLayoutCode(this),
                )
            }
            keyboard.showKeys()
        }
        // A clip copied in another app, then this keyboard opened:
        // capture it now (policy + sensitive gates still apply).
        capturePrimaryClip()
        refreshState()
        updateSuggestions()
    }

    /**
     * Re-read selection/model/permission state. The system may
     * cache the input view, so without this the IME could keep
     * showing "open the app first" after setup completed there.
     */
    private fun refreshState() {
        if (!::status.isInitialized ||
            recorder.isRecording || finishingRecording
        ) {
            return
        }
        AvaTheme.apply(this)
        lang = EngineHolder.selectionOrNull(this)?.language
        val modelReady = try {
            lang != null && EngineHolder.isModelInstalled(this)
        } catch (_: Throwable) {
            false
        }
        val micReady = ContextCompat.checkSelfPermission(
            this, Manifest.permission.RECORD_AUDIO,
        ) == PackageManager.PERMISSION_GRANTED
        voiceReady = modelReady && micReady && policy.voiceAllowed
        keyboardView?.visibility = View.VISIBLE
        voicePanel.visibility = View.GONE
        keyboardView?.refreshVoice()
        // An error bar stays until the next dictation; other
        // states clear when idle.
        if (recordingBar.state != VoiceUxState.ERROR) {
            recordingBar.hideBar()
        }
        when {
            !policy.voiceAllowed ->
                showNotice(s(R.string.ime_password_voice_off))
            lang == null -> showNotice(
                s(R.string.ime_open_app_choose), openApp = true,
            )
            !modelReady -> showNotice(
                s(R.string.ime_open_app_download), openApp = true,
            )
            !micReady -> showNotice(
                s(R.string.ime_mic_permission), openApp = true,
            )
            else -> hideNotice()
        }
    }

    /** One slim banner row; [openApp] adds the setup action. */
    private fun showNotice(message: String, openApp: Boolean = false) {
        if (!::noticeBar.isInitialized) return
        status.text = message
        noticeAction.visibility = if (openApp) View.VISIBLE else View.GONE
        noticeBar.visibility = View.VISIBLE
    }

    private fun hideNotice() {
        if (::noticeBar.isInitialized) {
            noticeBar.visibility = View.GONE
        }
    }

    /** Voice availability for the toolbar mic. */
    private var voiceReady = false

    private fun openContainingApp() {
        val intent = Intent(this, MainActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        runCatching { startActivity(intent) }
            .onFailure { showNotice(s(R.string.ime_open_app_choose), openApp = true) }
    }

    /** Stable-enough identity of the currently focused editor. */
    private fun editorKey(info: EditorInfo? = currentInputEditorInfo): String? =
        info?.let { "${it.packageName}|${it.fieldId}|${it.fieldName}" }

    /** Save recovered dictation text so it is never silently lost. */
    private fun saveToHistory(text: String, language: String?) {
        if (text.isEmpty()) return
        HistoryStore.add(
            this,
            HistoryEntry(
                text = text,
                language = language,
                timestampMillis = System.currentTimeMillis(),
                source = HistorySource.KEYBOARD,
            ),
        )
    }

    /**
     * Editor selection reports feed user-edit detection: moving
     * the cursor or editing the provisional span detaches sync so
     * dictation stops overwriting the user's text (recording
     * continues; the result is saved to history instead).
     */
    override fun onUpdateSelection(
        oldSelStart: Int,
        oldSelEnd: Int,
        newSelStart: Int,
        newSelEnd: Int,
        candidatesStart: Int,
        candidatesEnd: Int,
    ) {
        super.onUpdateSelection(
            oldSelStart, oldSelEnd, newSelStart, newSelEnd,
            candidatesStart, candidatesEnd,
        )
        if (!recorder.isRecording && !finishingRecording) return
        val detachedNow = editorAdapter.onSelectionReport(
            newSelStart, newSelEnd, candidatesStart, candidatesEnd,
        )
        if (detachedNow && ::status.isInitialized) {
            showNotice(s(R.string.ime_user_edited))
        }
    }

    // -- KeyboardActions ----------------------------------------------------

    override fun onText(text: String) {
        if (recorder.isRecording || finishingRecording) return
        runCatching { currentInputConnection?.commitText(text, 1) }
        updateSuggestions()
    }

    override fun onBackspace() {
        if (recorder.isRecording || finishingRecording) return
        val connection = currentInputConnection ?: return
        runCatching {
            val selected = connection.getSelectedText(0)
            if (!selected.isNullOrEmpty()) {
                connection.commitText("", 1)
            } else {
                // Code points, so emoji delete as one character.
                connection.deleteSurroundingTextInCodePoints(1, 0)
            }
        }
        updateSuggestions()
    }

    override fun onEnter() {
        if (recorder.isRecording || finishingRecording) return
        val connection = currentInputConnection ?: return
        runCatching {
            if (policy.enterCommitsNewline) {
                connection.commitText("\n", 1)
            } else if (!connection.performEditorAction(policy.imeAction)) {
                connection.commitText("\n", 1)
            }
        }
        updateSuggestions()
    }

    override fun onCursorMove(left: Boolean) {
        if (recorder.isRecording || finishingRecording) return
        // Visual left/right, the standard keyboard behaviour; in
        // RTL text visual-left is logically forward.
        runCatching {
            sendDownUpKeyEvents(
                if (left) KeyEvent.KEYCODE_DPAD_LEFT
                else KeyEvent.KEYCODE_DPAD_RIGHT,
            )
        }
        // Cursor position settles asynchronously in the editor;
        // refresh suggestions on the next frame.
        uiHandler.post { updateSuggestions() }
    }

    override fun onLayoutChanged(layout: KeyboardLayoutId) {
        KeyboardStore.setLastLayout(this, layout)
        updateSuggestions()
    }

    override fun onLayoutCodeChanged(code: String) {
        KeyboardStore.setLastLayoutCode(this, code)
        updateSuggestions()
    }

    override fun enabledLayoutCodes(): List<String> =
        KeyboardStore.enabledLayoutCodes(this)

    override fun onEnabledLayoutCodesChanged(codes: List<String>) {
        KeyboardStore.setEnabledLayoutCodes(this, codes)
    }

    override fun onSuggestionPicked(word: String) {
        if (!policy.suggestionsAllowed) return
        val connection = currentInputConnection ?: return
        val before = runCatching {
            connection.getTextBeforeCursor(64, 0)?.toString()
        }.getOrNull() ?: return
        val typed = WordContext.currentWord(before)
        runCatching {
            if (typed.isNotEmpty()) {
                connection.deleteSurroundingTextInCodePoints(
                    typed.codePointCount(0, typed.length), 0,
                )
            }
            connection.commitText("$word ", 1)
        }
        updateSuggestions()
    }

    override fun onAddPersonalWord(word: String) {
        if (KeyboardStore.addPersonalWord(this, word)) {
            showNotice(ui.getString(R.string.kb_personal_added, word))
        }
        updateSuggestions()
    }

    override fun onClipboardPaste(text: String) {
        if (recorder.isRecording || finishingRecording) return
        runCatching { currentInputConnection?.commitText(text, 1) }
        updateSuggestions()
    }

    override fun onClipboardDelete(entry: ClipboardEntry) {
        KeyboardStore.removeClipboardEntry(this, entry)
    }

    override fun onClipboardClearAll() {
        KeyboardStore.clearClipboardHistory(this)
    }

    override fun onEmojiPicked(emoji: String) {
        if (recorder.isRecording || finishingRecording) return
        runCatching { currentInputConnection?.commitText(emoji, 1) }
        KeyboardStore.addRecentEmoji(this, emoji)
        updateSuggestions()
    }

    override fun onOpenApp() = openContainingApp()

    override fun onVoiceToggle() = toggleRecording()

    override fun voiceEnabled(): Boolean = voiceReady

    override fun voiceLanguageLabel(): String? =
        lang?.let { Languages.byCode(it)?.native }

    override fun onVoiceLanguageCycle() = cycleDictationLanguage()

    override fun clipboardEntries(): List<ClipboardEntry> =
        KeyboardStore.clipboardEntries(this)

    override fun clipboardEnabled(): Boolean =
        KeyboardStore.clipboardHistoryEnabled(this)

    override fun recentEmoji(): List<String> =
        KeyboardStore.recentEmoji(this)

    /**
     * Refresh the suggestion strip from the text before the
     * cursor. Only ever reads field text when the field policy
     * allows suggestions — never in password/no-suggestions
     * fields — and the text is used in-memory only.
     */
    private fun updateSuggestions() {
        val keyboard = keyboardView ?: return
        if (!policy.suggestionsAllowed ||
            recorder.isRecording || finishingRecording
        ) {
            keyboard.setStripVisible(policy.suggestionsAllowed)
            if (!policy.suggestionsAllowed) return
            keyboard.setSuggestions(emptyList(), null, canAddPersonal = false)
            return
        }
        keyboard.setStripVisible(true)
        val before = runCatching {
            currentInputConnection?.getTextBeforeCursor(64, 0)?.toString()
        }.getOrNull() ?: ""
        val typed = WordContext.currentWord(before)
        if (typed.isEmpty()) {
            keyboard.setSuggestions(emptyList(), null, canAddPersonal = false)
            return
        }
        val engine = Wordlists.engineFor(
            this, WordContext.isPersianScript(typed),
        )
        keyboard.setSuggestions(
            suggestions = engine.suggest(typed),
            typedWord = typed,
            canAddPersonal = typed.length >= 3 && !engine.knows(typed),
        )
    }

    // -- Clipboard capture ----------------------------------------------------

    /**
     * Capture the primary clip into local history, gated by the
     * user toggle, the current field's policy (never from a
     * password field) and the source app's sensitive marking
     * (ClipDescription.EXTRA_IS_SENSITIVE, Android 13+; the
     * literal key is used so older versions simply have no
     * marking to read). Android 10+ only lets the focused app /
     * default IME read the clipboard, so this is best-effort.
     */
    private fun capturePrimaryClip() {
        val manager = clipboardManager ?: return
        runCatching {
            val clip = manager.primaryClip ?: return
            if (clip.itemCount == 0) return
            val sensitive = clip.description.extras?.getBoolean(
                ClipDescription.EXTRA_IS_SENSITIVE, false,
            ) ?: false
            val text = clip.getItemAt(0).coerceToText(this)?.toString()
                ?: return
            KeyboardStore.captureClipboard(
                context = this,
                text = text,
                fieldAllowsCapture = policy.clipboardCaptureAllowed,
                clipSensitive = sensitive,
            )
        }
        keyboardView?.refreshPanel()
    }

    // -- Dictation ------------------------------------------------------------

    private fun toggleRecording() {
        if (recorder.isRecording) {
            finishRecording()
            return
        }
        if (finishingRecording) return
        if (!policy.voiceAllowed) {
            showNotice(s(R.string.ime_password_voice_off))
            return
        }
        val chosen = lang
        if (chosen == null) {
            showNotice(s(R.string.ime_open_app_choose), openApp = true)
            return
        }
        val modelReady = try {
            EngineHolder.isModelInstalled(this)
        } catch (e: Throwable) {
            showNotice(ui.getString(R.string.status_error, e.toString()))
            return
        }
        if (!modelReady) {
            showNotice(s(R.string.ime_open_app_download), openApp = true)
            return
        }
        if (ContextCompat.checkSelfPermission(
                this, Manifest.permission.RECORD_AUDIO,
            ) != PackageManager.PERMISSION_GRANTED
        ) {
            // An IME cannot request runtime permissions itself.
            showNotice(s(R.string.ime_mic_permission), openApp = true)
            return
        }
        val generation = ++dictationGeneration
        editorAdapter.begin()
        segmentProgress = null
        val session = LongDictation(this, chosen) { done, total ->
            recordingBar.post {
                if (generation == dictationGeneration &&
                    recorder.isRecording
                ) {
                    segmentProgress = done to total
                    updateListeningStatus()
                }
            }
        }
        longDictation = session
        val guard = AudioFocusGuard(this) {
            // A call / another recorder took the mic: stop
            // cleanly and keep the transcript so far.
            recordingBar.post {
                if (generation == dictationGeneration &&
                    recorder.isRecording
                ) {
                    showNotice(s(R.string.ime_interrupted))
                    finishRecording()
                }
            }
        }
        focusGuard = guard
        guard.request()
        live.start(
            lang = chosen,
            onPartial = { partial ->
                recordingBar.post {
                    if (generation != dictationGeneration ||
                        !recorder.isRecording
                    ) {
                        return@post
                    }
                    // Minimal range update into the field, or
                    // preview-only after a user-edit detach.
                    val result = editorAdapter.onPartial(partial)
                    recordingBar.setPreview(partial)
                    if (result ==
                        TextEditorAdapter.PartialResult.DETACHED
                    ) {
                        showNotice(s(R.string.ime_user_edited))
                    }
                }
            },
            onFallback = {
                session.enableFallback()
                recordingBar.post {
                    if (generation == dictationGeneration &&
                        recorder.isRecording
                    ) {
                        showNotice(s(R.string.ime_live_unavailable))
                    }
                }
            },
        )
        val started = recorder.start(
            maxDurationSeconds = KeyboardStore.maxDurationSeconds(this),
            onLimit = { reason ->
                recordingBar.post {
                    if (generation != dictationGeneration) return@post
                    showNotice(s(
                        if (reason == RecordingLimitReason.STORAGE_GUARD) {
                            R.string.ime_storage_limit
                        } else {
                            R.string.ime_timeout
                        },
                    ))
                    // The recorder already stopped itself at the
                    // limit (isRecording is false); finalize
                    // unconditionally so the captured tail is
                    // transcribed/committed, not dropped.
                    finishRecording()
                }
            },
            onError = { message ->
                recordingBar.post {
                    if (generation != dictationGeneration ||
                        finishingRecording
                    ) {
                        return@post
                    }
                    if (recorder.elapsedSeconds >= 2 ||
                        session.segmentCount > 0
                    ) {
                        // Mid-recording failure (mic taken): keep
                        // what was captured instead of discarding.
                        session.enableFallback()
                        showNotice(s(R.string.ime_interrupted))
                        finishRecording()
                    } else {
                        // Capture never really started: keep any
                        // preview text in the field + history,
                        // show the error state, never discard.
                        dictationGeneration++
                        live.cancel()
                        session.cancel()
                        longDictation = null
                        focusGuard?.abandon()
                        focusGuard = null
                        saveToHistory(
                            editorAdapter.keepProvisionalAndReset(),
                            chosen,
                        )
                        showNotice(ui.getString(
                            R.string.status_mic_error, message,
                        ))
                        recordingBar.showError(
                            ui.getString(
                                R.string.status_mic_error, message,
                            ),
                        )
                        refreshState()
                    }
                }
            },
            onChunk = { chunk -> live.feed(chunk) },
            onSegment = { samples, index ->
                session.onSegment(samples, index)
            },
            onLevel = { level ->
                recordingBar.post { recordingBar.setLevel(level) }
            },
        )
        if (started) {
            keyboardView?.visibility = View.GONE
            voicePanel.visibility = View.VISIBLE
            hideNotice()
            recordingBar.showRecording()
            recordingBar.setPreview("")
            finishButton.text = s(R.string.ime_stop)
            finishButton.contentDescription = s(R.string.ime_stop_desc)
            finishButton.isEnabled = true
            cancelButton.contentDescription = s(R.string.ime_cancel_desc)
            pauseButton.text = s(R.string.ime_pause)
            updateListeningStatus()
            startElapsedTicker(generation)
        } else {
            live.cancel()
            session.cancel()
            longDictation = null
            guard.abandon()
            focusGuard = null
            editorAdapter.abandonAndReset()
        }
    }

    private fun togglePause() {
        if (!recorder.isRecording) return
        if (recorder.isPaused) {
            recorder.resume()
            pauseButton.text = s(R.string.ime_pause)
            recordingBar.showResumed()
        } else {
            recorder.pause()
            pauseButton.text = s(R.string.ime_resume)
            recordingBar.showPaused()
        }
        updateListeningStatus()
    }

    private fun updateListeningStatus() {
        val base = ui.getString(
            if (recorder.isPaused) {
                R.string.ime_paused_elapsed
            } else {
                R.string.ime_listening_elapsed
            },
            RecordingGuard.formatDuration(recorder.elapsedSeconds),
        )
        val progress = segmentProgress
        val text = if (progress != null && progress.second > 0) {
            base + " · " + ui.getString(
                R.string.ime_segment_progress,
                progress.first, progress.second,
            )
        } else {
            base
        }
        showNotice(text)
    }

    private fun startElapsedTicker(generation: Int) {
        stopElapsedTicker()
        val ticker = object : Runnable {
            override fun run() {
                if (generation != dictationGeneration ||
                    !recorder.isRecording
                ) {
                    return
                }
                updateListeningStatus()
                uiHandler.postDelayed(this, ELAPSED_TICK_MS)
            }
        }
        elapsedTicker = ticker
        uiHandler.postDelayed(ticker, ELAPSED_TICK_MS)
    }

    private fun stopElapsedTicker() {
        elapsedTicker?.let { uiHandler.removeCallbacks(it) }
        elapsedTicker = null
    }

    private fun finishRecording() {
        if (finishingRecording) return
        finishingRecording = true
        val chosen = lang ?: run { finishingRecording = false; return }
        val generation = dictationGeneration
        stopElapsedTicker()
        focusGuard?.abandon()
        focusGuard = null
        finishButton.text = s(R.string.ime_transcribing)
        finishButton.isEnabled = false
        pauseButton.isEnabled = false
        cancelButton.isEnabled = false
        recordingBar.showTranscribing()
        showNotice(s(R.string.ime_transcribing))
        val session = longDictation
        thread {
            val audio = recorder.stop()
            live.finish { finalText ->
                if (finalText != null) {
                    // Streaming won: segment temps are deleted
                    // untranscribed inside cancel().
                    session?.cancel()
                    translateThenPost(
                        generation, chosen, finalText, null,
                        usedFallback = false,
                    )
                } else if (session != null) {
                    session.enableFallback()
                    session.finish(audio) { merged, error ->
                        translateThenPost(
                            generation, chosen, merged ?: "", error,
                            usedFallback = true,
                        )
                    }
                } else {
                    postDictationResult(
                        generation, chosen, "", null, usedFallback = true,
                    )
                }
            }
        }
    }

    /**
     * Offline speech translation (0.5.9), on the finishing
     * background thread: only the finalized segment is translated,
     * exactly once, before commit. Partials stayed provisional
     * source-language composing text. On any failure the original
     * text is committed and the fallback is surfaced, never silent.
     */
    private fun translateThenPost(
        generation: Int,
        chosen: String,
        outcome: String,
        error: AvaTypeException?,
        usedFallback: Boolean,
    ) {
        if (error != null || outcome.isBlank()) {
            postDictationResult(generation, chosen, outcome, error, usedFallback)
            return
        }
        when (val result = Translation.maybeTranslateFinal(this, chosen, outcome)) {
            is Translation.Outcome.Commit -> postDictationResult(
                generation,
                if (result.translated) TranslationPrefs.target(this) else chosen,
                result.text,
                null,
                usedFallback,
            )
            is Translation.Outcome.Fallback -> postDictationResult(
                generation,
                chosen,
                result.original,
                null,
                usedFallback,
                translationFallback = true,
            )
        }
    }

    private fun postDictationResult(
        generation: Int,
        chosen: String,
        outcome: String,
        error: AvaTypeException?,
        usedFallback: Boolean,
        translationFallback: Boolean = false,
    ) {
        recordingBar.post {
            if (generation != dictationGeneration) return@post
            finishingRecording = false
            longDictation = null
            // The adapter lands the final (or the recovered best
            // partial on decode failure) as a minimal range edit,
            // or reports SaveOnly when the user edited / the field
            // changed / the editor rejected it. Either way the
            // text is kept: inserted, or saved to history.
            val result = editorAdapter.commitFinal(
                finalText = if (error == null) outcome else null,
                hadError = error != null,
            )
            var barMessage: String? = null
            var barIsError = false
            var terminalMessage: CharSequence = ""
            when (result) {
                is TextEditorAdapter.CommitOutcome.Inserted -> {
                    saveToHistory(result.text, chosen)
                    terminalMessage = when {
                        translationFallback ->
                            s(R.string.ime_translation_fallback)
                        result.recovered -> s(R.string.ime_kept_preview)
                        usedFallback ->
                            s(R.string.ime_live_unavailable_done)
                        else -> s(R.string.ime_ready)
                    }
                    barMessage = s(R.string.ime_inserted)
                    barIsError = result.recovered
                }
                is TextEditorAdapter.CommitOutcome.SaveOnly -> {
                    saveToHistory(result.text, chosen)
                    terminalMessage = when {
                        error != null && isModelError(error) ->
                            s(R.string.ime_model_unavailable)
                        result.reason == DetachReason.EDITOR_CHANGED ->
                            s(R.string.ime_field_changed)
                        else -> s(R.string.ime_saved_history)
                    }
                    recordingBar.setPreview(result.text)
                    barMessage = terminalMessage
                    barIsError = true
                }
                is TextEditorAdapter.CommitOutcome.NothingHeard -> {
                    terminalMessage = if (error != null) {
                        if (isModelError(error)) {
                            s(R.string.ime_model_unavailable)
                        } else {
                            ui.getString(
                                R.string.status_error, error.toString(),
                            )
                        }
                    } else {
                        s(R.string.ime_nothing_heard)
                    }
                    barMessage = terminalMessage
                    barIsError = error != null
                }
            }
            editorAdapter.abandonAndReset()
            refreshState()
            // refreshState recomputes the idle notice; the
            // terminal dictation message wins.
            if (terminalMessage.isNotEmpty()) {
                showNotice(terminalMessage.toString())
            }
            pauseButton.isEnabled = true
            cancelButton.isEnabled = true
            updateSuggestions()
            // refreshState keeps an error bar but clears others;
            // show the terminal state after it so it is visible.
            val message = barMessage
            if (message != null) {
                if (barIsError) {
                    recordingBar.showError(message)
                } else {
                    recordingBar.showInserted(message)
                    recordingBar.postDelayed(
                        {
                            if (generation == dictationGeneration) {
                                recordingBar.hideBar()
                            }
                        },
                        INSERTED_VISIBLE_MS,
                    )
                }
            }
        }
    }

    /** Model load/missing/corrupt errors get a recovery message. */
    private fun isModelError(error: AvaTypeException): Boolean =
        error.code == AvaTypeException.MODEL_MISSING ||
            error.code == AvaTypeException.MODEL_CORRUPT ||
            error.code == AvaTypeException.ENGINE_INIT_FAILURE ||
            error.code == AvaTypeException.UNKNOWN_PACK

    /**
     * Stop dictation. Explicit user cancel discards the preview
     * (and only our provisional span). Lifecycle stops
     * ([keepText]) keep recognized text: in the field when the
     * same editor is still connected, otherwise history only —
     * never into a different field, never silently discarded.
     */
    private fun cancelDictation(
        userInitiated: Boolean,
        keepText: Boolean = false,
        editorGone: Boolean = false,
    ) {
        if (!recorder.isRecording && !finishingRecording) return
        dictationGeneration++
        stopElapsedTicker()
        focusGuard?.abandon()
        focusGuard = null
        if (::live.isInitialized) live.cancel()
        longDictation?.cancel()
        longDictation = null
        recorder.cancel()
        finishingRecording = false
        if (keepText) {
            val best = if (editorGone) {
                editorAdapter.abandonAndReset()
            } else {
                editorAdapter.keepProvisionalAndReset()
            }
            saveToHistory(best, lang)
        } else {
            editorAdapter.cancel()
        }
        if (::finishButton.isInitialized) {
            pauseButton.isEnabled = true
            cancelButton.isEnabled = true
            refreshState()
            updateSuggestions()
            if (userInitiated) showNotice(s(R.string.ime_cancelled))
        }
    }

    override fun onFinishInput() {
        // No foreground service: leaving the field stops capture.
        // The provisional text stays in that field and the best
        // partial is saved to history instead of being discarded.
        cancelDictation(userInitiated = false, keepText = true)
        super.onFinishInput()
    }

    override fun onWindowHidden() {
        cancelDictation(userInitiated = false, keepText = true)
        super.onWindowHidden()
    }

    override fun onDestroy() {
        cancelDictation(userInitiated = false, keepText = true)
        runCatching {
            clipboardManager?.removePrimaryClipChangedListener(
                clipboardListener,
            )
        }
        clipboardManager = null
        keyboardView = null
        super.onDestroy()
    }

    companion object {
        private const val INSERTED_VISIBLE_MS = 1200L
        private const val ELAPSED_TICK_MS = 500L
    }
}
