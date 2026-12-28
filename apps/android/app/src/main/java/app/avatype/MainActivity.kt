package app.avatype

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import android.provider.Settings
import android.view.Gravity
import android.view.View
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.LinearLayout
import android.widget.Spinner
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import kotlin.concurrent.thread

/**
 * Containing app: choose a language (downloads its model pack once),
 * then batch-dictate — record, stop, and the complete recording is
 * transcribed on-device. There is no live/streaming transcription,
 * and the AvaType keyboard is a voice-dictation keyboard, not a full
 * QWERTY keyboard.
 *
 * No foreground service is used: recording only happens while this
 * activity (or the IME) is visible, capped at [Recorder.MAX_SECONDS]
 * seconds, and is discarded if the activity is paused mid-recording.
 */
class MainActivity : AppCompatActivity() {
    private val recorder = Recorder()
    private lateinit var status: TextView
    private lateinit var result: TextView
    private lateinit var micButton: Button

    /** Null until the user explicitly picks a language; no default. */
    private var lang: String? = null

    /** Dedupe guard for [ensureModelAsync]; UI thread only. */
    private var ensuringModel = false

    /** Guards against double-finish (tap + timeout racing). */
    @Volatile
    private var finishingRecording = false

    /** Bumped on every selection change so stale results are ignored. */
    private var ensureGeneration = 0

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(48, 64, 48, 48)
        }
        root.addView(TextView(this).apply {
            text = "آواتایپ — AvaType"
            textSize = 26f
            gravity = Gravity.CENTER
        })
        root.addView(TextView(this).apply {
            text = "تایپ صوتی آفلاین — ۷۳ زبان\n" +
                "Offline batch voice typing — 73 languages\n" +
                "Record, stop, then the recording is transcribed on-device " +
                "(no live transcription). The AvaType keyboard is a " +
                "voice-dictation keyboard, not a full QWERTY keyboard."
            gravity = Gravity.CENTER
        })
        status = TextView(this).apply { gravity = Gravity.CENTER }
        root.addView(status)

        lang = EngineHolder.selectionOrNull(this)?.language
        val spinner = Spinner(this)
        // Index 0 is an explicit "choose" placeholder so a first-run
        // user is never silently assigned a language.
        spinner.adapter = ArrayAdapter(
            this,
            android.R.layout.simple_spinner_dropdown_item,
            listOf("انتخاب زبان — Choose language") +
                Languages.all.map { "${it.native} (${it.english})" },
        )
        val selectedIndex = Languages.all.indexOfFirst { it.code == lang }
        spinner.setSelection(if (selectedIndex >= 0) selectedIndex + 1 else 0)
        spinner.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(
                parent: AdapterView<*>?, view: View?, position: Int, id: Long,
            ) {
                if (position == 0) return
                val selected = Languages.all[position - 1]
                if (selected.code != lang) {
                    try {
                        EngineHolder.setSelection(this@MainActivity, selected.code)
                        lang = selected.code
                        ensureGeneration++
                        ensureModelAsync()
                    } catch (e: AvaTypeException) {
                        status.text = "خطا: $e"
                    }
                }
            }

            override fun onNothingSelected(parent: AdapterView<*>?) {}
        }
        root.addView(spinner)

        micButton = Button(this).apply {
            text = "🎙 شروع گفتن"
            textSize = 20f
            isEnabled = false
            setOnClickListener { toggleRecording() }
        }
        root.addView(micButton)

        result = TextView(this).apply {
            textSize = 18f
            setPadding(16, 32, 16, 32)
        }
        root.addView(result)

        root.addView(Button(this).apply {
            text = "فعال‌سازی کیبورد آواتایپ"
            setOnClickListener {
                startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
            }
        })
        root.addView(TextView(this).apply {
            text = "صدا هرگز از گوشی خارج نمی‌شود. بدون حساب و بدون اینترنت (بعد از دانلود مدل)."
            gravity = Gravity.CENTER
        })
        setContentView(root)

        if (lang == null) {
            status.text = "اول زبان دیکته را انتخاب کنید — Choose a dictation language first"
        } else {
            ensureModelAsync()
        }
    }

    override fun onPause() {
        // No foreground service: leaving the activity ends capture and
        // discards the partial recording rather than recording unseen.
        if (recorder.isRecording) {
            recorder.cancel()
            micButton.text = "🎙 شروع گفتن"
            status.text = "ضبط لغو شد"
        }
        super.onPause()
    }

    private fun ensureModelAsync() {
        val chosen = lang ?: return
        if (ensuringModel) return
        val installed = try {
            EngineHolder.isModelInstalled(this)
        } catch (e: AvaTypeException) {
            status.text = "خطا: $e"
            micButton.isEnabled = false
            return
        }
        if (installed) {
            status.text = "مدل آماده است — آفلاین کار می‌کند"
            micButton.isEnabled = true
            return
        }
        ensuringModel = true
        val generation = ensureGeneration
        // The Android JNI download has no progress callback, so this
        // is indeterminate progress only; no percentage is claimed.
        status.text = "در حال دانلود مدل زبان انتخاب‌شده… (بدون نمایش درصد)"
        micButton.isEnabled = false
        thread {
            val error = try {
                EngineHolder.ensureModel(this)
                null
            } catch (e: AvaTypeException) {
                e
            }
            runOnUiThread {
                ensuringModel = false
                if (generation != ensureGeneration || chosen != lang) {
                    // Selection changed mid-download. The native call
                    // cannot be cancelled, but its result is stale:
                    // re-check for the now-selected pack instead.
                    ensureModelAsync()
                    return@runOnUiThread
                }
                if (error == null) {
                    status.text = "مدل آماده است"
                    micButton.isEnabled = true
                } else {
                    status.text = "دانلود مدل ناموفق بود: $error"
                    micButton.isEnabled = false
                }
            }
        }
    }

    private fun toggleRecording() {
        if (recorder.isRecording) {
            finishRecording()
            return
        }
        val chosen = lang
        if (chosen == null) {
            status.text = "اول زبان دیکته را انتخاب کنید — Choose a dictation language first"
            return
        }
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
            != PackageManager.PERMISSION_GRANTED
        ) {
            ActivityCompat.requestPermissions(
                this, arrayOf(Manifest.permission.RECORD_AUDIO), 1,
            )
            return
        }
        val started = recorder.start(
            onTimeout = {
                runOnUiThread {
                    status.text = "حداکثر ${Recorder.MAX_SECONDS} ثانیه رسید؛ در حال رونویسی…"
                    if (recorder.isRecording || micButton.text.contains("توقف")) {
                        finishRecording()
                    }
                }
            },
            onError = { message ->
                runOnUiThread {
                    status.text = "خطای میکروفون: $message"
                    micButton.text = "🎙 شروع گفتن"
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
            val outcome = try {
                val audio = recorder.stop()
                EngineHolder.transcribe(this, audio, chosen)
            } catch (e: AvaTypeException) {
                runOnUiThread { status.text = "خطا: $e" }
                ""
            }
            runOnUiThread {
                result.text = outcome.ifEmpty { "(چیزی شنیده نشد)" }
                micButton.text = "🎙 شروع گفتن"
                micButton.isEnabled = true
                finishingRecording = false
            }
        }
    }
}
