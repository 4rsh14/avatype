// Appearance settings: theme mode (pure-black default / soft-dark /
// light / system / imported custom), curated + custom accent with
// contrast validation, live preview, and theme JSON import/export.
// Everything applies immediately through App's prefs state (the
// whole window is the live preview; the preview card below shows
// the recording state next to the accent so their distinction is
// visible before dictating).
//
// Import/export route: the webview has no Tauri fs/dialog plugin,
// so import uses a file input + File.text() and export downloads a
// Blob (with copy-to-clipboard as a fallback where webview
// downloads are unavailable). No new dependency, no network.
import { useRef, useState } from "react";
import { fill, type Strings } from "./i18n";
import type { Prefs } from "./prefs";
import {
  ACCENTS,
  PRESETS,
  THEME_FILE_MAX_BYTES,
  buildExportTheme,
  isHexColor,
  resolveTheme,
  systemPrefersLight,
  validateCustomAccent,
  validateThemeText,
  type AccentChoice,
  type AccentId,
  type ThemeError,
  type ThemeModePref,
  type ThemePrefShape,
} from "./theme";

const ACCENT_LABEL_KEYS: Record<AccentId, keyof Strings> = {
  violet: "accentViolet",
  mint: "accentMint",
  blue: "accentBlue",
  amber: "accentAmber",
  rose: "accentRose",
  white: "accentWhite",
};

function errorText(t: Strings, error: ThemeError): string {
  const key = {
    tooLarge: "themeErrTooLarge",
    invalidJson: "themeErrInvalidJson",
    notObject: "themeErrNotObject",
    schemaVersion: "themeErrSchema",
    id: "themeErrId",
    name: "themeErrName",
    mode: "themeErrMode",
    missingRole: "themeErrMissingRole",
    badHex: "themeErrBadHex",
    contrast: "themeErrContrast",
    recordingDistinct: "themeErrRecording",
    radius: "themeErrRadius",
    spacing: "themeErrSpacing",
    unknownField: "themeErrUnknownField",
    author: "themeErrAuthor",
    description: "themeErrDescription",
  }[error.code] as keyof Strings;
  return fill(t[key], { detail: error.detail });
}

export function ThemeSettings({
  t,
  prefs,
  effectivePref,
  onChange,
}: {
  t: Strings;
  prefs: Prefs;
  /** Prefs with any demo override applied — what is on screen. */
  effectivePref: ThemePrefShape;
  onChange: (patch: Partial<Prefs>) => void;
}) {
  const resolved = resolveTheme(effectivePref, systemPrefersLight());
  const accentChoice = resolved.accentChoice;
  const [customHex, setCustomHex] = useState(
    accentChoice.kind === "custom" ? accentChoice.hex : resolved.colors.accent,
  );
  const [accentError, setAccentError] = useState<string | null>(null);
  const [importErrors, setImportErrors] = useState<string[]>([]);
  const [importedName, setImportedName] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const fileRef = useRef<HTMLInputElement>(null);

  const setAccent = (choice: AccentChoice) => {
    setAccentError(null);
    // Curated accents are a hue choice and adapt per brightness,
    // so they apply to both; a custom hex is validated against one
    // ground and is stored for the current brightness only.
    if (choice.kind === "custom") {
      onChange(
        resolved.mode === "dark" ? { accentDark: choice } : { accentLight: choice },
      );
    } else {
      onChange({ accentDark: choice, accentLight: choice });
    }
  };

  const applyCustomAccent = () => {
    const hex = customHex.trim().startsWith("#")
      ? customHex.trim()
      : `#${customHex.trim()}`;
    if (!isHexColor(hex)) {
      setAccentError(t.accentCustomInvalid);
      return;
    }
    // Validate against the theme's own ground (preset/custom bg),
    // not the accent-overridden colours.
    const base =
      resolved.id === "custom" && effectivePref.customTheme
        ? effectivePref.customTheme.colors
        : PRESETS[resolved.id === "custom" ? "pure-black" : resolved.id].colors;
    const check = validateCustomAccent(hex, base);
    if (!check.ok) {
      setAccentError(
        `${t.accentCustomInvalid} ${fill(t.accentContrast, { ratio: check.ratio.toFixed(2) })}`,
      );
      return;
    }
    setCustomHex(hex.toUpperCase());
    setAccent({ kind: "custom", hex: hex.toUpperCase() });
  };

  const importTheme = async (file: File) => {
    setImportedName(null);
    if (file.size > THEME_FILE_MAX_BYTES) {
      setImportErrors([t.themeErrTooLarge]);
      return;
    }
    const text = await file.text().catch(() => "");
    const result = validateThemeText(text);
    if (!result.ok) {
      // Invalid file: current theme stays exactly as it was.
      setImportErrors(result.errors.map((e) => errorText(t, e)));
      return;
    }
    setImportErrors([]);
    setImportedName(result.theme.name);
    // Show the imported theme as designed: clear the accent
    // override for its brightness.
    onChange({
      theme: "custom",
      customTheme: result.theme,
      ...(result.theme.mode === "dark"
        ? { accentDark: { kind: "preset" } as AccentChoice }
        : { accentLight: { kind: "preset" } as AccentChoice }),
    });
  };

  const exportJson = () =>
    JSON.stringify(buildExportTheme(effectivePref, systemPrefersLight()), null, 2);

  const downloadTheme = () => {
    const file = buildExportTheme(effectivePref, systemPrefersLight());
    const blob = new Blob([JSON.stringify(file, null, 2)], {
      type: "application/json",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${file.id}.avatype-theme.json`;
    a.click();
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);
  };

  const copyTheme = async () => {
    try {
      await navigator.clipboard.writeText(exportJson());
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2000);
    } catch {
      setCopied(false);
    }
  };

  const modes: { id: ThemeModePref; label: string }[] = [
    { id: "pure-black", label: t.themePureBlack },
    { id: "soft-dark", label: t.themeSoftDark },
    { id: "light", label: t.themeLight },
    { id: "system", label: t.themeSystem },
    ...(prefs.customTheme
      ? [{ id: "custom" as ThemeModePref, label: `${t.themeCustom}: ${prefs.customTheme.name}` }]
      : []),
  ];

  const swatchColors = (id: ThemeModePref) => {
    if (id === "custom" && prefs.customTheme) return prefs.customTheme.colors;
    if (id === "system") {
      return PRESETS[systemPrefersLight() ? "light" : "pure-black"].colors;
    }
    return PRESETS[id as keyof typeof PRESETS].colors;
  };

  return (
    <>
      <div className="field">
        <span>{t.theme}</span>
        <div className="theme-modes" role="radiogroup" aria-label={t.theme}>
          {modes.map((mode) => {
            const c = swatchColors(mode.id);
            const active = effectivePref.theme === mode.id;
            return (
              <button
                key={mode.id}
                type="button"
                role="radio"
                aria-checked={active}
                className={active ? "theme-mode active" : "theme-mode"}
                onClick={() => onChange({ theme: mode.id })}
              >
                <span
                  className="theme-swatch"
                  aria-hidden="true"
                  style={{ background: c.bg, borderColor: c.border }}
                >
                  <span style={{ background: c.surfaceRaised }} />
                  <span style={{ background: c.accent }} />
                  <span style={{ background: c.recording }} />
                </span>
                <span>{mode.label}</span>
              </button>
            );
          })}
        </div>
        <p className="hint">{t.themeHint}</p>
      </div>

      <div className="field">
        <span>{t.accent}</span>
        <div className="accent-row" role="radiogroup" aria-label={t.accent}>
          <button
            type="button"
            role="radio"
            aria-checked={accentChoice.kind === "preset"}
            className={accentChoice.kind === "preset" ? "accent-chip active" : "accent-chip"}
            onClick={() => setAccent({ kind: "preset" })}
          >
            {t.accentPreset}
          </button>
          {ACCENTS.map((accent) => {
            const variant = accent[resolved.mode];
            const active =
              accentChoice.kind === "curated" && accentChoice.id === accent.id;
            return (
              <button
                key={accent.id}
                type="button"
                role="radio"
                aria-checked={active}
                aria-label={t[ACCENT_LABEL_KEYS[accent.id]]}
                title={t[ACCENT_LABEL_KEYS[accent.id]]}
                className={active ? "accent-dot active" : "accent-dot"}
                style={{ background: variant.accent }}
                onClick={() => setAccent({ kind: "curated", id: accent.id })}
              />
            );
          })}
        </div>
        <div className="accent-custom">
          <label className="field">
            {t.accentCustom}
            <span className="accent-custom-inputs">
              <input
                type="color"
                aria-label={t.accentCustom}
                value={isHexColor(customHex) ? customHex : "#A78BFA"}
                onChange={(e) => setCustomHex(e.target.value.toUpperCase())}
              />
              <input
                dir="ltr"
                value={customHex}
                maxLength={7}
                onChange={(e) => setCustomHex(e.target.value)}
                aria-label={t.accentCustom}
              />
            </span>
          </label>
          <button type="button" className="btn ghost small" onClick={applyCustomAccent}>
            {t.accentCustomApply}
          </button>
        </div>
        {accentError && (
          <p className="error" role="alert">{accentError}</p>
        )}
        <p className="hint">{t.accentHint}</p>
      </div>

      <div className="theme-preview" aria-label={t.themePreview}>
        <p className="hint">{t.themePreview}</p>
        <p className="theme-preview-sample">{t.themePreviewSample}</p>
        <p className="hint">{t.themePreviewMuted}</p>
        <div className="row-actions">
          <span className="btn small theme-preview-btn" aria-hidden="true">
            {t.start}
          </span>
          <span className="phase-chip" aria-hidden="true">
            <span className="phase-dot recording" />
            {t.stateRecording}
          </span>
        </div>
      </div>

      <div className="field">
        <span>{t.themeImport}</span>
        <p className="hint">{t.themeImportHint}</p>
        <div className="row-actions">
          <button
            type="button"
            className="btn ghost small"
            onClick={() => fileRef.current?.click()}
          >
            {t.themeImport}
          </button>
          <input
            ref={fileRef}
            type="file"
            accept=".json,application/json"
            hidden
            aria-label={t.themeImport}
            onChange={(e) => {
              const file = e.target.files?.[0];
              e.target.value = "";
              if (file) void importTheme(file);
            }}
          />
          <button type="button" className="btn ghost small" onClick={downloadTheme}>
            {t.themeExport}
          </button>
          <button type="button" className="btn ghost small" onClick={copyTheme}>
            {copied ? t.copied : t.themeCopyJson}
          </button>
        </div>
        {importedName && (
          <p role="status">{fill(t.themeImported, { name: importedName })}</p>
        )}
        {importErrors.length > 0 && (
          <div role="alert">
            <p className="error">{t.themeImportFailed}</p>
            <ul className="theme-errors">
              {importErrors.map((message, i) => (
                <li key={i} className="error">{message}</li>
              ))}
            </ul>
          </div>
        )}
      </div>
    </>
  );
}
