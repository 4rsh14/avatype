# Phase Zero audit (pre-0.3.0 codebase)

Audit of the repository as it stood at 0.2.2, before the 0.3.0 media,
subtitle and MCP work. It records what could be reused, what was
missing, and where the new work conflicts with existing assumptions.
Evidence labels follow the project rule: compiled / unit /
integration / emulator / physical.

## What existed

| Area | State at 0.2.2 |
|---|---|
| `crates/tinyasr` | Vendored TinyASR engine (GPL-3.0-or-later), streaming + final pass, Silero VAD, tinylid language ID |
| `crates/avatype-core` | `audio`, `dictation`, `engine`, `languages`, `manifest`, `model_manager`, `storage`, `text` modules |
| `crates/avatype-cli` | `avatype` binary: `download-model`, `languages`, `transcribe`, `doctor` |
| `crates/avatype-ffi` | JNI / C FFI surface for Android and iOS |
| `apps/desktop` | Tauri 2 + React/TypeScript, RTL-aware, all-language picker |
| `apps/android` | Kotlin app + `InputMethodService` voice keyboard over JNI |
| `apps/ios` | Swift containing app + keyboard extension (App Group handoff) |
| `models/manifest.json` | Pinned manifest: 38 packs, 73 languages, per-file SHA-256 |
| `scripts/` | Language/version parity checks, SBOM, icon, manifest update |
| `.github/workflows/` | `ci`, `code-quality`, `desktop-build`, `mobile-build`, `release`, `security` |

## Reusable as-is

- **Engine contract**: `AsrEngine` in `avatype-core` takes 16 kHz mono
  `f32` samples and returns words with timestamps (`Word`), plus
  streaming events. Media transcription only has to produce that
  format; no engine change is needed.
- **Model manager**: pinned manifest, resumable download, SHA-256
  verification, atomic install (download → verify → rename),
  cancellation, manual/offline install, per-file status
  (`Installed` / `Missing` / `Corrupt` / `Unverified`). MCP model
  tools wrap this instead of reimplementing it.
- **Audio pipeline**: mono downmix, resampling to engine format,
  ring buffer, silence detection, WAV reading (`audio.rs`).
- **Languages**: the 73-language / 38-pack tables and resolution
  logic (`languages.rs`), already parity-checked in CI.
- **Storage**: local settings/history (`storage.rs`) — the pattern
  job metadata persistence follows.
- **Text**: dictionary, fa/en spacing normalization, RTL detection
  (`text.rs`), reused by subtitle cue text cleanup.
- **Shells**: Tauri desktop (host for Media Studio), Android IME,
  iOS app + keyboard. Dictation behaviour is untouched by 0.3.0.

## Missing (built new in 0.3.0)

- No media decoding beyond WAV: no FFmpeg/FFprobe integration, no
  container/track inspection, no audio extraction, no muxing.
- No subtitle model, cue timing, profiles, or SRT/WebVTT/TXT/JSON
  import/export.
- No translation provider abstraction of any kind.
- No job system: no persistent jobs, progress, cancel or retry for
  long operations (model download had its own progress callback).
- No MCP server, tools, resources or prompts.
- No desktop Media Studio UI; the desktop app was dictation-only.
- CLI had no media/subtitle/job subcommands.

## Conflicts and constraints found

- **Offline-first rule** (AGENTS.md: no cloud, account, telemetry or
  API key in core functionality) vs. translation: resolved by making
  translation an optional, disabled-by-default provider abstraction;
  core transcription/subtitles never require it. See
  [media-processing.md](media-processing.md).
- **No background daemons**: the product has no service, listener or
  polling anywhere. The MCP server therefore had to be an
  on-demand STDIO process started by the client, off by default.
  See [mcp-integration.md](mcp-integration.md).
- **Licence**: TinyASR code and models are GPL-3.0-or-later, so the
  whole distribution stays GPL-3.0-or-later; new crates do not
  change that. FFmpeg is an external process, not linked or bundled,
  so its licence stays the user's build's licence.
- **Single-file CLI**: `avatype-cli/src/main.rs` was one 172-line
  file with hand-rolled argument matching. New subcommands must not
  turn it into an unmaintainable switch; shared logic belongs in
  `avatype-media`, not in the CLI.
- **FFI surface size**: `avatype-ffi` is a single ~1,650-line file.
  Media/subtitle features are desktop + CLI + MCP in 0.3.0 and are
  deliberately not added to the mobile FFI.
- **Version parity**: `scripts/check-versions.py` and CI require
  every platform version field to agree; adding crates means the
  workspace version bump must stay in lockstep everywhere.

## Platform limits that shape 0.3.0

- Wayland: global shortcuts and synthetic input are
  compositor-controlled (documented, not bypassed).
- iOS keyboard extensions have no microphone access (Apple rule);
  iOS transcription is batch-only in the containing app.
- Android: no foreground service, no overlay permission; dictation
  only while the activity or IME is visible.
- FFmpeg availability differs per platform and per user build; it
  cannot be assumed present. See
  [platform-support.md](platform-support.md).

## Technical debt noted (not fixed by 0.3.0)

- Hand-rolled CLI argument parsing (no clap); acceptable at four
  commands, strained as commands grow.
- `model_manager.rs` (~1,650 lines) mixes download, verification and
  status; splitting it is future work.
- Desktop UI is a small set of large TSX files; Media Studio adds
  surface area on top of that.
- Other-language docs are preliminary/machine-translated and lag;
  English and Persian are the maintained pair.
- No diarization, no ASS editor, no browser edition — all
  explicitly later work, not 0.3.0 scope.
