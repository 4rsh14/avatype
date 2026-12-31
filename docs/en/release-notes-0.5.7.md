# AvaType 0.5.7 release notes

Android keyboard redesign release. Android versionCode 14 /
iOS build 14.

## What is new

- **The keyboard was rebuilt.** The oversized Speak and
  open-app bars are gone. Voice is a mic button in the
  toolbar, always visible, with a dictation-language chip;
  setup problems show as one slim notice banner. Recording
  swaps the keys for a compact voice panel (state, live
  preview, pause/cancel/finish) at keyboard height.
- **Persian layout fixed.** Eleven keys per letter row,
  balanced widths, optically centred glyphs, dedicated
  نیم‌فاصله key, responsive geometry (about 262 dp total on
  a typical phone, shorter in landscape).
- **All 73 voice languages are typeable.** Standard
  arrangements for Latin/Cyrillic/Arabic-script/Hebrew/
  Greek/Armenian/Georgian, alphabet grids for Indic/
  Ethiopic/SE-Asian scripts, kana and jamo grids, Latin
  for Chinese/Cantonese (no candidate engine yet —
  documented in docs/en/keyboard-design.md with the full
  per-language coverage table). Globe tap cycles enabled
  languages; long-press opens the 73-language picker.
  AvaType is not Persian-specific; Persian is a strength,
  not the boundary.
- **Configurable toolbar** (clipboard/emoji/cursor/settings
  toggles; voice always stays) and optional key haptics.
- App UI strings are complete in English, Persian and
  Arabic; the other 70 languages use a documented English
  fallback with correct RTL mirroring where applicable.

## Honest limits

Evidence is compiled/unit/CI plus labelled replica renders;
physical Galaxy A52s verification of the new keyboard is
still pending. Suggestion wordlists cover Persian and
English only. Han characters cannot be typed yet (no
candidate engine); zh/yue dictation works.
