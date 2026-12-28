package app.avatype

import android.content.Context
import android.content.res.ColorStateList
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.StateListDrawable
import android.widget.Button

/** Density-independent pixels for this context. */
fun Context.dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

/**
 * AvaType visual theme, matching the project site: deep blue-black
 * background, raised panels with hairline borders, near-white text,
 * and a turquoise accent. Dark always (the site theme), independent
 * of the system DayNight setting. The same values live in
 * res/values/colors.xml for the AppCompat theme; keep both in sync.
 */
object AvaTheme {
    /** Page background, #0e1217. */
    val background: Int = 0xFF0E1217.toInt()

    /** Card / panel surface, #151a21. */
    val panel: Int = 0xFF151A21.toInt()

    /** Hairline card and button borders, #303947. */
    val border: Int = 0xFF303947.toInt()

    /** Primary text, #ecf1f7. */
    val text: Int = 0xFFECF1F7.toInt()

    /** Secondary text; still high-contrast on [background]/[panel]. */
    val muted: Int = 0xFF9FB0C0.toInt()

    /** Turquoise accent, #42ddf4. */
    val accent: Int = 0xFF42DDF4.toInt()

    /** Dark text on a filled turquoise pill. */
    val onAccent: Int = background

    /** Recording dot only; semantic, not part of the site palette. */
    val recording: Int = 0xFFFF5A5A.toInt()

    /** Rounded card background: panel fill, hairline border. */
    fun card(
        context: Context,
        radiusDp: Int = 16,
        fill: Int = panel,
        stroke: Int = border,
        strokeDp: Int = 1,
    ): GradientDrawable = GradientDrawable().apply {
        shape = GradientDrawable.RECTANGLE
        cornerRadius = context.dp(radiusDp).toFloat()
        setColor(fill)
        if (strokeDp > 0) setStroke(context.dp(strokeDp), stroke)
    }

    /** Pill background: turquoise-filled, or panel with accent outline. */
    fun pill(context: Context, filled: Boolean, outline: Int = accent): GradientDrawable =
        GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = context.dp(28).toFloat()
            if (filled) {
                setColor(accent)
            } else {
                setColor(panel)
                setStroke(context.dp(1), outline)
            }
        }

    /**
     * Style a button as a theme pill. Filled pills are turquoise with
     * dark text; unfilled pills are panel with a border and light
     * text (pass [outline] = accent for a selected state).
     */
    fun stylePillButton(button: Button, filled: Boolean, outline: Int = border) {
        button.isAllCaps = false
        button.stateListAnimator = null
        button.elevation = 0f
        // Disabled pills fall back to a panel with the same outline,
        // so a disabled mic never looks tappable while a selected
        // (disabled) language pill keeps its turquoise outline.
        button.background = StateListDrawable().apply {
            addState(
                intArrayOf(-android.R.attr.state_enabled),
                pill(button.context, filled = false, outline = outline),
            )
            addState(intArrayOf(), pill(button.context, filled, outline))
        }
        val enabledColor = when {
            filled -> onAccent
            outline == accent -> accent
            else -> text
        }
        button.setTextColor(
            ColorStateList(
                arrayOf(
                    intArrayOf(-android.R.attr.state_enabled),
                    intArrayOf(),
                ),
                intArrayOf(
                    if (outline == accent) accent else muted,
                    enabledColor,
                ),
            ),
        )
    }
}
