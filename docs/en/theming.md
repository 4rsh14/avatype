# AvaType theming — presets, theme files, and the agent guideline (0.5.2)

[فارسی](../fa/theming.md)

Since 0.5.2 AvaType's default look is **pure black premium**:
`#000000` background, very dark gray surfaces, white text, and the
violet brand colour demoted to a small accent (logo, record
button). The purple-gradient look is gone as a default everywhere:
Android app and keyboard, desktop Voice Studio / Mini Studio /
overlay, iOS, and the project page.

## Modes and accents

| Mode | What it is |
|---|---|
| `pure-black` | Default dark. True black, maximum contrast. |
| `soft-dark` | Night dark with lower glare (`#121212` base). |
| `light` | Day theme (`#FAFAFA` base). |
| `system` | Follows the OS: dark → pure-black, light → light. |
| `dynamic` | Android 12+ Material You wallpaper colours (Android only). |
| `custom` | An imported theme file (below). |

Curated accents: violet `#A78BFA`, mint `#2DD4BF`, blue `#60A5FA`,
amber `#FBBF24`, rose `#FB7185`, white `#FFFFFF` (near-black on
light themes), plus a custom hex colour where the platform allows
it, contrast-checked before it applies. Android and desktop have a
settings picker with live preview; iOS offers the four non-dynamic
modes and curated accents (no custom import in the keyboard
extension — a stated limit, not a silent gap).

Migration: an existing explicit light/system choice is respected;
the old near-black dark and "no choice" both land on pure-black.
Soft-dark is a new opt-in nobody is silently moved to.

The **recording state is semantic**: its colour must stay clearly
distinct from the accent and from danger in every mode. If an
accent would collide (for example the mint accent equals the
default recording mint), recording switches to a fallback colour,
and it always also carries non-colour cues (pulsing dot, square
stop icon, text label).

Preset contrast (WCAG ratios): pure-black text/bg 21.00,
textMuted/bg 10.59, onAccent/accent 6.94, recording/bg 11.28;
soft-dark 16.73 / 10.74 / 6.94 / 10.06; light 18.09 / 9.33 /
6.06 / 5.24. All shipped presets meet WCAG AA for text.

## Theme files (customization as data)

A theme is one JSON file — data only, never code, never a URL to
fetch, capped at 64 KiB. Applying one never requires rebuilding
or code changes.

```json
{
  "schemaVersion": 1,
  "id": "graphite",
  "name": "Graphite",
  "mode": "dark",
  "colors": {
    "bg": "#0E0E0E", "surface": "#171717",
    "surfaceRaised": "#202020", "border": "#2E2E2E",
    "text": "#F5F5F5", "textMuted": "#C9C9C9",
    "textFaint": "#9C9C9C", "accent": "#FFFFFF",
    "accentStrong": "#FFFFFF", "onAccent": "#111111",
    "focus": "#FFFFFF", "recording": "#2DD4BF",
    "success": "#34D399", "warning": "#FBBF24",
    "danger": "#F87171"
  },
  "radius": { "small": 8, "medium": 12, "large": 16 },
  "spacing": { "unit": 4 },
  "author": "AvaType",
  "description": "Monochrome graphite, white accent."
}
```

Rules enforced by every importer (app, CLI, MCP — same validator
in `avatype-core`):

- `schemaVersion` must be `1`; `id` is a slug `[a-z0-9-]`, 1–64
  chars, and may not shadow a preset id when installed.
- All 15 colour roles are required, `#RRGGBB` only, no unknown
  roles or fields. `mode` (`dark`/`light`) must agree with the
  background/text luminance.
- Contrast minimums: text/bg, text/surface, textMuted/bg and
  onAccent/accent ≥ 4.5; textFaint/bg and recording/bg ≥ 3.0.
- Recording must be distinguishable: CIELAB ΔE ≥ 25 from both
  accent and danger (presets measure 93–102).
- `radius` values 0–64 with small ≤ medium ≤ large;
  `spacing.unit` 2–16.
- Invalid themes are rejected with a specific error and the
  current theme is left untouched.

Example themes ship in
[`brand/themes/`](../../brand/themes/): `warm-paper` (light
cream/terracotta), `deep-ocean` (dark navy/sky) and `graphite`
(monochrome). The token source of truth is
[`brand/tokens.json`](../../brand/tokens.json).

Import/export: Android (file picker, paste JSON, share) and
desktop (file import, download, copy JSON) in Settings →
Appearance. The agent binary stores selections under
`<data-dir>/themes/` (`current.json` plus one `<id>.json` per
custom theme, written atomically, re-validated on read).

## Agent guideline — designing a theme for a user

When a user asks their agent to restyle AvaType ("make it like
X app", "warmer", "easier on my eyes at night"):

1. **Start from a preset**, not from scratch: export `pure-black`,
   `soft-dark` or `light`, then change roles. Keep the semantic
   colours (recording/success/warning/danger) unless the user
   explicitly wants them changed — and even then keep the rules
   below.
2. **Respect the roles.** `bg` is the page, `surface` cards,
   `surfaceRaised` keys/popovers, `border` hairlines, `text` /
   `textMuted` / `textFaint` the text hierarchy, `accent` the one
   brand/action colour, `onAccent` text on accent. One accent;
   gradients are not part of the format on purpose.
3. **Validate before applying**:
   `avatype-agent theme validate my-theme.json` prints the
   contrast table, or use the MCP `validate_theme` tool. Fix
   every error it reports; do not argue with the contrast rules.
4. **Preview with the user**: apply via
   `avatype-agent theme apply my-theme.json` (or MCP
   `apply_theme` with `confirm: true`), let the user look, and
   iterate on the file. `theme list` / `list_theme_presets`
   shows presets, installed customs and the current selection;
   `theme export` / `export_theme` writes the current theme back
   out as a starting point.
5. **Never** put URLs, scripts or extra fields in a theme file,
   never ask the user to disable validation, and never make the
   recording colour look like the accent — the validator rejects
   it, and the user must always be able to tell recording from
   idle at a glance.

CLI summary: `avatype-agent theme list|current|validate <file>|`
`apply <preset-id|file|custom-id>|export [id|current]`
(`--json` supported). MCP tools (31 total since 0.5.2):
`validate_theme`, `list_theme_presets`, `apply_theme`,
`export_theme`. The MCP server remains off-by-default STDIO with
no network listener; theme content is passed as data, never as a
path the server would read outside its allowed roots.
