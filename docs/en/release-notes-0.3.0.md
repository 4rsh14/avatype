# AvaType 0.3.0 release notes (unreleased)

Status: **not tagged, not published.** Prepared on branch
`feat/avatype-0.3.0-media-mcp` for review. No store submission.

## New

- **Media transcription** (desktop Media Studio + CLI): inspect
  audio/video, pick an audio track, transcribe offline with the
  existing TinyASR models. Uses your system FFmpeg ≥ 4.4 — not
  bundled, never auto-installed; WAV works without it.
- **Subtitle engine**: segmentation profiles (general/movie/
  education/short-form), SRT/WebVTT/TXT/JSON export and parsing,
  Persian RTL and mixed fa/en, optional muxing into MP4/MKV.
- **Optional translation**: disabled by default; mock provider for
  testing and a user-configured OpenAI-compatible provider. Timing,
  cue IDs and order are preserved; nothing is sent anywhere without
  explicit configuration and confirmation.
- **Jobs**: persistent job metadata, real progress (never invented),
  cancellation, retry, restart recovery (interrupted, never lost).
- **Optional MCP server**: separate `avatype-mcp` STDIO binary for
  external AI agents — 24 tools, 6 resources, 5 prompts, root-
  restricted filesystem, confirm gates. Off by default, no daemon,
  no listener. AvaType never edits other apps' configs.
- **CLI**: `inspect`, `transcribe-media`, `export-subtitles`,
  `jobs`, `mcp-info`; `doctor` reports FFmpeg preflight.
- **Licensing**: `THIRD_PARTY_LICENSES.md`,
  `LICENSE_COMPATIBILITY_REPORT.md`, generated inventory script.
  Distribution stays GPL-3.0-or-later (TinyASR is GPL-3.0).
- **Size diet**: stripped release binaries (CLI 4.33 MB, MCP
  6.36 MB), size budget script + CI report, dependency
  classification in `dependency-diet.md`.

## Unchanged / limits

- Android/iOS remain voice-typing only; no media/MCP/FFmpeg weight.
- macOS ad-hoc signed/unnotarized; Windows checksums; iOS
  simulator-only. Physical-device testing of 0.3.0 is pending.
- No diarization, no ASS editor, no browser/WASM edition yet
  (investigation in `wasm-investigation.md`).
- External translation provider is implemented but not tested
  against a real provider; mock translation is tested.
