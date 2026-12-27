# Changelog

All notable changes to AvaType are documented here.
Format follows Keep a Changelog; versions follow SemVer.

## [Unreleased]

### Added
- Rust core: verified model manager, audio pipeline, fa/en text
  normalization, dictionary, local settings/history.
- TinyASR engine integration (vendored, GPL-3.0-or-later) with
  streaming sessions, language detection and word timestamps.
- CLI: `download-model`, `transcribe`, `doctor`.
- Tauri 2 desktop app: fa/en RTL UI, tray, global shortcut,
  Wayland `--toggle`, insertion with clipboard fallback.
- Android app and voice IME keyboard (Kotlin over Rust FFI).
- iOS containing app and compliant keyboard extension.
- CI/CD: tests, desktop bundles, Android APK/AAB, iOS simulator,
  tagged releases with checksums.
