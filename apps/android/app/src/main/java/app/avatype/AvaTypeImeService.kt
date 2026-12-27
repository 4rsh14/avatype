package app.avatype

import android.inputmethodservice.InputMethodService
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.concurrent.thread

/**
 * AvaType voice keyboard: tap the mic, speak Persian or English, tap
 * again and the text is committed into the focused field. Recognition
 * runs fully on-device through the Rust core.
 */
class AvaTypeImeService : InputMethodService() {
    private val recorder = Recorder()
    private var lang = "auto"
    private lateinit var status: TextView
    private lateinit var micButton: Button

    override fun onCreateInputView(): View {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(32, 24, 32, 24)
        }
        status = TextView(this).apply {
            text = if (EngineHolder.isModelInstalled(this@AvaTypeImeService)) {
                "آواتایپ — آماده"
            } else {
                "اول برنامه آواتایپ را باز کنید تا مدل دانلود شود"
            }
            gravity = Gravity.CENTER
        }
        root.addView(status)

        val langRow = LinearLayout(this).apply { gravity = Gravity.CENTER }
        for ((label, code) in listOf("خودکار" to "auto", "فارسی" to "fa", "EN" to "en")) {
            langRow.addView(Button(this).apply {
                text = label
                setOnClickListener { lang = code }
            })
        }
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
            setOnClickListener { toggleRecording() }
        }
        root.addView(micButton)
        return root
    }

    private fun toggleRecording() {
        if (recorder.isRecording) {
            micButton.text = "در حال رونویسی…"
            micButton.isEnabled = false
            thread {
                val audio = recorder.stop()
                val text = EngineHolder.transcribe(this, audio, lang)
                micButton.post {
                    if (text.isNotEmpty()) {
                        currentInputConnection?.commitText(text, 1)
                        status.text = "آواتایپ — آماده"
                    } else {
                        status.text = "چیزی شنیده نشد"
                    }
                    micButton.text = "🎙 بگو"
                    micButton.isEnabled = true
                }
            }
        } else {
            if (!EngineHolder.isModelInstalled(this)) {
                status.text = "اول برنامه آواتایپ را باز کنید تا مدل دانلود شود"
                return
            }
            recorder.start()
            micButton.text = "⏹ توقف"
            status.text = "در حال شنیدن…"
        }
    }

    override fun onFinishInput() {
        if (recorder.isRecording) {
            recorder.stop()
        }
        super.onFinishInput()
    }
}
