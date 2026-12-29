package app.avatype

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.inputmethodservice.InputMethodService
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.content.ContextCompat
import kotlin.concurrent.thread

/**
 * AvaType voice-dictation keyboard — not a full QWERTY keyboard.
 *
 * Live dictation: tap Speak, talk (at most [Recorder.MAX_SECONDS]
 * seconds), and the partial transcript is shown as composing text
 * in the focused field; tap Stop and the final text is committed,
 * or Cancel to discard everything including the composing text.
 * If a live streaming session cannot be opened or fails,
 * dictation falls back to batch transcription after stop and the
 * status line says so. Recognition is fully on-device.
 *
 * Interface language/theme follow the app ([AppPrefs] +
 * [AvaTheme]): fa/en/ar, RTL for fa/ar, dark by default, mint
 * recording state. The IME only cycles languages within the
 * pack selected in the app; there is no default language.
 *
 * Lifecycle (investigated for 0.4.0, no foreground service):
 * recording only happens while this IME is visible. Finishing
 * input, hiding the window, or switching editor discards the
 * partial recording and clears composing text — text never
 * commits into a different field (editor identity is checked on
 * every partial and on commit). Rotating recreates the input
 * view but not the service, so dictation continues and the new
 * view re-renders the recording/transcribing state. Leaving
 * during transcription also discards the result: the honest
 * trade-off of having no background service, and the reason no
 * FOREGROUND_SERVICE permission is declared.
 */
class AvaTypeImeService : InputMethodService() {
    private val recorder = Recorder()
    private lateinit var live: LiveTranscriber
    private var lang: String? = null

    /** Localized context for strings/direction; rebuilt per view. */
    private lateinit var ui: android.content.Context
    private lateinit var status: TextView
    private lateinit var micButton: Button
    private lateinit var cancelButton: Button
    private lateinit var openAppButton: Button
    private lateinit var langButton: Button
    private lateinit var recordingBar: RecordingBar

    /** Language/backspace/space buttons, disabled while dictating. */
    private val editButtons = mutableListOf<Button>()

    /** Guards against double-finish (tap + timeout racing). */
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
    }

    private fun s(resId: Int): String = ui.getString(resId)
    private fun s(resId: Int, arg: Int): String = ui.getString(resId, arg)

    override fun onCreateInputView(): View {
        AvaTheme.apply(this)
        ui = AppPrefs.localizedContext(this)
        val resolution = AppPrefs.resolveUiLanguage(this)
        val root = LinearLayout(ui).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(dp(16), dp(14), dp(16), dp(14))
            setBackgroundColor(AvaTheme.background)
            layoutDirection = if (resolution.isRtl) {
                View.LAYOUT_DIRECTION_RTL
            } else {
                View.LAYOUT_DIRECTION_LTR
            }
        }
        status = TextView(ui).apply {
            gravity = Gravity.CENTER
            textSize = 15f
            setTextColor(AvaTheme.text)
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        }
        root.addView(status)

        recordingBar = RecordingBar(ui).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(10) }
        }
        root.addView(recordingBar)

        editButtons.clear()
        val editRow = LinearLayout(ui).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(10) }
        }
        // Cycle through the languages of the selected pack; choosing
        // a language from another pack happens in the main app (it
        // needs a one-time, explicitly confirmed model download).
        langButton = editButton("") {
            val packLanguages = EngineHolder.packLanguages(this)
            if (packLanguages.isEmpty() || recorder.isRecording) {
                return@editButton
            }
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
        editButtons.add(langButton)
        editRow.addView(langButton)
        editRow.addView(editButton(s(R.string.ime_space)) {
            currentInputConnection?.commitText(" ", 1)
        }.also { editButtons.add(it) })
        editRow.addView(editButton("⌫") {
            // Code points, not UTF-16 units, so emoji and other
            // surrogate pairs delete as one character.
            currentInputConnection
                ?.deleteSurroundingTextInCodePoints(1, 0)
        }.apply {
            contentDescription = s(R.string.ime_backspace)
        }.also { editButtons.add(it) })
        root.addView(editRow)

        val actionRow = LinearLayout(ui).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(10) }
        }
        micButton = Button(ui).apply {
            textSize = 20f
            minHeight = dp(56)
            minimumHeight = dp(56)
            layoutParams = LinearLayout.LayoutParams(0, dp(56), 2f)
            AvaTheme.stylePillButton(this, filled = true)
            setOnClickListener { toggleRecording() }
        }
        actionRow.addView(micButton)
        cancelButton = Button(ui).apply {
            text = s(R.string.ime_cancel)
            textSize = 16f
            minHeight = dp(56)
            minimumHeight = dp(56)
            layoutParams = LinearLayout.LayoutParams(0, dp(56), 1f)
                .apply { marginStart = dp(8) }
            AvaTheme.stylePillButton(this, filled = false)
            visibility = View.GONE
            setOnClickListener { cancelDictation(userInitiated = true) }
        }
        actionRow.addView(cancelButton)
        root.addView(actionRow)

        openAppButton = Button(ui).apply {
            text = s(R.string.ime_open_app)
            textSize = 15f
            minHeight = dp(48)
            minimumHeight = dp(48)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(48),
            ).apply { topMargin = dp(10) }
            AvaTheme.stylePillButton(this, filled = false)
            visibility = View.GONE
            setOnClickListener { openContainingApp() }
        }
        root.addView(openAppButton)

        // targetSdk 37 edge-to-edge: keep the mic row above the
        // navigation bar in gesture and 3-button modes.
        root.applySystemBarInsets(top = false)
        refreshState()
        if (recorder.isRecording || finishingRecording) {
            // Input view recreated mid-dictation (e.g. rotation):
            // keep showing the true state on the new views.
            setEditButtonsEnabled(false)
            cancelButton.visibility =
                if (recorder.isRecording) View.VISIBLE else View.GONE
            if (recorder.isRecording) {
                recordingBar.showRecording()
                micButton.text = s(R.string.ime_stop)
                AvaTheme.stylePillButton(
                    micButton, filled = true,
                    fillColor = AvaTheme.recording,
                )
                status.text = s(R.string.ime_listening, Recorder.MAX_SECONDS)
            } else {
                recordingBar.showTranscribing()
                micButton.text = s(R.string.ime_transcribing)
                micButton.isEnabled = false
                status.text = s(R.string.ime_transcribing)
            }
        }
        return root
    }

    private fun editButton(label: String, onClick: () -> Unit): Button =
        Button(ui).apply {
            text = label
            textSize = 16f
            minHeight = dp(48)
            minimumHeight = dp(48)
            minWidth = dp(64)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, dp(48),
            ).apply { marginStart = dp(4); marginEnd = dp(4) }
            AvaTheme.stylePillButton(this, filled = false)
            setOnClickListener { onClick() }
        }

    override fun onStartInputView(info: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        // Editor changed under an active dictation: discard rather
        // than risk composing/committing into the wrong field.
        if ((recorder.isRecording || finishingRecording) &&
            dictationEditor != null && editorKey(info) != dictationEditor
        ) {
            cancelDictation(userInitiated = false)
        }
        refreshState()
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
        setEditButtonsEnabled(true)
        langButton.isEnabled = packLanguages.size > 1
        micButton.text = s(R.string.ime_speak)
        AvaTheme.stylePillButton(micButton, filled = true)
        micButton.isEnabled = modelReady && micReady
        cancelButton.visibility = View.GONE
        recordingBar.hideBar()
        status.text = when {
            lang == null -> s(R.string.ime_open_app_choose)
            !modelReady -> s(R.string.ime_open_app_download)
            !micReady -> s(R.string.ime_mic_permission)
            else -> s(R.string.ime_ready)
        }
        openAppButton.visibility =
            if (lang == null || !modelReady || !micReady) {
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

    private fun setEditButtonsEnabled(enabled: Boolean) {
        // Language is fixed per live session, and backspace/space
        // would fight the composing region while dictating.
        for (button in editButtons) button.isEnabled = enabled
        if (enabled) {
            val packLanguages = EngineHolder.packLanguages(this)
            editButtons.firstOrNull()?.isEnabled = packLanguages.size > 1
        }
    }

    private fun toggleRecording() {
        if (recorder.isRecording) {
            finishRecording()
            return
        }
        if (finishingRecording) return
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
                micButton.post {
                    if (generation == dictationGeneration && recorder.isRecording) {
                        status.text = s(R.string.ime_live_unavailable)
                    }
                }
            },
        )
        val started = recorder.start(
            onTimeout = {
                micButton.post {
                    status.text = s(R.string.ime_timeout, Recorder.MAX_SECONDS)
                    if (generation == dictationGeneration) finishRecording()
                }
            },
            onError = { message ->
                micButton.post {
                    if (generation != dictationGeneration || finishingRecording) {
                        return@post
                    }
                    dictationGeneration++
                    live.cancel()
                    clearComposing()
                    status.text = ui.getString(
                        R.string.status_mic_error, message,
                    )
                    refreshState()
                }
            },
            onChunk = { chunk -> live.feed(chunk) },
            onLevel = { level ->
                recordingBar.post { recordingBar.setLevel(level) }
            },
        )
        if (started) {
            setEditButtonsEnabled(false)
            recordingBar.showRecording()
            micButton.text = s(R.string.ime_stop)
            AvaTheme.stylePillButton(
                micButton, filled = true, fillColor = AvaTheme.recording,
            )
            cancelButton.visibility = View.VISIBLE
            openAppButton.visibility = View.GONE
            status.text = s(R.string.ime_listening, Recorder.MAX_SECONDS)
        } else {
            live.cancel()
        }
    }

    private fun finishRecording() {
        if (finishingRecording) return
        finishingRecording = true
        val chosen = lang ?: run { finishingRecording = false; return }
        val generation = dictationGeneration
        micButton.text = s(R.string.ime_transcribing)
        micButton.isEnabled = false
        cancelButton.visibility = View.GONE
        recordingBar.showTranscribing()
        status.text = s(R.string.ime_transcribing)
        thread {
            val audio = recorder.stop()
            live.finish { finalText ->
                var error: AvaTypeException? = null
                var usedFallback = false
                val outcome = if (finalText != null) {
                    finalText
                } else {
                    usedFallback = true
                    try {
                        EngineHolder.transcribe(this, audio, chosen)
                    } catch (e: AvaTypeException) {
                        error = e
                        ""
                    }
                }
                micButton.post {
                    if (generation != dictationGeneration) return@post
                    finishingRecording = false
                    when {
                        !sameEditor() -> {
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
                    refreshState()
                    // refreshState hides the bar; restore the brief
                    // inserted confirmation when it just committed.
                    if (outcome.isNotEmpty() && error == null && sameEditor()) {
                        recordingBar.showInserted(s(R.string.ime_inserted))
                        recordingBar.postDelayed(
                            { recordingBar.hideBar() }, INSERTED_VISIBLE_MS,
                        )
                    }
                }
            }
        }
    }

    /** Cancel dictation and clear composing text. */
    private fun cancelDictation(userInitiated: Boolean) {
        if (!recorder.isRecording && !finishingRecording) return
        dictationGeneration++
        if (::live.isInitialized) live.cancel()
        recorder.cancel()
        finishingRecording = false
        dictationEditor = null
        if (::micButton.isInitialized) {
            clearComposing()
            refreshState()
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
        super.onDestroy()
    }

    companion object {
        private const val INSERTED_VISIBLE_MS = 1200L
    }
}
