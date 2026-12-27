# VoxType (working name)

**English** | [فارسی](README.fa.md)

Free, open-source, offline-first voice typing for Linux, Windows, macOS,
Android and iOS — powered by Telegram's TinyASR INT4 models
(~35 MiB for Persian + English), with no account, no cloud and no telemetry.

> Status: early development. Research and architecture are done
> ([docs/en/research.md](docs/en/research.md),
> [docs/en/architecture.md](docs/en/architecture.md)); the TinyASR engine
> validation is the next step. Nothing here is a release yet, and platform
> support will only be claimed with test evidence.
>
> Note: "VoxType" collides with existing projects and will be renamed
> before the first public release.

## Goals

- System-wide dictation on desktop (hotkey, overlay, text insertion with
  clipboard fallback; Wayland via compositor-bound CLI toggle).
- Native Android app with a real voice keyboard (IME).
- iOS app with a compliant keyboard extension (recording in the app,
  insertion from the keyboard — iOS extensions have no microphone access).
- Automatic, verified model downloads; fully offline afterwards.
- Persian and English first-class, RTL included.

## Licence

GPL-3.0-or-later. TinyASR (code and models) is GPL-3.0-or-later; see
NOTICE for third-party attribution (Silero VAD MIT, YODAS v3 CC BY 3.0).
