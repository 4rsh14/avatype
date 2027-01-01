# Architecture (decision record, 2026-12-28)

## Decision

- **Shared Rust core** (`crates/`): ASR abstraction over TinyASR, model
  manager, audio pipeline (resample/mono/ring buffer), VAD/end-of-utterance,
  text post-processing (dictionary, fa/en punctuation spacing), storage
  (settings/history, local only), platform traits.
- **Desktop shell: Tauri 2** with a React + TypeScript UI (RTL-aware,
  all-73-language picker). Tauri gives small installers (system
  WebView), tray, global-shortcut and clipboard plugins on desktop.
  Mobile shells are native (Kotlin Android, Swift iOS) over the Rust
  FFI, because the keyboards need platform IME/extension APIs.
- **Native bridges where Tauri cannot go**:
  - Android: native Kotlin app + `InputMethodService` voice keyboard,
    calling the Rust core through JNI. There is **no foreground
    service** and no overlay permission: live streaming dictation
    (batch fallback) only runs while the activity or IME is visible,
    and leaving either discards the partial recording (see
    `apps/android/README.md`).
  - iOS: Swift containing app records (microphone), keyboard extension only
    inserts text shared through an App Group. No attempt to bypass the
    documented lack of microphone access in keyboard extensions.
  - Linux Wayland: global shortcuts cannot be registered by apps; the app
    exposes CLI remote control (`--toggle`, `--cancel`, Handy-style) so
    users bind a compositor shortcut (Hyprland/KDE/GNOME) to it. X11 uses
    the global-shortcut plugin. Text insertion: clipboard + synthetic paste
    where permitted, clipboard-only fallback, always documented per session.
- **Model manager**: versioned manifest (`models/manifest.json`) with pinned
  Hugging Face revision, per-pack size and SHA-256, resumable download,
  atomic install (download → verify → rename), cancellation, manual/offline
  install. Default pack: `en-fa`. Only `.tzf.gz` runtime packs, never
  float32 checkpoints.
- **Licence**: Apache-2.0 for AvaType's own code from 0.5.1
  (≤0.5.0 GPL-3.0-or-later; TinyASR code+models relicensed
  Apache-2.0 upstream 2026-12-29, vendored snapshot update
  pending — see licensing.md).
  NOTICE carries TinyASR, Silero VAD (MIT) and YODAS v3 (CC BY 3.0)
  attribution.

## Why not the alternatives

- Electron (OpenWhispr): footprint contradicts the lightweight goal.
- Separate native apps per platform: five codebases, no shared core.
- Whisper.cpp: model sizes (≥148 MB) and weaker Persian story than a
  dedicated 34 MiB fa pack; kept possible behind the ASR abstraction.

## Platform honesty rules

- "Supported" means: real entry point + tested integration, labelled as
  compiled / unit-tested / integration-tested / emulator / physical device.
- iOS IPA only with signing credentials; otherwise simulator/unsigned
  archive, labelled as such.
- Wayland insertion and hotkey limits are documented, not hidden.

## Build order

1. Validate TinyASR: build on Linux x86_64, transcribe fa+en samples,
   measure RAM/latency/RTF.
2. Rust core + model manager + CLI dictation proof.
3. Tauri desktop (Linux first: Arch is the maintainer's system).
4. Android app + IME.
5. iOS app + keyboard extension.
6. CI matrix, packaging, release automation, docs in English and
   Persian maintained, other languages preliminary/machine-translated.

## 0.3.0 media/MCP layer

`crates/avatype-media` is the shared service layer (media inspect/
extract/mux via the user's system FFmpeg, subtitle engine,
translation abstraction, persistent jobs) used identically by the
CLI, desktop Media Studio and the optional `avatype-mcp` STDIO
server. `avatype-core` and mobile do not depend on it, so voice
typing and Android/iOS carry no media/MCP/FFmpeg weight. FFmpeg is
detected/probed, never bundled or auto-installed; WAV transcription
works without it. See media-processing.md, mcp-integration.md and
dependency-diet.md.

## 0.4.0 identity, shells and update layer

Identity and design tokens live in `brand/` (voiceprint logo,
`tokens.json`/`tokens.css`); shells consume the tokens, dark by
default. Desktop gained a second window (floating Mini Studio,
label `mini`, same minimal event-listen capability as `main`;
snapshot polling retained for elapsed/level sampling) and
fa/en/ar locale files with frontend-only prefs — backend settings
storage is untouched, so existing installs migrate as-is. Android
and iOS shells were redesigned natively over the same FFI, with
the same interface-language resolution order everywhere
([localization.md](localization.md)).

`crates/avatype-update` is a separate opt-in layer (metadata,
preferences, manager, model updates) linked by the CLI and the
desktop shell's manual `check_for_updates` command only. The
voice-typing core path and mobile shells carry no update weight,
checks make no network request without a configured metadata
URL, and nothing downloads or installs from a check. See
[updates.md](updates.md) and
[engineering-report-0.4.0.md](engineering-report-0.4.0.md).

## 0.5.0 architecture notes (in development)

Multilingual packs are single registry records serving many
languages; code-switching and intent formatting live in
`avatype-core` as local deterministic pipelines; long recording
uses chunked transcription with boundary de-duplication;
`avatype-agent` (evolving `avatype-mcp`, alias kept) is a thin
headless shell over the same core — no duplicated logic, no GUI
or media weight in the voice core, FFmpeg still an optional
system dependency. See [agent-integration/](agent-integration/README.md)
and [release-notes-0.5.0.md](release-notes-0.5.0.md).

## Offline speech translation (0.5.9 Bergamot, 0.6.0 TinyTranslate)

`avatype-core::translation` runs two local engines behind one
`TextTranslator` trait and a `LocalTranslator` selector
(auto/tinytranslate/bergamot): TinyTranslate (0.6.0, vendored
zero-dependency Rust in `crates/tinytranslate`, Apache-2.0
code+models, modular shared packs, direct any-to-any among 82
languages incl. all 73 speech languages) as primary, and
Bergamot paired models (0.5.9, Mozilla Firefox Translations,
MPL-2.0) via the `fxtranslate` Rust engine in its portable
scalar configuration (the SIMD kernel assumes i8mm/AVX2 without
runtime dispatch) as the light/fast fa↔en fallback. All packs
are optional consent downloads through the same verified
model-manager path as ASR packs, from embedded manifests
(`models/tinytranslate-manifest.json`,
`models/translation-manifest.json`) whose download hosts are
fixed in code per provider; TinyTranslate deletion is
reference-counted over downloaded directions. The dictation
pipeline translates only finalized segments, only when the
recognized language matches the configured source, and falls
back to the original text with the reason surfaced.
`avatype-media` reuses the same engines through its existing
provider trait (`local`/`tinytranslate`/`bergamot` providers);
no second translation stack exists. See
[translation.md](translation.md).
