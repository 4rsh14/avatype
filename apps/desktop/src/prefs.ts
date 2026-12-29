// Frontend-only preferences (theme, interface-language override,
// onboarding flag, mini-studio toggle, update-check preference).
// Backend settings (pack, spoken language, hotkey, dictionary, …)
// stay in Rust storage via get_settings/save_settings — this file
// never duplicates them, so existing installs migrate untouched:
// absent prefs simply mean "dark theme, auto interface language,
// onboarding not yet seen" and App.tsx seeds the language override
// from the stored backend ui_language for returning users.
import type { UiLangPref } from "./i18n";

export type ThemePref = "dark" | "light" | "system";
export type UpdateCheckPref = "auto" | "manual" | "off";

export interface Prefs {
  theme: ThemePref;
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
  theme: "dark",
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

export function loadPrefs(): { prefs: Prefs; existed: boolean } {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return { prefs: { ...DEFAULT_PREFS }, existed: false };
    const parsed = JSON.parse(raw) as Partial<Prefs>;
    return { prefs: { ...DEFAULT_PREFS, ...parsed }, existed: true };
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

export function resolveTheme(pref: ThemePref): "dark" | "light" {
  if (pref !== "system") return pref;
  return typeof window !== "undefined" &&
    window.matchMedia("(prefers-color-scheme: light)").matches
    ? "light"
    : "dark";
}

export function applyTheme(pref: ThemePref): void {
  document.documentElement.dataset.theme = resolveTheme(pref);
}
