package app.avatype

import android.app.Application
import android.content.Context
import android.content.res.Configuration
import android.os.Build
import android.os.LocaleList
import androidx.appcompat.app.AppCompatDelegate
import androidx.core.os.LocaleListCompat
import java.util.Locale

// ThemeMode lives in ThemeSpec.kt (pure-black default, 0.5.2).

/**
 * Interface-language and theme preferences, stored in the existing
 * `avatype` SharedPreferences file next to the dictation
 * language/pack selection. Existing keys (`language`, `pack`) are
 * never touched here, so upgrades migrate by simply gaining the
 * new keys with their defaults.
 *
 * Interface language priority (see [LocaleResolver]): explicit
 * in-app choice > per-app language (Android 13+, via AppCompat
 * application locales) > system locales > dictation language >
 * English. Country/SIM/IP/timezone are never consulted.
 */
object AppPrefs {
    private const val PREFS = "avatype"
    private const val KEY_UI_LANGUAGE = "ui_language_explicit"
    private const val KEY_THEME = "theme_mode"
    private const val KEY_ONBOARDING_DONE = "onboarding_done"

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    // -- Interface language -------------------------------------------

    /** Explicit in-app choice ("fa"/"en"/"ar"), or null = automatic. */
    fun explicitUiLanguage(context: Context): String? =
        LocaleResolver.normalize(prefs(context).getString(KEY_UI_LANGUAGE, null))

    /**
     * Persist an explicit choice (or clear it with null for
     * automatic) and apply it through AppCompat, which on
     * Android 13+ writes the framework per-app locale and below
     * that stores it via the AppLocalesMetadataHolderService.
     * AppCompat recreates running activities; the IME re-reads on
     * its next input view.
     */
    fun setExplicitUiLanguage(context: Context, language: String?) {
        val normalized = LocaleResolver.normalize(language)
        val editor = prefs(context).edit()
        if (normalized == null) {
            editor.remove(KEY_UI_LANGUAGE)
        } else {
            editor.putString(KEY_UI_LANGUAGE, normalized)
        }
        editor.apply()
        AppCompatDelegate.setApplicationLocales(
            if (normalized == null) {
                LocaleListCompat.getEmptyLocaleList()
            } else {
                LocaleListCompat.forLanguageTags(normalized)
            },
        )
    }

    /** Per-app locale tags as AppCompat/framework report them. */
    fun perAppLanguageTags(): List<String> {
        val locales = AppCompatDelegate.getApplicationLocales()
        return (0 until locales.size()).mapNotNull { locales[it]?.toLanguageTag() }
    }

    /** System locale tags in the user's order (never country-derived). */
    fun systemLanguageTags(context: Context): List<String> =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            val locales: LocaleList =
                context.resources.configuration.locales
            (0 until locales.size()).map { locales[it].toLanguageTag() }
        } else {
            @Suppress("DEPRECATION")
            listOf(context.resources.configuration.locale.toLanguageTag())
        }

    /** Full resolution for UI copy and layout direction. */
    fun resolveUiLanguage(context: Context): LocaleResolver.Resolution =
        LocaleResolver.resolve(
            explicit = explicitUiLanguage(context),
            perApp = perAppLanguageTags(),
            system = systemLanguageTags(context),
            fallback = EngineHolder.selectionOrNull(context)?.language,
        )

    /**
     * A context whose resources render in the resolved interface
     * language. Activities get this from AppCompat; the IME
     * (a Service, not an AppCompat activity) wraps explicitly so
     * its strings and layout direction match the app.
     */
    fun localizedContext(context: Context): Context {
        val language = resolveUiLanguage(context).language
        val locale = Locale.forLanguageTag(language)
        val config = Configuration(context.resources.configuration)
        config.setLocale(locale)
        config.setLayoutDirection(locale)
        return context.createConfigurationContext(config)
    }

    // -- Theme ---------------------------------------------------------
    // Keys: theme_mode (mode id; <=0.5.1 wrote dark/light/system,
    // migrated on read by migrateThemeMode), theme_accent (curated
    // id or custom:#RRGGBB), custom_theme_json + custom_theme_dark
    // for an imported theme. The IME reads the same file, so app,
    // keyboard and recording bar always agree.

    private const val KEY_ACCENT = "theme_accent"
    private const val KEY_CUSTOM_THEME = "custom_theme_json"
    private const val KEY_CUSTOM_THEME_DARK = "custom_theme_dark"

    fun themeMode(context: Context): ThemeMode =
        migrateThemeMode(prefs(context).getString(KEY_THEME, null))

    fun setThemeMode(context: Context, mode: ThemeMode) {
        prefs(context).edit().putString(KEY_THEME, mode.id).apply()
    }

    fun accentChoice(context: Context): AccentChoice =
        AccentChoice.parse(prefs(context).getString(KEY_ACCENT, null))

    fun setAccentChoice(context: Context, choice: AccentChoice) {
        prefs(context).edit()
            .putString(KEY_ACCENT, choice.stored())
            .apply()
    }

    /** The imported theme, re-validated on read; null if absent/bad. */
    fun customTheme(context: Context): CustomTheme? {
        val json = prefs(context).getString(KEY_CUSTOM_THEME, null)
            ?: return null
        return (parseThemeJson(json) as? ThemeParseResult.Ok)?.theme
    }

    /**
     * Store an already-validated imported theme and switch to it.
     * Callers must validate first (parseThemeJson): an invalid
     * import never reaches here, so the current theme is untouched.
     */
    fun setCustomTheme(context: Context, theme: CustomTheme) {
        prefs(context).edit()
            .putString(KEY_CUSTOM_THEME, themeToJson(theme))
            .putBoolean(KEY_CUSTOM_THEME_DARK, theme.dark)
            .putString(KEY_THEME, ThemeMode.CUSTOM.id)
            .apply()
    }

    /** True when the dark palette should render right now. */
    fun isDark(context: Context): Boolean {
        val night = context.resources.configuration.uiMode and
            Configuration.UI_MODE_NIGHT_MASK
        val customDark = if (prefs(context).contains(KEY_CUSTOM_THEME_DARK)) {
            prefs(context).getBoolean(KEY_CUSTOM_THEME_DARK, true)
        } else {
            null
        }
        return themeIsDark(
            themeMode(context),
            systemDark = night == Configuration.UI_MODE_NIGHT_YES,
            customDark = customDark,
        )
    }

    // -- Dictation performance -----------------------------------------
    // Key: dictation_perf ("auto"/"low"/"balanced"/"max", default
    // auto). Read by EngineHolder/LongDictation on every use, so a
    // change applies from the next dictation; a live streaming
    // session keeps its engine until it ends (see EngineHolder).

    private const val KEY_DICTATION_PERF = "dictation_perf"

    fun dictationPerfMode(context: Context): DictationPerfMode =
        DictationPerfMode.parse(
            prefs(context).getString(KEY_DICTATION_PERF, null),
        )

    fun setDictationPerfMode(context: Context, mode: DictationPerfMode) {
        prefs(context).edit()
            .putString(KEY_DICTATION_PERF, mode.id)
            .apply()
    }

    // -- Onboarding ----------------------------------------------------

    fun onboardingDone(context: Context): Boolean =
        prefs(context).getBoolean(KEY_ONBOARDING_DONE, false)

    fun setOnboardingDone(context: Context) {
        prefs(context).edit().putBoolean(KEY_ONBOARDING_DONE, true).apply()
    }

    /**
     * Returning users are never forced through onboarding: anyone
     * who already picked a dictation language (including every
     * pre-0.4.0 install) counts as onboarded.
     */
    fun shouldShowOnboarding(context: Context): Boolean {
        if (onboardingDone(context)) return false
        if (EngineHolder.selectionOrNull(context) != null) {
            setOnboardingDone(context)
            return false
        }
        return true
    }
}

/**
 * Applies the persisted explicit interface language before any
 * activity or the IME starts. Without an explicit choice nothing
 * is forced: the per-app/system locales flow through AppCompat
 * and Android resources, so a system language change is respected
 * on the next start. With an explicit choice it wins over the
 * per-app setting, per the documented priority.
 */
class AvaApplication : Application() {
    override fun onCreate() {
        super.onCreate()
        val explicit = AppPrefs.explicitUiLanguage(this) ?: return
        val current = AppCompatDelegate.getApplicationLocales()
        val currentLanguage = if (current.isEmpty) {
            null
        } else {
            LocaleResolver.normalize(current[0]?.toLanguageTag())
        }
        if (currentLanguage != explicit) {
            AppCompatDelegate.setApplicationLocales(
                LocaleListCompat.forLanguageTags(explicit),
            )
        }
    }
}
