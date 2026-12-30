package app.avatype

import android.content.Context
import android.content.res.ColorStateList
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.graphics.drawable.StateListDrawable
import android.os.Build
import android.widget.Button

/** Density-independent pixels for this context. */
fun Context.dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

/**
 * A vector-drawable icon tinted with a theme colour, sized
 * for use as a button compound drawable. Icons are drawn
 * black in res/drawable/ic_kb_*.xml and never shown untinted.
 */
fun Context.tintedIcon(
    resId: Int,
    color: Int,
    sizeDp: Int = 24,
): android.graphics.drawable.Drawable? =
    getDrawable(resId)?.mutate()?.apply {
        setTint(color)
        val size = dp(sizeDp)
        setBounds(0, 0, size, size)
    }

/**
 * AvaType design tokens (0.5.1 keyboard pass).
 *
 * Dark is the default theme: near-black background `#0B0C10`,
 * surface `#171922`, accent `#A78BFA`, and recording mint
 * `#5EEAD4` used sparingly (recording state and the voiceprint
 * waveform only). Light: background `#F6F5FA`, accent `#7657C8`.
 * Corner radii are 16–20dp for cards, 7dp for keyboard keys,
 * pills fully rounded. Type is the system font — no bundled
 * font, keeping the app small.
 *
 * On Android 12+ (API 31) the palette is derived from the
 * Material You dynamic-color resources
 * (`android.R.color.system_*`) so the app and keyboard follow
 * the user's wallpaper palette; below API 31, and for the
 * recording/error brand colours, the static [DARK]/[LIGHT]
 * fallbacks below are used. No Material library is bundled for
 * this — the framework resources are enough and cost no APK
 * size. Dynamic mapping (dark / light):
 *
 * - background: neutral1_1000 / neutral1_50
 * - surface: neutral1_900 / neutral1_10
 * - border: neutral2_700 / neutral2_100
 * - text: neutral1_100 / neutral1_900
 * - muted: neutral2_200 / neutral2_700
 * - accent: accent1_200 / accent1_600
 * - onAccent: accent1_800 / accent1_0
 * - accentContainer: accent1_700 / accent1_100
 * - onAccentContainer: accent1_100 / accent1_900
 * - keyBackground (keyboard tray): neutral1_900 / neutral2_100
 * - keySurface (letter keys): neutral1_800 / neutral1_10
 * - keyPressed: neutral1_700 / neutral1_100
 * - functionKeySurface: neutral2_900 / neutral2_200
 * - functionKeyPressed: neutral2_700 / neutral2_300
 * - keyText: neutral1_100 / neutral1_900
 * - functionKeyText: neutral2_100 / neutral2_800
 *
 * The static dark values also live in res/values/colors.xml for
 * the AppCompat window theme; the in-app preference (dark
 * default / light / system) decides dark vs light via
 * [AvaTheme.apply]. Keep colors.xml in sync with [DARK].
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
        val accentContainer: Int,
        val onAccentContainer: Int,
        /** Keyboard tray behind the keys. */
        val keyBackground: Int,
        /** Letter/number key fill. */
        val keySurface: Int,
        val keyPressed: Int,
        /** Shift/backspace/enter/123/globe key fill. */
        val functionKeySurface: Int,
        val functionKeyPressed: Int,
        val keyText: Int,
        val functionKeyText: Int,
    )

    val DARK = Palette(
        background = 0xFF0B0C10.toInt(),
        surface = 0xFF171922.toInt(),
        border = 0xFF2C2E3D.toInt(),
        text = 0xFFF4F2FA.toInt(),
        muted = 0xFFB0ABC2.toInt(),
        accent = 0xFFA78BFA.toInt(),
        onAccent = 0xFF1B1430.toInt(),
        recording = 0xFF5EEAD4.toInt(),
        error = 0xFFF87171.toInt(),
        accentContainer = 0xFF3B2E63.toInt(),
        onAccentContainer = 0xFFE6DEFF.toInt(),
        keyBackground = 0xFF101117.toInt(),
        keySurface = 0xFF262838.toInt(),
        keyPressed = 0xFF3A3C52.toInt(),
        functionKeySurface = 0xFF17181F.toInt(),
        functionKeyPressed = 0xFF2A2B3A.toInt(),
        keyText = 0xFFF4F2FA.toInt(),
        functionKeyText = 0xFFD8D3E8.toInt(),
    )

    val LIGHT = Palette(
        background = 0xFFF6F5FA.toInt(),
        surface = 0xFFFFFFFF.toInt(),
        border = 0xFFE0DCEC.toInt(),
        text = 0xFF1B1A24.toInt(),
        muted = 0xFF5C5A6E.toInt(),
        accent = 0xFF7657C8.toInt(),
        onAccent = 0xFFFFFFFF.toInt(),
        // Mint darkened for contrast on light surfaces; still the
        // recording colour, never a general accent.
        recording = 0xFF0D9488.toInt(),
        error = 0xFFB3261E.toInt(),
        accentContainer = 0xFFE3DBFA.toInt(),
        onAccentContainer = 0xFF3A2A6B.toInt(),
        keyBackground = 0xFFECEAF3.toInt(),
        keySurface = 0xFFFFFFFF.toInt(),
        keyPressed = 0xFFDDD9EC.toInt(),
        functionKeySurface = 0xFFD8D4E6.toInt(),
        functionKeyPressed = 0xFFC6C0DC.toInt(),
        keyText = 0xFF1B1A24.toInt(),
        functionKeyText = 0xFF3E3B52.toInt(),
    )

    @Volatile
    private var palette: Palette = DARK

    /** Resolve and install the palette for [context]'s preference. */
    fun apply(context: Context): Palette {
        val dark = AppPrefs.isDark(context)
        palette = dynamicPalette(context, dark)
            ?: if (dark) DARK else LIGHT
        return palette
    }

    /**
     * Material You palette from framework dynamic-color
     * resources, or null below Android 12. The `system_*`
     * colour ids only exist on API 31+, so every read is behind
     * the version check; recording/error stay brand colours.
     */
    private fun dynamicPalette(context: Context, dark: Boolean): Palette? {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return null
        fun c(resId: Int): Int = context.getColor(resId)
        val base = if (dark) DARK else LIGHT
        return if (dark) {
            Palette(
                background = c(android.R.color.system_neutral1_1000),
                surface = c(android.R.color.system_neutral1_900),
                border = c(android.R.color.system_neutral2_700),
                text = c(android.R.color.system_neutral1_100),
                muted = c(android.R.color.system_neutral2_200),
                accent = c(android.R.color.system_accent1_200),
                onAccent = c(android.R.color.system_accent1_800),
                recording = base.recording,
                error = base.error,
                accentContainer = c(android.R.color.system_accent1_700),
                onAccentContainer = c(android.R.color.system_accent1_100),
                keyBackground = c(android.R.color.system_neutral1_900),
                keySurface = c(android.R.color.system_neutral1_800),
                keyPressed = c(android.R.color.system_neutral1_700),
                functionKeySurface = c(android.R.color.system_neutral2_900),
                functionKeyPressed = c(android.R.color.system_neutral2_700),
                keyText = c(android.R.color.system_neutral1_100),
                functionKeyText = c(android.R.color.system_neutral2_100),
            )
        } else {
            Palette(
                background = c(android.R.color.system_neutral1_50),
                surface = c(android.R.color.system_neutral1_10),
                border = c(android.R.color.system_neutral2_100),
                text = c(android.R.color.system_neutral1_900),
                muted = c(android.R.color.system_neutral2_700),
                accent = c(android.R.color.system_accent1_600),
                onAccent = c(android.R.color.system_accent1_0),
                recording = base.recording,
                error = base.error,
                accentContainer = c(android.R.color.system_accent1_100),
                onAccentContainer = c(android.R.color.system_accent1_900),
                keyBackground = c(android.R.color.system_neutral2_100),
                keySurface = c(android.R.color.system_neutral1_10),
                keyPressed = c(android.R.color.system_neutral1_100),
                functionKeySurface = c(android.R.color.system_neutral2_200),
                functionKeyPressed = c(android.R.color.system_neutral2_300),
                keyText = c(android.R.color.system_neutral1_900),
                functionKeyText = c(android.R.color.system_neutral2_800),
            )
        }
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
    val accentContainer: Int get() = palette.accentContainer
    val onAccentContainer: Int get() = palette.onAccentContainer
    val keyBackground: Int get() = palette.keyBackground
    val keySurface: Int get() = palette.keySurface
    val keyPressed: Int get() = palette.keyPressed
    val functionKeySurface: Int get() = palette.functionKeySurface
    val functionKeyPressed: Int get() = palette.functionKeyPressed
    val keyText: Int get() = palette.keyText
    val functionKeyText: Int get() = palette.functionKeyText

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

    /**
     * Key surface with pressed feedback: a state list (resting
     * [fill], pressed [pressedFill]) under a ripple clipped to
     * the same corner radius. No border — letter vs function
     * keys are separated by fill contrast and elevation, the
     * way modern keyboards do it.
     */
    fun keySurfaceDrawable(
        context: Context,
        fill: Int,
        pressedFill: Int,
        radiusDp: Int = 8,
    ): RippleDrawable {
        fun shape(color: Int) = GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = context.dp(radiusDp).toFloat()
            setColor(color)
        }
        val states = StateListDrawable().apply {
            addState(intArrayOf(android.R.attr.state_pressed), shape(pressedFill))
            addState(intArrayOf(), shape(fill))
        }
        val rippleColor = ColorStateList.valueOf(
            (pressedFill and 0x00FFFFFF) or 0x66000000,
        )
        return RippleDrawable(rippleColor, states, shape(0xFFFFFFFF.toInt()))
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
