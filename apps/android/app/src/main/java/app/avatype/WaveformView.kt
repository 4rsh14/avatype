package app.avatype

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.view.View

/**
 * The AvaType voiceprint motif: a row of rounded waveform bars.
 * Decorative brand element on Home/onboarding and the visual
 * language of the recording bar — drawn, not an image asset, so
 * it costs no APK size and follows the theme tokens. Accent bars
 * with a mint peak in the middle (mint stays sparing: recording
 * state and this peak). Not important for accessibility.
 */
class WaveformView(context: Context) : View(context) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
    }
    private val rect = RectF()

    init {
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val barWidth = context.dp(4).toFloat()
        val gap = context.dp(3).toFloat()
        val count = HEIGHTS.size
        val totalWidth = count * barWidth + (count - 1) * gap
        var x = (width - totalWidth) / 2f
        val centerY = height / 2f
        val peak = count / 2
        for (i in 0 until count) {
            val fraction = HEIGHTS[i]
            val half = (height * fraction / 2f).coerceAtLeast(barWidth / 2f)
            rect.set(x, centerY - half, x + barWidth, centerY + half)
            paint.color = if (i == peak) AvaTheme.recording else AvaTheme.accent
            paint.alpha = 110 + (145 * fraction).toInt().coerceIn(0, 145)
            canvas.drawRoundRect(rect, barWidth / 2f, barWidth / 2f, paint)
            x += barWidth + gap
        }
    }

    companion object {
        /** Fixed voiceprint silhouette, tallest at the centre. */
        private val HEIGHTS = floatArrayOf(
            0.22f, 0.34f, 0.28f, 0.46f, 0.38f, 0.62f, 0.5f, 0.78f,
            0.64f, 0.9f, 1f, 0.82f, 0.58f, 0.72f, 0.44f, 0.56f,
            0.36f, 0.48f, 0.3f, 0.4f, 0.24f,
        )
    }
}
