import { strings, type UiLang } from "./i18n";
import { DICTATION_LANGUAGES } from "./languages";
import type { PackInfo } from "./types";

export const LANG_BY_CODE = new Map(DICTATION_LANGUAGES.map((l) => [l.code, l]));

/** Pack languages in display order: Persian first, then English,
 *  then the rest in manifest order (fa/en are first-class here). */
export function orderedPackLanguages(pack: PackInfo): string[] {
  const rank = (code: string) => (code === "fa" ? 0 : code === "en" ? 1 : 2);
  return [...pack.languages].sort((a, b) => rank(a) - rank(b));
}

export function packTitle(pack: PackInfo, uiLang: UiLang): string {
  return orderedPackLanguages(pack)
    .map((code) => {
      const l = LANG_BY_CODE.get(code);
      if (!l) return code;
      return uiLang === "en" ? l.english : l.native;
    })
    .join(" + ");
}

/** Human description derived from pack composition (the manifest
 *  carries no description metadata). */
export function packDescription(pack: PackInfo, uiLang: UiLang): string {
  const t = strings[uiLang];
  const codes = orderedPackLanguages(pack);
  const names = codes.map((code) => {
    const l = LANG_BY_CODE.get(code);
    return l ? (uiLang === "en" ? l.english : l.native) : code;
  });
  const joiner = uiLang === "en" ? ", " : "، ";
  if (pack.default) return t.packDescDefault;
  if (codes.length === 1 && codes[0] === "fa") return t.packDescPersianOnly;
  if (codes.length === 1) return t.packDescSingle.replace("{name}", names[0]);
  let desc = t.packDescMulti
    .replace("{n}", String(codes.length))
    .replace("{langs}", names.join(joiner));
  if (codes.includes("en") && !codes.includes("fa")) desc += t.packDescWithEnglish;
  return desc;
}

export function formatPackSize(bytes: number, uiLang: UiLang): string {
  return `${(bytes / 1e6).toFixed(0)} ${strings[uiLang].megabytes}`;
}
