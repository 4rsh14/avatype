# AvaType brand assets (0.5.1)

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
  gradients/shadows/outlines (the one exception: the primary tile's
  built-in subtle `#171724 → #08080D` lift), or place the light variant on dark
  (or vice versa). Mint is reserved for recording/live states.
- The mark does not mirror in RTL layouts.

## Recording state

`logo-recording.svg`: centre bar and cursor dot turn mint
(`#5EEAD4`), bars breathe on a 1.2s cycle (`scaleY` 0.72 → 1,
staggered 120ms per bar from the inline-start side), dot pulses
opacity 0.35 → 1. Frame sequence for platforms without SVG
animation: rest (all bars 0.72) → wave crest travels bar 1→5 →
rest; the dot is at full opacity at the crest. Under
`prefers-reduced-motion` the animation is disabled and the mint
centre bar + dot alone carry the state. Native implementations
(Android `RecordingBar`, desktop overlay) should reuse these timings
and the token colours rather than inventing their own.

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
