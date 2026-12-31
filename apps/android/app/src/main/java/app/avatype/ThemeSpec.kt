package app.avatype

import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.sqrt

/**
 * AvaType theme system (0.5.2): pure-black default, curated
 * presets/accents, and the data-only JSON theme format v1 shared
 * with desktop/agent tooling. This file is pure Kotlin (no
 * Android imports) so parsing, validation, contrast and migration
 * are JVM unit-testable; [AvaTheme] turns a [ResolvedTheme] into
 * Android drawables and [AppPrefs] persists the choices.
 *
 * Preset ids: `pure-black` (default), `soft-dark`, `light`.
 * Modes add `system`, `dynamic` (Material You, Android 12+) and
 * `custom` (an imported theme). Purple is only a small accent;
 * there are no purple gradients in any preset.
 */
enum class ThemeMode(val id: String) {
    PURE_BLACK("pure-black"),
    SOFT_DARK("soft-dark"),
    LIGHT("light"),
    SYSTEM("system"),
    DYNAMIC("dynamic"),
    CUSTOM("custom"),
}

/**
 * Map a stored preference to a mode. Migration from <=0.5.1
 * (`dark`/`light`/`system`, absent = never chose): an explicit
 * light/system choice is respected as-is; explicit `dark` and
 * "no choice" both land on pure-black, because the old dark
 * theme was already a near-black default (`#08080D`) and
 * pure-black is its direct successor — soft-dark is a new,
 * lower-glare opt-in, so nobody is moved to it silently.
 * Unknown values fall back to the pure-black default.
 */
fun migrateThemeMode(stored: String?): ThemeMode = when (stored) {
    "light" -> ThemeMode.LIGHT
    "system" -> ThemeMode.SYSTEM
    "soft-dark" -> ThemeMode.SOFT_DARK
    "dynamic" -> ThemeMode.DYNAMIC
    "custom" -> ThemeMode.CUSTOM
    else -> ThemeMode.PURE_BLACK // null, "dark", "pure-black", junk
}

/** The 15 colour roles of theme format v1, as ARGB ints. */
data class ThemeColors(
    val bg: Int,
    val surface: Int,
    val surfaceRaised: Int,
    val border: Int,
    val text: Int,
    val textMuted: Int,
    val textFaint: Int,
    val accent: Int,
    val accentStrong: Int,
    val onAccent: Int,
    val focus: Int,
    val recording: Int,
    val success: Int,
    val warning: Int,
    val danger: Int,
) {
    fun toRoleMap(): Map<String, Int> = linkedMapOf(
        "bg" to bg, "surface" to surface,
        "surfaceRaised" to surfaceRaised, "border" to border,
        "text" to text, "textMuted" to textMuted,
        "textFaint" to textFaint, "accent" to accent,
        "accentStrong" to accentStrong, "onAccent" to onAccent,
        "focus" to focus, "recording" to recording,
        "success" to success, "warning" to warning,
        "danger" to danger,
    )

    companion object {
        val ROLES = listOf(
            "bg", "surface", "surfaceRaised", "border", "text",
            "textMuted", "textFaint", "accent", "accentStrong",
            "onAccent", "focus", "recording", "success",
            "warning", "danger",
        )

        fun fromRoleMap(roles: Map<String, Int>): ThemeColors =
            ThemeColors(
                bg = roles.getValue("bg"),
                surface = roles.getValue("surface"),
                surfaceRaised = roles.getValue("surfaceRaised"),
                border = roles.getValue("border"),
                text = roles.getValue("text"),
                textMuted = roles.getValue("textMuted"),
                textFaint = roles.getValue("textFaint"),
                accent = roles.getValue("accent"),
                accentStrong = roles.getValue("accentStrong"),
                onAccent = roles.getValue("onAccent"),
                focus = roles.getValue("focus"),
                recording = roles.getValue("recording"),
                success = roles.getValue("success"),
                warning = roles.getValue("warning"),
                danger = roles.getValue("danger"),
            )
    }
}

private fun hex(value: String): Int =
    (0xFF shl 24) or value.removePrefix("#").toInt(16)

/** `#RRGGBB` for an ARGB colour (alpha ignored; themes are opaque). */
fun colorToHex(color: Int): String =
    "#%06X".format(color and 0xFFFFFF)

/** Parse `#RRGGBB` (case-insensitive) or return null. */
fun parseHexColor(value: String): Int? {
    if (!Regex("^#[0-9A-Fa-f]{6}$").matches(value)) return null
    return hex(value)
}

/** Shipped presets. Every pair is contrast-checked in tests. */
object ThemePresets {
    val PURE_BLACK = ThemeColors(
        bg = hex("#000000"), surface = hex("#0A0A0A"),
        surfaceRaised = hex("#141414"), border = hex("#262626"),
        text = hex("#FFFFFF"), textMuted = hex("#B8B8B8"),
        textFaint = hex("#8A8A8A"), accent = hex("#A78BFA"),
        accentStrong = hex("#C4B5FD"), onAccent = hex("#140A2E"),
        focus = hex("#C4B5FD"), recording = hex("#2DD4BF"),
        success = hex("#34D399"), warning = hex("#FBBF24"),
        danger = hex("#F87171"),
    )
    val SOFT_DARK = ThemeColors(
        bg = hex("#121212"), surface = hex("#1B1B1B"),
        surfaceRaised = hex("#242424"), border = hex("#333333"),
        text = hex("#F2F2F2"), textMuted = hex("#C4C4C4"),
        textFaint = hex("#9A9A9A"), accent = hex("#A78BFA"),
        accentStrong = hex("#C4B5FD"), onAccent = hex("#140A2E"),
        focus = hex("#C4B5FD"), recording = hex("#2DD4BF"),
        success = hex("#34D399"), warning = hex("#FBBF24"),
        danger = hex("#F87171"),
    )
    val LIGHT = ThemeColors(
        bg = hex("#FAFAFA"), surface = hex("#FFFFFF"),
        surfaceRaised = hex("#FFFFFF"), border = hex("#D9D9D9"),
        text = hex("#111111"), textMuted = hex("#444444"),
        textFaint = hex("#666666"), accent = hex("#6D4AC8"),
        accentStrong = hex("#55339E"), onAccent = hex("#FFFFFF"),
        focus = hex("#55339E"), recording = hex("#0F766E"),
        success = hex("#047857"), warning = hex("#92400E"),
        danger = hex("#B91C1C"),
    )

    fun preset(id: String): ThemeColors? = when (id) {
        "pure-black" -> PURE_BLACK
        "soft-dark" -> SOFT_DARK
        "light" -> LIGHT
        else -> null
    }
}

/**
 * Curated accents. The dark values are the shared contract; each
 * also has a light-theme variant dark enough for AA text/fills on
 * the light preset (`white` becomes near-black there — a white
 * accent on a white surface would be invisible).
 */
data class CuratedAccent(val id: String, val darkHex: String, val lightHex: String)

val CURATED_ACCENTS = listOf(
    CuratedAccent("violet", "#A78BFA", "#6D4AC8"),
    CuratedAccent("mint", "#2DD4BF", "#0F766E"),
    CuratedAccent("blue", "#60A5FA", "#1D4ED8"),
    CuratedAccent("amber", "#FBBF24", "#92400E"),
    CuratedAccent("rose", "#FB7185", "#BE123C"),
    CuratedAccent("white", "#FFFFFF", "#111111"),
)

const val DEFAULT_ACCENT_ID = "violet"

/** Stored accent choice: a curated id, or `custom:#RRGGBB`. */
sealed interface AccentChoice {
    data class Curated(val id: String) : AccentChoice
    data class Custom(val hex: String) : AccentChoice

    fun stored(): String = when (this) {
        is Curated -> id
        is Custom -> "custom:$hex"
    }

    companion object {
        fun parse(stored: String?): AccentChoice {
            if (stored != null && stored.startsWith("custom:")) {
                val value = stored.removePrefix("custom:")
                if (parseHexColor(value) != null) {
                    return Custom(colorToHex(parseHexColor(value)!!))
                }
            }
            if (CURATED_ACCENTS.any { it.id == stored }) {
                return Curated(stored!!)
            }
            return Curated(DEFAULT_ACCENT_ID)
        }
    }
}

// -- Colour math ------------------------------------------------------

private fun channel(color: Int, shift: Int): Int =
    (color shr shift) and 0xFF

/** WCAG relative luminance of an opaque ARGB colour. */
fun relativeLuminance(color: Int): Double {
    fun linear(c: Int): Double {
        val s = c / 255.0
        return if (s <= 0.03928) s / 12.92
        else ((s + 0.055) / 1.055).pow(2.4)
    }
    return 0.2126 * linear(channel(color, 16)) +
        0.7152 * linear(channel(color, 8)) +
        0.0722 * linear(channel(color, 0))
}

/** WCAG contrast ratio, 1.0 (identical) to 21.0 (black/white). */
fun contrastRatio(a: Int, b: Int): Double {
    val la = relativeLuminance(a)
    val lb = relativeLuminance(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
}

/** CIELAB delta-E*ab between two colours (core rule: >= 25). */
fun colorDistance(a: Int, b: Int): Double {
    fun lab(color: Int): DoubleArray {
        fun lin(shift: Int): Double {
            val c = channel(color, shift) / 255.0
            return if (c <= 0.04045) c / 12.92
            else Math.pow((c + 0.055) / 1.055, 2.4)
        }
        val r = lin(16); val g = lin(8); val bl = lin(0)
        val xyz = doubleArrayOf(
            (r * 0.4124 + g * 0.3576 + bl * 0.1805) / 0.95047,
            r * 0.2126 + g * 0.7152 + bl * 0.0722,
            (r * 0.0193 + g * 0.1192 + bl * 0.9505) / 1.08883,
        )
        val f = xyz.map {
            if (it > 0.008856) Math.cbrt(it) else 7.787 * it + 16.0 / 116
        }
        return doubleArrayOf(
            116 * f[1] - 16, 500 * (f[0] - f[1]), 200 * (f[1] - f[2]),
        )
    }
    val x = lab(a); val y = lab(b)
    return sqrt(
        (x[0] - y[0]) * (x[0] - y[0]) +
            (x[1] - y[1]) * (x[1] - y[1]) +
            (x[2] - y[2]) * (x[2] - y[2]),
    )
}

/**
 * Minimum CIELAB delta-E for the recording colour to read as a
 * different state from accent/danger (same rule as avatype-core;
 * presets measure 93-102, mint accent = recording measures 0).
 */
const val RECORDING_MIN_DISTANCE = 25.0

fun recordingDistinguishable(colors: ThemeColors): Boolean =
    colorDistance(colors.recording, colors.accent) >=
        RECORDING_MIN_DISTANCE &&
        colorDistance(colors.recording, colors.danger) >=
        RECORDING_MIN_DISTANCE

/** Blend [a] toward [b] by [fraction] (0 = a, 1 = b). */
fun mixColor(a: Int, b: Int, fraction: Double): Int {
    fun mix(shift: Int): Int =
        (channel(a, shift) +
            (channel(b, shift) - channel(a, shift)) * fraction)
            .toInt().coerceIn(0, 255)
    return (0xFF shl 24) or (mix(16) shl 16) or
        (mix(8) shl 8) or mix(0)
}

/** Black or white, whichever contrasts more on [background]. */
fun bestOnColor(background: Int): Int {
    val black = hex("#000000")
    val white = hex("#FFFFFF")
    return if (contrastRatio(black, background) >=
        contrastRatio(white, background)
    ) black else white
}

/**
 * Recording fallbacks, tried in order when the chosen accent is
 * too close to the preset recording colour (e.g. mint accent):
 * recording must never look like idle/accent. Yellow and sky
 * stay clear of every curated accent and of danger.
 */
private val RECORDING_FALLBACKS_DARK =
    listOf("#2DD4BF", "#FACC15", "#38BDF8")
private val RECORDING_FALLBACKS_LIGHT =
    listOf("#0F766E", "#A16207", "#0369A1")

/**
 * Apply an accent colour to a palette: accent/accentStrong/focus
 * follow it, onAccent is re-derived for AA contrast, and the
 * recording colour moves to a fallback if the accent would make
 * recording indistinguishable.
 */
fun applyAccent(
    colors: ThemeColors,
    accent: Int,
    dark: Boolean,
): ThemeColors {
    val strong = if (dark) {
        mixColor(accent, hex("#FFFFFF"), 0.25)
    } else {
        mixColor(accent, hex("#000000"), 0.20)
    }
    var result = colors.copy(
        accent = accent,
        accentStrong = strong,
        focus = strong,
        onAccent = bestOnColor(accent),
    )
    if (!recordingDistinguishable(result)) {
        val fallbacks = if (dark) {
            RECORDING_FALLBACKS_DARK
        } else {
            RECORDING_FALLBACKS_LIGHT
        }
        for (candidate in fallbacks) {
            val trial = result.copy(recording = hex(candidate))
            if (recordingDistinguishable(trial) &&
                contrastRatio(trial.recording, trial.bg) >= 3.0
            ) {
                result = trial
                break
            }
        }
    }
    return result
}

/**
 * Validate a user-entered custom accent against a palette.
 * Returns an error message, or null when usable. The accent
 * must be visible on the background/surface (>= 3:1, the UI
 * component minimum); onAccent is derived, so it always passes.
 */
fun validateCustomAccent(hexValue: String, base: ThemeColors): String? {
    val accent = parseHexColor(hexValue)
        ?: return "accent must be a #RRGGBB hex colour"
    if (contrastRatio(accent, base.bg) < 3.0) {
        return "accent contrast on background is " +
            "%.2f:1 (needs 3:1)".format(contrastRatio(accent, base.bg))
    }
    if (contrastRatio(accent, base.surface) < 3.0) {
        return "accent contrast on surface is " +
            "%.2f:1 (needs 3:1)".format(
                contrastRatio(accent, base.surface),
            )
    }
    return null
}

/** Resolve the accent colour for a choice on a dark/light base. */
fun accentColor(choice: AccentChoice, dark: Boolean): Int =
    when (choice) {
        is AccentChoice.Custom -> parseHexColor(choice.hex)
            ?: hex("#A78BFA")
        is AccentChoice.Curated -> {
            val curated = CURATED_ACCENTS.firstOrNull { it.id == choice.id }
                ?: CURATED_ACCENTS.first()
            hex(if (dark) curated.darkHex else curated.lightHex)
        }
    }

// -- Validation (theme format v1 rules) --------------------------------

/**
 * Contrast/distinguishability rules every theme (preset or
 * imported) must satisfy. Returns human-readable errors; empty
 * means valid.
 */
fun validateThemeColors(colors: ThemeColors): List<String> {
    val errors = mutableListOf<String>()
    fun requireRatio(role: String, a: Int, b: Int, minimum: Double) {
        val ratio = contrastRatio(a, b)
        if (ratio < minimum) {
            errors += "$role contrast is %.2f:1 (needs %.1f:1)"
                .format(ratio, minimum)
        }
    }
    requireRatio("text/bg", colors.text, colors.bg, 4.5)
    requireRatio("text/surface", colors.text, colors.surface, 4.5)
    requireRatio("textMuted/bg", colors.textMuted, colors.bg, 4.5)
    requireRatio("onAccent/accent", colors.onAccent, colors.accent, 4.5)
    requireRatio("textFaint/bg", colors.textFaint, colors.bg, 3.0)
    requireRatio("recording/bg", colors.recording, colors.bg, 3.0)
    if (colorDistance(colors.recording, colors.accent) <
        RECORDING_MIN_DISTANCE
    ) {
        errors += "recording is too close to accent " +
            "(recording state must stay distinguishable)"
    }
    if (colorDistance(colors.recording, colors.danger) <
        RECORDING_MIN_DISTANCE
    ) {
        errors += "recording is too close to danger " +
            "(recording state must stay distinguishable)"
    }
    return errors
}

// -- Theme JSON format v1 ----------------------------------------------

data class ThemeRadius(
    val small: Int = 8,
    val medium: Int = 16,
    val large: Int = 20,
)

/** A validated imported (or exportable) theme. Data only. */
data class CustomTheme(
    val id: String,
    val name: String,
    val dark: Boolean,
    val colors: ThemeColors,
    val radius: ThemeRadius = ThemeRadius(),
    val spacingUnit: Int = 4,
    val author: String? = null,
    val description: String? = null,
)

const val THEME_JSON_MAX_BYTES = 64 * 1024

sealed interface ThemeParseResult {
    data class Ok(val theme: CustomTheme) : ThemeParseResult
    data class Invalid(val errors: List<String>) : ThemeParseResult
}

/**
 * Parse + validate theme JSON v1:
 * `{schemaVersion:1, id, name, mode:"dark"|"light",
 *   colors:{15 roles, #RRGGBB}, radius:{small,medium,large}?,
 *   spacing:{unit}?, author?, description?}` — the same field
 * set the core validator accepts, so example/core-exported
 * themes import here unchanged.
 * Data only: no code, no URLs, 64KiB cap, unknown keys rejected
 * so a typo cannot silently drop a role. An invalid theme is
 * rejected whole; the caller keeps the current theme untouched.
 */
fun parseThemeJson(text: String): ThemeParseResult {
    if (text.toByteArray(Charsets.UTF_8).size > THEME_JSON_MAX_BYTES) {
        return ThemeParseResult.Invalid(
            listOf("theme file is larger than 64KiB"),
        )
    }
    val root = try {
        JsonParser(text).parseDocument()
    } catch (e: JsonException) {
        return ThemeParseResult.Invalid(listOf("invalid JSON: ${e.message}"))
    }
    val errors = mutableListOf<String>()
    val obj = root as? JsonValue.Obj
        ?: return ThemeParseResult.Invalid(
            listOf("theme must be a JSON object"),
        )
    val allowedKeys = setOf(
        "schemaVersion", "id", "name", "mode", "colors",
        "radius", "spacing", "author", "description",
    )
    for (key in obj.entries.keys) {
        if (key !in allowedKeys) errors += "unknown key \"$key\""
    }
    val schema = (obj.entries["schemaVersion"] as? JsonValue.Num)?.value
    if (schema != 1.0) {
        errors += "schemaVersion must be 1"
    }
    val id = (obj.entries["id"] as? JsonValue.Str)?.value
    if (id == null ||
        !Regex("^[a-z0-9]([a-z0-9-]{0,62}[a-z0-9])?$").matches(id) ||
        "--" in id
    ) {
        errors += "id must be a slug: 1-64 chars of a-z, 0-9, -, " +
            "starting/ending alphanumeric, no double hyphen"
    }
    val name = (obj.entries["name"] as? JsonValue.Str)?.value
    if (name.isNullOrBlank() || name.length > 80 ||
        name.any { it.isISOControl() }
    ) {
        errors += "name must be 1-80 characters, no control chars"
    }
    // Optional metadata, validated exactly as in avatype-core:
    // author <= 80 chars, description <= 500, non-blank, no
    // control characters. Preserved on export.
    fun optionalText(field: String, maxChars: Int): String? {
        val raw = obj.entries[field] ?: return null
        val value = (raw as? JsonValue.Str)?.value
        if (value.isNullOrBlank() || value.length > maxChars ||
            value.any { it.isISOControl() }
        ) {
            errors += "$field must be 1-$maxChars characters, " +
                "no control chars"
            return null
        }
        return value
    }
    val author = optionalText("author", 80)
    val description = optionalText("description", 500)
    val mode = (obj.entries["mode"] as? JsonValue.Str)?.value
    if (mode != "dark" && mode != "light") {
        errors += "mode must be \"dark\" or \"light\""
    }
    val colorsObj = obj.entries["colors"] as? JsonValue.Obj
    val roles = mutableMapOf<String, Int>()
    if (colorsObj == null) {
        errors += "colors must be an object with the 15 roles"
    } else {
        for (key in colorsObj.entries.keys) {
            if (key !in ThemeColors.ROLES) {
                errors += "unknown colour role \"$key\""
            }
        }
        for (role in ThemeColors.ROLES) {
            val raw = (colorsObj.entries[role] as? JsonValue.Str)?.value
            val parsed = raw?.let { parseHexColor(it) }
            if (parsed == null) {
                errors += "colors.$role must be a #RRGGBB hex colour"
            } else {
                roles[role] = parsed
            }
        }
    }
    var radius = ThemeRadius()
    val radiusObj = obj.entries["radius"]
    if (radiusObj != null) {
        val radiusMap = (radiusObj as? JsonValue.Obj)?.entries
        if (radiusMap == null) {
            errors += "radius must be an object"
        } else {
            fun radiusValue(key: String, fallback: Int): Int {
                val value = (radiusMap[key] as? JsonValue.Num)?.value
                    ?: return fallback
                if (value < 0 || value > 64 || value % 1.0 != 0.0) {
                    errors += "radius.$key must be an integer 0-64"
                    return fallback
                }
                return value.toInt()
            }
            for (key in radiusMap.keys) {
                if (key !in setOf("small", "medium", "large")) {
                    errors += "unknown radius key \"$key\""
                }
            }
            radius = ThemeRadius(
                small = radiusValue("small", radius.small),
                medium = radiusValue("medium", radius.medium),
                large = radiusValue("large", radius.large),
            )
            if (!(radius.small <= radius.medium &&
                    radius.medium <= radius.large)
            ) {
                errors += "radius must satisfy small <= medium <= large"
            }
        }
    }
    var spacingUnit = 4
    val spacingObj = obj.entries["spacing"]
    if (spacingObj != null) {
        val spacingMap = (spacingObj as? JsonValue.Obj)?.entries
        val unit = (spacingMap?.get("unit") as? JsonValue.Num)?.value
        if (spacingMap == null || unit == null ||
            unit < 2 || unit > 16 || unit % 1.0 != 0.0
        ) {
            errors += "spacing.unit must be an integer 2-16"
        } else {
            spacingUnit = unit.toInt()
        }
        if (spacingMap != null) {
            for (key in spacingMap.keys) {
                if (key != "unit") errors += "unknown spacing key \"$key\""
            }
        }
    }
    if (errors.isNotEmpty()) return ThemeParseResult.Invalid(errors)
    val colors = ThemeColors.fromRoleMap(roles)
    val colorErrors = validateThemeColors(colors)
    if (colorErrors.isNotEmpty()) {
        return ThemeParseResult.Invalid(colorErrors)
    }
    return ThemeParseResult.Ok(
        CustomTheme(
            id = id!!, name = name!!.trim(), dark = mode == "dark",
            colors = colors, radius = radius,
            spacingUnit = spacingUnit,
            author = author, description = description,
        ),
    )
}

private fun authorJson(theme: CustomTheme): String {
    fun esc(value: String): String = buildString {
        append('"')
        for (ch in value) {
            when (ch) {
                '"' -> append("\\\"")
                '\\' -> append("\\\\")
                '\n' -> append("\\n")
                '\r' -> append("\\r")
                '\t' -> append("\\t")
                else -> if (ch < ' ') {
                    append("\\u%04x".format(ch.code))
                } else {
                    append(ch)
                }
            }
        }
        append('"')
    }
    val parts = mutableListOf<String>()
    theme.author?.let { parts += "\"author\": ${esc(it)}" }
    theme.description?.let { parts += "\"description\": ${esc(it)}" }
    return if (parts.isEmpty()) {
        ""
    } else {
        ",\n          " + parts.joinToString(",\n          ")
    }
}

/** Serialize a theme as format-v1 JSON (pretty, stable order). */
fun themeToJson(theme: CustomTheme): String {
    fun jsonString(value: String): String = buildString {
        append('"')
        for (ch in value) {
            when (ch) {
                '"' -> append("\\\"")
                '\\' -> append("\\\\")
                '\n' -> append("\\n")
                '\r' -> append("\\r")
                '\t' -> append("\\t")
                else -> if (ch < ' ') {
                    append("\\u%04x".format(ch.code))
                } else {
                    append(ch)
                }
            }
        }
        append('"')
    }
    val colors = theme.colors.toRoleMap().entries.joinToString(",\n") {
        "    ${jsonString(it.key)}: ${jsonString(colorToHex(it.value))}"
    }
    return """
        {
          "schemaVersion": 1,
          "id": ${jsonString(theme.id)},
          "name": ${jsonString(theme.name)},
          "mode": ${jsonString(if (theme.dark) "dark" else "light")},
          "colors": {
        $colors
          },
          "radius": {
            "small": ${theme.radius.small},
            "medium": ${theme.radius.medium},
            "large": ${theme.radius.large}
          },
          "spacing": { "unit": ${theme.spacingUnit} }${authorJson(theme)}
        }
    """.trimIndent() + "\n"
}

// -- Resolution ---------------------------------------------------------

data class ResolvedTheme(
    val colors: ThemeColors,
    val dark: Boolean,
    val radius: ThemeRadius = ThemeRadius(),
    val spacingUnit: Int = 4,
)

/**
 * Resolve mode + accent (+ imported theme / Material You colours
 * when the platform supplied them) to concrete colours.
 * Accent applies to presets and system; dynamic keeps the
 * wallpaper accent and custom keeps its own accent, by design.
 * A missing/invalid custom theme or unavailable dynamic colours
 * fall back to pure-black/light rather than breaking the UI.
 */
fun resolveTheme(
    mode: ThemeMode,
    systemDark: Boolean,
    accent: AccentChoice,
    custom: CustomTheme? = null,
    dynamic: ThemeColors? = null,
): ResolvedTheme = when (mode) {
    ThemeMode.PURE_BLACK -> ResolvedTheme(
        withAccent(ThemePresets.PURE_BLACK, accent, dark = true),
        dark = true,
    )
    ThemeMode.SOFT_DARK -> ResolvedTheme(
        withAccent(ThemePresets.SOFT_DARK, accent, dark = true),
        dark = true,
    )
    ThemeMode.LIGHT -> ResolvedTheme(
        withAccent(ThemePresets.LIGHT, accent, dark = false),
        dark = false,
    )
    ThemeMode.SYSTEM -> resolveTheme(
        if (systemDark) ThemeMode.PURE_BLACK else ThemeMode.LIGHT,
        systemDark, accent, custom, dynamic,
    )
    ThemeMode.DYNAMIC -> if (dynamic != null) {
        ResolvedTheme(dynamic, dark = systemDark)
    } else {
        resolveTheme(
            ThemeMode.SYSTEM, systemDark, accent, custom, dynamic,
        )
    }
    ThemeMode.CUSTOM -> if (custom != null) {
        ResolvedTheme(
            custom.colors, dark = custom.dark,
            radius = custom.radius, spacingUnit = custom.spacingUnit,
        )
    } else {
        resolveTheme(
            ThemeMode.PURE_BLACK, systemDark, accent, custom, dynamic,
        )
    }
}

/**
 * Preset + accent. The default violet accent leaves the shipped
 * preset byte-exact (accentStrong/onAccent are hand-tuned there);
 * any other accent re-derives those roles via [applyAccent].
 */
private fun withAccent(
    preset: ThemeColors,
    accent: AccentChoice,
    dark: Boolean,
): ThemeColors =
    if (accent == AccentChoice.Curated(DEFAULT_ACCENT_ID)) {
        preset
    } else {
        applyAccent(preset, accentColor(accent, dark), dark)
    }

/** Whether a mode renders dark right now (status-bar icons etc). */
fun themeIsDark(
    mode: ThemeMode,
    systemDark: Boolean,
    customDark: Boolean?,
): Boolean = when (mode) {
    ThemeMode.PURE_BLACK, ThemeMode.SOFT_DARK -> true
    ThemeMode.LIGHT -> false
    ThemeMode.SYSTEM, ThemeMode.DYNAMIC -> systemDark
    ThemeMode.CUSTOM -> customDark ?: true
}

// -- Minimal strict JSON parser (data only, no dependencies) -----------

internal class JsonException(message: String) : Exception(message)

internal sealed interface JsonValue {
    data class Obj(val entries: Map<String, JsonValue>) : JsonValue
    data class Arr(val items: List<JsonValue>) : JsonValue
    data class Str(val value: String) : JsonValue
    data class Num(val value: Double) : JsonValue
    data class Bool(val value: Boolean) : JsonValue
    data object Null : JsonValue
}

internal class JsonParser(private val text: String) {
    private var index = 0

    fun parseDocument(): JsonValue {
        val value = parseValue(depth = 0)
        skipWhitespace()
        if (index != text.length) fail("trailing content")
        return value
    }

    private fun fail(message: String): Nothing =
        throw JsonException("$message at offset $index")

    private fun skipWhitespace() {
        while (index < text.length && text[index] in " \t\n\r") index++
    }

    private fun parseValue(depth: Int): JsonValue {
        if (depth > 16) fail("nesting too deep")
        skipWhitespace()
        if (index >= text.length) fail("unexpected end")
        return when (text[index]) {
            '{' -> parseObject(depth)
            '[' -> parseArray(depth)
            '"' -> JsonValue.Str(parseString())
            't' -> literal("true", JsonValue.Bool(true))
            'f' -> literal("false", JsonValue.Bool(false))
            'n' -> literal("null", JsonValue.Null)
            else -> parseNumber()
        }
    }

    private fun literal(word: String, value: JsonValue): JsonValue {
        if (!text.startsWith(word, index)) fail("bad literal")
        index += word.length
        return value
    }

    private fun parseObject(depth: Int): JsonValue {
        index++ // {
        val entries = linkedMapOf<String, JsonValue>()
        skipWhitespace()
        if (index < text.length && text[index] == '}') {
            index++
            return JsonValue.Obj(entries)
        }
        while (true) {
            skipWhitespace()
            if (index >= text.length || text[index] != '"') {
                fail("object key must be a string")
            }
            val key = parseString()
            if (key in entries) fail("duplicate key \"$key\"")
            skipWhitespace()
            if (index >= text.length || text[index] != ':') {
                fail("expected ':'")
            }
            index++
            entries[key] = parseValue(depth + 1)
            skipWhitespace()
            if (index >= text.length) fail("unterminated object")
            when (text[index]) {
                ',' -> index++
                '}' -> {
                    index++
                    return JsonValue.Obj(entries)
                }
                else -> fail("expected ',' or '}'")
            }
        }
    }

    private fun parseArray(depth: Int): JsonValue {
        index++ // [
        val items = mutableListOf<JsonValue>()
        skipWhitespace()
        if (index < text.length && text[index] == ']') {
            index++
            return JsonValue.Arr(items)
        }
        while (true) {
            items += parseValue(depth + 1)
            if (items.size > 1024) fail("array too large")
            skipWhitespace()
            if (index >= text.length) fail("unterminated array")
            when (text[index]) {
                ',' -> index++
                ']' -> {
                    index++
                    return JsonValue.Arr(items)
                }
                else -> fail("expected ',' or ']'")
            }
        }
    }

    private fun parseString(): String {
        index++ // opening quote
        val out = StringBuilder()
        while (true) {
            if (index >= text.length) fail("unterminated string")
            val ch = text[index++]
            when (ch) {
                '"' -> return out.toString()
                '\\' -> {
                    if (index >= text.length) fail("bad escape")
                    when (val esc = text[index++]) {
                        '"', '\\', '/' -> out.append(esc)
                        'b' -> out.append('\b')
                        'f' -> out.append('\u000C')
                        'n' -> out.append('\n')
                        'r' -> out.append('\r')
                        't' -> out.append('\t')
                        'u' -> {
                            if (index + 4 > text.length) {
                                fail("bad unicode escape")
                            }
                            val code = text.substring(index, index + 4)
                                .toIntOrNull(16) ?: fail("bad unicode escape")
                            index += 4
                            out.append(code.toChar())
                        }
                        else -> fail("bad escape '\\$esc'")
                    }
                }
                else -> {
                    if (ch < ' ') fail("control character in string")
                    out.append(ch)
                }
            }
            if (out.length > 8192) fail("string too long")
        }
    }

    private fun parseNumber(): JsonValue {
        val start = index
        if (index < text.length && text[index] == '-') index++
        while (index < text.length &&
            text[index] in "0123456789.eE+-"
        ) index++
        val raw = text.substring(start, index)
        val value = raw.toDoubleOrNull() ?: fail("bad number")
        return JsonValue.Num(value)
    }
}
