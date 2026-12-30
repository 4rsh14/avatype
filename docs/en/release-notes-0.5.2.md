# AvaType 0.5.2 release notes

Status: in development, not yet published. v0.5.1 remains the
current published release until 0.5.2 is tagged and released.

## What is new in 0.5.2

- **Pure black premium default.** A user told us the
  purple-gradient theme read as vibe-coded and preferred pure
  black; they were right. The default is now `#000000` with very
  dark gray surfaces, white text and violet as a small accent
  only — across the Android app and keyboard, desktop Voice
  Studio / Mini Studio / overlay, iOS and the project page.
- **Theme modes and accents.** `pure-black` (default),
  `soft-dark` for night, `light` for day, `system`, Android
  Material You `dynamic`, and `custom` imported themes. Curated
  accents (violet, mint, blue, amber, rose, white) plus a
  contrast-checked custom colour, with live-preview settings on
  Android and desktop. Your existing explicit light/system
  choice is kept; old dark becomes pure-black. The recording
  colour always stays distinct from the accent.
- **Themes as data, designed by agents.** A versioned JSON theme
  format (15 colour roles, optional radius/spacing) with shared
  validation: contrast minimums and recording-state
  distinguishability are enforced, invalid themes change
  nothing. Import/export in the app settings, a
  `avatype-agent theme` CLI (list/current/validate/apply/export)
  and four MCP tools (`validate_theme`, `list_theme_presets`,
  `apply_theme`, `export_theme`; 31 tools total). The agent
  guideline in [theming.md](theming.md) shows an AI agent how to
  design, validate, preview and apply a theme for you — no code
  changes, no rebuild. Example themes: `warm-paper`,
  `deep-ocean`, `graphite` in `brand/themes/`.

## Honest limits

- iOS offers the non-dynamic modes and curated accents; custom
  theme import is not available in the iOS keyboard extension.
- No physical-device test of 0.5.2 yet; evidence is compiled /
  unit-tested / rendered-frontend and labelled replicas.
- Android signed APK installs over the signed 0.5.1
  (versionCode 9, same certificate). Store submission is not
  part of this release; macOS remains ad-hoc signed, Windows
  relies on checksums, iOS is simulator-only.
