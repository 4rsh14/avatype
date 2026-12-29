# 0.4.0 baseline audit (phase A)

Snapshot of the tree at the start of 0.4.0 (branch base `a3c31fa`,
version fields still `0.3.0` everywhere). Purpose: 0.4.0 is a visual
identity / design-system release, so this records what already exists
and must not be rebuilt or duplicated. Evidence is file paths in this
repo; platform claims keep their compiled/unit/emulator/physical
labels from `docs/en/platform-support.md` and `DEVICE_TESTING.md`
(physical-device testing of the current builds is still pending).

## Structure

- Rust workspace (`Cargo.toml`): `avatype-core`, `avatype-cli`,
  `avatype-ffi`, `avatype-media`, `avatype-mcp`, vendored `tinyasr`.
  Desktop Tauri shell is excluded from the workspace
  (`apps/desktop/src-tauri`, own `Cargo.lock`).
- Apps: `apps/desktop` (Tauri 2 + React/TS), `apps/android`
  (Kotlin, minSdk 26 / targetSdk 34), `apps/ios` (Swift app +
  keyboard extension, XcodeGen `project.yml`, iOS 17).
- Docs in `docs/en` + `docs/fa` (maintained pair) plus preliminary
  machine translations for the other supported languages.
- Licence: GPL-3.0-or-later for the whole distribution (TinyASR code
  and models); `NOTICE` carries TinyASR, Silero VAD (MIT) and
  YODAS v3 (CC BY 3.0) attribution.

## Core and FFI

- `crates/avatype-core/src`: `lib.rs` (`AsrEngine` trait, `Word`,
  `Event`, typed `Error` with codes), `audio.rs`, `dictation.rs`
  (state machine), `engine.rs`, `languages.rs`, `manifest.rs`,
  `model_manager.rs`, `storage.rs`, `text.rs` (dictionary, fa/en
  punctuation spacing).
- `crates/avatype-ffi/src/lib.rs`: C/JNI bridge (`Engine`,
  `CancelToken`, `Stream`) used by Android (JNI) and iOS (bridging
  header `Shared/avatype_ffi.h`).
- `crates/avatype-media` + `crates/avatype-mcp` (0.3.0): media
  inspect/extract/mux via the user's system FFmpeg (never bundled),
  subtitle engine, translation abstraction, persistent jobs, optional
  STDIO MCP server (24 tools / 6 resources / 5 prompts, off by
  default). Core and mobile do not depend on them.

## TinyASR, audio, VAD, LID

- `crates/tinyasr`: vendored engine (Zapformer ASR, fbank, ONNX
  runtime pieces, `vad.rs`, `lid/` language identification,
  `include/tinyasr.h`, `include/tinylid.h`).
- Audio pipeline in core: mono mixdown, resample to 16 kHz
  (`TARGET_RATE`), ring buffer, RMS level, silence detection, WAV
  readers. Silero VAD model ships inside model packs; tinylid powers
  the `auto` dictation language.
- No cloud/account/telemetry/API key in core functionality
  (`AGENTS.md` rule).

## Models

- `models/manifest.json`: 38 packs covering 73 languages, pinned
  Hugging Face revision of `TelegramMessenger/TinyASR`, per-file
  SHA-256 and sizes, `.tzf.gz` runtime packs only (never float32
  checkpoints). Default pack `en-fa`. Resumable download, atomic
  install (download → verify → rename), cancellation, manual/offline
  install. Models are on-demand downloads, never in installers.

## Desktop

- Tauri 2 shell (`src-tauri/src/lib.rs`, `media_studio.rs`): main
  window 600×760 (min 420×560) + transparent always-on-top overlay
  window (320×64, recording bar), tray, global shortcut (X11;
  Wayland uses CLI `--toggle`/`--cancel` remote control), clipboard
  insertion with documented fallbacks.
- Frontend `apps/desktop/src`: `App.tsx`, `Overlay.tsx`, `i18n.ts`,
  `languages.ts`, `styles.css`, `overlay.css` (React + TS, RTL-aware,
  73-language picker, Media Studio from 0.3.0).
- Icons before 0.4.0: none committed. `tauri.conf.json` referenced
  `icons/icon.{png,ico,icns}`, `.gitignore` excluded them, and CI ran
  `scripts/generate-icon.py` to draw a placeholder (concentric
  circles). Phase A replaces this with the real identity.

## Android and IME

- Kotlin app (`MainActivity`, `Recorder`, `RecordingBar`,
  `Streaming`, `EngineHolder`, `Native`, `ModelPacks`, `Languages`,
  `Theme`) + `AvaTypeImeService` voice keyboard over JNI.
- Live streaming dictation with batch fallback, 120 s cap, only while
  activity/IME is visible; no foreground service, no overlay
  permission. `supportsRtl=true`; permissions are only
  `RECORD_AUDIO` + `INTERNET` (model downloads).
- Icons before 0.4.0: none — the manifest declared no
  `android:icon`, so the launcher fell back to the platform default.
  Phase A adds an adaptive icon (foreground/background/monochrome).

## iOS and keyboard

- Swift containing app records; keyboard extension only inserts text
  shared through an App Group (no microphone in extensions; the
  limitation is documented, never bypassed). Simulator/unsigned
  builds only without signing credentials.
- Icons before 0.4.0: no asset catalog at all. Phase A adds
  `Assets.xcassets/AppIcon.appiconset` (1024×1024) and wires
  `ASSETCATALOG_COMPILER_APPICON_NAME` in `project.yml`.

## Settings and history

- `storage.rs`: local JSON in the app data dir, schema v1
  (`SETTINGS_SCHEMA_VERSION`), fields: UI language (fa/en), dictation
  language (auto/fa/en), model pack, hotkey, push-to-talk, insert
  text, clipboard fallback, start on login, keep history, personal
  dictionary. Corrupt files fall back to `.bak`, then quarantine —
  never silently reset. Files are `0600` on Unix; recordings are not
  persisted by default. History entries are local-only.

## CI, release, signing

- Workflows: `ci.yml` (version/language parity, Rust core matrix,
  frontend typecheck+build, Tauri compile), `code-quality.yml`,
  `desktop-build.yml`, `mobile-build.yml` (unsigned Android APK/AAB,
  iOS simulator), `release.yml` (tagged `v*` releases only),
  `security.yml`.
- Signing is configuration-gated and honest: Android release signing
  needs the four `ANDROID_*` secrets (partial config fails the job
  instead of silently shipping unsigned), Apple signing needs
  `APPLE_CERTIFICATE` + `APPLE_SIGNING_IDENTITY`, iOS is
  simulator-only without credentials. macOS is ad-hoc
  signed/unnotarized, Windows unsigned, no app-store submission.
- Size discipline: `scripts/check-sizes.py`, dependency-diet doc,
  stripped release profile with thin LTO.

## Already exists — 0.4.0 must not duplicate

Voice typing (streaming + batch), 73 languages / 38 model packs with
verified downloads, VAD + language ID, personal dictionary, fa/en
text post-processing, settings + local history, tray/hotkey/overlay,
Android IME, iOS keyboard insert flow, media transcription, subtitle
engine/export, translation abstraction, job system, MCP server,
Media Studio, CLI (incl. FFmpeg doctor), licensing/SBOM machinery,
EN+FA docs. 0.4.0 adds identity, design tokens and the visual
redesign on top of these; it does not reimplement any of them.
