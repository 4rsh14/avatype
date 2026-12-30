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
 * AvaType keyboard (0.5.0): voice dictation stays primary — the
 * big Speak button sits above a full typing keyboard (English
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
 * while this IME is visible. Finishing input, hiding the
 * window, or switching editor discards the partial recording
 * and clears composing text — text never commits into a
 * different field (editor identity is checked on every partial
 * and on commit). Rotating recreates the input view but not
 * the service, so dictation continues and the new view
 * re-renders the recording/transcribing state.
 */
class AvaTypeImeService : InputMethodService(), KeyboardActions {
    private val recorder = Recorder()
    private lateinit var live: LiveTranscriber
    private var lang: String? = null

    /** Localized context for strings/direction; rebuilt per view. */
    private lateinit var ui: Context
    private lateinit var status: TextView
    private lateinit var micButton: Button
    private lateinit var pauseButton: Button
    private lateinit var cancelButton: Button
    private lateinit var openAppButton: Button
    private lateinit var langButton: Button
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
     * Identity of the editor dictation started in. Partials and
     * the final commit only land while this is still the focused
     * editor, so text never leaks into a different field/app.
     */
    private var dictationEditor: String? = null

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
            setPadding(dp(6), dp(10), dp(6), dp(8))
            setBackgroundColor(AvaTheme.keyBackground)
            layoutDirection = if (resolution.isRtl) {
                View.LAYOUT_DIRECTION_RTL
            } else {
                View.LAYOUT_DIRECTION_LTR
            }
        }
        status = TextView(ui).apply {
            gravity = Gravity.CENTER
            textSize = 14f
            setTextColor(AvaTheme.text)
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        }
        root.addView(status)

        recordingBar = RecordingBar(ui).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(6) }
        }
        root.addView(recordingBar)

        // Voice row: dictation language + the primary Speak button.
        val voiceRow = LinearLayout(ui).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(8) }
        }
        langButton = Button(ui).apply {
            textSize = 15f
            minHeight = dp(56)
            minimumHeight = dp(56)
            minWidth = dp(72)
            layoutParams = LinearLayout.LayoutParams(0, dp(56), 1f)
            AvaTheme.stylePillButton(this, filled = false)
            setCompoundDrawables(
                ui.tintedIcon(R.drawable.ic_kb_globe, AvaTheme.muted, 20),
                null, null, null,
            )
            compoundDrawablePadding = dp(6)
            setOnClickListener { cycleDictationLanguage() }
        }
        voiceRow.addView(langButton)
        micButton = Button(ui).apply {
            textSize = 20f
            minHeight = dp(56)
            minimumHeight = dp(56)
            layoutParams = LinearLayout.LayoutParams(0, dp(56), 2.4f)
                .apply { marginStart = dp(8) }
            AvaTheme.stylePillButton(this, filled = true)
            setCompoundDrawables(
                ui.tintedIcon(R.drawable.ic_kb_mic, AvaTheme.onAccent, 24),
                null, null, null,
            )
            compoundDrawablePadding = dp(8)
            setOnClickListener { toggleRecording() }
        }
        voiceRow.addView(micButton)
        root.addView(voiceRow)

        // Pause/Cancel row, only while recording.
        val controlRow = LinearLayout(ui).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(8) }
        }
        pauseButton = Button(ui).apply {
            text = s(R.string.ime_pause)
            textSize = 16f
            minHeight = dp(52)
            minimumHeight = dp(52)
            layoutParams = LinearLayout.LayoutParams(0, dp(52), 1f)
            AvaTheme.stylePillButton(this, filled = false)
            visibility = View.GONE
            setOnClickListener { togglePause() }
        }
        controlRow.addView(pauseButton)
        cancelButton = Button(ui).apply {
            text = s(R.string.ime_cancel)
            textSize = 16f
            minHeight = dp(52)
            minimumHeight = dp(52)
            layoutParams = LinearLayout.LayoutParams(0, dp(52), 1f)
                .apply { marginStart = dp(8) }
            AvaTheme.stylePillButton(this, filled = false)
            visibility = View.GONE
            setOnClickListener { cancelDictation(userInitiated = true) }
        }
        controlRow.addView(cancelButton)
        root.addView(controlRow)

        openAppButton = Button(ui).apply {
            text = s(R.string.ime_open_app)
            textSize = 15f
            minHeight = dp(48)
            minimumHeight = dp(48)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(48),
            ).apply { topMargin = dp(8) }
            AvaTheme.stylePillButton(this, filled = false)
            visibility = View.GONE
            setOnClickListener { openContainingApp() }
        }
        root.addView(openAppButton)

        val keyboard = KeyboardView(
            context = ui,
            actions = this,
            initialLayout = policy.initialLayout
                ?: KeyboardStore.lastLayout(this),
            heightScale = KeyboardStore.height(this).scale,
        ).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(4) }
        }
        keyboardView = keyboard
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
            langButton.isEnabled = false
            if (recorder.isRecording) {
                recordingBar.showRecording()
                micButton.text = s(R.string.ime_stop)
                AvaTheme.stylePillButton(
                    micButton, filled = true,
                    fillColor = AvaTheme.recording,
                )
                pauseButton.visibility = View.VISIBLE
                pauseButton.text = s(
                    if (recorder.isPaused) {
                        R.string.ime_resume
                    } else {
                        R.string.ime_pause
                    },
                )
                cancelButton.visibility = View.VISIBLE
                updateListeningStatus()
            } else {
                recordingBar.showTranscribing()
                micButton.text = s(R.string.ime_transcribing)
                micButton.isEnabled = false
                status.text = s(R.string.ime_transcribing)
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
            status.text = ui.getString(R.string.status_error, e.toString())
        }
    }

    override fun onStartInputView(info: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        policy = EditorPolicies.from(
            inputType = info?.inputType ?: 0,
            imeOptions = info?.imeOptions ?: 0,
            suggestionsEnabledByUser =
                KeyboardStore.suggestionsEnabled(this),
        )
        // Editor changed under an active dictation: discard rather
        // than risk composing/committing into the wrong field.
        if ((recorder.isRecording || finishingRecording) &&
            dictationEditor != null && editorKey(info) != dictationEditor
        ) {
            cancelDictation(userInitiated = false)
        }
        keyboardView?.let { keyboard ->
            keyboard.setStripVisible(policy.suggestionsAllowed)
            val initial = policy.initialLayout
            if (initial != null) {
                keyboard.setLayout(initial)
            } else if (keyboard.currentLayout ==
                KeyboardLayoutId.SYMBOLS
            ) {
                keyboard.setLayout(KeyboardStore.lastLayout(this))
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
        if (!::status.isInitialized || !::micButton.isInitialized ||
            recorder.isRecording || finishingRecording
        ) {
            return
        }
        AvaTheme.apply(this)
        lang = EngineHolder.selectionOrNull(this)?.language
        val packLanguages = EngineHolder.packLanguages(this)
        val modelReady = try {
            lang != null && EngineHolder.isModelInstalled(this)
        } catch (_: Throwable) {
            false
        }
        val micReady = ContextCompat.checkSelfPermission(
            this, Manifest.permission.RECORD_AUDIO,
        ) == PackageManager.PERMISSION_GRANTED
        val language = lang?.let { Languages.byCode(it) }
        langButton.text = language?.native ?: "—"
        langButton.contentDescription = language?.let {
            ui.getString(R.string.lang_cycle, it.native)
        }
        langButton.isEnabled = packLanguages.size > 1
        keyboardView?.visibility = View.VISIBLE
        pauseButton.visibility = View.GONE
        cancelButton.visibility = View.GONE
        micButton.text = s(R.string.ime_speak)
        AvaTheme.stylePillButton(micButton, filled = true)
        micButton.isEnabled = modelReady && micReady && policy.voiceAllowed
        recordingBar.hideBar()
        status.text = when {
            !policy.voiceAllowed -> s(R.string.ime_password_voice_off)
            lang == null -> s(R.string.ime_open_app_choose)
            !modelReady -> s(R.string.ime_open_app_download)
            !micReady -> s(R.string.ime_mic_permission)
            else -> s(R.string.ime_ready)
        }
        openAppButton.visibility =
            if (policy.voiceAllowed &&
                (lang == null || !modelReady || !micReady)
            ) {
                View.VISIBLE
            } else {
                View.GONE
            }
    }

    private fun openContainingApp() {
        val intent = Intent(this, MainActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        runCatching { startActivity(intent) }
            .onFailure { status.text = s(R.string.ime_open_app_choose) }
    }

    /** Stable-enough identity of the currently focused editor. */
    private fun editorKey(info: EditorInfo? = currentInputEditorInfo): String? =
        info?.let { "${it.packageName}|${it.fieldId}|${it.fieldName}" }

    /** True while the editor dictation started in is still focused. */
    private fun sameEditor(): Boolean {
        val started = dictationEditor ?: return true
        return editorKey() == started
    }

    /** Remove composing text without committing it. UI thread only. */
    private fun clearComposing() {
        val connection = currentInputConnection ?: return
        runCatching {
            connection.setComposingText("", 1)
            connection.finishComposingText()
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
            status.text = ui.getString(R.string.kb_personal_added, word)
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
            status.text = s(R.string.ime_password_voice_off)
            return
        }
        val chosen = lang
        if (chosen == null) {
            status.text = s(R.string.ime_open_app_choose)
            return
        }
        val modelReady = try {
            EngineHolder.isModelInstalled(this)
        } catch (e: Throwable) {
            status.text = ui.getString(R.string.status_error, e.toString())
            return
        }
        if (!modelReady) {
            status.text = s(R.string.ime_open_app_download)
            return
        }
        if (ContextCompat.checkSelfPermission(
                this, Manifest.permission.RECORD_AUDIO,
            ) != PackageManager.PERMISSION_GRANTED
        ) {
            // An IME cannot request runtime permissions itself.
            status.text = s(R.string.ime_mic_permission)
            openAppButton.visibility = View.VISIBLE
            return
        }
        val generation = ++dictationGeneration
        dictationEditor = editorKey()
        segmentProgress = null
        val session = LongDictation(this, chosen) { done, total ->
            micButton.post {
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
            micButton.post {
                if (generation == dictationGeneration &&
                    recorder.isRecording
                ) {
                    status.text = s(R.string.ime_interrupted)
                    finishRecording()
                }
            }
        }
        focusGuard = guard
        guard.request()
        live.start(
            lang = chosen,
            onPartial = { partial ->
                micButton.post {
                    if (generation != dictationGeneration ||
                        !recorder.isRecording || !sameEditor()
                    ) {
                        return@post
                    }
                    runCatching {
                        currentInputConnection?.setComposingText(partial, 1)
                    }
                }
            },
            onFallback = {
                session.enableFallback()
                micButton.post {
                    if (generation == dictationGeneration &&
                        recorder.isRecording
                    ) {
                        status.text = s(R.string.ime_live_unavailable)
                    }
                }
            },
        )
        val started = recorder.start(
            maxDurationSeconds = KeyboardStore.maxDurationSeconds(this),
            onLimit = { reason ->
                micButton.post {
                    if (generation != dictationGeneration) return@post
                    status.text = s(
                        if (reason == RecordingLimitReason.STORAGE_GUARD) {
                            R.string.ime_storage_limit
                        } else {
                            R.string.ime_timeout
                        },
                    )
                    // The recorder already stopped itself at the
                    // limit (isRecording is false); finalize
                    // unconditionally so the captured tail is
                    // transcribed/committed, not dropped.
                    finishRecording()
                }
            },
            onError = { message ->
                micButton.post {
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
                        status.text = s(R.string.ime_interrupted)
                        finishRecording()
                    } else {
                        dictationGeneration++
                        live.cancel()
                        session.cancel()
                        longDictation = null
                        focusGuard?.abandon()
                        focusGuard = null
                        clearComposing()
                        status.text = ui.getString(
                            R.string.status_mic_error, message,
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
            langButton.isEnabled = false
            recordingBar.showRecording()
            micButton.text = s(R.string.ime_stop)
            AvaTheme.stylePillButton(
                micButton, filled = true, fillColor = AvaTheme.recording,
            )
            pauseButton.visibility = View.VISIBLE
            pauseButton.text = s(R.string.ime_pause)
            cancelButton.visibility = View.VISIBLE
            openAppButton.visibility = View.GONE
            updateListeningStatus()
            startElapsedTicker(generation)
        } else {
            live.cancel()
            session.cancel()
            longDictation = null
            guard.abandon()
            focusGuard = null
        }
    }

    private fun togglePause() {
        if (!recorder.isRecording) return
        if (recorder.isPaused) {
            recorder.resume()
            pauseButton.text = s(R.string.ime_pause)
        } else {
            recorder.pause()
            pauseButton.text = s(R.string.ime_resume)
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
        status.text = if (progress != null && progress.second > 0) {
            base + " · " + ui.getString(
                R.string.ime_segment_progress,
                progress.first, progress.second,
            )
        } else {
            base
        }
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
        micButton.text = s(R.string.ime_transcribing)
        micButton.isEnabled = false
        pauseButton.visibility = View.GONE
        cancelButton.visibility = View.GONE
        recordingBar.showTranscribing()
        status.text = s(R.string.ime_transcribing)
        val session = longDictation
        thread {
            val audio = recorder.stop()
            live.finish { finalText ->
                if (finalText != null) {
                    // Streaming won: segment temps are deleted
                    // untranscribed inside cancel().
                    session?.cancel()
                    postDictationResult(
                        generation, chosen, finalText, null,
                        usedFallback = false,
                    )
                } else if (session != null) {
                    session.enableFallback()
                    session.finish(audio) { merged, error ->
                        postDictationResult(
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

    private fun postDictationResult(
        generation: Int,
        chosen: String,
        outcome: String,
        error: AvaTypeException?,
        usedFallback: Boolean,
    ) {
        micButton.post {
            if (generation != dictationGeneration) return@post
            finishingRecording = false
            longDictation = null
            val editorSame = sameEditor()
            when {
                !editorSame -> {
                    status.text = s(R.string.ime_field_changed)
                    recordingBar.hideBar()
                }
                error != null -> {
                    clearComposing()
                    status.text = ui.getString(
                        R.string.status_error, error.toString(),
                    )
                    recordingBar.hideBar()
                }
                outcome.isNotEmpty() -> {
                    val committed = runCatching {
                        currentInputConnection?.commitText(outcome, 1)
                    }.getOrNull() == true
                    if (committed) {
                        HistoryStore.add(
                            this,
                            HistoryEntry(
                                text = outcome,
                                language = chosen,
                                timestampMillis =
                                    System.currentTimeMillis(),
                                source = HistorySource.KEYBOARD,
                            ),
                        )
                        status.text = if (usedFallback) {
                            s(R.string.ime_live_unavailable_done)
                        } else {
                            s(R.string.ime_ready)
                        }
                        recordingBar.showInserted(s(R.string.ime_inserted))
                        recordingBar.postDelayed(
                            {
                                if (generation == dictationGeneration) {
                                    recordingBar.hideBar()
                                }
                            },
                            INSERTED_VISIBLE_MS,
                        )
                    } else {
                        status.text = s(R.string.ime_no_field)
                        recordingBar.hideBar()
                    }
                }
                else -> {
                    clearComposing()
                    status.text = s(R.string.ime_nothing_heard)
                    recordingBar.hideBar()
                }
            }
            dictationEditor = null
            val inserted = outcome.isNotEmpty() && error == null &&
                editorSame
            refreshState()
            updateSuggestions()
            // refreshState hides the bar; restore the brief
            // inserted confirmation when it just committed.
            if (inserted) {
                recordingBar.showInserted(s(R.string.ime_inserted))
                recordingBar.postDelayed(
                    { recordingBar.hideBar() }, INSERTED_VISIBLE_MS,
                )
            }
        }
    }

    /** Cancel dictation and clear composing text. */
    private fun cancelDictation(userInitiated: Boolean) {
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
        dictationEditor = null
        if (::micButton.isInitialized) {
            clearComposing()
            refreshState()
            updateSuggestions()
            if (userInitiated) status.text = s(R.string.ime_cancelled)
        }
    }

    override fun onFinishInput() {
        // No foreground service: leaving the field discards capture
        // and clears any composing partial from that field.
        cancelDictation(userInitiated = false)
        super.onFinishInput()
    }

    override fun onWindowHidden() {
        cancelDictation(userInitiated = false)
        super.onWindowHidden()
    }

    override fun onDestroy() {
        cancelDictation(userInitiated = false)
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
