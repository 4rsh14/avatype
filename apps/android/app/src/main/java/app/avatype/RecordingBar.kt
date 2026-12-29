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
import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.sqrt

/**
 * Animated recording bar shown in the app and in the IME while
 * dictating: pulsing dot, level bars reacting to the microphone,
 * elapsed timer, and recording / transcribing / inserted states.
 * It is an ordinary in-window view — no overlay permission
 * (SYSTEM_ALERT_WINDOW) is used or needed. Hidden when idle.
 *
 * Reduced motion: when the system animator duration scale is 0 the
 * dot does not pulse and the bars stay at a fixed height; only the
 * timer (information, not motion) keeps updating.
 *
 * All methods must be called on the UI thread.
 */
class RecordingBar(context: Context) : LinearLayout(context) {

    enum class State { RECORDING, TRANSCRIBING, INSERTED }

    private val reducedMotion: Boolean = runCatching {
        Settings.Global.getFloat(
            context.contentResolver,
            Settings.Global.ANIMATOR_DURATION_SCALE,
            1f,
        ) == 0f
    }.getOrDefault(false)

    private val dot = View(context).apply {
        background = GradientDrawable().apply {
            shape = GradientDrawable.OVAL
            setColor(AvaTheme.recording)
        }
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

    private val timer = TextView(context).apply {
        textSize = 15f
        typeface = Typeface.MONOSPACE
        setTextColor(AvaTheme.muted)
        text = "00:00"
    }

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
        orientation = HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        background = AvaTheme.card(context, radiusDp = 20)
        setPadding(context.dp(16), context.dp(10), context.dp(16), context.dp(10))
        visibility = View.GONE
        addView(dot)
        addView(bars)
        addView(label)
        addView(timer)
    }

    /** Show the bar in the recording state and (re)start the timer. */
    fun showRecording() {
        visibility = View.VISIBLE
        label.text = context.getString(R.string.recording_label)
        contentDescription = context.getString(R.string.recording_label)
        startedAtElapsed = SystemClock.elapsedRealtime()
        timer.text = "00:00"
        handler.removeCallbacks(tick)
        handler.post(tick)
        startPulse()
    }

    /** Recording stopped; recognition is finishing. Timer freezes. */
    fun showTranscribing() {
        visibility = View.VISIBLE
        label.text = context.getString(R.string.transcribing_label)
        contentDescription = context.getString(R.string.transcribing_label)
        handler.removeCallbacks(tick)
        stopPulse()
        bars.setLevel(0f)
    }

    /** Final text landed; caller hides the bar after a short delay. */
    fun showInserted(text: String = context.getString(R.string.inserted_label)) {
        visibility = View.VISIBLE
        label.text = text
        contentDescription = context.getString(R.string.inserted_label)
        handler.removeCallbacks(tick)
        stopPulse()
        bars.setLevel(0f)
    }

    /** Hide and stop every animation/timer (stop, cancel, error). */
    fun hideBar() {
        handler.removeCallbacks(tick)
        stopPulse()
        visibility = View.GONE
    }

    /** Feed one microphone RMS level (0..1) from the recorder. */
    fun setLevel(rms: Float) {
        if (visibility != View.VISIBLE) return
        // Speech RMS is small; sqrt lifts quiet speech into view.
        bars.setLevel((sqrt(rms.coerceIn(0f, 1f)) * 1.6f).coerceIn(0f, 1f))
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
