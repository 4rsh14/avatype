# AvaType 0.4.0 release notes

Status: released as v0.4.0. No store submission, no update signing
key configured, physical-device testing pending.
Evidence labels: compiled / unit / integration / emulator /
physical — see [engineering-report-0.4.0.md](engineering-report-0.4.0.md).

## New

- **Identity**: "voiceprint" logo + design system (tokens, dark
  default, light/system options, computed WCAG AA contrast). Real
  icons on desktop, Android (adaptive) and iOS — no placeholder.
- **Desktop Voice Studio**: sidebar shell
  (Studio/Media/History/Models/Dictionary/Settings), live waveform,
  duration, transcript and insertion status, skippable onboarding,
  organized Settings, labelled demo mode.
- **Floating Mini Studio** (desktop, off by default): compact
  always-on-top dictation window with live states/transcript, pin
  and geometry persistence. Wayland placement stays the
  compositor's decision.
- **Interface in Persian/English/Arabic** on desktop, Android and
  iOS: auto-detected with a persisted override, RTL-aware, separate
  from the spoken language. See [localization.md](localization.md).
- **Android redesign**: voice-first Home, local History, searchable
  Models, Settings, skippable onboarding, localized IME with
  explicit Stop/Cancel, text share target. Fixes a bug that
  discarded finished dictation results.
- **iOS redesign**: Home/History/Models/Settings, skippable
  onboarding, searchable models, localized keyboard with explicit
  App Group/Full Access errors. Batch dictation and the keyboard
  microphone restriction are unchanged.
- **Update systems**: validated update metadata, opt-in
  preferences, resumable SHA-256-verified downloads and model
  updates in `crates/avatype-update`; CLI `update-check` /
  `model-status` / `model-cleanup`; desktop Settings → Updates runs
  a real manual check against a metadata URL you configure. With
  none configured, nothing is checked and no network request is
  made. See [updates.md](updates.md).

## Honest limits

- No automatic/background update checks are scheduled in this
  build, a check never downloads or installs, and signatures are
  reported **unverified** (no signing key configured yet).
  Download/install handoff in the shells is deferred until keys
  and per-platform consent flows exist.
- Signing unchanged: Android self-signed APK, macOS ad-hoc/not
  notarized, Windows unsigned, iOS simulator-only. Nothing on
  Google Play or the App Store.
- 0.4.0 redesigns are compiled/unit-checked as documented; no
  emulator or physical-device claim is made yet. Android Gradle
  and iOS simulator builds run in CI, not on the dev host.
- Marketing screenshots and a promo video were captured from the
  real desktop UI in labelled demo mode on the maintainer's host
  (not a physical device) and are in the README/project page.
