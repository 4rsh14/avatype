# Contributing to AvaType

Thanks for helping make offline Persian/English voice typing better.

## Ground rules

- **Offline-first, privacy-first.** No cloud, account, telemetry or API
  key may become required for core dictation. Audio never leaves the
  device and recordings are not persisted by default.
- **Licence:** Apache-2.0 for AvaType's own code from 0.5.1
  (releases <=0.5.0 were GPL-3.0-or-later). Check dependency and
  asset licences before adding them — no GPL/LGPL/AGPL (or other
  copyleft that would block Apache-2.0 distribution) without a
  licence review recorded in `LICENSE_COMPATIBILITY_REPORT.md`;
  update `NOTICE` when you add a component.
- **Honest platform claims.** Label test evidence as compiled / unit /
  integration / emulator / physical. Never claim a platform works
  without evidence. Wayland and iOS-keyboard limitations are
  documented, never bypassed.
- **Docs in both languages.** User-facing documentation ships in
  English and Persian together.
- **Models** come only from the pinned manifest (`models/manifest.json`)
  with SHA-256 verification. Never download float32 checkpoints.

## Development

```sh
cargo test --workspace --release          # core, CLI, FFI, TinyASR
cargo run --release -p avatype-cli -- download-model
cargo run --release -p avatype-cli -- transcribe sample.wav auto
cd apps/desktop && npm ci && npm run tauri dev
```

Android needs the NDK + `cargo-ndk`; iOS needs Xcode + XcodeGen.
See `docs/en/architecture.md`.

## Pull requests

Small, focused, with tests. Describe what you tested and on which
platform. CI must pass (fmt, clippy, tests, frontend build).
