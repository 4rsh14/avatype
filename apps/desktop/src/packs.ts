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

// ------------------------------------------------ multi-pack coverage
// A language can be covered by several packs (en by four, fa/bn by
// two) and one pack serves many languages. Availability is derived:
// a language is usable when ANY covering pack is installed. The
// backend `list_packs` already returns exactly one PackInfo per
// manifest pack with all of its languages; these pure helpers are
// the frontend mirror of core `packs_for_language` /
// `language_availability` / `pack_for_language`.

/** Every pack covering `lang`, smallest download first (stable, so
 *  ties keep manifest order like core). Empty for unknown codes. */
export function coveringPacks(packs: PackInfo[], lang: string): PackInfo[] {
  return packs
    .filter((p) => p.languages.includes(lang))
    .sort((a, b) => a.total_bytes - b.total_bytes);
}

/** True when at least one installed pack covers `lang`, so no
 *  download may be offered for that language. */
export function languageAvailable(packs: PackInfo[], lang: string): boolean {
  return coveringPacks(packs, lang).some((p) => p.installed);
}

/** The pack that should serve `lang`: the current pack when it is
 *  installed and covering (never churn a working selection), else
 *  the smallest installed covering pack (reuse, zero download),
 *  else the smallest covering pack (the one a download would
 *  fetch). `null` when no pack covers `lang`. */
export function resolvePackForLanguage(
  packs: PackInfo[],
  lang: string,
  currentPackId?: string,
): PackInfo | null {
  const covering = coveringPacks(packs, lang);
  const current = covering.find((p) => p.id === currentPackId);
  if (current?.installed) return current;
  return covering.find((p) => p.installed) ?? covering[0] ?? null;
}

/** Every dictation language usable offline right now: the union of
 *  installed packs' languages, in registry order. */
export function availableLanguages(packs: PackInfo[]): string[] {
  return DICTATION_LANGUAGES.filter((l) => languageAvailable(packs, l.code)).map(
    (l) => l.code,
  );
}

/** Onboarding recommendation for the chosen spoken languages.
 *  Prefers an installed pack covering all of them; when each is
 *  already covered by some installed pack (even different ones) an
 *  installed pack is recommended instead of offering a redundant
 *  download; otherwise the smallest pack covering all of them,
 *  falling back to the default pack. */
export function recommendedPack(packs: PackInfo[], codes: string[]): PackInfo | null {
  const coveringAll = packs
    .filter((p) => codes.every((code) => p.languages.includes(code)))
    .sort((a, b) => a.total_bytes - b.total_bytes);
  const installedCoveringAll = coveringAll.find((p) => p.installed);
  if (installedCoveringAll) return installedCoveringAll;
  if (codes.length > 0 && codes.every((code) => languageAvailable(packs, code))) {
    const first = resolvePackForLanguage(packs, codes[0]);
    if (first?.installed) return first;
  }
  return coveringAll[0] ?? packs.find((p) => p.default) ?? packs[0] ?? null;
}

/** Effective pack for a persisted (pack, language) selection: the
 *  selected pack when installed; otherwise, for an explicit
 *  language, the smallest installed pack covering it; for "auto",
 *  the smallest installed pack covering every language of the
 *  selected pack (so auto-detection scope is preserved). Falls back
 *  to the selected pack (download target) when nothing installed
 *  can serve the selection. Mirrors the Tauri `normalize_selection`. */
export function resolveSelectionPack(
  packs: PackInfo[],
  packId: string,
  lang: string,
): PackInfo | null {
  const selected = packs.find((p) => p.id === packId) ?? null;
  if (selected?.installed) return selected;
  if (lang !== "auto") {
    const resolved = resolvePackForLanguage(packs, lang, packId);
    if (resolved?.installed) return resolved;
    return selected ?? resolved;
  }
  if (selected) {
    const superset = packs
      .filter(
        (p) =>
          p.installed &&
          selected.languages.every((code) => p.languages.includes(code)),
      )
      .sort((a, b) => a.total_bytes - b.total_bytes)[0];
    if (superset) return superset;
  }
  return selected;
}
