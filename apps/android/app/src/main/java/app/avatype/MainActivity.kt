package app.avatype

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.provider.Settings
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import kotlin.concurrent.thread

/**
 * Containing app: choose a language from the model-pack list
 * (Telegram-style rows: name, coverage, size / Downloaded state,
 * description, Select/Download pill; choosing one downloads its
 * model pack once), then batch-dictate — record, stop, and the
 * complete recording is transcribed on-device. There is no
 * live/streaming transcription, and the AvaType keyboard is a
 * voice-dictation keyboard, not a full QWERTY keyboard.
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

    /** Packs known installed, for Downloaded rows; UI thread only. */
    private val installedPacks = mutableSetOf<String>()

    /** Pack currently downloading (indeterminate), if any. */
    private var downloadingPack: String? = null

    /** Live row views by language code, refreshed on state changes. */
    private val rowViews = mutableMapOf<String, LanguageRow>()

    private class LanguageRow(
        val container: LinearLayout,
        val subtitle: TextView,
        val pill: Button,
    )

    /** Row palette following the app DayNight theme (dark-first). */
    private class Palette(night: Boolean) {
        val background = if (night) Color.rgb(0x12, 0x12, 0x12) else Color.WHITE
        val surface = if (night) Color.rgb(0x1E, 0x1E, 0x1E) else Color.rgb(0xF5, 0xF5, 0xF5)
        val border = if (night) Color.rgb(0x33, 0x33, 0x33) else Color.rgb(0xDD, 0xDD, 0xDD)
        val text = if (night) Color.rgb(0xEC, 0xEC, 0xEC) else Color.rgb(0x1A, 0x1A, 0x1A)
        val muted = if (night) Color.rgb(0x9A, 0xA0, 0xA6) else Color.rgb(0x5F, 0x63, 0x68)
        val accent = Color.rgb(0x33, 0x90, 0xEC)
        val onAccent = Color.WHITE
    }

    private lateinit var palette: Palette

    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val night = resources.configuration.uiMode and
            Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
        palette = Palette(night)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(dp(16), dp(24), dp(16), dp(24))
            setBackgroundColor(palette.background)
        }
        root.addView(TextView(this).apply {
            text = "آواتایپ — AvaType"
            textSize = 26f
            gravity = Gravity.CENTER
            setTextColor(palette.text)
        })
        root.addView(TextView(this).apply {
            text = "تایپ صوتی آفلاین — ۷۳ زبان\n" +
                "Offline batch voice typing — 73 languages\n" +
                "Record, stop, then the recording is transcribed on-device " +
                "(no live transcription). The AvaType keyboard is a " +
                "voice-dictation keyboard, not a full QWERTY keyboard."
            gravity = Gravity.CENTER
            setTextColor(palette.muted)
        })
        status = TextView(this).apply {
            gravity = Gravity.CENTER
            setTextColor(palette.text)
            setPadding(0, dp(8), 0, dp(8))
        }
        root.addView(status)

        lang = EngineHolder.selectionOrNull(this)?.language

        micButton = Button(this).apply {
            text = "🎙 شروع گفتن"
            textSize = 20f
            isEnabled = false
            setOnClickListener { toggleRecording() }
        }
        root.addView(micButton)

        result = TextView(this).apply {
            textSize = 18f
            setPadding(dp(8), dp(16), dp(8), dp(16))
            setTextColor(palette.text)
        }
        root.addView(result)

        root.addView(Button(this).apply {
            text = "فعال‌سازی کیبورد آواتایپ"
            setOnClickListener {
                startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
            }
        })

        root.addView(TextView(this).apply {
            text = "زبان‌ها و مدل‌ها — Languages & model packs"
            textSize = 18f
            setTextColor(palette.text)
            setPadding(0, dp(24), 0, dp(4))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            )
        })
        root.addView(TextView(this).apply {
            text = "هر زبان یک مدل آفلاین دارد؛ بعضی مدل‌ها چند زبان را با هم " +
                "پوشش می‌دهند و با یک بار دانلود همه فعال می‌شوند. " +
                "کیفیت تشخیص بین زبان‌ها فرق می‌کند و برای بعضی زبان‌ها " +
                "ضعیف‌تر است. Quality varies by language."
            textSize = 13f
            setTextColor(palette.muted)
            setPadding(0, 0, 0, dp(12))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            )
        })

        // Persian + English (the recommended en-fa pack) first, then
        // the rest alphabetically by English name. Presentation only:
        // selection still persists language + its assigned pack.
        val ordered = Languages.all.sortedWith(
            compareBy<DictationLanguage>(
                { if (it.pack == ModelPacks.RECOMMENDED_PACK) 0 else 1 },
                { if (it.code == "fa") 0 else 1 },
                { it.english },
            ),
        )
        for (language in ordered) {
            root.addView(languageRow(language))
        }

        root.addView(TextView(this).apply {
            text = "صدا هرگز از گوشی خارج نمی‌شود. بدون حساب و بدون اینترنت (بعد از دانلود مدل)."
            gravity = Gravity.CENTER
            setTextColor(palette.muted)
            setPadding(0, dp(16), 0, 0)
        })
        setContentView(ScrollView(this).apply {
            setBackgroundColor(palette.background)
            addView(root)
        })

        refreshLanguageRows()
        refreshInstalledPacks()
        if (lang == null) {
            status.text = "اول زبان دیکته را انتخاب کنید — Choose a dictation language first"
        } else {
            ensureModelAsync()
        }
    }

    /** One Telegram-style row: name, state/size, description, pill. */
    private fun languageRow(language: DictationLanguage): View {
        val subtitle = TextView(this).apply {
            textSize = 13f
            setTextColor(palette.muted)
        }
        val texts = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            layoutParams = LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f,
            )
            addView(TextView(this@MainActivity).apply {
                text = ModelPacks.title(language)
                textSize = 16f
                setTextColor(palette.text)
                // First-strong direction keeps RTL native names
                // (fa/ar/he/ur/ku) rendering correctly in place.
                textDirection = View.TEXT_DIRECTION_FIRST_STRONG
            })
            addView(subtitle)
            addView(TextView(this@MainActivity).apply {
                text = ModelPacks.coverageLabel(language)
                textSize = 12f
                setTextColor(palette.muted)
                textDirection = View.TEXT_DIRECTION_FIRST_STRONG
            })
            addView(TextView(this@MainActivity).apply {
                text = ModelPacks.description(language)
                textSize = 12f
                setTextColor(palette.muted)
                textDirection = View.TEXT_DIRECTION_FIRST_STRONG
                setPadding(0, dp(2), 0, 0)
            })
        }
        val pill = Button(this).apply {
            isAllCaps = false
            textSize = 14f
            minWidth = dp(92)
            minimumWidth = dp(92)
            minHeight = dp(36)
            minimumHeight = dp(36)
            setPadding(dp(14), dp(6), dp(14), dp(6))
            stateListAnimator = null
            elevation = 0f
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { marginStart = dp(12) }
            setOnClickListener { selectLanguage(language) }
        }
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(14), dp(12), dp(14), dp(12))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { bottomMargin = dp(8) }
            addView(texts)
            addView(pill)
        }
        rowViews[language.code] = LanguageRow(row, subtitle, pill)
        return row
    }

    /** Re-render every row's state line, pill, and highlight. */
    private fun refreshLanguageRows() {
        for ((code, row) in rowViews) {
            val language = Languages.byCode(code) ?: continue
            val selected = code == lang
            val installed = language.pack in installedPacks
            val downloading = language.pack == downloadingPack
            val size = ModelPacks.sizeLabel(language.pack)
            row.subtitle.text = buildString {
                if (language.pack == ModelPacks.RECOMMENDED_PACK) {
                    append("⭐ پیشنهادی · Recommended · ")
                }
                when {
                    downloading -> append("در حال دانلود…")
                    installed -> append("دانلود شده · Downloaded")
                    else -> append("دانلود نشده")
                }
                if (size != null) append(" · ").append(size)
            }
            row.pill.text = when {
                downloading -> "دانلود…"
                selected && installed -> "✓ انتخاب‌شده"
                installed -> "انتخاب"
                else -> "دانلود"
            }
            row.pill.contentDescription = when {
                downloading -> "Downloading ${language.english} model pack"
                selected && installed -> "${language.english} selected"
                installed -> "Select ${language.english}"
                else -> "Download ${language.english} model pack" +
                    (size?.let { ", $it" } ?: "")
            }
            row.pill.isEnabled = !downloading && !(selected && installed)
            row.pill.background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                cornerRadius = dp(20).toFloat()
                if (selected && installed) {
                    setColor(palette.surface)
                    setStroke(dp(1), palette.accent)
                } else if (downloading) {
                    setColor(palette.border)
                } else {
                    setColor(palette.accent)
                }
            }
            row.pill.setTextColor(
                if (selected && installed) palette.accent else palette.onAccent,
            )
            row.container.background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                cornerRadius = dp(16).toFloat()
                setColor(palette.surface)
                setStroke(
                    if (selected) dp(2) else dp(1),
                    if (selected) palette.accent else palette.border,
                )
            }
        }
    }

    /**
     * Scan which packs are already on disk (off the UI thread; the
     * native check is a filesystem probe) so rows can show
     * Downloaded vs size. Rows show size until the scan lands.
     */
    private fun refreshInstalledPacks() {
        val packs = Languages.all.map { it.pack }.distinct()
        thread {
            val found = packs.filter { EngineHolder.isPackInstalled(this, it) }
            runOnUiThread {
                installedPacks.addAll(found)
                refreshLanguageRows()
            }
        }
    }

    private fun selectLanguage(selected: DictationLanguage) {
        if (selected.code == lang) {
            // Re-tapping the selected row retries a failed download.
            ensureModelAsync()
            return
        }
        try {
            EngineHolder.setSelection(this, selected.code)
            lang = selected.code
            ensureGeneration++
            refreshLanguageRows()
            ensureModelAsync()
        } catch (e: AvaTypeException) {
            status.text = "خطا: $e"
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
        val pack = Languages.byCode(chosen)?.pack
        if (installed) {
            if (pack != null) installedPacks.add(pack)
            status.text = "مدل آماده است — آفلاین کار می‌کند"
            micButton.isEnabled = true
            refreshLanguageRows()
            return
        }
        ensuringModel = true
        downloadingPack = pack
        refreshLanguageRows()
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
                if (downloadingPack == pack) downloadingPack = null
                if (error == null && pack != null) installedPacks.add(pack)
                refreshLanguageRows()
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
