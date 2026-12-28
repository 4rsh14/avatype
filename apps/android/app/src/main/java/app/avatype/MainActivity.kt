package app.avatype

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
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
 * model pack once), then dictate — a live partial transcript
 * appears while speaking and the final text lands on stop. If a
 * live streaming session cannot be opened or fails, dictation
 * falls back to batch transcription of the complete recording
 * after stop, and the status line says so. The AvaType keyboard
 * is a voice-dictation keyboard, not a full QWERTY keyboard.
 *
 * Themed after the project site (see [AvaTheme]): dark
 * blue-black background, panels, turquoise accent.
 *
 * No foreground service is used: recording only happens while this
 * activity (or the IME) is visible, capped at [Recorder.MAX_SECONDS]
 * seconds, and is discarded if the activity is paused mid-recording.
 */
class MainActivity : AppCompatActivity() {
    private val recorder = Recorder()
    private lateinit var live: LiveTranscriber
    private lateinit var status: TextView
    private lateinit var result: TextView
    private lateinit var micButton: Button
    private lateinit var recordingBar: RecordingBar

    /** Null until the user explicitly picks a language; no default. */
    private var lang: String? = null

    /** Dedupe guard for [ensureModelAsync]; UI thread only. */
    private var ensuringModel = false

    /** Guards against double-finish (tap + timeout racing). */
    @Volatile
    private var finishingRecording = false

    /** Bumped per dictation so stale partials/results are ignored. */
    private var dictationGeneration = 0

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

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        live = LiveTranscriber(this)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(dp(16), dp(24), dp(16), dp(24))
            setBackgroundColor(AvaTheme.background)
        }
        root.addView(TextView(this).apply {
            text = "آواتایپ — AvaType"
            textSize = 26f
            gravity = Gravity.CENTER
            setTextColor(AvaTheme.text)
        })
        root.addView(TextView(this).apply {
            text = "تایپ صوتی آفلاین — ۷۳ زبان\n" +
                "Offline voice typing — 73 languages\n" +
                "Speak and watch the live transcript; the final text " +
                "lands when you stop. If live transcription is " +
                "unavailable it falls back to transcribing after " +
                "stop. The AvaType keyboard is a voice-dictation " +
                "keyboard, not a full QWERTY keyboard."
            gravity = Gravity.CENTER
            setTextColor(AvaTheme.muted)
        })
        status = TextView(this).apply {
            gravity = Gravity.CENTER
            setTextColor(AvaTheme.text)
            setPadding(0, dp(8), 0, dp(8))
        }
        root.addView(status)

        lang = EngineHolder.selectionOrNull(this)?.language

        micButton = Button(this).apply {
            text = "🎙 شروع گفتن"
            textSize = 20f
            isEnabled = false
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                dp(56),
            )
            AvaTheme.stylePillButton(this, filled = true)
            setOnClickListener { toggleRecording() }
        }
        root.addView(micButton)

        recordingBar = RecordingBar(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(12) }
        }
        root.addView(recordingBar)

        result = TextView(this).apply {
            text = "متن رونویسی‌شده اینجا می‌آید…"
            textSize = 18f
            setPadding(dp(16), dp(16), dp(16), dp(16))
            setTextColor(AvaTheme.muted)
            background = AvaTheme.card(this@MainActivity)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(12) }
        }
        root.addView(result)

        root.addView(Button(this).apply {
            text = "فعال‌سازی کیبورد آواتایپ"
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                dp(48),
            ).apply { topMargin = dp(12) }
            AvaTheme.stylePillButton(this, filled = false)
            setOnClickListener {
                startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
            }
        })

        root.addView(TextView(this).apply {
            text = "زبان‌ها و مدل‌ها — Languages & model packs"
            textSize = 18f
            setTextColor(AvaTheme.text)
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
            setTextColor(AvaTheme.muted)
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
            setTextColor(AvaTheme.muted)
            setPadding(0, dp(16), 0, 0)
        })
        setContentView(ScrollView(this).apply {
            setBackgroundColor(AvaTheme.background)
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
            setTextColor(AvaTheme.muted)
        }
        val texts = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            layoutParams = LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f,
            )
            addView(TextView(this@MainActivity).apply {
                text = ModelPacks.title(language)
                textSize = 16f
                setTextColor(AvaTheme.text)
                // First-strong direction keeps RTL native names
                // (fa/ar/he/ur/ku) rendering correctly in place.
                textDirection = View.TEXT_DIRECTION_FIRST_STRONG
            })
            if (language.pack == ModelPacks.RECOMMENDED_PACK) {
                addView(TextView(this@MainActivity).apply {
                    text = "⭐ پیشنهادی · Recommended"
                    textSize = 11f
                    setTextColor(AvaTheme.accent)
                    background = AvaTheme.pill(this@MainActivity, filled = false)
                    setPadding(dp(8), dp(2), dp(8), dp(2))
                    layoutParams = LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.WRAP_CONTENT,
                        ViewGroup.LayoutParams.WRAP_CONTENT,
                    ).apply { topMargin = dp(4); bottomMargin = dp(4) }
                })
            }
            addView(subtitle)
            addView(TextView(this@MainActivity).apply {
                text = ModelPacks.coverageLabel(language)
                textSize = 12f
                setTextColor(AvaTheme.muted)
                textDirection = View.TEXT_DIRECTION_FIRST_STRONG
            })
            addView(TextView(this@MainActivity).apply {
                text = ModelPacks.description(language)
                textSize = 12f
                setTextColor(AvaTheme.muted)
                textDirection = View.TEXT_DIRECTION_FIRST_STRONG
                setPadding(0, dp(2), 0, 0)
            })
        }
        val pill = Button(this).apply {
            textSize = 14f
            minWidth = dp(92)
            minimumWidth = dp(92)
            minHeight = dp(36)
            minimumHeight = dp(36)
            setPadding(dp(14), dp(6), dp(14), dp(6))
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
            // Turquoise pill with dark text; the selected row gets
            // a panel pill with a turquoise outline instead.
            AvaTheme.stylePillButton(
                row.pill,
                filled = !(selected && installed) && !downloading,
                outline = if (selected && installed) {
                    AvaTheme.accent
                } else {
                    AvaTheme.border
                },
            )
            if (downloading) row.pill.setTextColor(AvaTheme.muted)
            row.container.background = AvaTheme.card(
                this,
                stroke = if (selected) AvaTheme.accent else AvaTheme.border,
                strokeDp = if (selected) 2 else 1,
            )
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
        if (recorder.isRecording || finishingRecording) {
            // One language per live session: no switching mid-dictation.
            status.text = "اول ضبط را تمام کنید — Finish dictating first"
            return
        }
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
        if (recorder.isRecording || finishingRecording) {
            dictationGeneration++
            live.cancel()
            recorder.cancel()
            finishingRecording = false
            recordingBar.hideBar()
            micButton.text = "🎙 شروع گفتن"
            micButton.isEnabled = true
            status.text = "ضبط لغو شد"
        }
        super.onPause()
    }

    private fun ensureModelAsync() {
        val chosen = lang ?: return
        if (ensuringModel) return
        val installed = try {
            EngineHolder.isModelInstalled(this)
        } catch (e: Throwable) {
            // Includes UnsatisfiedLinkError if the native library
            // failed to load: surface it, never crash on startup.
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
            } catch (e: UnsatisfiedLinkError) {
                // Native library missing/broken: without this the
                // thread dies and ensuringModel stays true forever,
                // leaving the UI stuck on "downloading".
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

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray,
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode != REQUEST_RECORD_AUDIO) return
        if (grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED) {
            status.text = "مجوز میکروفون داده شد؛ دوباره روی «شروع گفتن» بزنید"
            micButton.isEnabled = lang != null
        } else {
            // Denied (possibly permanently): say so instead of
            // silently doing nothing on the next tap.
            status.text = "مجوز میکروفون داده نشد؛ برای دیکته در تنظیمات " +
                "برنامه مجوز میکروفون را فعال کنید"
        }
    }

    override fun onResume() {
        super.onResume()
        // The IME can cycle language within the pack while this
        // activity is paused; re-sync instead of dictating in the
        // stale language. Only when it actually changed, so status
        // messages (e.g. "recording cancelled") are not clobbered.
        val persisted = EngineHolder.selectionOrNull(this)?.language
        if (persisted != null && persisted != lang &&
            !recorder.isRecording && !finishingRecording
        ) {
            lang = persisted
            ensureGeneration++
            refreshLanguageRows()
            ensureModelAsync()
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
                this, arrayOf(Manifest.permission.RECORD_AUDIO),
                REQUEST_RECORD_AUDIO,
            )
            return
        }
        val generation = ++dictationGeneration
        // Open the live session first so no chunk is missed; if it
        // cannot open, onFallback says so and batch takes over.
        live.start(
            lang = chosen,
            onPartial = { partial ->
                runOnUiThread {
                    if (generation == dictationGeneration && recorder.isRecording) {
                        result.text = partial
                    }
                }
            },
            onFallback = {
                runOnUiThread {
                    if (generation == dictationGeneration && recorder.isRecording) {
                        status.text = "رونویسی زنده در دسترس نیست؛ " +
                            "بعد از توقف رونویسی می‌شود"
                    }
                }
            },
        )
        val started = recorder.start(
            onTimeout = {
                runOnUiThread {
                    status.text = "حداکثر ${Recorder.MAX_SECONDS} ثانیه رسید؛ در حال رونویسی…"
                    if (generation == dictationGeneration &&
                        (recorder.isRecording || micButton.text.contains("توقف"))
                    ) {
                        finishRecording()
                    }
                }
            },
            onError = { message ->
                runOnUiThread {
                    // Note: finishingRecording is true here by
                    // construction; only a generation bump (pause /
                    // cancel) makes this result stale.
                    if (generation != dictationGeneration) {
                        return@runOnUiThread
                    }
                    dictationGeneration++
                    live.cancel()
                    recordingBar.hideBar()
                    status.text = "خطای میکروفون: $message"
                    micButton.text = "🎙 شروع گفتن"
                    micButton.isEnabled = true
                }
            },
            onChunk = { chunk -> live.feed(chunk) },
            onLevel = { level ->
                recordingBar.post { recordingBar.setLevel(level) }
            },
        )
        if (started) {
            result.text = ""
            result.setTextColor(AvaTheme.text)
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
                runOnUiThread {
                    if (generation != dictationGeneration || finishingRecording) {
                        return@runOnUiThread
                    }
                    when {
                        error != null -> {
                            status.text = "خطا: $error"
                            recordingBar.hideBar()
                        }
                        outcome.isNotEmpty() -> {
                            result.text = outcome
                            if (usedFallback) {
                                status.text = "رونویسی زنده در دسترس نبود؛ " +
                                    "بعد از توقف رونویسی شد"
                            }
                            recordingBar.showInserted("رونویسی شد ✓")
                            recordingBar.postDelayed(
                                {
                                    if (generation == dictationGeneration) {
                                        recordingBar.hideBar()
                                    }
                                },
                                INSERTED_VISIBLE_MS,
                            )
                        }
                        else -> {
                            result.text = "(چیزی شنیده نشد)"
                            recordingBar.hideBar()
                        }
                    }
                    micButton.text = "🎙 شروع گفتن"
                    micButton.isEnabled = true
                    finishingRecording = false
                }
            }
        }
    }

    companion object {
        private const val INSERTED_VISIBLE_MS = 1200L
        private const val REQUEST_RECORD_AUDIO = 1
    }
}
