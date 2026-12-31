package app.avatype

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.provider.Settings
import android.text.TextUtils
import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.sqrt

/**
 * Voice-state bar shown in the app and in the IME while dictating
 * (0.5.5 states): listening (pulsing dot, level bars, elapsed
 * timer, speech/silence indicator, live preview), paused,
 * processing, completed, and error — each labelled in text, never
 * by colour alone. It is an ordinary in-window view — no overlay
 * permission (SYSTEM_ALERT_WINDOW) is used or needed. Hidden when
 * idle. Layout is a single column that wraps at any keyboard
 * height/orientation; the preview caps at two lines.
 *
 * Reduced motion: when the system animator duration scale is 0 the
 * dot does not pulse and the bars stay at a fixed height; only the
 * timer and text state (information, not motion) keep updating.
 * No other animation is added: state changes are instant.
 *
 * All methods must be called on the UI thread.
 */
class RecordingBar(context: Context) : LinearLayout(context) {

    /** Current voice UX state; IDLE while hidden. */
    var state: VoiceUxState = VoiceUxState.IDLE
        private set

    private val reducedMotion: Boolean = runCatching {
        Settings.Global.getFloat(
            context.contentResolver,
            Settings.Global.ANIMATOR_DURATION_SCALE,
            1f,
        ) == 0f
    }.getOrDefault(false)

    private val dotDrawable = GradientDrawable().apply {
        shape = GradientDrawable.OVAL
        setColor(AvaTheme.recording)
    }

    private val dot = View(context).apply {
        background = dotDrawable
        layoutParams = LinearLayout.LayoutParams(context.dp(10), context.dp(10)).apply {
            marginEnd = context.dp(10)
        }
    }

    private val bars = LevelBarsView(context, reducedMotion).apply {
        layoutParams = LinearLayout.LayoutParams(context.dp(64), context.dp(24)).apply {
            marginEnd = context.dp(10)
        }
    }

    private val label = TextView(context).apply {
        textSize = 15f
        setTextColor(AvaTheme.text)
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
    }

    /** Speech vs silence while listening; hidden in other states. */
    private val speechLabel = TextView(context).apply {
        textSize = 12f
        setTextColor(AvaTheme.muted)
        layoutParams = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.WRAP_CONTENT,
            LinearLayout.LayoutParams.WRAP_CONTENT,
        ).apply { marginEnd = context.dp(10) }
        visibility = View.GONE
    }

    private val timer = TextView(context).apply {
        textSize = 15f
        typeface = Typeface.MONOSPACE
        setTextColor(AvaTheme.muted)
        text = "00:00"
    }

    /**
     * Live partial preview. In the IME this mirrors the composing
     * text (and becomes the only place new text appears after a
     * user-edit detach); in the app it is the partial transcript.
     */
    private val preview = TextView(context).apply {
        textSize = 15f
        setTextColor(AvaTheme.text)
        maxLines = 2
        ellipsize = TextUtils.TruncateAt.START
        textDirection = View.TEXT_DIRECTION_FIRST_STRONG
        layoutParams = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT,
        ).apply { topMargin = context.dp(6) }
        visibility = View.GONE
    }

    private val speechActivity = SpeechActivity()
    private val handler = Handler(Looper.getMainLooper())
    private var startedAtElapsed = 0L
    private var pulse: android.animation.ValueAnimator? = null

    private val tick = object : Runnable {
        override fun run() {
            val seconds = ((SystemClock.elapsedRealtime() - startedAtElapsed) / 1000)
                .coerceAtLeast(0)
            timer.text = "%02d:%02d".format(seconds / 60, seconds % 60)
            handler.postDelayed(this, 250)
        }
    }

    init {
        orientation = VERTICAL
        background = AvaTheme.card(context, radiusDp = 20)
        setPadding(context.dp(16), context.dp(10), context.dp(16), context.dp(10))
        visibility = View.GONE
        addView(LinearLayout(context).apply {
            orientation = HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            addView(dot)
            addView(bars)
            addView(label)
            addView(speechLabel)
            addView(timer)
        })
        addView(preview)
    }

    /** Show the listening state and (re)start the timer. */
    fun showRecording() {
        state = VoiceUxState.LISTENING
        visibility = View.VISIBLE
        label.text = context.getString(R.string.recording_label)
        contentDescription = context.getString(R.string.recording_label)
        dotDrawable.setColor(AvaTheme.recording)
        speechActivity.reset()
        speechLabel.visibility = View.VISIBLE
        speechLabel.text = context.getString(R.string.voice_silence)
        startedAtElapsed = SystemClock.elapsedRealtime()
        timer.text = "00:00"
        handler.removeCallbacks(tick)
        handler.post(tick)
        startPulse()
    }

    /** Paused: capture held, preview kept, timer keeps the total. */
    fun showPaused() {
        state = VoiceUxState.PAUSED
        visibility = View.VISIBLE
        label.text = context.getString(R.string.recording_paused_label)
        contentDescription = context.getString(R.string.recording_paused_label)
        dotDrawable.setColor(AvaTheme.warning)
        speechLabel.visibility = View.GONE
        handler.removeCallbacks(tick)
        stopPulse()
        bars.setLevel(0f)
    }

    /** Resume from pause without resetting timer or preview. */
    fun showResumed() {
        state = VoiceUxState.LISTENING
        visibility = View.VISIBLE
        label.text = context.getString(R.string.recording_label)
        contentDescription = context.getString(R.string.recording_label)
        dotDrawable.setColor(AvaTheme.recording)
        speechActivity.reset()
        speechLabel.visibility = View.VISIBLE
        speechLabel.text = context.getString(R.string.voice_silence)
        handler.removeCallbacks(tick)
        handler.post(tick)
        startPulse()
    }

    /** Recording stopped; recognition is finishing. Timer freezes. */
    fun showTranscribing() {
        state = VoiceUxState.PROCESSING
        visibility = View.VISIBLE
        label.text = context.getString(R.string.transcribing_label)
        contentDescription = context.getString(R.string.transcribing_label)
        dotDrawable.setColor(AvaTheme.accent)
        speechLabel.visibility = View.GONE
        handler.removeCallbacks(tick)
        stopPulse()
        bars.setLevel(0f)
    }

    /** Final text landed; caller hides the bar after a short delay. */
    fun showInserted(text: String = context.getString(R.string.inserted_label)) {
        state = VoiceUxState.COMPLETED
        visibility = View.VISIBLE
        label.text = text
        contentDescription = context.getString(R.string.inserted_label)
        dotDrawable.setColor(AvaTheme.success)
        speechLabel.visibility = View.GONE
        handler.removeCallbacks(tick)
        stopPulse()
        bars.setLevel(0f)
    }

    /**
     * Error state with a recovery message (what was kept and where).
     * Stays visible until the caller hides it or the next dictation
     * starts — errors are never flashed and hidden silently.
     */
    fun showError(message: String) {
        state = VoiceUxState.ERROR
        visibility = View.VISIBLE
        label.text = message
        contentDescription = message
        dotDrawable.setColor(AvaTheme.error)
        speechLabel.visibility = View.GONE
        handler.removeCallbacks(tick)
        stopPulse()
        bars.setLevel(0f)
    }

    /** Update the live preview; empty text hides the preview row. */
    fun setPreview(text: String) {
        if (text.isEmpty()) {
            preview.visibility = View.GONE
            preview.text = ""
        } else {
            preview.text = text
            preview.visibility = View.VISIBLE
        }
    }

    /** Hide and stop every animation/timer (idle, cancel). */
    fun hideBar() {
        state = VoiceUxState.IDLE
        handler.removeCallbacks(tick)
        stopPulse()
        speechActivity.reset()
        setPreview("")
        visibility = View.GONE
    }

    /** Feed one microphone RMS level (0..1) from the recorder. */
    fun setLevel(rms: Float) {
        if (visibility != View.VISIBLE) return
        // Speech RMS is small; sqrt lifts quiet speech into view.
        bars.setLevel((sqrt(rms.coerceIn(0f, 1f)) * 1.6f).coerceIn(0f, 1f))
        if (state == VoiceUxState.LISTENING &&
            speechActivity.update(rms, SystemClock.elapsedRealtime())
        ) {
            speechLabel.text = context.getString(
                if (speechActivity.isSpeaking) {
                    R.string.voice_speaking
                } else {
                    R.string.voice_silence
                },
            )
        }
    }

    private fun startPulse() {
        stopPulse()
        if (reducedMotion) return
        pulse = android.animation.ValueAnimator.ofFloat(1f, 0.25f).apply {
            duration = 650
            repeatMode = android.animation.ValueAnimator.REVERSE
            repeatCount = android.animation.ValueAnimator.INFINITE
            addUpdateListener { dot.alpha = it.animatedValue as Float }
            start()
        }
    }

    private fun stopPulse() {
        pulse?.cancel()
        pulse = null
        dot.alpha = 1f
    }

    override fun onDetachedFromWindow() {
        handler.removeCallbacks(tick)
        stopPulse()
        super.onDetachedFromWindow()
    }

    /** Five mint voiceprint bars showing recent microphone levels. */
    private class LevelBarsView(
        context: Context,
        private val reducedMotion: Boolean,
    ) : View(context) {
        private val levels = FloatArray(BAR_COUNT) { MIN_FRACTION }
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = AvaTheme.recording
            style = Paint.Style.FILL
        }
        private val rect = RectF()

        fun setLevel(level: Float) {
            if (reducedMotion) return
            System.arraycopy(levels, 1, levels, 0, BAR_COUNT - 1)
            levels[BAR_COUNT - 1] = level.coerceIn(MIN_FRACTION, 1f)
            invalidate()
        }

        override fun onDraw(canvas: Canvas) {
            super.onDraw(canvas)
            val barWidth = context.dp(4).toFloat()
            val gap = context.dp(3).toFloat()
            val totalWidth = BAR_COUNT * barWidth + (BAR_COUNT - 1) * gap
            var x = (width - totalWidth) / 2f
            val centerY = height / 2f
            for (i in 0 until BAR_COUNT) {
                val fraction = if (reducedMotion) 0.4f else levels[i]
                val halfHeight = (height * fraction / 2f).coerceAtLeast(barWidth / 2f)
                rect.set(x, centerY - halfHeight, x + barWidth, centerY + halfHeight)
                paint.alpha = 140 + (115 * fraction).toInt().coerceIn(0, 115)
                canvas.drawRoundRect(rect, barWidth / 2f, barWidth / 2f, paint)
                x += barWidth + gap
            }
        }

        companion object {
            private const val BAR_COUNT = 5
            private const val MIN_FRACTION = 0.12f
        }
    }
}
