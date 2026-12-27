package app.avatype

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import android.provider.Settings
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.view.View
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Spinner
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import kotlin.concurrent.thread

class MainActivity : AppCompatActivity() {
    private val recorder = Recorder()
    private lateinit var status: TextView
    private lateinit var result: TextView
    private lateinit var micButton: Button
    private var lang = "fa"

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
            text = "تایپ صوتی آفلاین — ۷۳ زبان\nOffline voice typing — 73 languages"
            gravity = Gravity.CENTER
        })
        status = TextView(this).apply { gravity = Gravity.CENTER }
        root.addView(status)

        lang = EngineHolder.language(this)
        val spinner = Spinner(this)
        spinner.adapter = ArrayAdapter(
            this,
            android.R.layout.simple_spinner_dropdown_item,
            Languages.all.map { "${it.native} (${it.english})" },
        )
        spinner.setSelection(Languages.all.indexOfFirst { it.code == lang }.coerceAtLeast(0))
        spinner.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(
                parent: AdapterView<*>?, view: View?, position: Int, id: Long,
            ) {
                val selected = Languages.all[position]
                if (selected.code != lang) {
                    lang = selected.code
                    EngineHolder.setLanguage(this@MainActivity, lang)
                    ensureModelAsync()
                }
            }

            override fun onNothingSelected(parent: AdapterView<*>?) {}
        }
        root.addView(spinner)

        micButton = Button(this).apply {
            text = "🎙 شروع گفتن"
            textSize = 20f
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
        ensureModelAsync()
    }

    private fun ensureModelAsync() {
        if (EngineHolder.isModelInstalled(this)) {
            status.text = "مدل آماده است — آفلاین کار می‌کند"
            return
        }
        status.text = "در حال دانلود مدل زبان انتخاب‌شده…"
        micButton.isEnabled = false
        thread {
            val ok = EngineHolder.ensureModel(this)
            runOnUiThread {
                status.text = if (ok) "مدل آماده است" else "دانلود مدل ناموفق بود؛ اینترنت را بررسی کنید"
                micButton.isEnabled = ok
            }
        }
    }

    private fun toggleRecording() {
        if (recorder.isRecording) {
            micButton.text = "در حال رونویسی…"
            micButton.isEnabled = false
            thread {
                val audio = recorder.stop()
                val text = EngineHolder.transcribe(this, audio, lang)
                runOnUiThread {
                    result.text = text.ifEmpty { "(چیزی شنیده نشد)" }
                    micButton.text = "🎙 شروع گفتن"
                    micButton.isEnabled = true
                }
            }
        } else {
            if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
                != PackageManager.PERMISSION_GRANTED
            ) {
                ActivityCompat.requestPermissions(
                    this, arrayOf(Manifest.permission.RECORD_AUDIO), 1,
                )
                return
            }
            recorder.start()
            micButton.text = "⏹ توقف"
        }
    }
}
