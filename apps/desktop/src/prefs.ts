// Frontend-only preferences (theme, interface-language override,
// onboarding flag, mini-studio toggle, update-check preference).
// Backend settings (pack, spoken language, hotkey, dictionary, …)
// stay in Rust storage via get_settings/save_settings — this file
// never duplicates them, so existing installs migrate untouched:
// absent prefs simply mean "pure-black theme, auto interface
// language, onboarding not yet seen" and App.tsx seeds the language
// override from the stored backend ui_language for returning users.
//
// Theme migration from the old dark/light/system values: an
// explicit light or system choice is respected as-is; the old
// "dark" (which was also the old default, so explicit and default
// are indistinguishable in storage) maps to the new pure-black
// default — still dark, without the old purple-tinted surfaces.
// Accent choices are stored per brightness (dark/light) because a
// custom accent that passes contrast on black may fail on white;
// curated accents adapt automatically. An imported custom theme is
// re-validated on load; a corrupt one falls back to pure-black
// instead of breaking startup.
import type { UiLangPref } from "./i18n";
import {
  parseAccentChoice,
  validateThemeFile,
  type AccentChoice,
  type ThemeFile,
  type ThemeModePref,
} from "./theme";

export type { AccentChoice, ThemeFile, ThemeModePref };
export type UpdateCheckPref = "auto" | "manual" | "off";

export interface Prefs {
  theme: ThemeModePref;
  accentDark: AccentChoice;
  accentLight: AccentChoice;
  customTheme: ThemeFile | null;
  uiLang: UiLangPref;
  onboarded: boolean;
  miniEnabled: boolean;
  miniPinned: boolean;
  updateCheck: UpdateCheckPref;
  /** Update metadata URL the user typed in Settings ("" = none;
   *  check_for_updates then makes no network request). */
  updateMetadataUrl: string;
  /** External translation provider config (Media Studio). Only the
   *  endpoint, model and the NAME of the environment variable that
   *  holds the API key are persisted — never the key itself. */
  translationEndpoint: string;
  translationModel: string;
  translationApiKeyEnv: string;
}

export const DEFAULT_PREFS: Prefs = {
  theme: "pure-black",
  accentDark: { kind: "preset" },
  accentLight: { kind: "preset" },
  customTheme: null,
  uiLang: "auto",
  onboarded: false,
  miniEnabled: false,
  miniPinned: true,
  updateCheck: "manual",
  updateMetadataUrl: "",
  translationEndpoint: "",
  translationModel: "",
  translationApiKeyEnv: "",
};

const KEY = "avatype.prefs.v1";

function migrateTheme(value: unknown): ThemeModePref {
  switch (value) {
    case "pure-black":
    case "soft-dark":
    case "light":
    case "system":
    case "custom":
      return value;
    case "dark":
    default:
      // Legacy "dark" and anything unrecognised -> pure-black.
      return "pure-black";
  }
}

export function loadPrefs(): { prefs: Prefs; existed: boolean } {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return { prefs: { ...DEFAULT_PREFS }, existed: false };
    const parsed = JSON.parse(raw) as Partial<Prefs> & { theme?: unknown };
    const custom = parsed.customTheme
      ? validateThemeFile(parsed.customTheme)
      : null;
    const customTheme = custom?.ok ? custom.theme : null;
    const theme = migrateTheme(parsed.theme);
    return {
      prefs: {
        ...DEFAULT_PREFS,
        ...parsed,
        theme: theme === "custom" && !customTheme ? "pure-black" : theme,
        accentDark: parseAccentChoice(parsed.accentDark),
        accentLight: parseAccentChoice(parsed.accentLight),
        customTheme,
      },
      existed: true,
    };
  } catch {
    return { prefs: { ...DEFAULT_PREFS }, existed: false };
  }
}

export function savePrefs(prefs: Prefs): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(prefs));
  } catch {
    // Storage unavailable (private mode etc.): preferences simply
    // do not persist; the app keeps working with in-memory values.
  }
}
