package app.avatype

import android.Manifest
import android.app.AlertDialog
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.Switch
import android.widget.Toast
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import java.text.DateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread

/**
 * Containing app, AvaType 0.4.0: voice-first Home, History,
 * Models and Settings tabs, plus a skippable first-run onboarding
 * (returning users are never forced through it).
 *
 * Dictation is live when the core offers a streaming session for
 * the selected language, with segmented batch transcription as
 * the honest fallback (the status line says which). Recording
 * is long-form (0.5.0): no fixed cap, user max duration plus a
 * storage guard, pause/resume, interruption recovery. The
 * AvaType keyboard is voice-primary with a full fa/en typing
 * keyboard underneath (see AvaTypeImeService).
 *
 * Design tokens: pure black by default (#000000 / #0A0A0A,
 * violet #A78BFA as a small accent, recording mint #2DD4BF
 * sparingly), soft-dark/light/system/dynamic/custom themes and
 * accent choice in Settings (ThemeSpec.kt); interface language fa/en/ar resolved by
 * [LocaleResolver] (explicit > per-app > system > dictation
 * language > English), RTL for fa/ar. Every touch target is at
 * least 44dp. No foreground service: recording only happens
 * while this activity (or the IME) is visible, and leaving
 * discards the partial recording. Rotation does not discard it
 * (configChanges), because the activity stays visible. The one
 * permission added since is REQUEST_INSTALL_PACKAGES for the
 * in-app updater (0.5.6, see UpdateClient): verified APKs go to
 * the system installer prompt, never a silent install.
 *
 * Model downloads never start silently: selecting a language
 * whose pack is not installed asks first, with pack, size and
 * covered languages, and only then downloads. Interrupted
 * downloads keep their partial files and offer an explicit
 * Resume (one bounded attempt per tap, no auto-retry loop);
 * storage usage and pack integrity state are shown in Models.
 * A failed final decode keeps the best live partial instead of
 * discarding recognized text (0.5.5).
 */
class MainActivity : AppCompatActivity() {
    private enum class Tab { HOME, HISTORY, MODELS, SETTINGS }

    private val recorder = Recorder()
    private lateinit var live: LiveTranscriber

    /** Null until the user explicitly picks a language; no default. */
    private var lang: String? = null

    private var tab: Tab = Tab.HOME
    private var translationStatus: TranslationStatus? = null
    private var translationBusy: String? = null
    private var translationError: Boolean = false
    private var onboardingStep: Int = -1 // -1 = not onboarding
    private var onboardingLang: String? = null

    private lateinit var content: LinearLayout
    private lateinit var bottomNav: LinearLayout
    private var rootView: LinearLayout? = null
    private var scrollView: ScrollView? = null
    private val tabButtons = mutableMapOf<Tab, Button>()

    // Home views, rebuilt on each render; null on other tabs.
    private var status: TextView? = null
    private var micButton: Button? = null
    private var pauseButton: Button? = null
    private var cancelButton: Button? = null
    private var cancelDownloadButton: Button? = null
    private var recordingBar: RecordingBar? = null
    private var recentText: TextView? = null
    private var stateValues = mutableMapOf<String, TextView>()

    // Onboarding status line, when that screen is showing.
    private var onboardingStatus: TextView? = null

    private var lastTranscript: String = ""
    private var modelReady: Boolean = false
    private var micRequestedOnce: Boolean = false
    private var searchQuery: String = ""

    /** Dedupe guard for [ensureModelAsync]; UI thread only. */
    private var ensuringModel = false

    private var longDictation: LongDictation? = null
    private var segmentProgress: Pair<Int, Int>? = null
    private var focusGuard: AudioFocusGuard? = null
    private val uiHandler = Handler(Looper.getMainLooper())
    private var elapsedTicker: Runnable? = null

    /** Guards against double-finish (tap + limit racing). */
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

    // -- In-app updater (0.5.6) --------------------------------------
    // Banner state only; the check/download run on background
    // threads and never block dictation or the keyboard (the IME
    // does no update work at all). See UpdateCore/UpdateClient.

    private enum class UpdateUi {
        NONE, AVAILABLE, DOWNLOADING, VERIFYING, READY, ERROR,
    }

    private var updateUi: UpdateUi = UpdateUi.NONE
    private var updateOffer: UpdateOffer? = null
    private var updateErrorRes: Int = 0
    private var updateProgress: Int = 0
    private var updateChecking: Boolean = false
    private var updateInstallInFlight: Boolean = false
    private var updateCheckStatus: String? = null
    private var updateForeground: Boolean = false
    private val updateCancelled = AtomicBoolean(false)
    private var updateBanner: LinearLayout? = null
    private var updateProgressBar: ProgressBar? = null
    private var updateProgressText: TextView? = null

    /** Models-dir file names, for partial-download detection. */
    private var modelFileNames: List<String> = emptyList()

    /** Best live partial of the current dictation (recovery text). */
    private var bestPartial: String = ""

    /** Live row views by language code, refreshed on state changes. */
    private val rowViews = mutableMapOf<String, LanguageRow>()
    private var modelsList: LinearLayout? = null

    private class LanguageRow(
        val container: LinearLayout,
        val subtitle: TextView,
        val coverage: TextView,
        val description: TextView,
        val recommendedBadge: TextView,
        val pill: Button,
    )

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        AvaTheme.apply(this)
        live = LiveTranscriber(this)
        lang = EngineHolder.selectionOrNull(this)?.language
        lastTranscript = HistoryStore.entries(this).firstOrNull()?.text ?: ""
        if (AppPrefs.shouldShowOnboarding(this)) {
            onboardingStep = 0
        }
        buildChrome()
        render()
        refreshInstalledPacks()
        checkModelReady()
        maybeCheckForUpdateOnLaunch()
    }

    // -- Chrome ---------------------------------------------------------

    private fun buildChrome() {
        val resolution = AppPrefs.resolveUiLanguage(this)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(AvaTheme.background)
            layoutDirection = if (resolution.isRtl) {
                View.LAYOUT_DIRECTION_RTL
            } else {
                View.LAYOUT_DIRECTION_LTR
            }
        }
        content = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(20), dp(16), dp(24))
        }
        rootView = root
        val scroll = ScrollView(this).apply {
            setBackgroundColor(AvaTheme.background)
            addView(content)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f,
            )
        }
        scrollView = scroll
        root.addView(scroll)
        bottomNav = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setBackgroundColor(AvaTheme.surface)
            setPadding(dp(8), dp(6), dp(8), dp(6))
        }
        val labels = listOf(
            Tab.HOME to R.string.tab_home,
            Tab.HISTORY to R.string.tab_history,
            Tab.MODELS to R.string.tab_models,
            Tab.SETTINGS to R.string.tab_settings,
        )
        for ((value, labelRes) in labels) {
            val button = Button(this).apply {
                text = getString(labelRes)
                textSize = 14f
                minHeight = dp(48)
                minimumHeight = dp(48)
                layoutParams = LinearLayout.LayoutParams(
                    0, dp(48), 1f,
                ).apply { marginStart = dp(2); marginEnd = dp(2) }
                setOnClickListener {
                    if (recorder.isRecording || finishingRecording) {
                        setStatus(getString(R.string.status_finish_first))
                        return@setOnClickListener
                    }
                    tab = value
                    render()
                }
            }
            tabButtons[value] = button
            bottomNav.addView(button)
        }
        root.addView(bottomNav)
        // targetSdk 37 edge-to-edge: insets go on the non-scrolling
        // ScrollView viewport (clipToPadding clips scrolled content
        // below the status bar) and on the bottom nav above the
        // navigation bar (gesture and 3-button alike). Putting the
        // top inset on the scrolling child would let it scroll away.
        scroll.applySystemBarInsets(bottom = false)
        bottomNav.applySystemBarInsets(top = false)
        setContentView(root)
    }

    private fun render() {
        // Live theme preview: chrome backgrounds follow the
        // currently resolved palette on every render, so picking
        // a mode/accent in Settings repaints the whole app.
        rootView?.setBackgroundColor(AvaTheme.background)
        scrollView?.setBackgroundColor(AvaTheme.background)
        if (::bottomNav.isInitialized) {
            bottomNav.setBackgroundColor(AvaTheme.surface)
        }
        content.removeAllViews()
        updateBanner = null
        updateProgressBar = null
        updateProgressText = null
        rowViews.clear()
        modelsList = null
        status = null
        micButton = null
        cancelButton = null
        cancelDownloadButton = null
        recordingBar = null
        recentText = null
        onboardingStatus = null
        stateValues.clear()
        bottomNav.visibility = if (onboardingStep >= 0) View.GONE else View.VISIBLE
        for ((value, button) in tabButtons) {
            AvaTheme.stylePillButton(button, filled = value == tab)
        }
        if (onboardingStep >= 0) {
            renderOnboarding()
            return
        }
        // Non-blocking update banner above whichever tab is open.
        refreshUpdateBanner()
        when (tab) {
            Tab.HOME -> renderHome()
            Tab.HISTORY -> renderHistory()
            Tab.MODELS -> renderModels()
            Tab.SETTINGS -> renderSettings()
        }
    }

    // -- Small view helpers ----------------------------------------------

    private fun title(text: String, size: Float = 26f): TextView =
        TextView(this).apply {
            this.text = text
            textSize = size
            setTextColor(AvaTheme.text)
        }

    private fun body(text: String, size: Float = 15f): TextView =
        TextView(this).apply {
            this.text = text
            textSize = size
            setTextColor(AvaTheme.text)
            setLineSpacing(0f, 1.25f)
        }

    private fun muted(text: String, size: Float = 13f): TextView =
        TextView(this).apply {
            this.text = text
            textSize = size
            setTextColor(AvaTheme.muted)
            setLineSpacing(0f, 1.25f)
        }

    private fun card(): LinearLayout = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        background = AvaTheme.card(this@MainActivity)
        setPadding(dp(16), dp(14), dp(16), dp(14))
        layoutParams = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.WRAP_CONTENT,
        ).apply { topMargin = dp(12) }
    }

    private fun pillButton(
        text: String,
        filled: Boolean,
        heightDp: Int = 48,
        onClick: () -> Unit,
    ): Button = Button(this).apply {
        this.text = text
        textSize = 15f
        minHeight = dp(44)
        minimumHeight = dp(44)
        layoutParams = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, dp(heightDp),
        ).apply { topMargin = dp(10) }
        AvaTheme.stylePillButton(this, filled = filled)
        setOnClickListener { onClick() }
    }

    private fun setStatus(text: String) {
        status?.text = text
        onboardingStatus?.text = text
    }

    private fun copyToClipboard(text: String) {
        val clipboard = getSystemService(Context.CLIPBOARD_SERVICE)
            as ClipboardManager
        clipboard.setPrimaryClip(ClipData.newPlainText("AvaType", text))
        setStatus(getString(R.string.copied))
    }

    private fun micGranted(): Boolean =
        ContextCompat.checkSelfPermission(
            this, Manifest.permission.RECORD_AUDIO,
        ) == PackageManager.PERMISSION_GRANTED

    private fun keyboardEnabled(): Boolean {
        val imm = getSystemService(Context.INPUT_METHOD_SERVICE)
            as InputMethodManager
        return imm.enabledInputMethodList.any { it.packageName == packageName }
    }

    private fun openKeyboardSettings() {
        startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
    }

    private fun requestMic() {
        micRequestedOnce = true
        ActivityCompat.requestPermissions(
            this, arrayOf(Manifest.permission.RECORD_AUDIO),
            REQUEST_RECORD_AUDIO,
        )
    }

    // -- Home -------------------------------------------------------------

    private fun renderHome() {
        content.addView(WaveformView(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(44),
            )
        })
        content.addView(title(getString(R.string.app_name)).apply {
            gravity = Gravity.CENTER
            setPadding(0, dp(8), 0, 0)
        })
        content.addView(muted(getString(R.string.tagline), 14f).apply {
            gravity = Gravity.CENTER
        })
        status = body(homeStatusText(), 15f).apply {
            gravity = Gravity.CENTER
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
            setPadding(dp(8), dp(14), dp(8), dp(2))
        }
        content.addView(status)

        // State card: language, model, microphone, keyboard — the
        // four things that decide whether dictation can start.
        val stateCard = card()
        val language = lang?.let { Languages.byCode(it) }
        stateCard.addView(stateRow(
            "language", getString(R.string.card_language),
            language?.let { ModelPacks.title(it) }
                ?: getString(R.string.value_not_selected),
        ))
        val homePack = language?.let { resolvedPack(it) }
        stateCard.addView(stateRow(
            "model", getString(R.string.card_model),
            when {
                language == null || homePack == null ->
                    getString(R.string.value_not_selected)
                downloadingPack in language.packs ->
                    getString(R.string.value_downloading)
                modelReady -> "$homePack · " +
                    getString(R.string.value_installed_verified) +
                    (ModelPacks.sizeLabel(homePack)
                        ?.let { " · $it" } ?: "")
                languagePackState(language) == PackState.PARTIAL ->
                    "$homePack · " +
                        getString(R.string.value_partial_download) +
                        (ModelPacks.sizeLabel(homePack)
                            ?.let { " · $it" } ?: "")
                else -> "$homePack · " +
                    getString(R.string.value_not_downloaded) +
                    (ModelPacks.sizeLabel(homePack)
                        ?.let { " · $it" } ?: "")
            },
        ))
        stateCard.addView(stateRow(
            "mic", getString(R.string.card_microphone),
            getString(
                if (micGranted()) R.string.permission_granted
                else R.string.permission_not_granted,
            ),
        ))
        stateCard.addView(stateRow(
            "keyboard", getString(R.string.card_keyboard),
            getString(
                if (keyboardEnabled()) R.string.keyboard_enabled
                else R.string.keyboard_not_enabled,
            ),
        ))
        // One contextual action, only when something is missing.
        when {
            language == null -> stateCard.addView(pillButton(
                getString(R.string.action_choose_model), filled = false,
            ) { tab = Tab.MODELS; render() })
            !modelReady && downloadingPack == null ->
                stateCard.addView(pillButton(
                    getString(
                        if (languagePackState(language) ==
                            PackState.PARTIAL
                        ) {
                            R.string.action_resume_download
                        } else {
                            R.string.action_download
                        },
                    ) + " · " +
                        (homePack?.let { ModelPacks.sizeLabel(it) }
                            ?: language.pack),
                    filled = false,
                ) { confirmDownload(language) })
            !micGranted() -> stateCard.addView(pillButton(
                getString(R.string.action_grant_mic), filled = false,
            ) { requestMic() })
            !keyboardEnabled() -> stateCard.addView(pillButton(
                getString(R.string.action_enable_keyboard), filled = false,
            ) { openKeyboardSettings() })
        }
        content.addView(stateCard)
        downloadProgressViews().forEach { content.addView(it) }
        if (language != null && !modelReady &&
            downloadingPack == null &&
            languagePackState(language) == PackState.PARTIAL
        ) {
            content.addView(muted(
                getString(R.string.status_download_partial), 13f,
            ).apply { setPadding(dp(4), dp(10), dp(4), 0) })
        }

        micButton = Button(this).apply {
            textSize = 20f
            minHeight = dp(64)
            minimumHeight = dp(64)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(64),
            ).apply { topMargin = dp(16) }
            setOnClickListener { toggleRecording() }
        }
        content.addView(micButton)
        pauseButton = pillButton(
            getString(
                if (recorder.isPaused) R.string.ime_resume
                else R.string.ime_pause,
            ),
            filled = false,
        ) { togglePause() }.apply { visibility = View.GONE }
        content.addView(pauseButton)
        cancelButton = pillButton(
            getString(R.string.mic_cancel), filled = false,
        ) { cancelRecording() }.apply { visibility = View.GONE }
        content.addView(cancelButton)
        cancelDownloadButton = pillButton(
            getString(R.string.action_cancel_download), filled = false,
        ) {
            EngineHolder.requestCancelDownload()
            setStatus(getString(R.string.status_download_cancelled))
        }.apply {
            visibility = if (downloadingPack != null) View.VISIBLE else View.GONE
        }
        content.addView(cancelDownloadButton)

        recordingBar = RecordingBar(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(12) }
        }
        content.addView(recordingBar)

        val recentCard = card()
        recentCard.addView(muted(getString(R.string.recent_transcript), 12f))
        recentText = body(
            lastTranscript.ifEmpty { getString(R.string.recent_none) }, 17f,
        ).apply {
            textDirection = View.TEXT_DIRECTION_FIRST_STRONG
            setPadding(0, dp(6), 0, 0)
            if (lastTranscript.isEmpty()) setTextColor(AvaTheme.muted)
        }
        recentCard.addView(recentText)
        if (lastTranscript.isNotEmpty()) {
            recentCard.addView(pillButton(
                getString(R.string.action_copy), filled = false,
            ) { copyToClipboard(lastTranscript) })
        }
        content.addView(recentCard)
        content.addView(muted(getString(R.string.offline_note), 12f).apply {
            gravity = Gravity.CENTER
            setPadding(dp(8), dp(16), dp(8), 0)
        })
        updateMicButton()
        if (recorder.isRecording) {
            recordingBar?.showRecording()
            recordingBar?.setPreview(bestPartial)
            pauseButton?.visibility = View.VISIBLE
            cancelButton?.visibility = View.VISIBLE
        } else if (finishingRecording) {
            recordingBar?.showTranscribing()
            recordingBar?.setPreview(bestPartial)
        }
    }

    private fun stateRow(key: String, label: String, value: String): View {
        val valueView = body(value, 15f).apply {
            gravity = Gravity.END
            textDirection = View.TEXT_DIRECTION_FIRST_STRONG
            layoutParams = LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f,
            )
        }
        stateValues[key] = valueView
        return LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(44)
            setPadding(0, dp(4), 0, dp(4))
            addView(muted(label, 14f).apply {
                layoutParams = LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT,
                    ViewGroup.LayoutParams.WRAP_CONTENT,
                ).apply { marginEnd = dp(12) }
            })
            addView(valueView)
        }
    }

    private fun homeStatusText(): String = when {
        recorder.isRecording -> {
            val base = getString(
                if (recorder.isPaused) R.string.status_paused_elapsed
                else R.string.status_listening_elapsed,
                RecordingGuard.formatDuration(recorder.elapsedSeconds),
            )
            val progress = segmentProgress
            if (progress != null && progress.second > 0) {
                base + " · " + getString(
                    R.string.ime_segment_progress,
                    progress.first, progress.second,
                )
            } else {
                base
            }
        }
        finishingRecording -> getString(R.string.status_transcribing)
        lang == null -> getString(R.string.status_choose_language)
        downloadingPack != null -> getString(R.string.status_downloading_model)
        !modelReady -> getString(R.string.status_model_missing)
        !micGranted() -> getString(R.string.status_mic_denied)
        else -> getString(R.string.status_ready_offline)
    }

    private fun updateMicButton() {
        val button = micButton ?: return
        when {
            recorder.isRecording -> {
                button.text = getString(R.string.mic_stop)
                button.isEnabled = true
                AvaTheme.stylePillButton(
                    button, filled = true, fillColor = AvaTheme.recording,
                )
            }
            finishingRecording -> {
                button.text = getString(R.string.mic_transcribing)
                button.isEnabled = false
                AvaTheme.stylePillButton(button, filled = true)
            }
            else -> {
                button.text = getString(R.string.mic_start)
                button.isEnabled = lang != null && modelReady &&
                    downloadingPack == null
                AvaTheme.stylePillButton(button, filled = true)
            }
        }
        pauseButton?.visibility =
            if (recorder.isRecording) View.VISIBLE else View.GONE
        pauseButton?.text = getString(
            if (recorder.isPaused) R.string.ime_resume
            else R.string.ime_pause,
        )
        cancelButton?.visibility =
            if (recorder.isRecording) View.VISIBLE else View.GONE
        cancelDownloadButton?.visibility =
            if (downloadingPack != null) View.VISIBLE else View.GONE
    }

    /** Refresh Home state without a full re-render (keeps scroll). */
    private fun refreshHome() {
        if (tab != Tab.HOME || onboardingStep >= 0) return
        render()
    }

    // -- History ------------------------------------------------------------

    private fun renderHistory() {
        content.addView(title(getString(R.string.history_title), 24f))
        val entries = HistoryStore.entries(this)
        content.addView(muted(
            resources.getQuantityString(
                R.plurals.history_count, entries.size, entries.size,
            ), 14f,
        ).apply { setPadding(0, dp(4), 0, 0) })
        if (!HistoryStore.keepHistory(this)) {
            content.addView(muted(getString(R.string.history_off_note))
                .apply { setPadding(0, dp(10), 0, 0) })
        }
        if (entries.isEmpty()) {
            val empty = card()
            empty.addView(WaveformView(this).apply {
                layoutParams = LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, dp(36),
                )
            })
            empty.addView(muted(getString(R.string.history_empty), 15f).apply {
                gravity = Gravity.CENTER
                setPadding(dp(8), dp(10), dp(8), dp(4))
            })
            content.addView(empty)
            return
        }
        val dateFormat = DateFormat.getDateTimeInstance(
            DateFormat.SHORT, DateFormat.SHORT,
            Locale.forLanguageTag(AppPrefs.resolveUiLanguage(this).language),
        )
        for (entry in entries) {
            val entryCard = card()
            entryCard.addView(body(entry.text, 16f).apply {
                textDirection = View.TEXT_DIRECTION_FIRST_STRONG
            })
            val sourceLabel = getString(when (entry.source) {
                HistorySource.DICTATION -> R.string.source_dictation
                HistorySource.KEYBOARD -> R.string.source_keyboard
                HistorySource.SHARED -> R.string.source_shared
            })
            val languageLabel = entry.language
                ?.let { Languages.byCode(it)?.native }
            entryCard.addView(muted(
                listOfNotNull(
                    dateFormat.format(Date(entry.timestampMillis)),
                    sourceLabel,
                    languageLabel,
                ).joinToString(" · "), 12f,
            ).apply { setPadding(0, dp(6), 0, 0) })
            val actions = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
            }
            actions.addView(pillButton(
                getString(R.string.action_copy), filled = false,
            ) { copyToClipboard(entry.text) }.apply {
                layoutParams = LinearLayout.LayoutParams(0, dp(48), 1f)
                    .apply { topMargin = dp(10); marginEnd = dp(6) }
            })
            actions.addView(pillButton(
                getString(R.string.action_delete), filled = false,
            ) {
                HistoryStore.remove(this@MainActivity, entry)
                render()
            }.apply {
                layoutParams = LinearLayout.LayoutParams(0, dp(48), 1f)
                    .apply { topMargin = dp(10); marginStart = dp(6) }
            })
            entryCard.addView(actions)
            content.addView(entryCard)
        }
        content.addView(pillButton(
            getString(R.string.history_clear), filled = false,
        ) {
            AlertDialog.Builder(this)
                .setTitle(R.string.history_clear)
                .setMessage(R.string.history_clear_confirm)
                .setPositiveButton(R.string.action_delete) { _, _ ->
                    HistoryStore.clear(this)
                    lastTranscript = ""
                    render()
                }
                .setNegativeButton(R.string.mic_cancel, null)
                .show()
        })
    }

    // -- Models -------------------------------------------------------------

    private fun renderModels() {
        content.addView(title(getString(R.string.models_title), 24f))
        content.addView(muted(getString(R.string.models_intro), 14f)
            .apply { setPadding(0, dp(6), 0, dp(4)) })
        // Storage visibility: actual on-disk model bytes (shared
        // files counted once), installed count, free space.
        val storage = EngineHolder.storageSummary(this, installedPacks)
        content.addView(body(
            if (storage.freeBytes >= 0) {
                getString(
                    R.string.models_storage,
                    ModelManagement.formatBytes(storage.modelsBytes),
                    storage.installedPackCount,
                    ModelManagement.formatBytes(storage.freeBytes),
                )
            } else {
                getString(
                    R.string.models_storage_no_free,
                    ModelManagement.formatBytes(storage.modelsBytes),
                    storage.installedPackCount,
                )
            },
            14f,
        ).apply { setPadding(0, dp(8), 0, 0) })
        content.addView(muted(
            getString(R.string.models_integrity_note), 12f,
        ).apply { setPadding(0, dp(6), 0, dp(4)) })
        if (downloadingPack != null) {
            content.addView(body(
                getString(R.string.status_downloading_model), 14f,
            ).apply { setPadding(0, dp(8), 0, 0) })
            downloadProgressViews().forEach { content.addView(it) }
            content.addView(pillButton(
                getString(R.string.action_cancel_download), filled = false,
            ) { EngineHolder.requestCancelDownload() })
        } else {
            val selected = lang?.let { Languages.byCode(it) }
            if (selected != null && !modelReady &&
                languagePackState(selected) == PackState.PARTIAL
            ) {
                content.addView(body(
                    getString(R.string.status_download_partial), 14f,
                ).apply { setPadding(0, dp(8), 0, 0) })
                content.addView(pillButton(
                    getString(R.string.action_resume_download),
                    filled = false,
                ) { confirmDownload(selected) })
            }
        }
        val search = EditText(this).apply {
            hint = getString(R.string.models_search_hint)
            setText(searchQuery)
            setSelection(searchQuery.length)
            setTextColor(AvaTheme.text)
            setHintTextColor(AvaTheme.muted)
            background = AvaTheme.card(this@MainActivity)
            setPadding(dp(16), dp(12), dp(16), dp(12))
            minHeight = dp(52)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(12); bottomMargin = dp(12) }
            addTextChangedListener(object : TextWatcher {
                override fun afterTextChanged(s: Editable?) {
                    searchQuery = s?.toString() ?: ""
                    rebuildModelRows()
                }
                override fun beforeTextChanged(
                    s: CharSequence?, a: Int, b: Int, c: Int,
                ) = Unit
                override fun onTextChanged(
                    s: CharSequence?, a: Int, b: Int, c: Int,
                ) = Unit
            })
        }
        content.addView(search)
        modelsList = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }
        content.addView(modelsList)
        rebuildModelRows()
    }

    private fun rebuildModelRows() {
        val list = modelsList ?: return
        list.removeAllViews()
        rowViews.clear()
        val query = searchQuery.trim().lowercase()
        // Persian + English (the recommended en-fa pack) first, then
        // the rest alphabetically by English name. Presentation only.
        val ordered = Languages.all.sortedWith(
            compareBy<DictationLanguage>(
                {
                    if (ModelPacks.RECOMMENDED_PACK in it.packs) 0 else 1
                },
                { if (it.code == "fa") 0 else 1 },
                { it.english },
            ),
        ).filter { language ->
            query.isEmpty() ||
                language.english.lowercase().contains(query) ||
                language.native.lowercase().contains(query) ||
                language.code.contains(query) ||
                language.packs.any { it.contains(query) }
        }
        if (ordered.isEmpty()) {
            list.addView(muted(getString(R.string.models_no_results), 15f)
                .apply { gravity = Gravity.CENTER; setPadding(0, dp(20), 0, 0) })
            return
        }
        for (language in ordered) {
            list.addView(languageRow(language))
        }
        refreshLanguageRows()
    }

    /**
     * The pack this language would use right now: current pack if
     * it covers the language and is installed, else smallest
     * installed covering pack, else smallest covering download.
     */
    private fun resolvedPack(language: DictationLanguage): String =
        ModelPacks.resolvePack(
            language, installedPacks,
            currentPack = EngineHolder.pack(this),
        )

    /** State of a language's packs (installed/partial/…). */
    private fun languagePackState(
        language: DictationLanguage,
    ): PackState = ModelManagement.languageState(
        language, installedPacks, modelFileNames, downloadingPack,
    )

    /**
     * Indeterminate download progress + cancel. The JNI download
     * reports no percentage, so none is invented; the bar only
     * says "working", next to the pack/size text already shown.
     */
    private fun downloadProgressViews(): List<View> {
        if (downloadingPack == null) return emptyList()
        val bar = ProgressBar(
            this, null, android.R.attr.progressBarStyleHorizontal,
        ).apply {
            isIndeterminate = true
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(6),
            ).apply { topMargin = dp(10) }
            contentDescription =
                getString(R.string.status_downloading_model)
        }
        return listOf(bar)
    }

    /** One row: name, state/size, coverage, description, pill. */
    private fun languageRow(language: DictationLanguage): View {
        val subtitle = muted("", 13f)
        val coverage = muted("", 12f).apply {
            textDirection = View.TEXT_DIRECTION_FIRST_STRONG
        }
        val description = muted("", 12f).apply {
            textDirection = View.TEXT_DIRECTION_FIRST_STRONG
            setPadding(0, dp(2), 0, 0)
        }
        // Shown only while the resolved pack is the recommended
        // one; refreshLanguageRows toggles it as packs install.
        val recommendedBadge = TextView(this).apply {
            text = getString(R.string.pack_recommended)
            textSize = 11f
            setTextColor(AvaTheme.accent)
            background = AvaTheme.pill(this@MainActivity, filled = false)
            setPadding(dp(8), dp(2), dp(8), dp(2))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(4); bottomMargin = dp(4) }
            visibility = View.GONE
        }
        val texts = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            layoutParams = LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f,
            )
            addView(body(ModelPacks.title(language), 16f).apply {
                textDirection = View.TEXT_DIRECTION_FIRST_STRONG
            })
            addView(recommendedBadge)
            addView(subtitle)
            addView(coverage)
            addView(description)
        }
        val pill = Button(this).apply {
            textSize = 14f
            minWidth = dp(92)
            minimumWidth = dp(92)
            minHeight = dp(44)
            minimumHeight = dp(44)
            setPadding(dp(14), dp(6), dp(14), dp(6))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, dp(44),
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
        rowViews[language.code] = LanguageRow(
            row, subtitle, coverage, description, recommendedBadge, pill,
        )
        return row
    }

    /** Re-render every row's state line, pill, and highlight. */
    private fun refreshLanguageRows() {
        for ((code, row) in rowViews) {
            val language = Languages.byCode(code) ?: continue
            val selected = code == lang
            val resolved = resolvedPack(language)
            val installed = ModelPacks.isLanguageAvailable(
                language, installedPacks,
            )
            val downloading = downloadingPack in language.packs
            val partial = !installed && !downloading &&
                languagePackState(language) == PackState.PARTIAL
            val size = ModelPacks.sizeLabel(resolved)
            row.subtitle.text = buildString {
                append(getString(when {
                    downloading -> R.string.value_downloading
                    installed -> R.string.value_installed_verified
                    partial -> R.string.value_partial_download
                    else -> R.string.value_not_downloaded
                }))
                append(" · ").append(resolved)
                if (size != null) append(" · ").append(size)
            }
            row.coverage.text =
                ModelPacks.coverageLabel(this, language, resolved)
            row.description.text =
                ModelPacks.description(this, language, resolved)
            row.recommendedBadge.visibility =
                if (resolved == ModelPacks.RECOMMENDED_PACK) {
                    View.VISIBLE
                } else {
                    View.GONE
                }
            row.pill.text = getString(when {
                downloading -> R.string.value_downloading
                selected && installed -> R.string.action_selected
                installed -> R.string.action_select
                partial -> R.string.action_resume_download
                else -> R.string.action_download
            })
            row.pill.contentDescription =
                row.pill.text.toString() + " — " + language.english +
                    (size?.let { ", $it" } ?: "")
            row.pill.isEnabled = !downloading && !(selected && installed)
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
     * Downloaded vs size. All 38 manifest packs are probed — the
     * old scan over each language's smallest pack missed packs no
     * language pins to (fa). The set is replaced, not unioned, so
     * a deleted pack stops counting: delete en-fa while en-km
     * remains and English stays available while Persian does not
     * (unless fa is installed). If the persisted pack vanished
     * but another covering pack remains, the selection is
     * re-resolved onto it instead of demanding a re-download.
     * Rows show size until the scan lands.
     */
    private fun refreshInstalledPacks() {
        thread {
            val found = EngineHolder.installedPacks(this)
            val fileNames = EngineHolder.modelFileNames(this)
            runOnUiThread {
                installedPacks.clear()
                installedPacks.addAll(found)
                modelFileNames = fileNames
                val selection = EngineHolder.selectionOrNull(this)
                val repaired = selection != null &&
                    selection.pack !in found &&
                    ModelPacks.isLanguageAvailable(
                        selection.language, found,
                    )
                if (repaired) {
                    // setSelection probes covering packs and picks
                    // the smallest installed one.
                    runCatching {
                        EngineHolder.setSelection(
                            this, selection.language,
                        )
                    }
                    checkModelReady()
                }
                refreshLanguageRows()
                if (repaired && onboardingStep < 0) render()
            }
        }
    }

    private fun selectLanguage(selected: DictationLanguage) {
        if (recorder.isRecording || finishingRecording) {
            setStatus(getString(R.string.status_finish_first))
            return
        }
        if (ModelPacks.isLanguageAvailable(selected, installedPacks)) {
            applySelection(selected)
            return
        }
        // Explicit confirm before any download, with size/coverage.
        confirmDownload(selected)
    }

    private fun applySelection(selected: DictationLanguage) {
        try {
            EngineHolder.setSelection(this, selected.code)
            lang = selected.code
            ensureGeneration++
            checkModelReady()
            refreshLanguageRows()
            setStatus(homeStatusText())
        } catch (e: AvaTypeException) {
            setStatus(getString(R.string.status_error, e.toString()))
        }
    }

    /** Ask, then download. Cancelling changes nothing at all. */
    private fun confirmDownload(language: DictationLanguage) {
        // Only reached when no covering pack is installed, so the
        // resolved pack is the smallest covering download.
        val pack = resolvedPack(language)
        val coverage = ModelPacks.packLanguages(pack)
            .joinToString(", ") { ModelPacks.isolate(it.native, it.rtl) }
        val resuming =
            languagePackState(language) == PackState.PARTIAL
        AlertDialog.Builder(this)
            .setTitle(
                if (resuming) {
                    R.string.action_resume_download
                } else {
                    R.string.download_confirm_title
                },
            )
            .setMessage(getString(
                R.string.download_confirm_body,
                pack,
                ModelPacks.sizeLabel(pack) ?: "?",
                coverage,
            ))
            .setPositiveButton(
                if (resuming) {
                    R.string.action_resume_download
                } else {
                    R.string.action_download
                },
            ) { _, _ ->
                applySelection(language)
                ensureModelAsync()
                if (tab == Tab.MODELS) render()
            }
            .setNegativeButton(R.string.mic_cancel, null)
            .show()
    }

    // -- Settings -------------------------------------------------------------
    // Sections mirror desktop where they apply: appearance,
    // interface language, dictation/keyboard, history & privacy,
    // about. Only options that actually work are shown.

    private fun renderSettings() {
        content.addView(title(getString(R.string.settings_title), 24f))

        val appearance = card()
        appearance.addView(body(getString(R.string.settings_appearance), 16f))
        val mode = AppPrefs.themeMode(this)
        appearance.addView(optionRow(
            getString(R.string.theme_pure_black),
            mode == ThemeMode.PURE_BLACK,
        ) { setTheme(ThemeMode.PURE_BLACK) })
        appearance.addView(optionRow(
            getString(R.string.theme_soft_dark),
            mode == ThemeMode.SOFT_DARK,
        ) { setTheme(ThemeMode.SOFT_DARK) })
        appearance.addView(optionRow(
            getString(R.string.theme_light), mode == ThemeMode.LIGHT,
        ) { setTheme(ThemeMode.LIGHT) })
        appearance.addView(optionRow(
            getString(R.string.theme_system), mode == ThemeMode.SYSTEM,
        ) { setTheme(ThemeMode.SYSTEM) })
        if (AvaTheme.dynamicAvailable()) {
            appearance.addView(optionRow(
                getString(R.string.theme_dynamic),
                mode == ThemeMode.DYNAMIC,
            ) { setTheme(ThemeMode.DYNAMIC) })
        } else {
            appearance.addView(muted(
                getString(R.string.theme_dynamic_note), 12f,
            ).apply { setPadding(0, dp(6), 0, 0) })
        }
        val customTheme = AppPrefs.customTheme(this)
        if (customTheme != null) {
            appearance.addView(optionRow(
                getString(R.string.theme_custom, customTheme.name),
                mode == ThemeMode.CUSTOM,
            ) { setTheme(ThemeMode.CUSTOM) })
        }
        appearance.addView(muted(getString(R.string.theme_note), 12f)
            .apply { setPadding(0, dp(6), 0, 0) })

        appearance.addView(body(
            getString(R.string.theme_accent), 15f,
        ).apply { setPadding(0, dp(14), 0, 0) })
        if (mode == ThemeMode.DYNAMIC || mode == ThemeMode.CUSTOM) {
            appearance.addView(muted(
                getString(R.string.theme_accent_locked), 12f,
            ).apply { setPadding(0, dp(6), 0, 0) })
        } else {
            appearance.addView(accentSwatches())
            appearance.addView(muted(
                getString(R.string.theme_accent_note), 12f,
            ).apply { setPadding(0, dp(6), 0, 0) })
        }

        appearance.addView(body(
            getString(R.string.theme_preview), 15f,
        ).apply { setPadding(0, dp(14), 0, 6) })
        appearance.addView(themePreview())

        appearance.addView(pillButton(
            getString(R.string.theme_import), filled = false,
        ) { importThemeFile() })
        appearance.addView(pillButton(
            getString(R.string.theme_import_paste), filled = false,
        ) { importThemePaste() })
        appearance.addView(pillButton(
            getString(R.string.theme_export), filled = false,
        ) { exportThemeFile() })
        appearance.addView(pillButton(
            getString(R.string.theme_share), filled = false,
        ) { shareTheme() })
        content.addView(appearance)

        val uiLanguage = card()
        uiLanguage.addView(body(
            getString(R.string.settings_interface_language), 16f,
        ))
        val explicit = AppPrefs.explicitUiLanguage(this)
        val detected = AppPrefs.resolveUiLanguage(this).language
        uiLanguage.addView(optionRow(
            getString(R.string.ui_lang_auto, nativeUiName(detected)),
            explicit == null,
        ) { setUiLanguage(null) })
        for (code in LocaleResolver.SUPPORTED) {
            uiLanguage.addView(optionRow(
                nativeUiName(code), explicit == code,
            ) { setUiLanguage(code) })
        }
        uiLanguage.addView(muted(getString(R.string.ui_lang_note), 12f)
            .apply { setPadding(0, dp(6), 0, 0) })
        content.addView(uiLanguage)

        val dictation = card()
        dictation.addView(body(getString(R.string.settings_dictation), 16f))
        val language = lang?.let { Languages.byCode(it) }
        dictation.addView(stateRow(
            "settings-language", getString(R.string.card_language),
            language?.let { ModelPacks.title(it) }
                ?: getString(R.string.value_not_selected),
        ))
        dictation.addView(stateRow(
            "settings-keyboard", getString(R.string.card_keyboard),
            getString(
                if (keyboardEnabled()) R.string.keyboard_enabled
                else R.string.keyboard_not_enabled,
            ),
        ))
        dictation.addView(muted(getString(R.string.settings_keyboard_note), 13f)
            .apply { setPadding(0, dp(6), 0, 0) })
        dictation.addView(pillButton(
            getString(R.string.action_choose_model), filled = false,
        ) { tab = Tab.MODELS; render() })
        dictation.addView(pillButton(
            getString(R.string.action_enable_keyboard), filled = false,
        ) { openKeyboardSettings() })
        dictation.addView(body(
            getString(R.string.settings_max_duration), 15f,
        ).apply { setPadding(0, dp(14), 0, 0) })
        val maxDuration = KeyboardStore.maxDurationSeconds(this)
        for (seconds in RecordingGuard.DURATION_CHOICES_SECONDS) {
            dictation.addView(optionRow(
                durationLabel(seconds), maxDuration == seconds,
            ) {
                KeyboardStore.setMaxDurationSeconds(this, seconds)
                render()
            })
        }
        dictation.addView(muted(
            getString(R.string.settings_max_duration_note), 12f,
        ).apply { setPadding(0, dp(6), 0, 0) })
        dictation.addView(body(
            getString(R.string.settings_dictation_perf), 15f,
        ).apply { setPadding(0, dp(14), 0, 0) })
        val perfMode = AppPrefs.dictationPerfMode(this)
        for (mode in DictationPerfMode.entries) {
            dictation.addView(optionRow(
                getString(perfModeLabel(mode)), perfMode == mode,
            ) {
                AppPrefs.setDictationPerfMode(this, mode)
                render()
            })
        }
        dictation.addView(muted(
            getString(R.string.settings_dictation_perf_note), 12f,
        ).apply { setPadding(0, dp(6), 0, 0) })
        content.addView(dictation)

        // Offline speech translation: speak source, type target,
        // direct any-to-any among the 73 speech languages via
        // TinyTranslate (Bergamot fa<->en light/fast fallback).
        // Models are separate consent downloads; status is loaded
        // off the main thread and cached for re-renders.
        val translation = card()
        translation.addView(body(getString(R.string.translation_section), 16f))
        translation.addView(settingsSwitch(
            R.string.translation_enable,
            TranslationPrefs.enabled(this),
        ) { TranslationPrefs.setEnabled(this, it) })
        fun languageLabel(code: String): String =
            Languages.byCode(code)?.let { "${it.native} (${it.english})" } ?: code
        fun pickTranslationLanguage(isSource: Boolean) {
            val labels = Languages.all
                .map { "${it.native} (${it.english})" }.toTypedArray()
            val current = if (isSource) {
                TranslationPrefs.source(this)
            } else {
                TranslationPrefs.target(this)
            }
            val checked = Languages.all.indexOfFirst { it.code == current }
            AlertDialog.Builder(this)
                .setTitle(R.string.translation_pick_language)
                .setSingleChoiceItems(labels, checked) { dialog, which ->
                    val code = Languages.all[which].code
                    if (isSource) {
                        TranslationPrefs.setPair(
                            this, code, TranslationPrefs.target(this),
                        )
                    } else {
                        TranslationPrefs.setPair(
                            this, TranslationPrefs.source(this), code,
                        )
                    }
                    dialog.dismiss()
                    render()
                }
                .show()
        }
        translation.addView(body(
            getString(R.string.translation_source), 15f,
        ).apply { setPadding(0, dp(12), 0, 0) })
        translation.addView(optionRow(
            languageLabel(TranslationPrefs.source(this)), true,
        ) { pickTranslationLanguage(isSource = true) })
        translation.addView(body(
            getString(R.string.translation_target), 15f,
        ).apply { setPadding(0, dp(12), 0, 0) })
        translation.addView(optionRow(
            languageLabel(TranslationPrefs.target(this)), true,
        ) { pickTranslationLanguage(isSource = false) })
        translation.addView(body(
            getString(R.string.translation_engine), 15f,
        ).apply { setPadding(0, dp(12), 0, 0) })
        for ((engine, labelRes) in listOf(
            "auto" to R.string.translation_engine_auto,
            "tinytranslate" to R.string.translation_engine_tiny,
            "bergamot" to R.string.translation_engine_bergamot,
        )) {
            translation.addView(optionRow(
                getString(labelRes),
                TranslationPrefs.engine(this) == engine,
            ) {
                TranslationPrefs.setEngine(this, engine)
                render()
            })
        }
        translation.addView(body(
            getString(R.string.translation_beam), 15f,
        ).apply { setPadding(0, dp(12), 0, 0) })
        for ((beam, labelRes) in listOf(
            1 to R.string.translation_beam_1,
            2 to R.string.translation_beam_2,
            4 to R.string.translation_beam_4,
        )) {
            translation.addView(optionRow(
                getString(labelRes),
                TranslationPrefs.beam(this) == beam,
            ) {
                TranslationPrefs.setBeam(this, beam)
                render()
            })
        }
        translation.addView(muted(getString(R.string.translation_hint), 12f)
            .apply { setPadding(0, dp(6), 0, 0) })
        val tStatus = translationStatus
        if (tStatus == null) {
            if (translationBusy == null) {
                translationBusy = "status"
                thread {
                    val loaded = Translation.status(this@MainActivity)
                    runOnUiThread {
                        translationStatus = loaded
                        translationBusy = null
                        if (tab == Tab.SETTINGS) render()
                    }
                }
            }
        } else {
            val srcCode = TranslationPrefs.source(this)
            val tgtCode = TranslationPrefs.target(this)
            val busy = translationBusy != null
            fun refreshTranslation() {
                val loaded = Translation.status(this@MainActivity)
                runOnUiThread {
                    translationStatus = loaded
                    translationBusy = null
                    if (tab == Tab.SETTINGS) render()
                }
            }
            // Selected TinyTranslate direction: shared-file aware
            // download size (core/languages already present are
            // not fetched again), refcounted delete.
            val ttInstalled = tStatus.ttDirectionInstalled(srcCode, tgtCode)
            val ttLabel = "TinyTranslate $srcCode → $tgtCode · " +
                if (ttInstalled) {
                    getString(
                        R.string.translation_installed,
                        ModelManagement.formatBytes(
                            tStatus.ttCoreOnDiskBytes +
                                tStatus.ttLanguageOnDisk(srcCode) +
                                tStatus.ttLanguageOnDisk(tgtCode),
                        ),
                    )
                } else {
                    getString(
                        R.string.translation_not_downloaded,
                        ModelManagement.formatBytes(
                            tStatus.ttDirectionDownloadBytes(srcCode, tgtCode),
                        ),
                    )
                }
            translation.addView(muted(ttLabel, 13f)
                .apply { setPadding(0, dp(8), 0, 0) })
            if (ttInstalled) {
                translation.addView(pillButton(
                    getString(R.string.translation_delete), filled = false,
                ) {
                    if (!busy) {
                        translationBusy = "tt-delete"
                        thread {
                            Translation.delete(
                                this@MainActivity, srcCode, tgtCode,
                                "tinytranslate",
                            )
                            refreshTranslation()
                        }
                        render()
                    }
                })
            } else {
                translation.addView(pillButton(
                    if (translationBusy == "tt-download") {
                        getString(R.string.translation_downloading)
                    } else {
                        getString(R.string.translation_download)
                    },
                    filled = false,
                ) {
                    if (!busy && srcCode != tgtCode) {
                        translationBusy = "tt-download"
                        translationError = false
                        thread {
                            val ok = Translation.download(
                                this@MainActivity, srcCode, tgtCode,
                                "tinytranslate",
                            )
                            runOnUiThread { translationError = !ok }
                            refreshTranslation()
                        }
                        render()
                    }
                })
            }
            translation.addView(muted(
                getString(R.string.translation_core) + " · " +
                    if (tStatus.ttCoreInstalled) {
                        getString(
                            R.string.translation_installed,
                            ModelManagement.formatBytes(
                                tStatus.ttCoreOnDiskBytes,
                            ),
                        )
                    } else {
                        getString(
                            R.string.translation_not_downloaded,
                            ModelManagement.formatBytes(
                                tStatus.ttCoreDownloadBytes,
                            ),
                        )
                    },
                13f,
            ).apply { setPadding(0, dp(8), 0, 0) })
            for (code in listOf(srcCode, tgtCode).distinct()) {
                val onDisk = tStatus.ttLanguageOnDisk(code)
                if (onDisk > 0) {
                    translation.addView(muted(
                        "$code · " + getString(
                            R.string.translation_installed,
                            ModelManagement.formatBytes(onDisk),
                        ),
                        13f,
                    ).apply { setPadding(0, dp(8), 0, 0) })
                    translation.addView(pillButton(
                        getString(R.string.translation_delete_language),
                        filled = false,
                    ) {
                        if (!busy) {
                            translationBusy = "tt-lang-$code"
                            thread {
                                Translation.deleteLanguage(
                                    this@MainActivity, code,
                                )
                                refreshTranslation()
                            }
                            render()
                        }
                    })
                }
            }
            for (pair in tStatus.pairs) {
                val label = "Bergamot ${pair.source} → ${pair.target} · " +
                    if (pair.installed) {
                        getString(
                            R.string.translation_installed,
                            ModelManagement.formatBytes(pair.onDiskBytes),
                        )
                    } else {
                        getString(
                            R.string.translation_not_downloaded,
                            ModelManagement.formatBytes(pair.downloadBytes),
                        )
                    }
                translation.addView(muted(label, 13f)
                    .apply { setPadding(0, dp(8), 0, 0) })
                if (pair.installed) {
                    translation.addView(pillButton(
                        getString(R.string.translation_delete), filled = false,
                    ) {
                        if (!busy) {
                            translationBusy = pair.source
                            thread {
                                Translation.delete(
                                    this@MainActivity, pair.source,
                                    pair.target, "bergamot",
                                )
                                refreshTranslation()
                            }
                            render()
                        }
                    })
                } else {
                    translation.addView(pillButton(
                        if (translationBusy == pair.source) {
                            getString(R.string.translation_downloading)
                        } else {
                            getString(R.string.translation_download)
                        },
                        filled = false,
                    ) {
                        if (!busy) {
                            translationBusy = pair.source
                            translationError = false
                            thread {
                                val ok = Translation.download(
                                    this@MainActivity, pair.source,
                                    pair.target, "bergamot",
                                )
                                runOnUiThread { translationError = !ok }
                                refreshTranslation()
                            }
                            render()
                        }
                    })
                }
            }
            if (translationError) {
                translation.addView(muted(
                    getString(R.string.translation_download_failed), 12f,
                ).apply { setPadding(0, dp(6), 0, 0) })
            }
            translation.addView(muted(
                getString(
                    R.string.translation_coverage,
                    tStatus.upstreamDirections,
                    tStatus.upstreamLanguages,
                ), 12f,
            ).apply { setPadding(0, dp(6), 0, 0) })
        }
        content.addView(translation)

        val keyboard = card()
        keyboard.addView(body(getString(R.string.card_keyboard), 16f))
        keyboard.addView(muted(
            getString(R.string.settings_keyboard_full_note), 13f,
        ).apply { setPadding(0, dp(6), 0, 0) })
        keyboard.addView(body(
            getString(R.string.settings_keyboard_height), 15f,
        ).apply { setPadding(0, dp(12), 0, 0) })
        val height = KeyboardStore.height(this)
        keyboard.addView(optionRow(
            getString(R.string.kb_height_compact),
            height == KeyboardHeight.COMPACT,
        ) { KeyboardStore.setHeight(this, KeyboardHeight.COMPACT); render() })
        keyboard.addView(optionRow(
            getString(R.string.kb_height_normal),
            height == KeyboardHeight.NORMAL,
        ) { KeyboardStore.setHeight(this, KeyboardHeight.NORMAL); render() })
        keyboard.addView(optionRow(
            getString(R.string.kb_height_tall),
            height == KeyboardHeight.TALL,
        ) { KeyboardStore.setHeight(this, KeyboardHeight.TALL); render() })
        keyboard.addView(settingsSwitch(
            R.string.settings_suggestions,
            KeyboardStore.suggestionsEnabled(this),
        ) { KeyboardStore.setSuggestionsEnabled(this, it) })
        val toolbar = KeyboardStore.toolbarConfig(this)
        keyboard.addView(body(
            getString(R.string.settings_toolbar), 15f,
        ).apply { setPadding(0, dp(12), 0, 0) })
        keyboard.addView(settingsSwitch(
            R.string.settings_toolbar_clipboard, toolbar.clipboard,
        ) {
            KeyboardStore.setToolbarAction(
                this, ToolbarAction.CLIPBOARD, it,
            )
        })
        keyboard.addView(settingsSwitch(
            R.string.settings_toolbar_emoji, toolbar.emoji,
        ) {
            KeyboardStore.setToolbarAction(this, ToolbarAction.EMOJI, it)
        })
        keyboard.addView(settingsSwitch(
            R.string.settings_toolbar_cursor, toolbar.cursor,
        ) {
            KeyboardStore.setToolbarAction(this, ToolbarAction.CURSOR, it)
        })
        keyboard.addView(settingsSwitch(
            R.string.settings_toolbar_settings, toolbar.settings,
        ) {
            KeyboardStore.setToolbarAction(
                this, ToolbarAction.SETTINGS, it,
            )
        })
        keyboard.addView(settingsSwitch(
            R.string.settings_haptics,
            KeyboardStore.hapticsEnabled(this),
        ) { KeyboardStore.setHapticsEnabled(this, it) })
        keyboard.addView(settingsSwitch(
            R.string.settings_clipboard_history,
            KeyboardStore.clipboardHistoryEnabled(this),
        ) { KeyboardStore.setClipboardHistoryEnabled(this, it) })
        keyboard.addView(muted(
            getString(R.string.settings_clipboard_note), 12f,
        ))
        keyboard.addView(pillButton(
            getString(R.string.kb_clipboard_clear), filled = false,
        ) { KeyboardStore.clearClipboardHistory(this) })
        keyboard.addView(stateRow(
            "settings-personal",
            getString(R.string.settings_personal_dict),
            KeyboardStore.personalWords(this).size.toString(),
        ))
        keyboard.addView(pillButton(
            getString(R.string.settings_personal_clear), filled = false,
        ) {
            KeyboardStore.clearPersonalWords(this)
            render()
        })
        content.addView(keyboard)

        val privacy = card()
        privacy.addView(body(getString(R.string.settings_history_privacy), 16f))
        privacy.addView(Switch(this).apply {
            text = getString(R.string.keep_history)
            textSize = 15f
            setTextColor(AvaTheme.text)
            isChecked = HistoryStore.keepHistory(this@MainActivity)
            minHeight = dp(48)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(48),
            ).apply { topMargin = dp(6) }
            setOnCheckedChangeListener { _, checked ->
                HistoryStore.setKeepHistory(this@MainActivity, checked)
            }
        })
        privacy.addView(muted(getString(R.string.keep_history_note), 13f))
        privacy.addView(muted(getString(R.string.offline_note), 13f)
            .apply { setPadding(0, dp(6), 0, 0) })
        privacy.addView(pillButton(
            getString(R.string.history_clear), filled = false,
        ) {
            AlertDialog.Builder(this@MainActivity)
                .setTitle(R.string.history_clear)
                .setMessage(R.string.history_clear_confirm)
                .setPositiveButton(R.string.action_delete) { _, _ ->
                    HistoryStore.clear(this@MainActivity)
                    lastTranscript = ""
                }
                .setNegativeButton(R.string.mic_cancel, null)
                .show()
        })
        content.addView(privacy)

        val backup = card()
        backup.addView(body(getString(R.string.backup_title), 16f))
        backup.addView(muted(getString(R.string.backup_note), 13f)
            .apply { setPadding(0, dp(6), 0, 0) })
        backup.addView(pillButton(
            getString(R.string.backup_export), filled = false,
        ) { exportBackupFile() })
        backup.addView(pillButton(
            getString(R.string.backup_share), filled = false,
        ) { shareBackup() })
        backup.addView(pillButton(
            getString(R.string.backup_import), filled = false,
        ) { importBackupFile() })
        content.addView(backup)

        content.addView(updateSettingsCard())

        val about = card()
        about.addView(body(getString(R.string.settings_about), 16f))
        val version = runCatching {
            packageManager.getPackageInfo(packageName, 0).versionName
        }.getOrNull() ?: ""
        about.addView(muted(getString(R.string.about_version, version), 14f)
            .apply { setPadding(0, dp(6), 0, 0) })
        about.addView(muted(
            getString(R.string.about_limits), 13f,
        ).apply { setPadding(0, dp(6), 0, 0) })
        content.addView(about)
    }

    /** A settings switch row (≥48dp), like the history toggle. */
    private fun settingsSwitch(
        labelRes: Int,
        checked: Boolean,
        onChange: (Boolean) -> Unit,
    ): Switch = Switch(this).apply {
        text = getString(labelRes)
        textSize = 15f
        setTextColor(AvaTheme.text)
        isChecked = checked
        minHeight = dp(48)
        layoutParams = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, dp(48),
        ).apply { topMargin = dp(6) }
        setOnCheckedChangeListener { _, value -> onChange(value) }
    }

    private fun perfModeLabel(mode: DictationPerfMode): Int = when (mode) {
        DictationPerfMode.AUTO -> R.string.perf_auto
        DictationPerfMode.LOW -> R.string.perf_low
        DictationPerfMode.BALANCED -> R.string.perf_balanced
        DictationPerfMode.MAX -> R.string.perf_max
    }

    private fun durationLabel(seconds: Int): String = when (seconds) {
        0 -> getString(R.string.duration_unlimited)
        else -> getString(R.string.duration_minutes, seconds / 60)
    }

    private fun nativeUiName(code: String): String = when (code) {
        "fa" -> "فارسی"
        "ar" -> "العربية"
        else -> "English"
    }

    /** A ≥48dp selectable row; selected gets accent outline + check. */
    private fun optionRow(
        label: String,
        selected: Boolean,
        onClick: () -> Unit,
    ): Button = Button(this).apply {
        text = if (selected) "✓  $label" else label
        textSize = 15f
        gravity = Gravity.START or Gravity.CENTER_VERTICAL
        minHeight = dp(48)
        minimumHeight = dp(48)
        setPadding(dp(16), dp(6), dp(16), dp(6))
        layoutParams = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, dp(48),
        ).apply { topMargin = dp(8) }
        AvaTheme.stylePillButton(
            this, filled = false,
            outline = if (selected) AvaTheme.accent else AvaTheme.border,
        )
        setOnClickListener { onClick() }
    }

    private fun setTheme(mode: ThemeMode) {
        if (recorder.isRecording || finishingRecording) return
        AppPrefs.setThemeMode(this, mode)
        AvaTheme.apply(this)
        // Status/navigation icon contrast follows the new palette.
        enableEdgeToEdge()
        render()
    }

    private fun setAccent(choice: AccentChoice) {
        if (recorder.isRecording || finishingRecording) return
        AppPrefs.setAccentChoice(this, choice)
        AvaTheme.apply(this)
        render()
    }

    private fun accentLabel(id: String): String = getString(
        when (id) {
            "mint" -> R.string.accent_mint
            "blue" -> R.string.accent_blue
            "amber" -> R.string.accent_amber
            "rose" -> R.string.accent_rose
            "white" -> R.string.accent_white
            else -> R.string.accent_violet
        },
    )

    /** Curated accent circles (48dp) + a custom-hex entry. */
    private fun accentSwatches(): LinearLayout {
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(8) }
        }
        val choice = AppPrefs.accentChoice(this)
        fun swatch(color: Int, selected: Boolean, label: String): Button =
            Button(this).apply {
                text = if (selected) "✓" else ""
                textSize = 16f
                setTextColor(bestOnColor(color))
                contentDescription = label
                minWidth = dp(48)
                minimumWidth = dp(48)
                minHeight = dp(48)
                minimumHeight = dp(48)
                stateListAnimator = null
                elevation = 0f
                background = GradientDrawable().apply {
                    shape = GradientDrawable.OVAL
                    setColor(color)
                    setStroke(
                        dp(if (selected) 3 else 1),
                        if (selected) AvaTheme.text else AvaTheme.border,
                    )
                }
                layoutParams = LinearLayout.LayoutParams(dp(48), dp(48))
                    .apply { marginEnd = dp(8) }
            }
        for (accent in CURATED_ACCENTS) {
            val color = parseHexColor(
                if (AvaTheme.isDark) accent.darkHex else accent.lightHex,
            ) ?: AvaTheme.accent
            row.addView(swatch(
                color,
                choice == AccentChoice.Curated(accent.id),
                accentLabel(accent.id),
            ).apply {
                setOnClickListener {
                    setAccent(AccentChoice.Curated(accent.id))
                }
            })
        }
        val custom = choice as? AccentChoice.Custom
        row.addView(swatch(
            custom?.let { parseHexColor(it.hex) } ?: AvaTheme.surfaceRaised,
            custom != null,
            getString(R.string.theme_accent_custom),
        ).apply {
            if (custom == null) {
                text = "+"
                setTextColor(AvaTheme.text)
            }
            setOnClickListener { customAccentDialog() }
        })
        return row
    }

    private fun customAccentDialog() {
        val input = EditText(this).apply {
            hint = getString(R.string.theme_accent_custom_hint)
            inputType = InputType.TYPE_CLASS_TEXT
            setTextColor(AvaTheme.text)
            setHintTextColor(AvaTheme.muted)
            (AppPrefs.accentChoice(this@MainActivity)
                as? AccentChoice.Custom)?.let { setText(it.hex) }
        }
        AlertDialog.Builder(this)
            .setTitle(R.string.theme_accent_custom_title)
            .setView(input)
            .setPositiveButton(R.string.action_apply) { _, _ ->
                val value = input.text.toString().trim()
                val normalized = parseHexColor(value)
                    ?.let { colorToHex(it) }
                // Validate against the preset the accent will sit
                // on (system follows the OS brightness).
                val base = when (AppPrefs.themeMode(this)) {
                    ThemeMode.SOFT_DARK -> ThemePresets.SOFT_DARK
                    ThemeMode.LIGHT -> ThemePresets.LIGHT
                    ThemeMode.SYSTEM -> if (AvaTheme.isDark) {
                        ThemePresets.PURE_BLACK
                    } else {
                        ThemePresets.LIGHT
                    }
                    else -> ThemePresets.PURE_BLACK
                }
                val error = if (normalized == null) {
                    "accent must be a #RRGGBB hex colour"
                } else {
                    validateCustomAccent(normalized, base)
                }
                if (error != null || normalized == null) {
                    Toast.makeText(
                        this,
                        getString(
                            R.string.theme_accent_invalid,
                            error ?: value,
                        ),
                        Toast.LENGTH_LONG,
                    ).show()
                } else {
                    setAccent(AccentChoice.Custom(normalized))
                }
            }
            .setNegativeButton(R.string.mic_cancel, null)
            .show()
    }

    /**
     * Live preview of the resolved theme: sample text, accent and
     * recording pills, and keyboard-key fills. The whole settings
     * screen repaints on every change too; this card shows the
     * keyboard/recording colours that are not on this screen.
     */
    private fun themePreview(): LinearLayout {
        val preview = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = AvaTheme.card(
                this@MainActivity, fill = AvaTheme.background,
            )
            setPadding(dp(14), dp(12), dp(14), dp(12))
        }
        preview.addView(body(getString(R.string.theme_preview_text), 15f))
        preview.addView(muted(getString(R.string.tagline), 12f))
        val pills = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(10) }
        }
        pills.addView(Button(this).apply {
            text = getString(R.string.theme_accent)
            textSize = 13f
            minHeight = dp(44)
            minimumHeight = dp(44)
            layoutParams = LinearLayout.LayoutParams(0, dp(44), 1f)
                .apply { marginEnd = dp(6) }
            AvaTheme.stylePillButton(this, filled = true)
            isClickable = false
        })
        pills.addView(Button(this).apply {
            text = "● " + getString(R.string.theme_preview_recording)
            textSize = 13f
            minHeight = dp(44)
            minimumHeight = dp(44)
            layoutParams = LinearLayout.LayoutParams(0, dp(44), 1f)
                .apply { marginStart = dp(6) }
            AvaTheme.stylePillButton(
                this, filled = true, fillColor = AvaTheme.recording,
            )
            isClickable = false
        })
        preview.addView(pills)
        val keys = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setBackgroundColor(AvaTheme.keyBackground)
            setPadding(dp(6), dp(6), dp(6), dp(6))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(10) }
        }
        for ((label, fill, textColor) in listOf(
            Triple("ق", AvaTheme.keySurface, AvaTheme.keyText),
            Triple("A", AvaTheme.keySurface, AvaTheme.keyText),
            Triple("⇧", AvaTheme.functionKeySurface,
                AvaTheme.functionKeyText),
            Triple("⌫", AvaTheme.functionKeySurface,
                AvaTheme.functionKeyText),
        )) {
            keys.addView(TextView(this).apply {
                text = label
                textSize = 15f
                gravity = Gravity.CENTER
                setTextColor(textColor)
                background = AvaTheme.keySurfaceDrawable(
                    this@MainActivity, fill, AvaTheme.keyPressed,
                )
                layoutParams = LinearLayout.LayoutParams(0, dp(44), 1f)
                    .apply { marginStart = dp(3); marginEnd = dp(3) }
            })
        }
        preview.addView(keys)
        return preview
    }

    // -- Theme import/export (data-only JSON, format v1) ---------------

    /** The currently resolved theme as an exportable theme. */
    private fun currentThemeExport(): CustomTheme {
        val mode = AppPrefs.themeMode(this)
        if (mode == ThemeMode.CUSTOM) {
            AppPrefs.customTheme(this)?.let { return it }
        }
        val (id, name) = when (mode) {
            ThemeMode.SOFT_DARK -> "soft-dark" to "Soft Dark"
            ThemeMode.LIGHT -> "light" to "Light"
            ThemeMode.DYNAMIC -> "dynamic" to "Dynamic (Material You)"
            ThemeMode.SYSTEM -> if (AvaTheme.isDark) {
                "pure-black" to "Pure Black"
            } else {
                "light" to "Light"
            }
            else -> "pure-black" to "Pure Black"
        }
        return CustomTheme(
            id = id, name = name, dark = AvaTheme.isDark,
            colors = AvaTheme.colors, radius = AvaTheme.radius,
        )
    }

    private fun importThemeFile() {
        if (recorder.isRecording || finishingRecording) return
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            // Validation, not the picker filter, decides what is a
            // theme; many file managers hide .json otherwise.
            type = "*/*"
        }
        @Suppress("DEPRECATION")
        startActivityForResult(intent, REQUEST_IMPORT_THEME)
    }

    private fun exportThemeFile() {
        val theme = currentThemeExport()
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "application/json"
            putExtra(Intent.EXTRA_TITLE, "avatype-theme-${theme.id}.json")
        }
        @Suppress("DEPRECATION")
        startActivityForResult(intent, REQUEST_EXPORT_THEME)
    }

    private fun shareTheme() {
        val theme = currentThemeExport()
        val intent = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_SUBJECT, "avatype-theme-${theme.id}.json")
            putExtra(Intent.EXTRA_TEXT, themeToJson(theme))
        }
        startActivity(
            Intent.createChooser(intent, getString(R.string.theme_share)),
        )
    }

    // -- Backup / migration (data-only JSON, schema v1) ------------

    private fun exportBackupFile() {
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "application/json"
            putExtra(Intent.EXTRA_TITLE, "avatype-backup.json")
        }
        @Suppress("DEPRECATION")
        startActivityForResult(intent, REQUEST_EXPORT_BACKUP)
    }

    private fun shareBackup() {
        val intent = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_SUBJECT, "avatype-backup.json")
            putExtra(
                Intent.EXTRA_TEXT,
                backupToJson(BackupStore.collect(this@MainActivity)),
            )
        }
        startActivity(
            Intent.createChooser(intent, getString(R.string.backup_share)),
        )
    }

    private fun importBackupFile() {
        if (recorder.isRecording || finishingRecording) return
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
        }
        @Suppress("DEPRECATION")
        startActivityForResult(intent, REQUEST_IMPORT_BACKUP)
    }

    /**
     * Validate then apply a backup. Invalid input shows the
     * validation errors and leaves every setting untouched;
     * nothing is written before validation passes.
     */
    private fun applyImportedBackup(json: String) {
        when (val result = parseBackupJson(json)) {
            is BackupParseResult.Ok -> {
                val missingPacks =
                    BackupStore.apply(this, result.backup)
                if (missingPacks == null) {
                    Toast.makeText(
                        this, R.string.theme_file_error,
                        Toast.LENGTH_LONG,
                    ).show()
                    return
                }
                AvaTheme.apply(this)
                enableEdgeToEdge()
                refreshInstalledPacks()
                render()
                val message = if (missingPacks.isEmpty()) {
                    getString(R.string.backup_imported)
                } else {
                    getString(
                        R.string.backup_imported_packs,
                        missingPacks.joinToString(", "),
                    )
                }
                AlertDialog.Builder(this)
                    .setTitle(R.string.backup_title)
                    .setMessage(message)
                    .setPositiveButton(android.R.string.ok, null)
                    .show()
            }
            is BackupParseResult.Invalid -> {
                AlertDialog.Builder(this)
                    .setTitle(R.string.backup_import_invalid_title)
                    .setMessage(getString(
                        R.string.backup_import_invalid,
                        result.errors.joinToString("\n"),
                    ))
                    .setPositiveButton(android.R.string.ok, null)
                    .show()
            }
        }
    }

    private fun importThemePaste() {
        if (recorder.isRecording || finishingRecording) return
        val input = EditText(this).apply {
            hint = getString(R.string.theme_import_hint)
            inputType = InputType.TYPE_CLASS_TEXT or
                InputType.TYPE_TEXT_FLAG_MULTI_LINE
            minLines = 6
            setTextColor(AvaTheme.text)
            setHintTextColor(AvaTheme.muted)
        }
        AlertDialog.Builder(this)
            .setTitle(R.string.theme_import_title)
            .setView(input)
            .setPositiveButton(R.string.action_apply) { _, _ ->
                applyImportedTheme(input.text.toString())
            }
            .setNegativeButton(R.string.mic_cancel, null)
            .show()
    }

    /**
     * Validate then apply an imported theme. Invalid input shows
     * the validation errors and leaves the current theme exactly
     * as it was; nothing is stored before validation passes.
     */
    private fun applyImportedTheme(json: String) {
        when (val result = parseThemeJson(json)) {
            is ThemeParseResult.Ok -> {
                AppPrefs.setCustomTheme(this, result.theme)
                AvaTheme.apply(this)
                enableEdgeToEdge()
                render()
                Toast.makeText(
                    this,
                    getString(R.string.theme_imported, result.theme.name),
                    Toast.LENGTH_LONG,
                ).show()
            }
            is ThemeParseResult.Invalid -> {
                AlertDialog.Builder(this)
                    .setTitle(R.string.theme_import_invalid_title)
                    .setMessage(getString(
                        R.string.theme_import_invalid,
                        result.errors.joinToString("\n"),
                    ))
                    .setPositiveButton(android.R.string.ok, null)
                    .show()
            }
        }
    }

    @Deprecated("File-picker results; no activity-result dependency")
    override fun onActivityResult(
        requestCode: Int,
        resultCode: Int,
        data: Intent?,
    ) {
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode != RESULT_OK) return
        val uri = data?.data ?: return
        when (requestCode) {
            REQUEST_IMPORT_THEME -> {
                // Read at most the 64KiB cap (+1 to detect overflow);
                // a huge file is rejected without loading it whole.
                val bytes = runCatching {
                    contentResolver.openInputStream(uri)?.use { stream ->
                        val buffer = ByteArray(THEME_JSON_MAX_BYTES + 1)
                        var total = 0
                        while (total < buffer.size) {
                            val read = stream.read(
                                buffer, total, buffer.size - total,
                            )
                            if (read < 0) break
                            total += read
                        }
                        buffer.copyOf(total)
                    }
                }.getOrNull()
                if (bytes == null) {
                    Toast.makeText(
                        this, R.string.theme_file_error, Toast.LENGTH_LONG,
                    ).show()
                } else if (bytes.size > THEME_JSON_MAX_BYTES) {
                    applyImportedTheme(
                        // Oversized: let the validator produce the
                        // size error without decoding the file.
                        " ".repeat(THEME_JSON_MAX_BYTES + 1),
                    )
                } else {
                    applyImportedTheme(String(bytes, Charsets.UTF_8))
                }
            }
            REQUEST_EXPORT_THEME -> {
                val written = runCatching {
                    contentResolver.openOutputStream(uri, "wt")?.use {
                        it.write(
                            themeToJson(currentThemeExport())
                                .toByteArray(Charsets.UTF_8),
                        )
                    } != null
                }.getOrDefault(false)
                Toast.makeText(
                    this,
                    if (written) {
                        R.string.theme_exported
                    } else {
                        R.string.theme_file_error
                    },
                    Toast.LENGTH_LONG,
                ).show()
            }
            REQUEST_IMPORT_BACKUP -> {
                // Read at most the 256KiB cap (+1 for overflow).
                val bytes = runCatching {
                    contentResolver.openInputStream(uri)?.use { stream ->
                        val buffer = ByteArray(BACKUP_JSON_MAX_BYTES + 1)
                        var total = 0
                        while (total < buffer.size) {
                            val read = stream.read(
                                buffer, total, buffer.size - total,
                            )
                            if (read < 0) break
                            total += read
                        }
                        buffer.copyOf(total)
                    }
                }.getOrNull()
                if (bytes == null) {
                    Toast.makeText(
                        this, R.string.theme_file_error, Toast.LENGTH_LONG,
                    ).show()
                } else if (bytes.size > BACKUP_JSON_MAX_BYTES) {
                    applyImportedBackup(
                        " ".repeat(BACKUP_JSON_MAX_BYTES + 1),
                    )
                } else {
                    applyImportedBackup(String(bytes, Charsets.UTF_8))
                }
            }
            REQUEST_EXPORT_BACKUP -> {
                val written = runCatching {
                    contentResolver.openOutputStream(uri, "wt")?.use {
                        it.write(
                            backupToJson(BackupStore.collect(this))
                                .toByteArray(Charsets.UTF_8),
                        )
                    } != null
                }.getOrDefault(false)
                Toast.makeText(
                    this,
                    if (written) {
                        R.string.backup_exported
                    } else {
                        R.string.theme_file_error
                    },
                    Toast.LENGTH_LONG,
                ).show()
            }
        }
    }

    private fun setUiLanguage(code: String?) {
        if (recorder.isRecording || finishingRecording) return
        // AppCompat recreates the activity with the new locales;
        // the explicit choice is persisted first (priority rule).
        AppPrefs.setExplicitUiLanguage(this, code)
    }

    // -- Onboarding -----------------------------------------------------------
    // Skippable at every step, adaptive (already-granted mic /
    // installed model / enabled keyboard are shown as done), and
    // never shown to returning users (see AppPrefs).

    private fun renderOnboarding() {
        val steps = 7
        val step = onboardingStep.coerceIn(0, steps - 1)
        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        header.addView(muted(
            getString(R.string.onboarding_step, step + 1, steps), 13f,
        ).apply {
            layoutParams = LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f,
            )
        })
        header.addView(Button(this).apply {
            text = getString(R.string.onboarding_skip)
            textSize = 14f
            minHeight = dp(44)
            minimumHeight = dp(44)
            minWidth = dp(72)
            AvaTheme.stylePillButton(this, filled = false)
            setOnClickListener { finishOnboarding(Tab.HOME) }
        })
        content.addView(header)
        content.addView(WaveformView(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(40),
            ).apply { topMargin = dp(10); bottomMargin = dp(6) }
        })
        onboardingStatus = body("", 14f).apply {
            gravity = Gravity.CENTER
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        }

        when (step) {
            0 -> {
                content.addView(title(getString(R.string.ob_welcome_title), 24f))
                content.addView(body(getString(R.string.ob_welcome_body))
                    .apply { setPadding(0, dp(10), 0, 0) })
            }
            1 -> {
                content.addView(title(getString(R.string.ob_ui_lang_title), 24f))
                content.addView(muted(getString(R.string.ob_ui_lang_body), 14f)
                    .apply { setPadding(0, dp(8), 0, 0) })
                val explicit = AppPrefs.explicitUiLanguage(this)
                val detected = AppPrefs.resolveUiLanguage(this).language
                content.addView(optionRow(
                    getString(R.string.ui_lang_auto, nativeUiName(detected)),
                    explicit == null,
                ) { setUiLanguage(null) })
                for (code in LocaleResolver.SUPPORTED) {
                    content.addView(optionRow(
                        nativeUiName(code), explicit == code,
                    ) { setUiLanguage(code) })
                }
            }
            2 -> {
                content.addView(title(getString(R.string.ob_spoken_title), 24f))
                content.addView(muted(getString(R.string.ob_spoken_body), 14f)
                    .apply { setPadding(0, dp(8), 0, 0) })
                for (code in listOf("fa", "en", "ar")) {
                    val language = Languages.byCode(code) ?: continue
                    content.addView(optionRow(
                        ModelPacks.title(language),
                        onboardingLang == code || lang == code,
                    ) {
                        onboardingLang = code
                        render()
                    })
                }
                content.addView(pillButton(
                    getString(R.string.ob_spoken_browse), filled = false,
                ) { finishOnboarding(Tab.MODELS) })
            }
            3 -> renderOnboardingModel()
            4 -> {
                content.addView(title(getString(R.string.ob_mic_title), 24f))
                content.addView(body(getString(R.string.ob_mic_body))
                    .apply { setPadding(0, dp(10), 0, 0) })
                if (micGranted()) {
                    content.addView(body(getString(R.string.ob_mic_granted))
                        .apply { setPadding(0, dp(12), 0, 0) })
                } else {
                    content.addView(pillButton(
                        getString(R.string.ob_mic_grant), filled = true,
                    ) { requestMic() })
                }
            }
            5 -> {
                content.addView(title(getString(R.string.ob_keyboard_title), 24f))
                content.addView(body(getString(R.string.ob_keyboard_body))
                    .apply { setPadding(0, dp(10), 0, 0) })
                if (keyboardEnabled()) {
                    content.addView(body(getString(R.string.ob_keyboard_enabled))
                        .apply { setPadding(0, dp(12), 0, 0) })
                } else {
                    content.addView(pillButton(
                        getString(R.string.ob_keyboard_open), filled = true,
                    ) { openKeyboardSettings() })
                }
            }
            else -> {
                content.addView(title(getString(R.string.ob_finish_title), 24f))
                content.addView(body(getString(R.string.ob_finish_body))
                    .apply { setPadding(0, dp(10), 0, 0) })
            }
        }
        content.addView(onboardingStatus)

        val nav = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(20) }
        }
        if (step > 0) {
            nav.addView(pillButton(
                getString(R.string.onboarding_back), filled = false,
            ) {
                onboardingStep = step - 1
                render()
            }.apply {
                layoutParams = LinearLayout.LayoutParams(0, dp(52), 1f)
                    .apply { marginEnd = dp(6) }
            })
        }
        nav.addView(pillButton(
            getString(
                if (step == steps - 1) R.string.onboarding_finish
                else R.string.onboarding_continue,
            ),
            filled = true,
        ) {
            if (step == steps - 1) {
                finishOnboarding(Tab.HOME)
            } else {
                // Persist a spoken-language choice made on step 3
                // only when leaving it, and only the selection —
                // the download still needs its own confirm (step 4).
                if (step == 2) {
                    onboardingLang?.let { code ->
                        Languages.byCode(code)?.let { applySelection(it) }
                    }
                }
                onboardingStep = step + 1
                render()
            }
        }.apply {
            layoutParams = LinearLayout.LayoutParams(0, dp(52), 1f)
                .apply { if (step > 0) marginStart = dp(6) }
        })
        content.addView(nav)
    }

    private fun renderOnboardingModel() {
        content.addView(title(getString(R.string.ob_model_title), 24f))
        val language = (onboardingLang ?: lang)?.let { Languages.byCode(it) }
        if (language == null) {
            content.addView(body(getString(R.string.status_choose_language))
                .apply { setPadding(0, dp(10), 0, 0) })
            return
        }
        val pack = resolvedPack(language)
        val coverage = ModelPacks.packLanguages(pack)
            .joinToString(", ") { ModelPacks.isolate(it.native, it.rtl) }
        content.addView(body(getString(
            R.string.ob_model_body,
            pack,
            ModelPacks.sizeLabel(pack) ?: "?",
            coverage,
        )).apply { setPadding(0, dp(10), 0, 0) })
        when {
            downloadingPack in language.packs -> {
                content.addView(
                    body(getString(R.string.status_downloading_model))
                        .apply { setPadding(0, dp(12), 0, 0) },
                )
                downloadProgressViews().forEach { content.addView(it) }
                content.addView(pillButton(
                    getString(R.string.action_cancel_download),
                    filled = false,
                ) { EngineHolder.requestCancelDownload() })
            }
            ModelPacks.isLanguageAvailable(language, installedPacks) ||
                modelReady -> content.addView(
                body(getString(R.string.ob_model_ready))
                    .apply { setPadding(0, dp(12), 0, 0) },
            )
            else -> {
                // The button itself is the explicit confirm: pack,
                // size and coverage are on screen above it. An
                // interrupted download resumes instead.
                if (languagePackState(language) == PackState.PARTIAL) {
                    content.addView(muted(
                        getString(R.string.status_download_partial),
                        13f,
                    ).apply { setPadding(0, dp(10), 0, 0) })
                }
                content.addView(pillButton(
                    if (languagePackState(language) ==
                        PackState.PARTIAL
                    ) {
                        getString(R.string.action_resume_download)
                    } else {
                        getString(
                            R.string.ob_model_download,
                            ModelPacks.sizeLabel(pack) ?: pack,
                        )
                    },
                    filled = true,
                ) {
                    applySelection(language)
                    ensureModelAsync()
                    render()
                })
                content.addView(muted(getString(R.string.ob_model_later), 13f)
                    .apply { gravity = Gravity.CENTER; setPadding(0, dp(8), 0, 0) })
            }
        }
    }

    private fun finishOnboarding(destination: Tab) {
        AppPrefs.setOnboardingDone(this)
        onboardingStep = -1
        tab = destination
        render()
    }

    // -- Model state / download ----------------------------------------------

    /** Cheap installed check for the current selection; no download. */
    private fun checkModelReady() {
        modelReady = try {
            lang != null && EngineHolder.isModelInstalled(this)
        } catch (_: Throwable) {
            // Typed FFI error or native library load failure: the
            // Home state card shows "not downloaded" and the
            // download action surfaces the real error.
            false
        }
        if (modelReady) {
            // The persisted pack (possibly an alternative covering
            // pack, and isModelInstalled may have just repaired
            // it), never assumed to be the smallest covering one.
            EngineHolder.pack(this)?.let { installedPacks.add(it) }
        }
    }

    /**
     * Download the selected pack. Only ever called after an
     * explicit user confirm (Models dialog, Home download action,
     * or the onboarding download button) — never on launch.
     * Indeterminate progress only: the JNI call reports no
     * percentage, and none is invented.
     */
    private fun ensureModelAsync() {
        val chosen = lang ?: return
        if (ensuringModel) return
        checkModelReady()
        if (modelReady) {
            setStatus(getString(R.string.status_ready_offline))
            updateMicButton()
            return
        }
        ensuringModel = true
        val pack = EngineHolder.selectionOrNull(this)?.pack
            ?: Languages.byCode(chosen)?.let { resolvedPack(it) }
        downloadingPack = pack
        refreshLanguageRows()
        updateMicButton()
        setStatus(getString(R.string.status_downloading_model))
        val generation = ensureGeneration
        thread {
            val error = try {
                EngineHolder.ensureModel(this)
                null
            } catch (e: AvaTypeException) {
                e
            } catch (e: UnsatisfiedLinkError) {
                // Native library missing/broken: without this the
                // thread dies and ensuringModel stays true forever.
                e
            }
            runOnUiThread {
                ensuringModel = false
                if (downloadingPack == pack) downloadingPack = null
                if (error == null && pack != null) installedPacks.add(pack)
                checkModelReady()
                refreshLanguageRows()
                if (generation != ensureGeneration || chosen != lang) {
                    // Selection changed mid-download. The native call
                    // cannot be un-started, but its result is stale;
                    // do not auto-download the new pack — that needs
                    // its own confirm.
                    setStatus(homeStatusText())
                    updateMicButton()
                    return@runOnUiThread
                }
                // Refresh partial state: a cancelled/failed
                // download keeps partial files for Resume; a
                // success clears the partial marker. One bounded
                // attempt per explicit tap — no auto-retry loop.
                modelFileNames = EngineHolder.modelFileNames(this)
                when {
                    error == null ->
                        setStatus(getString(R.string.status_ready_offline))
                    error is AvaTypeException &&
                        error.code == AvaTypeException.CANCELLED ->
                        setStatus(getString(
                            R.string.status_download_cancelled_partial,
                        ))
                    else -> setStatus(getString(
                        R.string.status_download_failed_resume,
                        error.toString(),
                    ))
                }
                if (onboardingStep >= 0) render() else refreshHome()
            }
        }
    }

    // -- Lifecycle --------------------------------------------------------------

    override fun onPause() {
        updateForeground = false
        // No foreground service: leaving the activity ends capture
        // and discards the partial recording rather than recording
        // unseen. (Rotation keeps the activity visible via
        // configChanges and does not reach here as a discard.)
        if (recorder.isRecording || finishingRecording) {
            cancelRecording(showStatus = false)
        }
        super.onPause()
    }

    override fun onResume() {
        super.onResume()
        updateForeground = true
        AvaTheme.apply(this)
        // The IME can cycle language within the pack while this
        // activity is paused; re-sync instead of dictating in the
        // stale language.
        val persisted = EngineHolder.selectionOrNull(this)?.language
        if (persisted != null && persisted != lang &&
            !recorder.isRecording && !finishingRecording
        ) {
            lang = persisted
            ensureGeneration++
            checkModelReady()
        }
        // Mic/keyboard state may have changed in system settings
        // while we were away; reflect it honestly. Packs may also
        // have been installed/deleted outside the app: re-scan so
        // row availability follows the disk.
        if (!recorder.isRecording && !finishingRecording) {
            render()
            refreshInstalledPacks()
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
            render()
            setStatus(getString(R.string.status_mic_granted))
        } else {
            setStatus(getString(R.string.status_mic_denied))
            if (micRequestedOnce &&
                !ActivityCompat.shouldShowRequestPermissionRationale(
                    this, Manifest.permission.RECORD_AUDIO,
                )
            ) {
                // Permanently denied: the system dialog will not
                // show again, so offer the app-settings route.
                AlertDialog.Builder(this)
                    .setMessage(R.string.status_mic_denied)
                    .setPositiveButton(R.string.action_grant_mic) { _, _ ->
                        startActivity(Intent(
                            Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                            Uri.fromParts("package", packageName, null),
                        ))
                    }
                    .setNegativeButton(R.string.mic_cancel, null)
                    .show()
            }
        }
    }

    // -- Dictation --------------------------------------------------------------

    private fun toggleRecording() {
        if (recorder.isRecording) {
            finishRecording()
            return
        }
        if (finishingRecording) return
        val chosen = lang
        if (chosen == null) {
            setStatus(getString(R.string.status_choose_language))
            tab = Tab.MODELS
            render()
            return
        }
        if (!modelReady) {
            setStatus(getString(R.string.status_model_missing))
            return
        }
        if (!micGranted()) {
            requestMic()
            return
        }
        val generation = ++dictationGeneration
        segmentProgress = null
        bestPartial = ""
        val session = LongDictation(this, chosen) { done, total ->
            runOnUiThread {
                if (generation == dictationGeneration &&
                    recorder.isRecording
                ) {
                    segmentProgress = done to total
                    setStatus(homeStatusText())
                }
            }
        }
        longDictation = session
        val guard = AudioFocusGuard(this) {
            runOnUiThread {
                if (generation == dictationGeneration &&
                    recorder.isRecording
                ) {
                    setStatus(getString(R.string.ime_interrupted))
                    finishRecording()
                }
            }
        }
        focusGuard = guard
        guard.request()
        // Open the live session first so no chunk is missed; if it
        // cannot open, onFallback says so and segmented batch
        // transcription takes over (see LongDictation).
        live.start(
            lang = chosen,
            onPartial = { partial ->
                runOnUiThread {
                    if (generation == dictationGeneration &&
                        recorder.isRecording
                    ) {
                        bestPartial = partial
                        recentText?.text = partial
                        recentText?.setTextColor(AvaTheme.text)
                        recordingBar?.setPreview(partial)
                    }
                }
            },
            onFallback = {
                session.enableFallback()
                runOnUiThread {
                    if (generation == dictationGeneration &&
                        recorder.isRecording
                    ) {
                        setStatus(getString(
                            R.string.status_live_unavailable,
                        ))
                    }
                }
            },
        )
        val started = recorder.start(
            maxDurationSeconds = KeyboardStore.maxDurationSeconds(this),
            onLimit = { reason ->
                runOnUiThread {
                    if (generation != dictationGeneration) return@runOnUiThread
                    setStatus(getString(
                        if (reason ==
                            RecordingLimitReason.STORAGE_GUARD
                        ) {
                            R.string.ime_storage_limit
                        } else {
                            R.string.status_timeout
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
                runOnUiThread {
                    if (generation != dictationGeneration) {
                        return@runOnUiThread
                    }
                    if (recorder.elapsedSeconds >= 2 ||
                        session.segmentCount > 0
                    ) {
                        session.enableFallback()
                        setStatus(getString(R.string.ime_interrupted))
                        finishRecording()
                    } else {
                        // Capture failed early: keep any preview
                        // text and show the error state.
                        dictationGeneration++
                        live.cancel()
                        session.cancel()
                        longDictation = null
                        focusGuard?.abandon()
                        focusGuard = null
                        if (bestPartial.isNotEmpty()) {
                            lastTranscript = bestPartial
                            HistoryStore.add(
                                this,
                                HistoryEntry(
                                    text = bestPartial,
                                    language = chosen,
                                    timestampMillis =
                                        System.currentTimeMillis(),
                                    source = HistorySource.DICTATION,
                                ),
                            )
                        }
                        recordingBar?.showError(getString(
                            R.string.status_mic_error, message,
                        ))
                        setStatus(getString(
                            R.string.status_mic_error, message,
                        ))
                        updateMicButton()
                    }
                }
            },
            onChunk = { chunk -> live.feed(chunk) },
            onSegment = { samples, index ->
                session.onSegment(samples, index)
            },
            onLevel = { level ->
                recordingBar?.post { recordingBar?.setLevel(level) }
            },
        )
        if (started) {
            recordingBar?.showRecording()
            recordingBar?.setPreview("")
            setStatus(homeStatusText())
            updateMicButton()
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
            recordingBar?.showResumed()
        } else {
            recorder.pause()
            recordingBar?.showPaused()
        }
        setStatus(homeStatusText())
        updateMicButton()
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
                setStatus(homeStatusText())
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

    /**
     * Stop capture. Explicit user cancel discards the preview;
     * lifecycle stops ([showStatus] false, e.g. onPause) keep the
     * best partial in history instead of discarding recognized
     * text unseen.
     */
    private fun cancelRecording(showStatus: Boolean = true) {
        dictationGeneration++
        stopElapsedTicker()
        focusGuard?.abandon()
        focusGuard = null
        live.cancel()
        longDictation?.cancel()
        longDictation = null
        recorder.cancel()
        finishingRecording = false
        recordingBar?.hideBar()
        if (!showStatus && bestPartial.isNotEmpty()) {
            lastTranscript = bestPartial
            HistoryStore.add(
                this,
                HistoryEntry(
                    text = bestPartial,
                    language = lang,
                    timestampMillis = System.currentTimeMillis(),
                    source = HistorySource.DICTATION,
                ),
            )
        }
        bestPartial = ""
        if (showStatus) {
            setStatus(getString(R.string.status_recording_cancelled))
        }
        updateMicButton()
    }

    private fun finishRecording() {
        if (finishingRecording) return
        finishingRecording = true
        val chosen = lang ?: run { finishingRecording = false; return }
        val generation = dictationGeneration
        stopElapsedTicker()
        focusGuard?.abandon()
        focusGuard = null
        updateMicButton()
        setStatus(getString(R.string.status_transcribing))
        recordingBar?.showTranscribing()
        val session = longDictation
        thread {
            // Stop first: joining the recorder worker guarantees
            // every chunk is queued to the live session before
            // finish runs behind them on the stream thread.
            val audio = recorder.stop()
            live.finish { finalText ->
                if (finalText != null) {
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
                        generation, chosen, "", null,
                        usedFallback = true,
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
        runOnUiThread {
            // Stale only when the generation moved on
            // (pause/cancel). finishingRecording is true by
            // construction here and must not discard the result.
            if (generation != dictationGeneration) {
                return@runOnUiThread
            }
            finishingRecording = false
            longDictation = null
            // A failed/empty final keeps the best live partial:
            // recognized text is never silently discarded.
            val resolved = DictationRecovery.resolveFinal(
                finalText = if (error == null) outcome else null,
                bestPartial = bestPartial,
                hadError = error != null,
            )
            var barError: String? = null
            var barInserted = false
            when {
                resolved.text.isNotEmpty() -> {
                    lastTranscript = resolved.text
                    HistoryStore.add(
                        this,
                        HistoryEntry(
                            text = resolved.text,
                            language = chosen,
                            timestampMillis =
                                System.currentTimeMillis(),
                            source = HistorySource.DICTATION,
                        ),
                    )
                    when {
                        resolved.recovered -> {
                            val message = if (error != null &&
                                isModelError(error)
                            ) {
                                getString(
                                    R.string.status_model_load_failed,
                                    error.toString(),
                                )
                            } else {
                                getString(R.string.status_kept_preview)
                            }
                            setStatus(message)
                            barError = message
                        }
                        usedFallback -> setStatus(getString(
                            R.string.status_live_unavailable_done,
                        ))
                        else -> setStatus(getString(
                            R.string.status_ready_offline,
                        ))
                    }
                    barInserted = !resolved.recovered
                }
                error != null -> {
                    val message = if (isModelError(error)) {
                        getString(
                            R.string.status_model_load_failed,
                            error.toString(),
                        )
                    } else {
                        getString(
                            R.string.status_error, error.toString(),
                        )
                    }
                    setStatus(message)
                    barError = message
                }
                else -> {
                    // Nothing heard is not an error state.
                    setStatus(getString(R.string.status_nothing_heard))
                }
            }
            val previewText = resolved.text
            bestPartial = ""
            updateMicButton()
            if (tab == Tab.HOME && onboardingStep < 0) render()
            // render() rebuilt the bar; re-apply the terminal
            // state so completed/error stays visible.
            when {
                barError != null -> {
                    recordingBar?.showError(barError)
                    recordingBar?.setPreview(previewText)
                }
                barInserted -> {
                    recordingBar?.showInserted()
                    recordingBar?.setPreview(previewText)
                    recordingBar?.postDelayed(
                        { recordingBar?.hideBar() },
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


    // -- In-app updater -----------------------------------------------------
    // Launch check (throttled, opt-out in Settings), non-blocking
    // banner, verified download, PackageInstaller handoff. All
    // network/disk work is on background threads; the banner is a
    // plain card in the scroll content, so dictation and the
    // keyboard are never blocked or interrupted by a check. The
    // system install prompt only appears after the user taps
    // update (and never while recording: then the banner waits
    // with an Install button).

    private fun maybeCheckForUpdateOnLaunch() {
        val due = UpdateClient.isReleasePackage(this) &&
            UpdatePrefs.enabled(this) &&
            updateCheckDue(
                System.currentTimeMillis(),
                UpdatePrefs.lastCheckMs(this),
            )
        if (!due) {
            // No check this launch (debug build, opted out, or
            // throttled): drop any stale downloaded APK so the
            // cache never accumulates old installers.
            thread(name = "avatype-update-clean") {
                UpdateClient.cleanStaleDownloads(this)
            }
            return
        }
        runUpdateCheck(manual = false)
    }

    private fun runUpdateCheck(manual: Boolean) {
        if (updateChecking ||
            updateUi == UpdateUi.DOWNLOADING ||
            updateUi == UpdateUi.VERIFYING
        ) {
            return
        }
        if (!UpdateClient.isReleasePackage(this)) return
        updateChecking = true
        if (manual) {
            updateCheckStatus = getString(R.string.update_checking)
            if (tab == Tab.SETTINGS) render()
        }
        // Stamp the attempt up front: an offline failure still
        // counts for the throttle, so launches do not hammer.
        UpdatePrefs.setLastCheckMs(this, System.currentTimeMillis())
        thread(name = "avatype-update-check") {
            val metadata = UpdateClient.fetchMetadata()
            val installed = UpdateClient.installedVersion(this)
            val decision = if (metadata != null && installed != null) {
                evaluateUpdate(
                    metadata = metadata,
                    installedPackage = packageName,
                    currentVersion = installed.first,
                    currentVersionCode = installed.second,
                    deviceArch = UpdateClient.deviceArch(),
                    skippedVersion = UpdatePrefs.skippedVersion(this),
                    snoozedVersion = UpdatePrefs.snoozedVersion(this),
                    snoozeUntilMs = UpdatePrefs.snoozeUntilMs(this),
                    nowMs = System.currentTimeMillis(),
                    manual = manual,
                    rolloutSeed = UpdatePrefs.rolloutSeed(this),
                )
            } else {
                null
            }
            uiHandler.post {
                updateChecking = false
                applyUpdateDecision(decision, manual)
            }
        }
    }

    /** Drop a previously shown offer that fresh metadata
     *  withdrew. An in-flight download/verify keeps its state;
     *  its own verification still gates the install handoff. */
    private fun clearStaleUpdateOffer() {
        if (updateUi == UpdateUi.DOWNLOADING ||
            updateUi == UpdateUi.VERIFYING
        ) {
            return
        }
        if (updateOffer != null || updateUi != UpdateUi.NONE) {
            updateOffer = null
            updateUi = UpdateUi.NONE
            refreshUpdateBanner()
        }
    }

    private fun applyUpdateDecision(
        decision: UpdateDecision?,
        manual: Boolean,
    ) {
        when (decision) {
            is UpdateDecision.Available -> {
                updateOffer = decision.offer
                if (updateUi == UpdateUi.NONE ||
                    updateUi == UpdateUi.ERROR
                ) {
                    updateUi = UpdateUi.AVAILABLE
                }
                val keep = UpdateClient.apkFile(this, decision.offer)
                thread(name = "avatype-update-clean") {
                    UpdateClient.cleanStaleDownloads(this, keep)
                }
                if (manual) {
                    updateCheckStatus = getString(
                        R.string.update_available_title,
                        decision.offer.version.toString(),
                    )
                }
                if (manual && tab == Tab.SETTINGS) {
                    render()
                } else {
                    refreshUpdateBanner()
                }
            }
            UpdateDecision.UpToDate -> {
                clearStaleUpdateOffer()
                thread(name = "avatype-update-clean") {
                    UpdateClient.cleanStaleDownloads(this)
                }
                if (manual) {
                    updateCheckStatus =
                        getString(R.string.update_up_to_date)
                    if (tab == Tab.SETTINGS) render()
                }
            }
            is UpdateDecision.NotOffered,
            UpdateDecision.NoMatchingRelease -> {
                // Fresh metadata no longer offers what an earlier
                // check showed (withdrawn/skipped/staged): the
                // stale banner must not stay actionable.
                clearStaleUpdateOffer()
                if (manual) {
                    updateCheckStatus =
                        getString(R.string.update_check_failed)
                    if (tab == Tab.SETTINGS) render()
                }
            }
            else -> {
                // Automatic checks fail silently (offline, skipped,
                // snoozed, staged, unusable metadata): no banner,
                // no status change, dictation untouched. A manual
                // check says honestly that it could not confirm.
                if (manual) {
                    updateCheckStatus =
                        getString(R.string.update_check_failed)
                    if (tab == Tab.SETTINGS) render()
                }
            }
        }
    }

    /** Insert/rebuild/remove the banner card at the top of content. */
    private fun refreshUpdateBanner() {
        if (!::content.isInitialized) return
        val existing = updateBanner
        if (updateUi == UpdateUi.NONE || updateOffer == null) {
            if (existing != null) content.removeView(existing)
            updateBanner = null
            updateProgressBar = null
            updateProgressText = null
            return
        }
        if (onboardingStep >= 0) return
        if (existing == null &&
            (recorder.isRecording || finishingRecording)
        ) {
            // Do not shove the recording UI around mid-dictation;
            // the next render (after dictation) shows the banner.
            return
        }
        val banner = buildUpdateBanner()
        if (existing != null) {
            val index = content.indexOfChild(existing)
            content.removeView(existing)
            content.addView(banner, if (index >= 0) index else 0)
        } else {
            content.addView(banner, 0)
        }
        updateBanner = banner
    }

    private fun buildUpdateBanner(): LinearLayout {
        val offer = updateOffer!!
        val banner = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = AvaTheme.card(
                this@MainActivity, stroke = AvaTheme.accent,
            )
            setPadding(dp(16), dp(14), dp(16), dp(14))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { bottomMargin = dp(12) }
        }
        updateProgressBar = null
        updateProgressText = null
        when (updateUi) {
            UpdateUi.AVAILABLE -> {
                banner.addView(body(
                    getString(
                        R.string.update_available_title,
                        offer.version.toString(),
                    ), 16f,
                ))
                val current = UpdateClient.installedVersion(this)
                    ?.first?.toString() ?: ""
                banner.addView(muted(
                    getString(
                        R.string.update_available_body,
                        offer.version.toString(),
                        updateSizeLabel(offer),
                        current,
                    ), 13f,
                ).apply { setPadding(0, dp(6), 0, 0) })
                val summary = offer.notes.trim()
                if (summary.isNotEmpty()) {
                    banner.addView(muted(
                        if (summary.length > 280) {
                            summary.take(280).trimEnd() + "…"
                        } else {
                            summary
                        }, 13f,
                    ).apply {
                        setPadding(0, dp(6), 0, 0)
                        textDirection =
                            View.TEXT_DIRECTION_FIRST_STRONG
                    })
                }
                banner.addView(pillButton(
                    getString(R.string.update_action_update),
                    filled = true,
                ) { startUpdateDownload() })
                banner.addView(updateSecondaryRow(offer))
            }
            UpdateUi.DOWNLOADING, UpdateUi.VERIFYING -> {
                banner.addView(body(
                    getString(
                        R.string.update_available_title,
                        offer.version.toString(),
                    ), 16f,
                ))
                val verifying = updateUi == UpdateUi.VERIFYING
                updateProgressText = muted(
                    if (verifying) {
                        getString(R.string.update_verifying)
                    } else {
                        getString(
                            R.string.update_downloading, updateProgress,
                        )
                    }, 13f,
                ).apply { setPadding(0, dp(6), 0, 0) }
                banner.addView(updateProgressText)
                updateProgressBar = ProgressBar(
                    this, null,
                    android.R.attr.progressBarStyleHorizontal,
                ).apply {
                    max = 100
                    isIndeterminate = verifying
                    if (!verifying) progress = updateProgress
                    layoutParams = LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, dp(6),
                    ).apply { topMargin = dp(10) }
                    contentDescription = getString(
                        R.string.update_available_title,
                        offer.version.toString(),
                    )
                }
                banner.addView(updateProgressBar)
                if (!verifying) {
                    banner.addView(pillButton(
                        getString(R.string.action_cancel_download),
                        filled = false,
                    ) { updateCancelled.set(true) })
                }
            }
            UpdateUi.READY -> {
                banner.addView(body(
                    getString(
                        R.string.update_ready_title,
                        offer.version.toString(),
                    ), 16f,
                ))
                banner.addView(muted(
                    getString(R.string.update_ready_body), 13f,
                ).apply { setPadding(0, dp(6), 0, 0) })
                banner.addView(pillButton(
                    getString(R.string.update_action_install),
                    filled = true,
                ) { installReadyUpdate() })
                banner.addView(updateSecondaryRow(offer))
            }
            UpdateUi.ERROR -> {
                banner.addView(body(
                    getString(
                        R.string.update_available_title,
                        offer.version.toString(),
                    ), 16f,
                ))
                banner.addView(muted(
                    getString(updateErrorRes), 13f,
                ).apply { setPadding(0, dp(6), 0, 0) })
                banner.addView(pillButton(
                    getString(R.string.update_action_update),
                    filled = true,
                ) { startUpdateDownload() })
                banner.addView(pillButton(
                    getString(R.string.update_dismiss), filled = false,
                ) {
                    updateUi = UpdateUi.AVAILABLE
                    refreshUpdateBanner()
                })
            }
            UpdateUi.NONE -> Unit
        }
        return banner
    }

    /** Later / Skip / Release-notes row under the primary action. */
    private fun updateSecondaryRow(offer: UpdateOffer): LinearLayout {
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(8) }
        }
        fun secondary(text: String, onClick: () -> Unit): Button =
            Button(this).apply {
                this.text = text
                textSize = 14f
                minHeight = dp(48)
                minimumHeight = dp(48)
                layoutParams = LinearLayout.LayoutParams(
                    0, dp(48), 1f,
                ).apply { marginStart = dp(2); marginEnd = dp(2) }
                AvaTheme.stylePillButton(this, filled = false)
                setOnClickListener { onClick() }
            }
        row.addView(secondary(getString(R.string.update_action_later)) {
            UpdatePrefs.setSnooze(
                this, offer.version,
                System.currentTimeMillis() + UPDATE_SNOOZE_MS,
            )
            updateUi = UpdateUi.NONE
            updateOffer = null
            refreshUpdateBanner()
        })
        row.addView(secondary(getString(R.string.update_action_skip)) {
            UpdatePrefs.setSkippedVersion(this, offer.version)
            val file = UpdateClient.apkFile(this, offer)
            thread(name = "avatype-update-clean") { file.delete() }
            updateUi = UpdateUi.NONE
            updateOffer = null
            refreshUpdateBanner()
        })
        if (offer.notesUrl != null) {
            row.addView(secondary(
                getString(R.string.update_release_notes),
            ) { openUpdateNotes(offer) })
        }
        return row
    }

    private fun openUpdateNotes(offer: UpdateOffer) {
        val url = offer.notesUrl ?: return
        if (!UpdateMetadataParser.isHttpsUrl(url)) return
        try {
            startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (e: Exception) {
            setStatus(getString(R.string.update_check_failed))
        }
    }

    private fun updateSizeLabel(offer: UpdateOffer): String {
        val bytes = offer.artifact.sizeBytes ?: 0L
        return String.format(Locale.US, "%.1f MB", bytes / 1_000_000.0)
    }

    private fun showInstallPermissionDialog() {
        AlertDialog.Builder(this)
            .setTitle(R.string.update_permission_title)
            .setMessage(R.string.update_permission_body)
            .setPositiveButton(
                R.string.update_permission_open_settings,
            ) { _, _ ->
                UpdateClient.openInstallPermissionSettings(this)
            }
            .setNegativeButton(R.string.mic_cancel, null)
            .show()
    }

    private fun startUpdateDownload() {
        val offer = updateOffer ?: return
        if (updateUi == UpdateUi.DOWNLOADING ||
            updateUi == UpdateUi.VERIFYING
        ) {
            return
        }
        if (!UpdateClient.canRequestInstalls(this)) {
            // Honest permission flow before any bytes move: explain,
            // send the user to the system grant screen, keep the
            // banner so one more tap continues after they return.
            showInstallPermissionDialog()
            return
        }
        updateCancelled.set(false)
        updateProgress = 0
        updateUi = UpdateUi.DOWNLOADING
        refreshUpdateBanner()
        thread(name = "avatype-update-download") {
            val file = UpdateClient.apkFile(this, offer)
            // A previously verified download of this exact version
            // (permission detour, snooze) is reused after a full
            // re-verification, never trusted as-is.
            val reused = file.isFile &&
                UpdateClient.verifyDownloadedFile(this, offer, file)
            val result = if (reused) {
                UpdateClient.DownloadResult.OK
            } else {
                if (file.isFile) file.delete()
                UpdateClient.downloadApk(
                    offer, file, updateCancelled,
                ) { percent ->
                    uiHandler.post {
                        updateProgress = percent
                        updateProgressBar?.progress = percent
                        updateProgressText?.text = getString(
                            R.string.update_downloading, percent,
                        )
                    }
                }
            }
            var verified = false
            if (result == UpdateClient.DownloadResult.OK &&
                !updateCancelled.get()
            ) {
                uiHandler.post {
                    if (updateOffer == offer) {
                        updateUi = UpdateUi.VERIFYING
                        refreshUpdateBanner()
                    }
                }
                verified = UpdateClient.verifyApk(this, offer, file)
                if (!verified) file.delete()
            }
            uiHandler.post {
                if (updateOffer != offer) return@post
                when {
                    updateCancelled.get() ||
                        result ==
                        UpdateClient.DownloadResult.CANCELLED -> {
                        updateUi = UpdateUi.AVAILABLE
                        refreshUpdateBanner()
                    }
                    result != UpdateClient.DownloadResult.OK -> {
                        updateErrorRes = R.string.update_error_download
                        updateUi = UpdateUi.ERROR
                        refreshUpdateBanner()
                    }
                    !verified -> {
                        updateErrorRes = R.string.update_error_verify
                        updateUi = UpdateUi.ERROR
                        refreshUpdateBanner()
                    }
                    else -> {
                        updateUi = UpdateUi.READY
                        refreshUpdateBanner()
                        // Continue straight to Android's prompt, as
                        // tapped — unless dictation is running or
                        // the app is backgrounded, in which case
                        // the Ready banner's Install button waits.
                        if (updateForeground &&
                            !recorder.isRecording &&
                            !finishingRecording
                        ) {
                            installReadyUpdate()
                        }
                    }
                }
            }
        }
    }

    private fun installReadyUpdate() {
        if (updateInstallInFlight) return
        val offer = updateOffer ?: return
        val file = UpdateClient.apkFile(this, offer)
        if (!file.isFile) {
            updateUi = UpdateUi.AVAILABLE
            startUpdateDownload()
            return
        }
        if (!UpdateClient.canRequestInstalls(this)) {
            showInstallPermissionDialog()
            return
        }
        // Session copy is disk I/O; keep it off the UI thread.
        // The banner stays Ready; the in-flight guard stops a
        // second tap from opening a second session.
        updateInstallInFlight = true
        thread(name = "avatype-update-install") {
            val committed = UpdateClient.install(this, file)
            uiHandler.post {
                updateInstallInFlight = false
                if (updateOffer != offer) return@post
                if (committed) {
                    // Android's own update/cancel prompt owns the
                    // flow now; the receiver reports the outcome.
                    updateUi = UpdateUi.NONE
                    updateOffer = null
                    refreshUpdateBanner()
                } else {
                    updateErrorRes = R.string.update_error_install
                    updateUi = UpdateUi.ERROR
                    refreshUpdateBanner()
                }
            }
        }
    }

    /** Settings card: opt-out switch, manual check, honest status. */
    private fun updateSettingsCard(): LinearLayout {
        val card = card()
        card.addView(body(getString(R.string.update_settings_title), 16f))
        if (!UpdateClient.isReleasePackage(this)) {
            card.addView(muted(
                getString(R.string.update_debug_note), 13f,
            ).apply { setPadding(0, dp(6), 0, 0) })
            return card
        }
        card.addView(settingsSwitch(
            R.string.update_auto_check,
            UpdatePrefs.enabled(this),
        ) { UpdatePrefs.setEnabled(this, it) })
        card.addView(muted(
            getString(R.string.update_auto_check_note), 13f,
        ))
        card.addView(pillButton(
            getString(
                if (updateChecking) {
                    R.string.update_checking
                } else {
                    R.string.update_check_now
                },
            ),
            filled = false,
        ) { runUpdateCheck(manual = true) }.apply {
            isEnabled = !updateChecking
        })
        val status = updateCheckStatus ?: run {
            val last = UpdatePrefs.lastCheckMs(this)
            if (last <= 0L) {
                getString(R.string.update_never_checked)
            } else {
                val format = DateFormat.getDateTimeInstance(
                    DateFormat.SHORT, DateFormat.SHORT,
                    Locale.forLanguageTag(
                        AppPrefs.resolveUiLanguage(this).language,
                    ),
                )
                getString(
                    R.string.update_last_checked,
                    format.format(Date(last)),
                )
            }
        }
        card.addView(muted(status, 13f)
            .apply { setPadding(0, dp(6), 0, 0) })
        return card
    }

    companion object {
        private const val INSERTED_VISIBLE_MS = 1200L
        private const val ELAPSED_TICK_MS = 500L
        private const val REQUEST_RECORD_AUDIO = 1
        private const val REQUEST_IMPORT_THEME = 2
        private const val REQUEST_EXPORT_THEME = 3
        private const val REQUEST_IMPORT_BACKUP = 4
        private const val REQUEST_EXPORT_BACKUP = 5
    }
}
