# AvaType design system (0.5.2)

Calm, premium, minimal. One motif — the **voiceprint**: vertical
waveform bars rising to an A-like peak, resolving into a transcript
line with a cursor dot. Voice becoming text is the product; the
identity says exactly that and nothing else. No generic microphone
glyph, no gradient decoration, no decoration without information.

Machine-readable tokens: `brand/tokens.json` and `brand/tokens.css`
(CSS custom properties, `--av-*`). This document explains them;
if they disagree, the token files win and this file is the bug.

## 0.5.2 pure-black theme system

Default is now **pure black** (`bg #000000`, surfaces `#0A0A0A` /
`#141414`, border `#262626`, white text); violet `#A78BFA` is a
small accent only and purple gradients are gone as a default on
every surface. Presets `pure-black` / `soft-dark` / `light`, modes
adding `system`, Android `dynamic` (Material You) and `custom`
theme files, curated + custom accents, and the agent theme
guideline are documented in [theming.md](theming.md). Tokens carry
all three presets, the accent set and the theme-file contract;
Material 3 roles are re-mapped per preset with neutral surfaces.

## 0.5.1 premium pass

Near-black dark theme (`bg #08080D`), one bolder voiceprint geometry
(58-wide bars, heights 132/220/316/220/132 on the 512 grid, thicker
transcript line/dot so the mark survives 16px; subtle `#171724` top
lift on the primary tile only), and the same palette expressed as
**Material 3 colour roles** in `brand/tokens.json` (`color.m3`) and
`--av-m3-*` in `brand/tokens.css`: primary `#C4B5FD` / onPrimary
`#2A1A52` / primaryContainer `#3B2A6B`, tertiary = recording mint
`#5EEAD4`, surface containers `#0C0C13 → #12121B → #1B1B28 → #252535`,
outline `#4A4A5E`, outlineVariant `#262635` (light roles alongside).
Type gains a 56px hero size (project page), radius gains `xl` 28
(hero tiles/sheets); spacing/elevation/motion unchanged.

Applied to: project page (`site/index.html` — white primary CTA on
near-black is a page-only treatment; in-app primary stays accent),
desktop Voice/Mini Studio CSS, iOS `AvaPalette`/`AvaTokens`, Android
`res/values/colors.xml`. The Android IME palette (`Theme.kt`, owned
by the keyboard redesign) must move to these exact dark values —
bg `#08080D`, surface `#101018`, border `#262635`, text `#F6F5FB`,
muted `#ABA8BC` — so app screens and IME match.

### Android dynamic colour (Material You)

On Android 12+ the IME/app may substitute system dynamic colours
(`android.R.color.system_accent1_*`, `system_accent2_*`,
`system_neutral1_*`, `system_neutral2_*`) for the M3 primary /
secondary / surface-container roles. Rules: recording mint
(tertiary) and error never come from dynamic colour; text/background
pairs must still pass AA; when dynamic colour is unavailable or the
user picks the AvaType theme, the fixed roles above are the fallback.
No Material library dependency is required for this mapping.

## Themes

Dark is the default (maintainer preference, and dictation often
happens over other apps at night). Light is a full peer, not an
inversion: deeper violet for contrast, white surfaces, soft shadows
instead of inset highlights. Follow the system setting only when the
user chooses "system"; first run is dark.

## Colour tokens

| Token | Dark | Light | Role |
|---|---|---|---|
| `bg` | `#08080D` | `#F8F7FB` | app background |
| `surface` | `#101018` | `#FFFFFF` | cards, panels |
| `surfaceRaised` | `#171724` | `#FFFFFF` | menus, dialogs, hover |
| `border` | `#262635` | `#DDD9EA` | hairlines (never the only signal) |
| `text` | `#F6F5FB` | `#1B1A24` | primary text |
| `textMuted` | `#ABA8BC` | `#55536B` | secondary text |
| `textFaint` | `#8E8AA3` | `#6E6A85` | captions, placeholders |
| `accent` | `#A78BFA` | `#7657C8` | brand violet, primary actions |
| `accentStrong` | `#C4B5FD` | `#5E3FA8` | emphasis, focus (dark), links |
| `onAccent` | `#1B1035` | `#FFFFFF` | text on accent fills |
| `recording` | `#5EEAD4` | `#0F766E` | recording/live state only |
| `danger` | `#FCA5A5` | `#B91C1C` | destructive, errors |
| `warning` | `#FCD34D` | `#92400E` | warnings |
| `success` | `#5EEAD4` | `#0F766E` | completion |
| `focus` | `#C4B5FD` | `#5E3FA8` | focus ring |

Mint (`recording`) is rationed: it means "listening now" or "done",
never decoration. If mint appears, something is live.

### Contrast (WCAG 2.x, computed)

All text pairs pass AA (≥ 4.5:1); focus rings pass non-text
contrast (≥ 3:1) by a wide margin.

| Pair | Ratio |
|---|---|
| dark `text` on `bg` | 18.43 |
| dark `textMuted` on `bg` / surfaceContainer | 8.62 / 8.03 |
| dark `textFaint` on `bg` | 6.01 |
| dark `accent` on `bg` | 7.34 |
| dark `accentStrong` on `bg` | 10.82 |
| white CTA text `#08080D` on `#FFFFFF` (site) | 19.98 |
| dark `onAccent` on `accent` | 6.58 |
| dark `recording` on `bg` | 13.51 |
| dark `danger` / `warning` on `bg` | 10.53 / 13.86 |
| light `text` on `bg` / `surface` | 16.14 / 17.22 |
| light `textMuted` on `bg` / `surface` | 6.94 / 7.41 |
| light `textFaint` on `bg` | 4.85 |
| light `accent` on `bg` / `surface` | 4.96 / 5.29 |
| light `onAccent` on `accent` | 5.29 |
| light `accentStrong` on `bg` | 7.15 |
| light `recording` / `danger` / `warning` on `bg` | 5.13 / 6.07 / 6.65 |

Colour is never the only signal: recording also shows a pulsing
waveform and a timer, errors carry text, selected states carry a
check or weight change as well as colour.

## Typography

- Persian: **Vazirmatn**, fallback Tahoma/system. Line-height 1.9 —
  Persian script needs the air; never squeeze it to Latin leading.
- English: **Inter**, fallback system-ui. Line-height 1.55.
- Mono (paths, hotkeys, model ids): ui-monospace stack.
- Scale (px): 12 caption, 13 small, 15 body, 17 large, 20 title,
  32 display, 56 hero (project page only). Weights 400/500/600/700 only.
- Body lines ≤ ~80 characters. Numbers in timers/sizes use tabular
  figures where the font supports them.
- Fonts are bundled subsets or system fonts only — no webfont CDN
  (offline-first, and size budget). Vazirmatn subsetting is a
  packaging task for the redesign phases, not a runtime fetch.

## Spacing, radius, elevation

- Spacing scale (px): 4, 8, 12, 16, 24, 32, 48. Layout rhythm is
  16/24; 4/8 are for icon-to-label gaps only.
- Radius: 12 small controls, **16 cards, 20 sheets/dialogs, 28 hero
  tiles**, pill
  for chips and the recording bar. The logo tile radius (112/512 ≈
  22%) matches the 20px sheet radius at icon scale.
- Elevation: dark uses a 1px inset top highlight + deep soft shadow;
  light uses two soft neutral shadows. No coloured shadows, no glow
  except the recording state's mint pulse.

## Motion

- Durations: 120ms micro (hover, press), 200ms standard (panel,
  toggle), 320ms large (sheet, route). Easing
  `cubic-bezier(0.2, 0, 0, 1)`; exits `cubic-bezier(0.4, 0, 1, 1)`.
- One orchestrated moment: the voiceprint bars breathe while
  recording (1.2s cycle, staggered 120ms per bar, mint centre bar —
  see `brand/logo-recording.svg`). Everything else is quiet.
- Motion answers actions (what changed, where it went); no ambient
  entrance choreography.
- `prefers-reduced-motion`: durations collapse to 0 and the
  recording bars hold still (mint + timer still communicate state).
  Token CSS already zeroes the duration variables.

## Components (token contracts)

- **Primary button**: accent fill, `onAccent` text, radius 16,
  min-height 44 (56 for the main dictation action). Hover:
  `accentStrong` fill (dark) / darker accent (light). Active:
  scale 0.98. Disabled: surface fill, `textFaint`, no shadow —
  and a reason nearby if the user might wonder why.
- **Secondary/ghost**: surface/transparent fill, border hairline,
  `text`; hover `surfaceRaised`.
- **Danger**: danger text on surface; filled only for the final
  confirm of a destructive action.
- **Input/select**: surface fill, border, radius 16, min-height 44;
  focus = 2px `focus` ring at 2px offset (never outline:none
  without replacement). Error: danger border + message text.
- **Card**: surface, radius 16–20, elevation `card`, padding 16/24.
- **Chip** (language, model pack): pill, surfaceRaised, 13px;
  selected = accent fill + check icon.
- **Toggle**: 48×28 track, accent when on, knob travels with
  `duration-fast`; label is always text, never colour alone.
- **List row** (history, models): min-height 56, hairline divider,
  primary text 15 + muted 13 metadata, trailing action ≥ 44px.
- **Recording bar / mini studio**: pill, dark surface in both
  themes (it floats over other apps), voiceprint bars animated,
  mint centre bar + timer, stop/cancel ≥ 44px targets.
- **Toast**: surfaceRaised, radius 16, elevation `overlay`, one
  action max, plain words ("Saved", "Model downloaded").
- **Dialog/sheet**: radius 20, elevation `overlay`, scrim
  `rgba(8,8,12,0.55)`, focus trapped, Esc closes.
- **Empty/error/offline states**: designed, with the next step as a
  button (download a model, grant microphone, retry). No lorem, no
  vague apology; errors say what happened and how to fix it.

## RTL / LTR

- Persian is first-class, not a translation layer: `dir=rtl` flips
  layout via logical properties (`margin-inline-*`,
  `inset-inline-*`, `text-align: start`). No physical left/right in
  component CSS.
- The voiceprint mark does not mirror (a waveform has no direction);
  directional icons (back, send, chevrons) do.
- Mixed fa/en text: rely on bidi isolation (`<bdi>`, `unicode-bidi:
  isolate`) for model names, paths and hotkeys inside Persian
  sentences; hotkeys and file paths stay LTR.
- Test every screen in both directions before calling it done.

## Accessibility floor

- Touch targets ≥ 44px (56px for primary dictation), spacing ≥ 8px
  between targets.
- Visible focus on every interactive element; full keyboard path
  for dictation start/stop, settings and history.
- AA contrast as tabled above; text never below 12px.
- Reduced motion honoured; no information carried by animation or
  colour alone.
- Screen-reader labels in the UI language (fa/en), state changes
  (recording started/stopped, transcription ready) announced.

## Brand assets

See `brand/README.md` for logo variants, clear space, minimum sizes
and the recording-state frames. Regenerate everything with
`python3 brand/build_assets.py` (Pillow); desktop icons can also be
rebuilt dependency-free with `scripts/generate-icon.py`.
