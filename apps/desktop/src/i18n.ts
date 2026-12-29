// Interface-language plumbing. Strings live in src/locales/{fa,en,ar}.ts
// (stable keys, fa is the key source of truth). The interface language
// is separate from the spoken/dictation language: a Persian interface
// can dictate English and vice versa.
import { ar } from "./locales/ar";
import { en } from "./locales/en";
import { fa, type LocaleStrings } from "./locales/fa";

export type UiLang = "fa" | "en" | "ar";
export type UiLangPref = UiLang | "auto";
export type Strings = LocaleStrings;

export const strings: Record<UiLang, LocaleStrings> = { fa, en, ar };

export function isUiLang(value: string | null | undefined): value is UiLang {
  return value === "fa" || value === "en" || value === "ar";
}

export function isRtlLang(lang: UiLang): boolean {
  return lang === "fa" || lang === "ar";
}

/** Automatic interface-language detection from the platform locale
 *  (navigator.languages in the webview). Persian/Arabic systems get
 *  their language; anything else falls back to English. */
export function detectUiLang(
  locales: readonly string[] = typeof navigator !== "undefined"
    ? navigator.languages?.length
      ? navigator.languages
      : [navigator.language]
    : [],
): UiLang {
  for (const locale of locales) {
    const base = locale.toLowerCase().split("-")[0];
    if (isUiLang(base)) return base;
  }
  return "en";
}

export function resolveUiLang(pref: UiLangPref): UiLang {
  return pref === "auto" ? detectUiLang() : pref;
}

/** Apply lang/dir to the document (RTL for fa/ar, LTR for en). */
export function applyDocumentLang(lang: UiLang): void {
  document.documentElement.lang = lang;
  document.documentElement.dir = isRtlLang(lang) ? "rtl" : "ltr";
}

/** Fill {name}-style placeholders in a locale string. */
export function fill(template: string, values: Record<string, string | number>): string {
  return template.replace(/\{(\w+)\}/g, (match, key: string) =>
    key in values ? String(values[key]) : match,
  );
}
