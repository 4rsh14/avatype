package app.avatype

import android.inputmethodservice.InputMethodService
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.concurrent.thread

/**
 * AvaType voice-dictation keyboard — not a full QWERTY keyboard.
 *
 * Batch dictation only: tap the mic, speak (at most
 * [Recorder.MAX_SECONDS] seconds), tap again, and the complete
 * recording is transcribed on-device and committed into the focused
 * field. Nothing is transcribed live while speaking. Recognition
 * runs fully on-device through the Rust core.
 *
 * No foreground service is used: recording only happens while this
 * IME is visible and is discarded when input finishes. Language and
 * model pack are chosen in the main app (pack download happens
 * there); the IME only cycles languages within the selected pack.
 * There is no default language: without a selection the IME asks
 * the user to open the app first.
 */
class AvaTypeImeService : InputMethodService() {
    private val recorder = Recorder()
    private var lang: String? = null
    private lateinit var status: TextView
    private lateinit var micButton: Button

    /** Guards against double-finish (tap + timeout racing). */
    @Volatile
    private var finishingRecording = false

    override fun onCreateInputView(): View {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(32, 24, 32, 24)
        }
        lang = EngineHolder.selectionOrNull(this)?.language
        val packLanguages = EngineHolder.packLanguages(this)
        val modelReady = try {
            lang != null && EngineHolder.isModelInstalled(this)
        } catch (_: AvaTypeException) {
            false
        }
        status = TextView(this).apply {
            text = when {
                lang == null ->
                    "اول برنامه آواتایپ را باز کنید و زبان را انتخاب کنید"
                !modelReady ->
                    "اول برنامه آواتایپ را باز کنید تا مدل دانلود شود"
                else -> "آواتایپ — آماده (ضبط، توقف، رونویسی)"
            }
            gravity = Gravity.CENTER
        }
        root.addView(status)

        val langRow = LinearLayout(this).apply { gravity = Gravity.CENTER }
        // Cycle through the languages of the selected pack; choosing a
        // language from another pack happens in the main app (it needs a
        // one-time model download).
        val langButton = Button(this).apply {
            text = lang?.let { Languages.byCode(it)?.native } ?: "—"
            isEnabled = packLanguages.size > 1
            setOnClickListener {
                if (packLanguages.isEmpty()) return@setOnClickListener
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
        langRow.addView(langButton)
        langRow.addView(Button(this).apply {
            text = "⌫"
            setOnClickListener {
                currentInputConnection?.deleteSurroundingText(1, 0)
            }
        })
        langRow.addView(Button(this).apply {
            text = "فاصله"
            setOnClickListener { currentInputConnection?.commitText(" ", 1) }
        })
        root.addView(langRow)

        micButton = Button(this).apply {
            text = "🎙 بگو"
            textSize = 22f
            isEnabled = modelReady
            setOnClickListener { toggleRecording() }
        }
        root.addView(micButton)
        return root
    }

    private fun toggleRecording() {
        if (recorder.isRecording) {
            finishRecording()
            return
        }
        val chosen = lang
        if (chosen == null) {
            status.text = "اول برنامه آواتایپ را باز کنید و زبان را انتخاب کنید"
            return
        }
        val modelReady = try {
            EngineHolder.isModelInstalled(this)
        } catch (e: AvaTypeException) {
            status.text = "خطا: $e"
            return
        }
        if (!modelReady) {
            status.text = "اول برنامه آواتایپ را باز کنید تا مدل دانلود شود"
            return
        }
        val started = recorder.start(
            onTimeout = {
                micButton.post {
                    status.text = "حداکثر ${Recorder.MAX_SECONDS} ثانیه رسید؛ در حال رونویسی…"
                    finishRecording()
                }
            },
            onError = { message ->
                micButton.post {
                    status.text = "خطای میکروفون: $message"
                    micButton.text = "🎙 بگو"
                    micButton.isEnabled = true
                }
            },
        )
        if (started) {
            micButton.text = "⏹ توقف"
            status.text = "در حال شنیدن… (حداکثر ${Recorder.MAX_SECONDS} ثانیه)"
        }
    }

    private fun finishRecording() {
        if (finishingRecording) return
        finishingRecording = true
        val chosen = lang ?: run { finishingRecording = false; return }
        micButton.text = "در حال رونویسی…"
        micButton.isEnabled = false
        thread {
            var error: AvaTypeException? = null
            val text = try {
                val audio = recorder.stop()
                EngineHolder.transcribe(this, audio, chosen)
            } catch (e: AvaTypeException) {
                error = e
                ""
            }
            micButton.post {
                when {
                    error != null -> status.text = "خطا: $error"
                    text.isNotEmpty() -> {
                        currentInputConnection?.commitText(text, 1)
                        status.text = "آواتایپ — آماده"
                    }
                    else -> status.text = "چیزی شنیده نشد"
                }
                micButton.text = "🎙 بگو"
                micButton.isEnabled = true
                finishingRecording = false
            }
        }
    }

    override fun onFinishInput() {
        // No foreground service: leaving the field discards capture.
        if (recorder.isRecording) {
            recorder.cancel()
        }
        super.onFinishInput()
    }

    override fun onDestroy() {
        if (recorder.isRecording) {
            recorder.cancel()
        }
        super.onDestroy()
    }
}
