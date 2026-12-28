# Changelog

All notable changes to AvaType are documented here.
Format follows Keep a Changelog; versions follow SemVer.

## [Unreleased]

## [0.2.0] - 2026-12-28

First tagged-release candidate. This is a release-readiness pass, not
a store release: nothing is published to Google Play or the App
Store, and signing limitations are stated per artifact (see below).

### Added
- Rust core: verified model manager, audio pipeline, text
  normalization, dictionary, local settings/history.
- TinyASR engine integration (vendored, GPL-3.0-or-later) with
  streaming sessions, language detection and word timestamps.
- All 73 TinyASR language codes across 38 model packs (36.6-46.3 MB
  per pack download, SHA-256 verified, pinned manifest). Recognition
  quality is not claimed to be equal for every language; measured
  evidence so far covers Persian and English on synthetic speech.
- CLI: `download-model`, `languages`, `transcribe`, `doctor`.
- Tauri 2 desktop app (Linux/Windows/macOS): streaming dictation with
  live partials, tray, global shortcut, Wayland `--toggle`,
  insertion with clipboard fallback.
- Android app and voice-dictation IME keyboard (Kotlin over Rust
  FFI). Mobile dictation is batch mode (record, then transcribe);
  the keyboard is a voice keyboard, not a full QWERTY keyboard.
- iOS containing app and compliant keyboard extension. Keyboard
  extensions have no microphone access (Apple restriction, not
  bypassed): record in the app, insert from the keyboard.
- Documentation in all 73 languages (English and Persian maintained;
  other translations are preliminary/machine translations).
- Release-readiness checks: `scripts/check-versions.py` (every
  platform version field must agree with the tag) and
  `scripts/check-languages.py` (73-code/38-pack parity across the
  manifest and all platform registries), both wired into CI and
  release verification.
- CI/CD: tests, desktop bundles, Android APK/AAB, iOS simulator
  build, tagged releases with SHA-256 checksums.

### Changed
- Version synchronized to 0.2.0 across the Rust workspace, desktop
  app, Android (`versionCode` 2) and iOS (build 2). The vendored
  TinyASR crate keeps its upstream version 0.1.0.
- Release workflow: tag/version verification before building,
  precise per-platform artifact selection with architecture checks,
  macOS Intel cross-compiled on current runners, and explicit
  signing status per artifact. Without signing secrets, Android
  artifacts are unsigned, iOS ships only as a labelled simulator
  build, and desktop bundles are unsigned/unnotarized -- none of
  these are production-signed builds.
- Licence scanning in CI is fail-closed.

### Known limitations
- Test evidence is labelled compiled / unit / integration /
  emulator / physical; several platforms are compile-gated only and
  real-microphone accuracy is not yet measured.
- Branding is a generated placeholder icon; no screenshots yet.
