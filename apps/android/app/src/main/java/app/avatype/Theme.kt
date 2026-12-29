package app.avatype

import android.content.Context
import android.content.res.ColorStateList
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.StateListDrawable
import android.widget.Button

/** Density-independent pixels for this context. */
fun Context.dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

/**
 * AvaType 0.4.0 design tokens, shared with desktop/iOS.
 *
 * Dark is the default theme: background `#101117`, surface
 * `#191A24`, accent `#A78BFA`, and recording mint `#5EEAD4` used
 * sparingly (recording state and the voiceprint waveform only).
 * Light: background `#F8F7FB`, accent `#7657C8`. Corner radii are
 * 16–20dp for cards; pills stay fully rounded. Type is the system
 * font (Vazirmatn where the platform provides it, native
 * otherwise) — no bundled font, keeping the app small.
 *
 * The dark values also live in res/values/colors.xml for the
 * AppCompat window theme; the in-app preference (dark default /
 * light / system) decides the palette via [AvaTheme.apply].
 * Keep colors.xml in sync with [DARK].
 */
object AvaTheme {
    class Palette(
        val background: Int,
        val surface: Int,
        val border: Int,
        val text: Int,
        val muted: Int,
        val accent: Int,
        val onAccent: Int,
        val recording: Int,
        val error: Int,
    )

    val DARK = Palette(
        background = 0xFF101117.toInt(),
        surface = 0xFF191A24.toInt(),
        border = 0xFF2A2B3A.toInt(),
        text = 0xFFF2F0FA.toInt(),
        muted = 0xFFA7A3BC.toInt(),
        accent = 0xFFA78BFA.toInt(),
        onAccent = 0xFF1B1430.toInt(),
        recording = 0xFF5EEAD4.toInt(),
        error = 0xFFF87171.toInt(),
    )

    val LIGHT = Palette(
        background = 0xFFF8F7FB.toInt(),
        surface = 0xFFFFFFFF.toInt(),
        border = 0xFFE2DEF0.toInt(),
        text = 0xFF1B1A24.toInt(),
        muted = 0xFF5C5A6E.toInt(),
        accent = 0xFF7657C8.toInt(),
        onAccent = 0xFFFFFFFF.toInt(),
        // Mint darkened for contrast on light surfaces; still the
        // recording colour, never a general accent.
        recording = 0xFF0D9488.toInt(),
        error = 0xFFB3261E.toInt(),
    )

    @Volatile
    private var palette: Palette = DARK

    /** Resolve and install the palette for [context]'s preference. */
    fun apply(context: Context): Palette {
        palette = if (AppPrefs.isDark(context)) DARK else LIGHT
        return palette
    }

    val background: Int get() = palette.background
    val surface: Int get() = palette.surface

    /** Back-compat name for [surface]. */
    val panel: Int get() = palette.surface
    val border: Int get() = palette.border
    val text: Int get() = palette.text
    val muted: Int get() = palette.muted
    val accent: Int get() = palette.accent
    val onAccent: Int get() = palette.onAccent
    val recording: Int get() = palette.recording
    val error: Int get() = palette.error

    /** Rounded card background: surface fill, hairline border. */
    fun card(
        context: Context,
        radiusDp: Int = 18,
        fill: Int = surface,
        stroke: Int = border,
        strokeDp: Int = 1,
    ): GradientDrawable = GradientDrawable().apply {
        shape = GradientDrawable.RECTANGLE
        cornerRadius = context.dp(radiusDp).toFloat()
        setColor(fill)
        if (strokeDp > 0) setStroke(context.dp(strokeDp), stroke)
    }

    /** Pill background: accent-filled, or surface with an outline. */
    fun pill(
        context: Context,
        filled: Boolean,
        outline: Int = accent,
        fillColor: Int = accent,
    ): GradientDrawable = GradientDrawable().apply {
        shape = GradientDrawable.RECTANGLE
        cornerRadius = context.dp(28).toFloat()
        if (filled) {
            setColor(fillColor)
        } else {
            setColor(surface)
            setStroke(context.dp(1), outline)
        }
    }

    /**
     * Style a button as a theme pill. Filled pills are accent with
     * [onAccent] text (pass [fillColor] = recording mint for the
     * recording state); unfilled pills are surface with a border
     * and primary text (pass [outline] = accent for a selected
     * state). Touch targets are the caller's job: every button in
     * the app/IME is at least 44dp tall.
     */
    fun stylePillButton(
        button: Button,
        filled: Boolean,
        outline: Int = border,
        fillColor: Int = accent,
    ) {
        button.isAllCaps = false
        button.stateListAnimator = null
        button.elevation = 0f
        // Disabled pills fall back to a surface with the same
        // outline, so a disabled mic never looks tappable while a
        // selected (disabled) language pill keeps its accent outline.
        button.background = StateListDrawable().apply {
            addState(
                intArrayOf(-android.R.attr.state_enabled),
                pill(button.context, filled = false, outline = outline),
            )
            addState(
                intArrayOf(),
                pill(button.context, filled, outline, fillColor),
            )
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
