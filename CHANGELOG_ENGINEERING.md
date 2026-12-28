# Engineering Changelog

Internal/engineering changes per release. User-facing notes live
in `CHANGELOG.md`.

## 0.2.2 (2026-12-29) — hardening round

Audit: `ENGINEERING_AUDIT.md` (A01–A38 verified against code;
already-fixed items marked, not reworked).

- core/audio: WAV validation (PCM 8/16/24/32, float32, extensible;
  typed errors), sample-rate window (rate-0 OOM fixed),
  windowed-sinc anti-alias resampling, true fixed ring buffer,
  NaN-safe RMS/silence.
- core/storage: corrupt-JSON backup fallback + quarantine (no
  silent data loss), fsync/atomic writes, 0600/0700, settings
  schema v1 + migration, clear-history deletes backups.
- core/text: whole-phrase dictionary (Unicode/ZWNJ boundaries,
  no cascade), Persian spacing/ZWNJ/ي-ك/quote rules.
- core/languages: LID confidence gate 0.40 (uncalibrated).
- core/dictation: formal state machine; desktop boundary wiring.
- core/models: cross-process flock, `.part` symlink guard,
  create_new temps, rename-with-retry replace.
- ffi: panic guards on all entries, 30-min batch cap, cancel
  token API; JNI/Kotlin/Swift download-cancel wiring.
- desktop: 30-min dictation cap, history-save errors surfaced,
  enigo 0.6 + zbus 5.19.1 (audit advisories), core LID resolver.
- android: finish-guard stuck-UI fix, mic-permission feedback,
  IME permission check + state refresh, native-load failure
  handling, Recorder leak/spin fixes, code-point backspace.
  targetSdk stays 34 (documented decision).
- ios: App Group failures explicit (no silent fallback/no-op).
- docs en/fa: Android foreground-service claim removed,
  streaming/batch claims synced. DEVICE_TESTING.md added.
- ci: least-privilege tokens, timeouts, persist-credentials off,
  desktop cargo-audit fail-closed, CycloneDX SBOM in release +
  checksums, check-versions coverage gaps closed.
- benchmarks: WER/CER/RTF manifest harness + self-test (no
  dataset numbers claimed). TESTING_MATRIX.md added.
- tests: Rust workspace 71 → 87; desktop 23.

## 0.2.1 (2026-12-28)

Device-feedback fixes: self-signed Android, macOS ad-hoc signing,
Wayland-aware insertion, descriptive model list, Android
streaming FFI + IME composing text, site theme, recording overlay.

## 0.2.0 (2026-12-28)

First official release: pack-aware language fallback, persisted
pack selection, model-manager integrity/repair/locking, release
pipeline redesign, 73-language/38-pack parity, CSP, audit clean.
