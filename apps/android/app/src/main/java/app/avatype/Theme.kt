package app.avatype

import android.content.Context
import android.content.res.ColorStateList
import android.content.res.Configuration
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
 * AvaType design tokens (0.5.2 pure-black theme system).
 *
 * Default is pure black: background `#000000`, surfaces
 * `#0A0A0A`/`#141414`, white text, violet demoted to a small
 * accent; no purple gradients anywhere. Modes: pure-black,
 * soft-dark, light, system (pure-black/light by OS), dynamic
 * (Material You, Android 12+), custom (imported theme JSON).
 * Presets, accents, contrast rules and the JSON format live in
 * ThemeSpec.kt (pure Kotlin, unit-tested); this file maps the
 * resolved 15 roles onto the app/keyboard surfaces and builds
 * drawables. The recording colour stays semantic and distinct
 * from accent/danger in every mode (see ThemeSpec.applyAccent).
 *
 * Dynamic mode reads the framework `system_*` colours (API 31+,
 * no Material library bundled); recording/success/warning/danger
 * stay semantic. Below API 31 dynamic falls back to system.
 * res/values/colors.xml mirrors the pure-black preset for the
 * AppCompat window theme; keep it in sync with
 * [ThemePresets.PURE_BLACK].
 */
object AvaTheme {
    class Palette(
        val colors: ThemeColors,
        val dark: Boolean,
        val radius: ThemeRadius,
        val spacingUnit: Int,
    ) {
        val background: Int = colors.bg
        val surface: Int = colors.surface
        val surfaceRaised: Int = colors.surfaceRaised
        val border: Int = colors.border
        val text: Int = colors.text
        val muted: Int = colors.textMuted
        val textFaint: Int = colors.textFaint
        val accent: Int = colors.accent
        val accentStrong: Int = colors.accentStrong
        val onAccent: Int = colors.onAccent
        val focus: Int = colors.focus
        val recording: Int = colors.recording
        val success: Int = colors.success
        val warning: Int = colors.warning
        val danger: Int = colors.danger

        /** Back-compat name for [danger]. */
        val error: Int = colors.danger

        val accentContainer: Int = mixColor(
            colors.accent, colors.bg, if (dark) 0.78 else 0.86,
        )
        val onAccentContainer: Int =
            if (dark) colors.accentStrong else colors.accent

        /** Keyboard tray behind the keys. */
        val keyBackground: Int =
            if (dark) colors.bg
            else mixColor(colors.bg, colors.border, 0.55)

        /** Letter/number key fill. */
        val keySurface: Int =
            if (dark) colors.surfaceRaised else colors.surface
        val keyPressed: Int = mixColor(keySurface, colors.border, 0.7)

        /** Shift/backspace/enter/123/globe key fill. */
        val functionKeySurface: Int =
            if (dark) colors.surface
            else mixColor(colors.bg, colors.border, 0.35)
        val functionKeyPressed: Int =
            mixColor(functionKeySurface, colors.border, 0.7)
        val keyText: Int = colors.text
        val functionKeyText: Int = colors.textMuted
    }

    @Volatile
    private var palette: Palette = Palette(
        ThemePresets.PURE_BLACK, dark = true, ThemeRadius(), 4,
    )

    /** Resolve and install the palette for [context]'s preference. */
    fun apply(context: Context): Palette {
        val mode = AppPrefs.themeMode(context)
        val night = context.resources.configuration.uiMode and
            Configuration.UI_MODE_NIGHT_MASK
        val systemDark = night == Configuration.UI_MODE_NIGHT_YES
        val resolved = resolveTheme(
            mode = mode,
            systemDark = systemDark,
            accent = AppPrefs.accentChoice(context),
            custom = if (mode == ThemeMode.CUSTOM) {
                AppPrefs.customTheme(context)
            } else {
                null
            },
            dynamic = if (mode == ThemeMode.DYNAMIC) {
                dynamicColors(context, systemDark)
            } else {
                null
            },
        )
        palette = Palette(
            resolved.colors, resolved.dark,
            resolved.radius, resolved.spacingUnit,
        )
        return palette
    }

    /**
     * Material You colours from framework dynamic-color
     * resources, or null below Android 12. The `system_*` ids
     * only exist on API 31+, so every read is behind the version
     * check; semantic colours come from the matching preset.
     * If the wallpaper accent would hide the recording state,
     * the recording colour moves to a fallback (applyAccent
     * logic, without touching the wallpaper accent itself).
     */
    private fun dynamicColors(
        context: Context,
        dark: Boolean,
    ): ThemeColors? {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return null
        fun c(resId: Int): Int = context.getColor(resId)
        val semantic = if (dark) {
            ThemePresets.PURE_BLACK
        } else {
            ThemePresets.LIGHT
        }
        val colors = if (dark) {
            ThemeColors(
                bg = c(android.R.color.system_neutral1_1000),
                surface = c(android.R.color.system_neutral1_900),
                surfaceRaised = c(android.R.color.system_neutral1_800),
                border = c(android.R.color.system_neutral2_700),
                text = c(android.R.color.system_neutral1_100),
                textMuted = c(android.R.color.system_neutral2_200),
                textFaint = c(android.R.color.system_neutral2_400),
                accent = c(android.R.color.system_accent1_200),
                accentStrong = c(android.R.color.system_accent1_100),
                onAccent = c(android.R.color.system_accent1_800),
                focus = c(android.R.color.system_accent1_100),
                recording = semantic.recording,
                success = semantic.success,
                warning = semantic.warning,
                danger = semantic.danger,
            )
        } else {
            ThemeColors(
                bg = c(android.R.color.system_neutral1_50),
                surface = c(android.R.color.system_neutral1_10),
                surfaceRaised = c(android.R.color.system_neutral1_10),
                border = c(android.R.color.system_neutral2_100),
                text = c(android.R.color.system_neutral1_900),
                textMuted = c(android.R.color.system_neutral2_700),
                textFaint = c(android.R.color.system_neutral2_500),
                accent = c(android.R.color.system_accent1_600),
                accentStrong = c(android.R.color.system_accent1_700),
                onAccent = c(android.R.color.system_accent1_0),
                focus = c(android.R.color.system_accent1_700),
                recording = semantic.recording,
                success = semantic.success,
                warning = semantic.warning,
                danger = semantic.danger,
            )
        }
        // Keep the wallpaper accent, but never let it swallow
        // the recording state.
        return if (recordingDistinguishable(colors)) {
            colors
        } else {
            applyAccent(colors, colors.accent, dark)
                .copy(
                    accentStrong = colors.accentStrong,
                    onAccent = colors.onAccent,
                    focus = colors.focus,
                )
        }
    }

    /** True when Material You dynamic colour is available. */
    fun dynamicAvailable(): Boolean =
        Build.VERSION.SDK_INT >= Build.VERSION_CODES.S

    val colors: ThemeColors get() = palette.colors
    val isDark: Boolean get() = palette.dark
    val radius: ThemeRadius get() = palette.radius
    val background: Int get() = palette.background
    val surface: Int get() = palette.surface

    /** Back-compat name for [surface]. */
    val panel: Int get() = palette.surface
    val surfaceRaised: Int get() = palette.surfaceRaised
    val border: Int get() = palette.border
    val text: Int get() = palette.text
    val muted: Int get() = palette.muted
    val textFaint: Int get() = palette.textFaint
    val accent: Int get() = palette.accent
    val accentStrong: Int get() = palette.accentStrong
    val onAccent: Int get() = palette.onAccent
    val focus: Int get() = palette.focus
    val recording: Int get() = palette.recording
    val success: Int get() = palette.success
    val warning: Int get() = palette.warning
    val danger: Int get() = palette.danger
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

    /**
     * Rounded card background: surface fill, hairline border.
     * [radiusDp] -1 (default) uses the theme's medium radius.
     */
    fun card(
        context: Context,
        radiusDp: Int = -1,
        fill: Int = surface,
        stroke: Int = border,
        strokeDp: Int = 1,
    ): GradientDrawable = GradientDrawable().apply {
        shape = GradientDrawable.RECTANGLE
        cornerRadius = context.dp(
            if (radiusDp >= 0) radiusDp else palette.radius.medium + 2,
        ).toFloat()
        setColor(fill)
        if (strokeDp > 0) setStroke(context.dp(strokeDp), stroke)
    }

    /**
     * Key surface with pressed feedback: a state list (resting
     * [fill], pressed [pressedFill]) under a ripple clipped to
     * the same corner radius. No border — letter vs function
     * keys are separated by fill contrast, the way modern
     * keyboards do it. [radiusDp] -1 uses the theme small radius.
     */
    fun keySurfaceDrawable(
        context: Context,
        fill: Int,
        pressedFill: Int,
        radiusDp: Int = -1,
    ): RippleDrawable {
        val radius = if (radiusDp >= 0) radiusDp else palette.radius.small
        fun shape(color: Int) = GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = context.dp(radius).toFloat()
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
     * [onAccent] text (pass [fillColor] = recording for the
     * recording state; its text then uses the background colour,
     * which contrasts on the semantic recording colour in every
     * mode); unfilled pills are surface with a border and primary
     * text (pass [outline] = accent for a selected state). Touch
     * targets are the caller's job: every button in the app/IME
     * is at least 44dp tall.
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
            filled && fillColor == recording -> bestOnColor(recording)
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
