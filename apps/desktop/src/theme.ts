// AvaType theme system (pure-black default).
//
// Source of truth for the values here is brand/tokens.json; this
// module mirrors the shipped presets/accents for the desktop
// frontend and implements the shared theme-file contract:
//
//   { schemaVersion: 1, id, name, mode: "dark" | "light",
//     colors: { 15 roles, "#RRGGBB" },
//     radius?: { small, medium, large }, spacing?: { unit } }
//
// A theme file is data only: size-capped, never fetched, never
// executed. Validation requires every role, #RRGGBB hex, WCAG
// contrast minimums (text/bg, text/surface, textMuted/bg and
// onAccent/accent >= 4.5; textFaint/bg and recording/bg >= 3) and a
// recording colour clearly distinct from accent and danger
// (CIELAB delta-E >= 25, same rule as avatype-core). Invalid themes are rejected
// without touching the current theme.
//
// Recording stays distinguishable for every accent choice: when an
// accent (e.g. curated mint) would collide with the recording
// colour, recording switches to the first alternate that is
// distinct from both accent and danger. The recording state also
// always carries non-colour cues (pulsing dot, square stop icon,
// text label), so it never relies on hue alone.

export type Brightness = "dark" | "light";
export type PresetId = "pure-black" | "soft-dark" | "light";
export type ThemeModePref = PresetId | "system" | "custom";
export type AccentId = "violet" | "mint" | "blue" | "amber" | "rose" | "white";

export const COLOR_ROLES = [
  "bg",
  "surface",
  "surfaceRaised",
  "border",
  "text",
  "textMuted",
  "textFaint",
  "accent",
  "accentStrong",
  "onAccent",
  "focus",
  "recording",
  "success",
  "warning",
  "danger",
] as const;
export type ColorRole = (typeof COLOR_ROLES)[number];
export type ThemeColors = Record<ColorRole, string>;

export interface ThemeRadius {
  small: number;
  medium: number;
  large: number;
}

export interface ThemeFile {
  schemaVersion: 1;
  id: string;
  name: string;
  mode: Brightness;
  colors: ThemeColors;
  radius?: ThemeRadius;
  spacing?: { unit: number };
  author?: string;
  description?: string;
}

export type AccentChoice =
  | { kind: "preset" }
  | { kind: "curated"; id: AccentId }
  | { kind: "custom"; hex: string };

export interface ThemePrefShape {
  theme: ThemeModePref;
  accentDark: AccentChoice;
  accentLight: AccentChoice;
  customTheme: ThemeFile | null;
}

export const THEME_FILE_MAX_BYTES = 64 * 1024;
export const RECORDING_MIN_DISTANCE = 25; // CIELAB delta-E
export const DEFAULT_RADIUS: ThemeRadius = { small: 14, medium: 20, large: 28 };
export const DEFAULT_SPACING_UNIT = 4;

export const PRESETS: Record<PresetId, { mode: Brightness; colors: ThemeColors }> = {
  "pure-black": {
    mode: "dark",
    colors: {
      bg: "#000000", surface: "#0A0A0A", surfaceRaised: "#141414",
      border: "#262626", text: "#FFFFFF", textMuted: "#B8B8B8",
      textFaint: "#8A8A8A", accent: "#A78BFA", accentStrong: "#C4B5FD",
      onAccent: "#140A2E", focus: "#C4B5FD", recording: "#2DD4BF",
      success: "#34D399", warning: "#FBBF24", danger: "#F87171",
    },
  },
  "soft-dark": {
    mode: "dark",
    colors: {
      bg: "#121212", surface: "#1B1B1B", surfaceRaised: "#242424",
      border: "#333333", text: "#F2F2F2", textMuted: "#C4C4C4",
      textFaint: "#9A9A9A", accent: "#A78BFA", accentStrong: "#C4B5FD",
      onAccent: "#140A2E", focus: "#C4B5FD", recording: "#2DD4BF",
      success: "#34D399", warning: "#FBBF24", danger: "#F87171",
    },
  },
  light: {
    mode: "light",
    colors: {
      bg: "#FAFAFA", surface: "#FFFFFF", surfaceRaised: "#FFFFFF",
      border: "#D9D9D9", text: "#111111", textMuted: "#444444",
      textFaint: "#666666", accent: "#6D4AC8", accentStrong: "#55339E",
      onAccent: "#FFFFFF", focus: "#55339E", recording: "#0F766E",
      success: "#047857", warning: "#92400E", danger: "#B91C1C",
    },
  },
};

interface AccentVariant {
  accent: string;
  accentStrong: string;
  onAccent: string;
}

// Curated accents. The dark values are the shared contract set; the
// light values are darker adaptations of the same hues so accent
// text and on-accent text keep WCAG AA contrast on a light ground
// ("white" becomes near-black mono in light mode — white on white
// would be invisible).
export const ACCENTS: { id: AccentId; dark: AccentVariant; light: AccentVariant }[] = [
  {
    id: "violet",
    dark: { accent: "#A78BFA", accentStrong: "#C4B5FD", onAccent: "#140A2E" },
    light: { accent: "#6D4AC8", accentStrong: "#55339E", onAccent: "#FFFFFF" },
  },
  {
    id: "mint",
    dark: { accent: "#2DD4BF", accentStrong: "#5EEAD4", onAccent: "#000000" },
    light: { accent: "#0F766E", accentStrong: "#115E59", onAccent: "#FFFFFF" },
  },
  {
    id: "blue",
    dark: { accent: "#60A5FA", accentStrong: "#93C5FD", onAccent: "#000000" },
    light: { accent: "#1D4ED8", accentStrong: "#1E40AF", onAccent: "#FFFFFF" },
  },
  {
    id: "amber",
    dark: { accent: "#FBBF24", accentStrong: "#FCD34D", onAccent: "#000000" },
    light: { accent: "#92400E", accentStrong: "#78350F", onAccent: "#FFFFFF" },
  },
  {
    id: "rose",
    dark: { accent: "#FB7185", accentStrong: "#FDA4AF", onAccent: "#000000" },
    light: { accent: "#BE123C", accentStrong: "#9F1239", onAccent: "#FFFFFF" },
  },
  {
    id: "white",
    dark: { accent: "#FFFFFF", accentStrong: "#FFFFFF", onAccent: "#000000" },
    light: { accent: "#111111", accentStrong: "#000000", onAccent: "#FFFFFF" },
  },
];

// Fallback recording colours, tried in order when the accent would
// collide with the theme's recording colour.
// Fuchsia/violet first: sky blue is too close to mint in RGB space
// and pink too close to danger red to pass the distance rule.
const RECORDING_ALTERNATES: Record<Brightness, string[]> = {
  dark: ["#2DD4BF", "#E879F9", "#38BDF8", "#FACC15", "#A3E635"],
  light: ["#0F766E", "#7C3AED", "#0369A1", "#A16207", "#4D7C0F"],
};

/* ---------------- colour maths ---------------- */

const HEX_RE = /^#[0-9a-fA-F]{6}$/;

export function isHexColor(value: unknown): value is string {
  return typeof value === "string" && HEX_RE.test(value);
}

export function normalizeHex(hex: string): string {
  return hex.toUpperCase();
}

function rgb(hex: string): [number, number, number] {
  return [
    parseInt(hex.slice(1, 3), 16),
    parseInt(hex.slice(3, 5), 16),
    parseInt(hex.slice(5, 7), 16),
  ];
}

function toHex(r: number, g: number, b: number): string {
  const part = (v: number) =>
    Math.round(Math.min(255, Math.max(0, v))).toString(16).padStart(2, "0");
  return `#${part(r)}${part(g)}${part(b)}`.toUpperCase();
}

/** Mix `hex` toward `target` by `amount` (0..1). */
export function mix(hex: string, target: string, amount: number): string {
  const [r1, g1, b1] = rgb(hex);
  const [r2, g2, b2] = rgb(target);
  return toHex(
    r1 + (r2 - r1) * amount,
    g1 + (g2 - g1) * amount,
    b1 + (b2 - b1) * amount,
  );
}

export function withAlpha(hex: string, alpha: number): string {
  const [r, g, b] = rgb(hex);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

function luminance(hex: string): number {
  const channel = (v: number) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };
  const [r, g, b] = rgb(hex);
  return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
}

/** WCAG 2.x contrast ratio, 1..21. */
export function contrastRatio(a: string, b: string): number {
  const la = luminance(a);
  const lb = luminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

/** CIELAB delta-E*ab between two hex colours (core rule: >= 25). */
export function colorDistance(a: string, b: string): number {
  const lab = (hex: string): [number, number, number] => {
    const lin = rgb(hex).map((v) => {
      const c = v / 255;
      return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
    });
    const [r, g, bl] = lin;
    const xyz = [
      (r * 0.4124 + g * 0.3576 + bl * 0.1805) / 0.95047,
      r * 0.2126 + g * 0.7152 + bl * 0.0722,
      (r * 0.0193 + g * 0.1192 + bl * 0.9505) / 1.08883,
    ];
    const f = xyz.map((t) =>
      t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116,
    );
    return [116 * f[1] - 16, 500 * (f[0] - f[1]), 200 * (f[1] - f[2])];
  };
  const [l1, a1, b1] = lab(a);
  const [l2, a2, b2] = lab(b);
  return Math.hypot(l1 - l2, a1 - a2, b1 - b2);
}

/** Black or white, whichever reads better on `hex`. Always >= ~4.58. */
export function bestInk(hex: string): string {
  return contrastRatio("#000000", hex) >= contrastRatio("#FFFFFF", hex)
    ? "#000000"
    : "#FFFFFF";
}

/* ---------------- validation ---------------- */

export interface ThemeError {
  code:
    | "tooLarge"
    | "invalidJson"
    | "notObject"
    | "schemaVersion"
    | "id"
    | "name"
    | "mode"
    | "missingRole"
    | "badHex"
    | "contrast"
    | "recordingDistinct"
    | "radius"
    | "spacing"
    | "unknownField"
    | "author"
    | "description";
  /** Role / pair / value the error is about, for the UI message. */
  detail: string;
}

export type ThemeValidation =
  | { ok: true; theme: ThemeFile }
  | { ok: false; errors: ThemeError[] };

const CONTRAST_RULES: { fg: ColorRole; bg: ColorRole; min: number }[] = [
  { fg: "text", bg: "bg", min: 4.5 },
  { fg: "text", bg: "surface", min: 4.5 },
  { fg: "textMuted", bg: "bg", min: 4.5 },
  { fg: "onAccent", bg: "accent", min: 4.5 },
  { fg: "textFaint", bg: "bg", min: 3 },
  { fg: "recording", bg: "bg", min: 3 },
];

export function validateThemeFile(value: unknown): ThemeValidation {
  const errors: ThemeError[] = [];
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    return { ok: false, errors: [{ code: "notObject", detail: "" }] };
  }
  const raw = value as Record<string, unknown>;

  // Same field allowlist as avatype-core: unknown keys are
  // rejected so a typo cannot silently drop a role, and the
  // optional author/description metadata is accepted.
  const ALLOWED_FIELDS = [
    "schemaVersion", "id", "name", "mode", "colors",
    "radius", "spacing", "author", "description",
  ];
  for (const key of Object.keys(raw)) {
    if (!ALLOWED_FIELDS.includes(key)) {
      errors.push({ code: "unknownField", detail: key });
    }
  }
  const optionalText = (
    field: "author" | "description",
    maxChars: number,
  ): string | undefined => {
    const v = raw[field];
    if (v === undefined) return undefined;
    if (
      typeof v !== "string" || v.trim().length === 0 ||
      v.length > maxChars || /[\u0000-\u001f\u007f]/.test(v)
    ) {
      errors.push({ code: field, detail: "" });
      return undefined;
    }
    return v;
  };
  const author = optionalText("author", 80);
  const description = optionalText("description", 500);

  if (raw.schemaVersion !== 1) {
    errors.push({ code: "schemaVersion", detail: String(raw.schemaVersion ?? "") });
  }
  const id = raw.id;
  if (typeof id !== "string" || !/^[a-z0-9]([a-z0-9-]{0,62}[a-z0-9])?$/.test(id) || id.includes("--")) {
    errors.push({ code: "id", detail: typeof id === "string" ? id : "" });
  }
  const name = raw.name;
  if (typeof name !== "string" || name.trim().length === 0 || name.length > 80) {
    errors.push({ code: "name", detail: "" });
  }
  const mode = raw.mode;
  if (mode !== "dark" && mode !== "light") {
    errors.push({ code: "mode", detail: typeof mode === "string" ? mode : "" });
  }

  const rawColors =
    typeof raw.colors === "object" && raw.colors !== null && !Array.isArray(raw.colors)
      ? (raw.colors as Record<string, unknown>)
      : {};
  for (const key of Object.keys(rawColors)) {
    if (!(COLOR_ROLES as readonly string[]).includes(key)) {
      errors.push({ code: "unknownField", detail: `colors.${key}` });
    }
  }
  const colors = {} as ThemeColors;
  let colorsComplete = true;
  for (const role of COLOR_ROLES) {
    const v = rawColors[role];
    if (v === undefined) {
      errors.push({ code: "missingRole", detail: role });
      colorsComplete = false;
    } else if (!isHexColor(v)) {
      errors.push({ code: "badHex", detail: role });
      colorsComplete = false;
    } else {
      colors[role] = normalizeHex(v);
    }
  }

  let radius: ThemeRadius | undefined;
  if (raw.radius !== undefined) {
    const r = raw.radius as Record<string, unknown> | null;
    const okRadius =
      typeof r === "object" && r !== null &&
      Object.keys(r).every((k) =>
        ["small", "medium", "large"].includes(k),
      ) &&
      (["small", "medium", "large"] as const).every(
        (k) => typeof r[k] === "number" && Number.isFinite(r[k]) && r[k] >= 0 && r[k] <= 64,
      ) &&
      (r.small as number) <= (r.medium as number) &&
      (r.medium as number) <= (r.large as number);
    if (!okRadius) {
      errors.push({ code: "radius", detail: "" });
    } else {
      radius = {
        small: r.small as number,
        medium: r.medium as number,
        large: r.large as number,
      };
    }
  }

  let spacing: { unit: number } | undefined;
  if (raw.spacing !== undefined) {
    const s = raw.spacing as Record<string, unknown> | null;
    const unit = typeof s === "object" && s !== null ? s.unit : undefined;
    if (
      typeof s === "object" && s !== null &&
      Object.keys(s).some((k) => k !== "unit")
    ) {
      errors.push({ code: "unknownField", detail: "spacing" });
    }
    if (typeof unit !== "number" || !Number.isFinite(unit) || unit < 2 || unit > 16) {
      errors.push({ code: "spacing", detail: "" });
    } else {
      spacing = { unit };
    }
  }

  if (colorsComplete) {
    for (const rule of CONTRAST_RULES) {
      const ratio = contrastRatio(colors[rule.fg], colors[rule.bg]);
      if (ratio < rule.min) {
        errors.push({
          code: "contrast",
          detail: `${rule.fg}/${rule.bg} ${ratio.toFixed(2)} < ${rule.min}`,
        });
      }
    }
    if (
      colorDistance(colors.recording, colors.accent) < RECORDING_MIN_DISTANCE ||
      colorDistance(colors.recording, colors.danger) < RECORDING_MIN_DISTANCE
    ) {
      errors.push({ code: "recordingDistinct", detail: colors.recording });
    }
  }

  if (errors.length > 0) return { ok: false, errors };
  const theme: ThemeFile = {
    schemaVersion: 1,
    id: id as string,
    name: (name as string).trim(),
    mode: mode as Brightness,
    colors,
  };
  if (radius) theme.radius = radius;
  if (spacing) theme.spacing = spacing;
  if (author) theme.author = author;
  if (description) theme.description = description;
  return { ok: true, theme };
}

/** Validate theme JSON text (size cap enforced before parsing). */
export function validateThemeText(text: string): ThemeValidation {
  if (new TextEncoder().encode(text).length > THEME_FILE_MAX_BYTES) {
    return { ok: false, errors: [{ code: "tooLarge", detail: "" }] };
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return { ok: false, errors: [{ code: "invalidJson", detail: "" }] };
  }
  return validateThemeFile(parsed);
}

/** Validate a user-picked custom accent against the current ground. */
export function validateCustomAccent(
  hex: string,
  base: ThemeColors,
): { ok: true; ratio: number } | { ok: false; ratio: number } {
  if (!isHexColor(hex)) return { ok: false, ratio: 0 };
  const ratio = contrastRatio(normalizeHex(hex), base.bg);
  return ratio >= 3 ? { ok: true, ratio } : { ok: false, ratio };
}

/* ---------------- resolution ---------------- */

export interface ResolvedTheme {
  /** Preset id, or "custom" for an imported theme. */
  id: PresetId | "custom";
  mode: Brightness;
  colors: ThemeColors;
  radius: ThemeRadius;
  spacingUnit: number;
  /** Imported theme name, when id is "custom". */
  name: string | null;
  accentChoice: AccentChoice;
}

function accentVariant(
  choice: AccentChoice,
  mode: Brightness,
  base: ThemeColors,
): AccentVariant | null {
  if (choice.kind === "preset") return null;
  if (choice.kind === "curated") {
    const found = ACCENTS.find((a) => a.id === choice.id);
    return found ? found[mode] : null;
  }
  const accent = normalizeHex(choice.hex);
  // accentStrong carries accent-coloured text, so walk it toward
  // white (dark ground) or black (light ground) until it meets AA
  // against the background; focus follows accentStrong.
  const target = mode === "dark" ? "#FFFFFF" : "#000000";
  let strong = accent;
  for (let step = 0; step < 20 && contrastRatio(strong, base.bg) < 4.5; step++) {
    strong = mix(strong, target, 0.18);
  }
  return { accent, accentStrong: strong, onAccent: bestInk(accent) };
}

/** Keep recording distinct from accent/danger after an accent change. */
function ensureRecordingDistinct(colors: ThemeColors, mode: Brightness): ThemeColors {
  const distinct = (rec: string) =>
    colorDistance(rec, colors.accent) >= RECORDING_MIN_DISTANCE &&
    colorDistance(rec, colors.danger) >= RECORDING_MIN_DISTANCE;
  if (distinct(colors.recording)) return colors;
  const candidates = RECORDING_ALTERNATES[mode].filter(
    (c) => distinct(c) && contrastRatio(c, colors.bg) >= 3,
  );
  const pick =
    candidates[0] ??
    [...RECORDING_ALTERNATES[mode]].sort(
      (a, b) =>
        Math.min(colorDistance(b, colors.accent), colorDistance(b, colors.danger)) -
        Math.min(colorDistance(a, colors.accent), colorDistance(a, colors.danger)),
    )[0];
  return { ...colors, recording: pick };
}

export function effectiveColors(
  base: ThemeColors,
  mode: Brightness,
  choice: AccentChoice,
): ThemeColors {
  const variant = accentVariant(choice, mode, base);
  const withAccent = variant
    ? {
        ...base,
        accent: variant.accent,
        accentStrong: variant.accentStrong,
        onAccent: variant.onAccent,
        focus: variant.accentStrong,
      }
    : { ...base };
  return ensureRecordingDistinct(withAccent, mode);
}

export function systemPrefersLight(): boolean {
  return (
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-color-scheme: light)").matches
  );
}

export function resolveTheme(pref: ThemePrefShape, prefersLight: boolean): ResolvedTheme {
  if (pref.theme === "custom" && pref.customTheme) {
    const custom = pref.customTheme;
    const choice = custom.mode === "dark" ? pref.accentDark : pref.accentLight;
    return {
      id: "custom",
      mode: custom.mode,
      colors: effectiveColors(custom.colors, custom.mode, choice),
      radius: custom.radius ?? DEFAULT_RADIUS,
      spacingUnit: custom.spacing?.unit ?? DEFAULT_SPACING_UNIT,
      name: custom.name,
      accentChoice: choice,
    };
  }
  const presetId: PresetId =
    pref.theme === "soft-dark" || pref.theme === "light"
      ? pref.theme
      : pref.theme === "system"
        ? prefersLight
          ? "light"
          : "pure-black"
        : "pure-black";
  const preset = PRESETS[presetId];
  const choice = preset.mode === "dark" ? pref.accentDark : pref.accentLight;
  return {
    id: presetId,
    mode: preset.mode,
    colors: effectiveColors(preset.colors, preset.mode, choice),
    radius: DEFAULT_RADIUS,
    spacingUnit: DEFAULT_SPACING_UNIT,
    name: null,
    accentChoice: choice,
  };
}

/** The theme file representing what is currently on screen. */
export function buildExportTheme(pref: ThemePrefShape, prefersLight: boolean): ThemeFile {
  const resolved = resolveTheme(pref, prefersLight);
  const presetNames: Record<PresetId, string> = {
    "pure-black": "Pure Black",
    "soft-dark": "Soft Dark",
    light: "Light",
  };
  const accentSuffix =
    resolved.accentChoice.kind === "curated"
      ? `-${resolved.accentChoice.id}`
      : resolved.accentChoice.kind === "custom"
        ? "-custom-accent"
        : "";
  const file: ThemeFile = {
    schemaVersion: 1,
    id:
      resolved.id === "custom"
        ? (pref.customTheme?.id ?? "custom") + accentSuffix
        : resolved.id + accentSuffix,
    name:
      resolved.id === "custom"
        ? (resolved.name ?? "Custom")
        : presetNames[resolved.id],
    mode: resolved.mode,
    colors: resolved.colors,
    radius: resolved.radius,
    spacing: { unit: resolved.spacingUnit },
  };
  return file;
}

/* ---------------- applying to the document ---------------- */

/**
 * Paint a resolved theme as CSS variables on <html>. styles.css /
 * overlay.css carry the pure-black values as the no-JS default;
 * these inline variables are the live source once JS runs, so
 * accent overrides and imported themes need no extra stylesheets.
 */
export function applyResolvedTheme(resolved: ResolvedTheme): void {
  const root = document.documentElement;
  const c = resolved.colors;
  root.dataset.theme = resolved.id;
  root.dataset.mode = resolved.mode;
  root.style.colorScheme = resolved.mode;
  const vars: Record<string, string> = {
    "--bg": c.bg,
    "--surface": c.surface,
    "--surface-2": c.surfaceRaised,
    "--surface-3": mix(c.surfaceRaised, c.text, 0.07),
    "--border": c.border,
    "--text": c.text,
    "--muted": c.textMuted,
    "--faint": c.textFaint,
    "--accent": c.accent,
    "--accent-strong": c.accentStrong,
    "--accent-ink": c.onAccent,
    "--accent-soft": withAlpha(c.accent, resolved.mode === "dark" ? 0.14 : 0.1),
    "--focus": c.focus,
    "--recording": c.recording,
    "--recording-ink": bestInk(c.recording),
    "--success": c.success,
    "--success-ink": bestInk(c.success),
    "--warn": c.warning,
    "--danger": c.danger,
    "--danger-ink": bestInk(c.danger),
    "--shadow":
      resolved.mode === "dark"
        ? "0 18px 44px rgba(0, 0, 0, 0.55)"
        : "0 18px 44px rgba(17, 17, 17, 0.16)",
    "--radius": `${resolved.radius.medium}px`,
    "--radius-s": `${resolved.radius.small}px`,
    "--radius-l": `${resolved.radius.large}px`,
    "--space-unit": `${resolved.spacingUnit}px`,
  };
  for (const [name, value] of Object.entries(vars)) {
    root.style.setProperty(name, value);
  }
}

export function applyThemePref(pref: ThemePrefShape): ResolvedTheme {
  const resolved = resolveTheme(pref, systemPrefersLight());
  applyResolvedTheme(resolved);
  return resolved;
}

/** Parse a stored accent choice defensively (prefs migration). */
export function parseAccentChoice(value: unknown): AccentChoice {
  if (typeof value === "object" && value !== null) {
    const raw = value as Record<string, unknown>;
    if (
      raw.kind === "curated" &&
      ACCENTS.some((a) => a.id === raw.id)
    ) {
      return { kind: "curated", id: raw.id as AccentId };
    }
    if (raw.kind === "custom" && isHexColor(raw.hex)) {
      return { kind: "custom", hex: normalizeHex(raw.hex) };
    }
  }
  return { kind: "preset" };
}
