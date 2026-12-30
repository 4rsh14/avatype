# AvaType brand assets (pure-black theme system)

The mark is a **voiceprint**: five vertical waveform bars rising to
an A-like peak (heights 132/220/316/220/132, bar width 58, on a
512 grid), resolving
into a transcript line with a cursor dot — speech becoming text.
Original geometry, drawn from constants in `build_assets.py`; no
icon-library microphone, no stock glyph.

## Files

| File | Use |
|---|---|
| `logo-primary.svg` | Dark tile; app icons, avatars, dark surfaces |
| `logo-symbol.svg` | Transparent symbol, accent bars |
| `logo-dark.svg` | Transparent, for dark backgrounds (mint dot) |
| `logo-light.svg` | Transparent, for light backgrounds (deep violet) |
| `logo-mono.svg` | `currentColor`; print, embossing, themed icons |
| `logo-recording.svg` | Animated recording state (see below) |
| `wordmark-dark.svg` | Symbol + AvaType + آواتایپ, for dark backgrounds |
| `wordmark-light.svg` | Symbol + AvaType + آواتایپ, for light backgrounds |
| `png/` | Raster renders (16–1024) of primary/symbol/light |
| `tokens.json`, `tokens.css` | Design tokens; see `docs/en/design-system.md` |
| `build_assets.py` | Regenerates all of the above + platform icons + site favicon/OG |

Wordmark text uses the brand font stacks (Inter / Vazirmatn with
system fallbacks) as live `<text>`; convert to outlines before print
or where the fonts are unavailable.

## Rules

- Clear space: at least the height of the shortest bar (≈ 23% of the
  mark's height) on every side.
- Minimum size: 16px for the tile (peak silhouette + transcript line
  stay readable; verified at 16/24/48), 24px for symbol-only,
  96px wide for the wordmark lockup.
- Do not recolour outside the token palette, stretch, rotate, add
  gradients/shadows/outlines, or place the light variant on dark
  (or vice versa). The default look is pure black with neutral
  grays; violet is a small accent only, never a gradient wash.
  Mint is reserved for recording/live states.
- The mark does not mirror in RTL layouts.

## Recording state

`logo-recording.svg`: centre bar and cursor dot turn mint
(`#2DD4BF` on dark, `#0F766E` on light), bars breathe on a 1.2s cycle (`scaleY` 0.72 → 1,
staggered 120ms per bar from the inline-start side), dot pulses
opacity 0.35 → 1. Frame sequence for platforms without SVG
animation: rest (all bars 0.72) → wave crest travels bar 1→5 →
rest; the dot is at full opacity at the crest. Under
`prefers-reduced-motion` the animation is disabled and the mint
centre bar + dot alone carry the state. Native implementations
(Android `RecordingBar`, desktop overlay) should reuse these timings
and the token colours rather than inventing their own.

## Themes

`tokens.json` is the source of truth; `tokens.css` mirrors it.
Shipped presets (all 15 colour roles each): **pure-black**
(default; `#000000` ground, `#0A0A0A`/`#141414` surfaces, white
text), **soft-dark** (`#121212` ground, lower glare) and **light**
(`#FAFAFA` ground). Modes on top of the presets: system (follow
the OS; dark resolves to pure-black), custom (an imported theme
file), and dynamic colour on Android only. The `color.m3` mapping
carries the same palettes in Material 3 role names per preset.

Curated accents: violet `#A78BFA`, mint `#2DD4BF`, blue `#60A5FA`,
amber `#FBBF24`, rose `#FB7185`, white `#FFFFFF` on dark, with
darker adaptations of the same hues on light (white becomes
near-black mono). A custom accent hex is allowed when it keeps
contrast >= 3 against the background; accent-strong/focus and
on-accent are derived to keep text at WCAG AA. Accent choices are
stored per brightness.

Recording is semantic and must stay distinguishable from the
accent and from danger in every mode/accent (Euclidean RGB
CIELAB delta-E >= 25, contrast >= 3 on the background). When an accent
would collide — curated mint is the recording colour itself —
recording switches to the first alternate in
`recordingAlternates` that passes both rules (fuchsia on dark,
violet on light for a mint accent). Recording also always carries
non-colour cues: pulsing dot, square stop icon, text label.

### Theme file format (v1)

Themes are data, importable/exportable as JSON:

```json
{
  "schemaVersion": 1,
  "id": "my-theme",
  "name": "My Theme",
  "mode": "dark",
  "colors": {
    "bg": "#000000", "surface": "#0A0A0A", "surfaceRaised": "#141414",
    "border": "#262626", "text": "#FFFFFF", "textMuted": "#B8B8B8",
    "textFaint": "#8A8A8A", "accent": "#A78BFA",
    "accentStrong": "#C4B5FD", "onAccent": "#140A2E",
    "focus": "#C4B5FD", "recording": "#2DD4BF",
    "success": "#34D399", "warning": "#FBBF24", "danger": "#F87171"
  },
  "radius": { "small": 14, "medium": 20, "large": 28 },
  "spacing": { "unit": 4 }
}
```

`radius` and `spacing` are optional. Validation: 64 KiB cap, all
15 roles present as `#RRGGBB`, contrast text/bg, text/surface,
textMuted/bg and onAccent/accent >= 4.5, textFaint/bg and
recording/bg >= 3, recording distinct from accent/danger (above).
No code, no URLs fetched; an invalid file is rejected without
changing the current theme.

## Platform integration

- Desktop: `apps/desktop/src-tauri/icons/` (`icon.png` 512,
  `32x32.png`, `128x128.png`, `128x128@2x.png`, multi-size
  `icon.ico`, `icon.icns` with 128/256/512/1024 elements),
  referenced from `tauri.conf.json`. Committed; CI's
  `scripts/generate-icon.py` redraws the same geometry without
  dependencies.
- Android: adaptive icon in `res/mipmap-anydpi-v26/` with vector
  foreground + monochrome layers in `res/drawable/` and background
  colour `#101117`; symbol scaled into the 66dp safe-zone circle so
  circular masks never clip the transcript line. Referenced as
  `android:icon` / `android:roundIcon` in the manifest (minSdk 26,
  so no legacy PNG mipmaps are needed).
- iOS: `apps/ios/AvaType/Assets.xcassets/AppIcon.appiconset`
  (single 1024×1024, full-bleed, no alpha; the system applies the
  mask), wired via `ASSETCATALOG_COMPILER_APPICON_NAME` in
  `project.yml`.

Regenerate everything after any geometry/colour change:

```sh
python3 brand/build_assets.py   # requires Pillow
```
