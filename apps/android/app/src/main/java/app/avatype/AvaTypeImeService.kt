package app.avatype

import android.Manifest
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
 * Live dictation: tap the mic, speak (at most
 * [Recorder.MAX_SECONDS] seconds), and the partial transcript is
 * shown as composing text in the focused field while speaking;
 * tap again and the final text is committed. If a live streaming
 * session cannot be opened or fails, dictation falls back to
 * batch transcription of the complete recording after stop, and
 * the status line says so. Recognition runs fully on-device
 * through the Rust core. Themed after the project site (see
 * [AvaTheme]).
 *
 * No foreground service and no overlay permission are used:
 * recording only happens while this IME is visible and is
 * discarded (composing text cleared) when input finishes or the
 * window hides. Language and model pack are chosen in the main
 * app (pack download happens there); the IME only cycles
 * languages within the selected pack. There is no default
 * language: without a selection the IME asks the user to open
 * the app first.
 */
class AvaTypeImeService : InputMethodService() {
    private val recorder = Recorder()
    private lateinit var live: LiveTranscriber
    private var lang: String? = null
    private lateinit var status: TextView
    private lateinit var micButton: Button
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

    override fun onCreateInputView(): View {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(dp(16), dp(16), dp(16), dp(16))
            setBackgroundColor(AvaTheme.background)
        }
        lang = EngineHolder.selectionOrNull(this)?.language
        val packLanguages = EngineHolder.packLanguages(this)
        val modelReady = try {
            lang != null && EngineHolder.isModelInstalled(this)
        } catch (_: Throwable) {
            // Typed FFI error or native library load failure.
            false
        }
        status = TextView(this).apply {
            text = when {
                lang == null ->
                    "اول برنامه آواتایپ را باز کنید و زبان را انتخاب کنید"
                !modelReady ->
                    "اول برنامه آواتایپ را باز کنید تا مدل دانلود شود"
                else -> "آواتایپ — آماده"
            }
            gravity = Gravity.CENTER
            setTextColor(AvaTheme.text)
        }
        root.addView(status)

        recordingBar = RecordingBar(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(10) }
        }
        root.addView(recordingBar)

        editButtons.clear()
        val langRow = LinearLayout(this).apply {
            gravity = Gravity.CENTER
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(10) }
        }
        // Cycle through the languages of the selected pack; choosing a
        // language from another pack happens in the main app (it needs a
        // one-time model download).
        langButton = Button(this).apply {
            text = lang?.let { Languages.byCode(it)?.native } ?: "—"
            isEnabled = packLanguages.size > 1
            AvaTheme.stylePillButton(this, filled = false)
            setOnClickListener {
                if (packLanguages.isEmpty() || recorder.isRecording) {
                    return@setOnClickListener
                }
                val idx = packLanguages.indexOfFirst { it.code == lang }
                val next = packLanguages[(idx + 1) % packLanguages.size]
                try {
                    EngineHolder.setLanguageInCurrentPack(this@AvaTypeImeService, next.code)
                    lang = next.code
                    text = next.native
                } catch (e: AvaTypeException) {
                    status.text = "خطا: $e"
                }
            }
        }
        editButtons.add(langButton)
        langRow.addView(langButton)
        langRow.addView(Button(this).apply {
            text = "⌫"
            AvaTheme.stylePillButton(this, filled = false)
            setOnClickListener {
                // Code points, not UTF-16 units, so emoji and
                // other surrogate pairs delete as one character.
                currentInputConnection
                    ?.deleteSurroundingTextInCodePoints(1, 0)
            }
        }.also { editButtons.add(it) })
        langRow.addView(Button(this).apply {
            text = "فاصله"
            AvaTheme.stylePillButton(this, filled = false)
            setOnClickListener { currentInputConnection?.commitText(" ", 1) }
        }.also { editButtons.add(it) })
        root.addView(langRow)

        micButton = Button(this).apply {
            text = "🎙 بگو"
            textSize = 22f
            isEnabled = modelReady
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                dp(56),
            ).apply { topMargin = dp(10) }
            AvaTheme.stylePillButton(this, filled = true)
            setOnClickListener { toggleRecording() }
        }
        root.addView(micButton)
        if (recorder.isRecording) {
            // Input view recreated mid-dictation (e.g. rotation):
            // keep showing the recording state on the new views.
            setEditButtonsEnabled(false)
            recordingBar.showRecording()
            micButton.text = "⏹ توقف"
            status.text = "در حال شنیدن… (حداکثر ${Recorder.MAX_SECONDS} ثانیه)"
        }
        return root
    }

    override fun onStartInputView(info: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        refreshState()
    }

    /**
     * Re-read selection/model state. The system may cache the input
     * view, so without this the IME could keep showing "open the
     * app first" (mic disabled) after the user has selected a
     * language and downloaded the model in the containing app.
     */
    private fun refreshState() {
        if (!::status.isInitialized || !::micButton.isInitialized ||
            !::langButton.isInitialized || recorder.isRecording ||
            finishingRecording
        ) {
            return
        }
        lang = EngineHolder.selectionOrNull(this)?.language
        val packLanguages = EngineHolder.packLanguages(this)
        val modelReady = try {
            lang != null && EngineHolder.isModelInstalled(this)
        } catch (_: Throwable) {
            false
        }
        langButton.text = lang?.let { Languages.byCode(it)?.native } ?: "—"
        setEditButtonsEnabled(true)
        micButton.isEnabled = modelReady
        micButton.text = "🎙 بگو"
        status.text = when {
            lang == null ->
                "اول برنامه آواتایپ را باز کنید و زبان را انتخاب کنید"
            !modelReady ->
                "اول برنامه آواتایپ را باز کنید تا مدل دانلود شود"
            else -> "آواتایپ — آماده"
        }
        // setEditButtonsEnabled restored the pack-size rule using a
        // fresh packLanguages read; keep the local read authoritative.
        langButton.isEnabled = packLanguages.size > 1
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
            // Restore the language button's pack-size rule.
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
            status.text = "اول برنامه آواتایپ را باز کنید و زبان را انتخاب کنید"
            return
        }
        val modelReady = try {
            EngineHolder.isModelInstalled(this)
        } catch (e: Throwable) {
            status.text = "خطا: $e"
            return
        }
        if (!modelReady) {
            status.text = "اول برنامه آواتایپ را باز کنید تا مدل دانلود شود"
            return
        }
        if (ContextCompat.checkSelfPermission(
                this, Manifest.permission.RECORD_AUDIO,
            ) != PackageManager.PERMISSION_GRANTED
        ) {
            // An IME cannot request runtime permissions itself;
            // without this check AudioRecord fails (or captures
            // silence) with only a generic microphone error.
            status.text = "مجوز میکروفون داده نشده؛ اول برنامه آواتایپ را " +
                "باز کنید و مجوز میکروفون را بدهید"
            return
        }
        val generation = ++dictationGeneration
        dictationEditor = editorKey()
        // Open the live session first so no chunk is missed; if it
        // cannot open, onFallback says so and batch takes over.
        live.start(
            lang = chosen,
            onPartial = { partial ->
                micButton.post {
                    if (generation != dictationGeneration ||
                        !recorder.isRecording || !sameEditor()
                    ) {
                        return@post
                    }
                    // Live partial as composing text in the field.
                    runCatching {
                        currentInputConnection?.setComposingText(partial, 1)
                    }
                }
            },
            onFallback = {
                micButton.post {
                    if (generation == dictationGeneration && recorder.isRecording) {
                        status.text = "رونویسی زنده در دسترس نیست؛ " +
                            "بعد از توقف رونویسی می‌شود"
                    }
                }
            },
        )
        val started = recorder.start(
            onTimeout = {
                micButton.post {
                    status.text = "حداکثر ${Recorder.MAX_SECONDS} ثانیه رسید؛ در حال رونویسی…"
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
                    recordingBar.hideBar()
                    setEditButtonsEnabled(true)
                    status.text = "خطای میکروفون: $message"
                    micButton.text = "🎙 بگو"
                    micButton.isEnabled = true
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
            micButton.text = "⏹ توقف"
            status.text = "در حال شنیدن… (حداکثر ${Recorder.MAX_SECONDS} ثانیه)"
        } else {
            live.cancel()
        }
    }

    private fun finishRecording() {
        if (finishingRecording) return
        finishingRecording = true
        val chosen = lang ?: run { finishingRecording = false; return }
        val generation = dictationGeneration
        micButton.text = "در حال رونویسی…"
        micButton.isEnabled = false
        recordingBar.showTranscribing()
        thread {
            // Stop first: joining the recorder worker guarantees
            // every chunk is queued to the live session before
            // finish runs behind them on the stream thread.
            val audio = recorder.stop()
            live.finish { finalText ->
                // Stream thread: batch fallback also runs here, off UI.
                // The composing partial stays visible meanwhile.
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
                    when {
                        !sameEditor() -> {
                            // Field changed mid-dictation: never
                            // commit into the wrong editor.
                            status.text = "فیلد تغییر کرد؛ متن درج نشد"
                            recordingBar.hideBar()
                        }
                        error != null -> {
                            clearComposing()
                            status.text = "خطا: $error"
                            recordingBar.hideBar()
                        }
                        outcome.isNotEmpty() -> {
                            // Replaces the composing partial.
                            val committed = runCatching {
                                currentInputConnection?.commitText(outcome, 1)
                            }.getOrNull() == true
                            if (committed) {
                                status.text = if (usedFallback) {
                                    "رونویسی زنده در دسترس نبود؛ " +
                                        "بعد از توقف رونویسی و درج شد"
                                } else {
                                    "آواتایپ — آماده"
                                }
                                recordingBar.showInserted()
                                recordingBar.postDelayed(
                                    {
                                        if (generation == dictationGeneration) {
                                            recordingBar.hideBar()
                                        }
                                    },
                                    INSERTED_VISIBLE_MS,
                                )
                            } else {
                                status.text = "فیلدی برای درج متن نیست"
                                recordingBar.hideBar()
                            }
                        }
                        else -> {
                            clearComposing()
                            status.text = "چیزی شنیده نشد"
                            recordingBar.hideBar()
                        }
                    }
                    setEditButtonsEnabled(true)
                    micButton.text = "🎙 بگو"
                    micButton.isEnabled = true
                    finishingRecording = false
                }
            }
        }
    }

    /** Cancel dictation and clear composing text (editor going away). */
    private fun cancelDictation() {
        if (!recorder.isRecording && !finishingRecording) return
        dictationGeneration++
        if (::live.isInitialized) live.cancel()
        recorder.cancel()
        finishingRecording = false
        if (::micButton.isInitialized) {
            clearComposing()
            recordingBar.hideBar()
            setEditButtonsEnabled(true)
            micButton.text = "🎙 بگو"
            micButton.isEnabled = true
        }
    }

    override fun onFinishInput() {
        // No foreground service: leaving the field discards capture
        // and clears any composing partial from that field.
        cancelDictation()
        super.onFinishInput()
    }

    override fun onWindowHidden() {
        cancelDictation()
        super.onWindowHidden()
    }

    override fun onDestroy() {
        cancelDictation()
        super.onDestroy()
    }

    companion object {
        private const val INSERTED_VISIBLE_MS = 1200L
    }
}
