package app.avatype

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity

/**
 * Android share target for plain text (ACTION_SEND text/plain).
 *
 * Meaningful scope only: the shared text is previewed, and on
 * explicit confirmation saved to AvaType History on this phone,
 * where it can be copied or re-shared. Android stays media-free
 * in 0.4.0 — there is no subtitle/translation conversion here
 * (that workflow is desktop/core), no PDF/OCR handling, and
 * nothing is uploaded. Discarding saves nothing.
 */
class ShareActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        AvaTheme.apply(this)
        val shared = extractSharedText(intent)
        val resolution = AppPrefs.resolveUiLanguage(this)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(20), dp(16), dp(24))
            setBackgroundColor(AvaTheme.background)
            layoutDirection = if (resolution.isRtl) {
                View.LAYOUT_DIRECTION_RTL
            } else {
                View.LAYOUT_DIRECTION_LTR
            }
        }
        root.addView(WaveformView(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(36),
            )
        })
        root.addView(TextView(this).apply {
            text = getString(R.string.share_title)
            textSize = 24f
            setTextColor(AvaTheme.text)
            setPadding(0, dp(10), 0, 0)
        })
        val status = TextView(this).apply {
            textSize = 14f
            setTextColor(AvaTheme.muted)
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
            setPadding(0, dp(8), 0, 0)
        }

        if (shared.isNullOrBlank()) {
            root.addView(TextView(this).apply {
                text = getString(R.string.share_empty)
                textSize = 16f
                setTextColor(AvaTheme.text)
                setPadding(0, dp(14), 0, 0)
            })
            root.addView(actionButton(getString(R.string.share_discard), true) {
                finish()
            })
            setContentView(edgeToEdgeScroll(root))
            return
        }

        val text = shared.trim()
        root.addView(TextView(this).apply {
            this.text = getString(R.string.share_note)
            textSize = 14f
            setTextColor(AvaTheme.muted)
            setLineSpacing(0f, 1.25f)
            setPadding(0, dp(8), 0, 0)
        })
        root.addView(TextView(this).apply {
            this.text = resources.getQuantityString(
                R.plurals.share_chars, text.length, text.length,
            )
            textSize = 12f
            setTextColor(AvaTheme.muted)
            setPadding(0, dp(8), 0, 0)
        })
        // Preview: first-strong direction so mixed fa/en/ar text
        // renders in its own direction inside the card.
        root.addView(TextView(this).apply {
            this.text = text
            textSize = 17f
            setTextColor(AvaTheme.text)
            textDirection = View.TEXT_DIRECTION_FIRST_STRONG
            setLineSpacing(0f, 1.3f)
            background = AvaTheme.card(this@ShareActivity)
            setPadding(dp(16), dp(14), dp(16), dp(14))
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply { topMargin = dp(12) }
        })
        root.addView(status)
        if (!HistoryStore.keepHistory(this)) {
            status.text = getString(R.string.share_history_off)
        }
        root.addView(actionButton(getString(R.string.share_save), true) {
            val saved = HistoryStore.add(
                this,
                HistoryEntry(
                    text = text,
                    language = null,
                    timestampMillis = System.currentTimeMillis(),
                    source = HistorySource.SHARED,
                ),
            )
            if (saved) {
                status.text = getString(R.string.share_saved)
                status.setTextColor(AvaTheme.recording)
                // Brief confirmation, then back to the sending app.
                status.postDelayed({ finish() }, SAVED_VISIBLE_MS)
            } else {
                status.text = getString(R.string.share_history_off)
            }
        })
        root.addView(actionButton(getString(R.string.action_copy), false) {
            val clipboard = getSystemService(Context.CLIPBOARD_SERVICE)
                as ClipboardManager
            clipboard.setPrimaryClip(ClipData.newPlainText("AvaType", text))
            status.text = getString(R.string.copied)
        })
        root.addView(actionButton(getString(R.string.share_discard), false) {
            finish()
        })
        setContentView(edgeToEdgeScroll(root))
    }

    /** Scroll container padded by the system-bar insets. */
    private fun edgeToEdgeScroll(root: View): ScrollView =
        ScrollView(this).apply {
            setBackgroundColor(AvaTheme.background)
            // clipToPadding stays true: the inset padding is on this
            // non-scrolling viewport, so scrolled content is clipped
            // below the status bar instead of passing under its icons.
            addView(root)
            applySystemBarInsets()
        }

    private fun actionButton(
        label: String,
        filled: Boolean,
        onClick: () -> Unit,
    ): Button = Button(this).apply {
        text = label
        textSize = 16f
        minHeight = dp(52)
        minimumHeight = dp(52)
        gravity = Gravity.CENTER
        layoutParams = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, dp(52),
        ).apply { topMargin = dp(12) }
        AvaTheme.stylePillButton(this, filled = filled)
        setOnClickListener { onClick() }
    }

    private fun extractSharedText(intent: Intent?): String? {
        if (intent?.action != Intent.ACTION_SEND) return null
        if (intent.type != "text/plain") return null
        val body = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)
            ?.toString()
        val subject = intent.getStringExtra(Intent.EXTRA_SUBJECT)
        return when {
            !body.isNullOrBlank() && !subject.isNullOrBlank() &&
                !body.contains(subject) -> "$subject\n\n$body"
            !body.isNullOrBlank() -> body
            else -> subject
        }
    }

    companion object {
        private const val SAVED_VISIBLE_MS = 900L
    }
}
