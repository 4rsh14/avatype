<div align="center">

<img src="brand/png/logo-primary-256.png" alt="AvaType voiceprint logo" width="128" height="128">

# AvaType · آواتایپ

### Speak. It types — fully offline, in 73 languages

Free, open source, private by design. No account, no cloud, no
telemetry: your voice never leaves your device.

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**No account · No cloud · No API key · No subscription · No telemetry**

Your voice never leaves your device.

</div>

<details>
<summary>🌍 Read this page in your language (73 languages)</summary>

[Afrikaans](docs/af/README.md) · [አማርኛ](docs/am/README.md) · [العربية](docs/ar/README.md) · [অসমীয়া](docs/as/README.md) · [Azərbaycan](docs/az/README.md) · [Башҡорт](docs/ba/README.md) · [Беларуская](docs/be/README.md) · [Български](docs/bg/README.md) · [বাংলা](docs/bn/README.md) · [Bosanski](docs/bs/README.md) · [Čeština](docs/cs/README.md) · [Dansk](docs/da/README.md) · [Deutsch](docs/de/README.md) · [Ελληνικά](docs/el/README.md) · [English](README.md) · [Español](docs/es/README.md) · [Eesti](docs/et/README.md) · [فارسی](docs/fa/README.md) · [Suomi](docs/fi/README.md) · [Français](docs/fr/README.md) · [ગુજરાતી](docs/gu/README.md) · [עברית](docs/he/README.md) · [हिन्दी](docs/hi/README.md) · [Hrvatski](docs/hr/README.md) · [Magyar](docs/hu/README.md) · [Հայերեն](docs/hy/README.md) · [Bahasa Indonesia](docs/id/README.md) · [Íslenska](docs/is/README.md) · [Italiano](docs/it/README.md) · [日本語](docs/ja/README.md) · [ქართული](docs/ka/README.md) · [Қазақша](docs/kk/README.md) · [ខ្មែរ](docs/km/README.md) · [ಕನ್ನಡ](docs/kn/README.md) · [한국어](docs/ko/README.md) · [کوردی](docs/ku/README.md) · [Кыргызча](docs/ky/README.md) · [ລາວ](docs/lo/README.md) · [Lietuvių](docs/lt/README.md) · [Latviešu](docs/lv/README.md) · [Македонски](docs/mk/README.md) · [മലയാളം](docs/ml/README.md) · [Монгол](docs/mn/README.md) · [मराठी](docs/mr/README.md) · [Bahasa Melayu](docs/ms/README.md) · [မြန်မာ](docs/my/README.md) · [Nederlands](docs/nl/README.md) · [Norsk](docs/no/README.md) · [ଓଡ଼ିଆ](docs/or/README.md) · [ਪੰਜਾਬੀ](docs/pa/README.md) · [Polski](docs/pl/README.md) · [Português](docs/pt/README.md) · [Română](docs/ro/README.md) · [Русский](docs/ru/README.md) · [සිංහල](docs/si/README.md) · [Slovenčina](docs/sk/README.md) · [Slovenščina](docs/sl/README.md) · [Shqip](docs/sq/README.md) · [Српски](docs/sr/README.md) · [Svenska](docs/sv/README.md) · [தமிழ்](docs/ta/README.md) · [తెలుగు](docs/te/README.md) · [Тоҷикӣ](docs/tg/README.md) · [ไทย](docs/th/README.md) · [Türkmen](docs/tk/README.md) · [Türkçe](docs/tr/README.md) · [Татарча](docs/tt/README.md) · [Українська](docs/uk/README.md) · [اردو](docs/ur/README.md) · [Oʻzbek](docs/uz/README.md) · [Tiếng Việt](docs/vi/README.md) · [粵語](docs/yue/README.md) · [中文](docs/zh/README.md)

</details>

---

AvaType is a free, open-source, **offline-first voice typing** app for
Linux, Windows, macOS, Android and iOS, powered by Telegram's
[TinyASR](https://github.com/dkaraush/tinyasr) INT4 models. Pick your
language, download its model pack once (**36.6–46.3 MB** depending on
the pack, SHA-256 verified), and dictate anywhere — with no internet,
no account and no tracking. Persian and English also ship in a single
combined pack with full RTL support. Recognition quality is **not**
claimed to be equal for all 73 languages; measured evidence so far
covers Persian and English (see below).

## 📸 See it

[![AvaType 0.4.0 promo video (22 seconds, silent)](docs/assets/video/poster.png)](docs/assets/video/avatype-0.4.0-promo.mp4)

▶️ **[Watch the 22-second promo](docs/assets/video/avatype-0.4.0-promo.mp4)**
(silent, Persian + English captions).

| Voice Studio — Persian, recording (RTL, dark) | Voice Studio — English, done (LTR, dark) |
|---|---|
| ![Voice Studio in Persian while recording](docs/assets/screenshots/01-voice-studio-fa-recording.png) | ![Voice Studio in English after dictation](docs/assets/screenshots/02-voice-studio-en-completed.png) |
| **Media Studio — file → transcript & subtitles** | **Speech models — 73 languages, 38 packs** |
| ![Media Studio in Persian](docs/assets/screenshots/03-media-studio-fa.png) | ![Speech model packs](docs/assets/screenshots/04-models-en.png) |
| **Onboarding (Persian)** | **Floating Mini Studio (Persian)** |
| ![Onboarding in Persian](docs/assets/screenshots/05-onboarding-fa.png) | ![Mini Studio while recording](docs/assets/screenshots/08-mini-studio-fa-recording.png) |

More: [History](docs/assets/screenshots/06-history-fa.png) ·
[light theme](docs/assets/screenshots/07-voice-studio-en-light.png) ·
[Settings](docs/assets/screenshots/09-settings-en.png).

> **Honest label:** these are the real 0.4.0 desktop UI rendered in
> its built-in demo mode (sample data, visible "Demo data" badge, no
> backend running) on the build host — not photos of a phone.
> **v0.5.3 is the current published release** (the screenshots
> and promo still show the 0.4.0 UI). Physical-device testing is
> still pending; see platform status below.

## 🇮🇷 فارسی

آواتایپ تایپ صوتی کاملاً آفلاین است: حرف بزنید، روی همان دستگاه به
متن تبدیل می‌شود و هیچ‌جا ارسال نمی‌شود — بدون حساب، بدون ابر، بدون
تله‌متری. مستندات کامل فارسی: **[docs/fa/README.md](docs/fa/README.md)**.

## ✨ Highlights

- **73 languages, 38 model packs** — from Persian and Arabic to
  Japanese, Hindi, Ukrainian and Cantonese. Only the pack you choose
  is downloaded.
- **Truly offline** — recognition, voice activity detection, language
  identification and paragraphing all run on-device on CPU.
- **Fast and small** — measured ~25× real time for fa/en synthetic
  speech on a laptop CPU, 80–95 MB RAM, 5 MB CLI, 21 MB desktop
  binary (other languages/packs not yet benchmarked).
- **System-wide dictation** — global hotkey and text insertion on
  desktop, a keyboard (IME) on Android, and a compliant app +
  keyboard-extension flow on iOS. The Android keyboard is a
  full keyboard for **all 73 voice languages** (0.5.7 redesign:
  mic in the toolbar, Persian layout with ZWNJ, clipboard,
  emoji, suggestions) — AvaType is not Persian-specific;
  Persian is a strength, not the boundary. See
  docs/en/keyboard-design.md for the coverage table.
- **Live text on desktop** — streaming partial results with
  punctuation, capitalization, word timestamps and end-of-turn
  detection. Android dictation also streams live partials in the
  app and IME (batch fallback); iOS is batch mode.
- **Private by architecture** — no telemetry, no analytics, no audio
  upload, no persistent recordings by default.
- **Offline speech translation (0.6.0)** — speak one language,
  type another, direct any-to-any among all 73 speech languages
  with the vendored TinyTranslate engine (82 languages with
  packs, modular shared downloads: first direction ~47 MB, each
  extra language ~10 MB); Mozilla Bergamot fa↔en stays as the
  light/fast fallback (~15 MB per direction, ~5× faster at
  comparable fa↔en quality). Optional consent downloads only,
  pinned SHA-256, finalized segments only, original text as
  fallback — see [docs/en/translation.md](docs/en/translation.md).
- **Media + subtitles (0.3.0, desktop/CLI)** — transcribe audio/video
  files, generate/edit/export SRT/WebVTT subtitles, optional
  translation via a provider *you* configure (disabled by default).
  Uses your system FFmpeg (≥4.4, not bundled, never auto-installed);
  WAV transcription works without it. Mobile stays voice-typing only.
- **Optional MCP server (0.3.0)** — `avatype-mcp`, a separate STDIO
  binary for external AI agents, off by default, no daemon/listener.
  See [docs/en/mcp-integration.md](docs/en/mcp-integration.md).
  **AI agents:** follow the step-by-step setup tutorial in
  [docs/agent-integration/README.md](docs/agent-integration/README.md)
  ([فارسی](docs/agent-integration/README.fa.md)) — since 0.5.0 a
  standalone `avatype-agent` binary ships in per-OS/arch release
  archives (MCP stdio + CLI); in 0.4.0 it built from source only.
- **Redesign + identity (0.4.0)** — voiceprint logo and design
  system, Voice Studio desktop with floating Mini Studio, redesigned
  Android/iOS apps, skippable onboarding everywhere, interface in
  Persian/English/Arabic (auto-detected, RTL-aware) separate from the
  spoken language. See [docs/en/design-system.md](docs/en/design-system.md)
  and [docs/en/localization.md](docs/en/localization.md).
- **Pure-black themes + agent theming (0.5.2)** —
  pure-black premium default (no purple gradients), soft-dark /
  light / system / Android dynamic modes, curated and custom
  accents, and themes as data: a validated JSON theme format with
  import/export, `avatype-agent theme` CLI and MCP theme tools so
  an AI agent can design and apply a theme for you. See
  [docs/en/theming.md](docs/en/theming.md).
- **In-app updater (0.5.6)** — Android checks `version.json`
  on launch (6h throttle, opt-out), downloads the signed APK
  in-app, verifies SHA-256 + signing certificate, and hands
  off to Android's native update prompt; desktop AppImage/
  Windows/macOS update via the minisign-verified Tauri
  updater (deb/rpm get verified-download guidance, never
  overwritten); iOS shows an honest notice + link. See
  [docs/en/updates.md](docs/en/updates.md) and
  [0.5.6 release notes](docs/en/release-notes-0.5.6.md).
- **Voice-typing experience (0.5.5)** — core
  prefix-diff text synchronization (minimal range updates,
  user-edit freeze/protection, never silently discard recognized
  text) wired into the Android IME with a pure-Kotlin fallback,
  labelled dictation states with live preview and best-partial
  recovery, session/VAD/decode configuration with a configurable
  final beam, deterministic paragraph segmentation, model
  download/resume/storage management, and a Persian regression
  suite. See [0.5.5 release notes](docs/en/release-notes-0.5.5.md).
- **Dictation performance (0.5.4)** — smart
  dictation thread budget on desktop/Android/iOS (auto/low/
  balanced/max; i7-11700 auto 8 threads was hardcoded 4,
  Galaxy A52s class auto 4 on the big cluster), parallel
  long-dictation final pass on Android, and
  `scripts/benchmark-dictation.py`. See
  [docs/en/dictation-performance.md](docs/en/dictation-performance.md)
  and [0.5.4 release notes](docs/en/release-notes-0.5.4.md).
- **Faster media pipeline + GPU investigation (0.5.3)** — parallel speech-segment transcription with a
  smart thread budget, Silero VAD silence skipping, streaming
  bounded-memory decode (60-min synthetic peak RSS 554 -> 90 MB
  on a 4-core VM), and honest GPU work: feasibility study,
  runtime GPU detection and backend selection in the agent
  (`avatype-agent gpu`, MCP `gpu_status`, 32 tools), CPU
  fallback always explicit until a GPU kernel is measured on
  real hardware. See [docs/en/gpu.md](docs/en/gpu.md) and
  [0.5.3 release notes](docs/en/release-notes-0.5.3.md).
- **Opt-in update checks (0.4.0)** — manual check against update
  metadata you configure; no telemetry, no background checks in this
  build, nothing downloads or installs from a check, and signatures
  are reported unverified until a signing key is configured. See
  [docs/en/updates.md](docs/en/updates.md).
- **0.5.0** — all 20 multilingual
  packs registered once for all their languages in core and every
  shell (e.g. one en-fa pack serves English + Persian, and English
  is equally served by an installed en-es-it-pt — no duplicate
  downloads); mixed Persian/English
  code-switching preserved in one sentence; intent-aware local
  formatting (casual/formal/email/notes/bullets/verbatim, no cloud
  LLM, never invents facts); full Android keyboard (above); long /
  streaming recording without the old fixed 120-second cap; and
  `avatype-agent`, a standalone no-GUI binary (MCP over stdio + CLI)
  evolving `avatype-mcp`, whose name keeps working as an alias.
  See [0.5.0 release notes](docs/en/release-notes-0.5.0.md)
  and [agent integration](docs/en/agent-integration/README.md).

## 📊 Measured performance

Linux x86_64, synthetic clean speech (real-microphone accuracy still
to be measured — synthetic speech is easier):

| Test | Result |
|---|---|
| Persian, 8.2 s clip | word-perfect in 318 ms (RTF 0.039), language ID p = 0.955 |
| English, 6.8 s clip | word-perfect in 383 ms (RTF 0.056) |
| Model load | 0.3–0.9 s |
| Peak RAM (incl. VAD + LID) | 80–95 MB |
| Persian + English pack download | 36.6 MB total |

Upstream TinyASR benchmarks (not ours): Persian FLEURS WER 5.5,
English FLEURS WER 7.8. Details:
[TinyASR validation](docs/en/tinyasr-validation.md).

## 🖥️ Platforms & status

Version 0.6.0, in development: TinyTranslate any-to-any offline
speech translation (direct among all 73 speech languages,
Bergamot fa↔en light/fast fallback), on top of 0.5.9 (Bergamot
fa↔en speech translation), 0.5.8 (ASR speech-recall fixes,
keyboard uppercase fix),
0.5.7 (keyboard redesign) and 0.5.6 (in-app updater). Test evidence is
labelled honestly — compiled is not the same as physically tested.

| Piece | State |
|---|---|
| TinyASR engine validation (fa/en) | ✅ measured on Linux x86_64 |
| Rust core (model manager, audio, text, storage) | ✅ unit + integration tests |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ end-to-end on Linux |
| Desktop app (Tauri 2, Voice Studio + Mini Studio, fa/en/ar RTL UI, all-language picker) | ✅ builds in CI; real mic/insertion testing pending |
| Android app + IME keyboard (full keyboard since 0.5.0, SDK 37; 0.4.0 was voice-first) | 🟡 code complete, CI compile gate; physical/emulator test pending |
| iOS app + keyboard extension (0.4.0 redesign) | 🟡 code complete, unsigned simulator build in CI |
| `avatype-agent` standalone binary (0.5.0) | 🟡 MCP stdio + CLI in per-OS/arch release archives; real-client test pending |
| CI/CD (tests, bundles, APK/AAB, tagged releases) | ✅ workflows live |

Nothing is published to Google Play or the App Store. Branding is
the voiceprint logo (0.4.0, `brand/`). The screenshots and promo
video above show the real 0.4.0 UI in demo mode with sample data,
rendered on the build host. v0.5.3 is published but not yet
physically tested on the maintainer's phone or computer.

## ⬇️ Download & install

Current published release: **v0.5.3** — downloads on
[GitHub Releases](https://github.com/4rsh14/avatype/releases) and
the [project page](https://4rsh14.github.io/avatype/). Three
desktop install paths, all
checksum-verified against the release `SHA256SUMS.txt`:

1. **Ask your AI agent** — copy the install prompt from the
   [download page](https://4rsh14.github.io/avatype/) and paste it
   into your agent; it detects OS/arch, downloads the correct
   release artifact, verifies SHA-256, installs, and reports back.
2. **One-line installer** — `scripts/install.sh` (Linux/macOS) /
   `scripts/install.ps1` (Windows) from this repo: arch detection,
   SHA-256 verification, no unnecessary admin. Download-then-run
   is documented in [docs/en/install.md](docs/en/install.md) —
   blind pipe-to-shell is never the only path.
3. **Direct downloads** — per-platform artifacts on the
   [GitHub Releases page](https://github.com/4rsh14/avatype/releases)
   and the [project page](https://4rsh14.github.io/avatype/),
   labelled by arch/version/format with checksums.

Android: install the signed (self-signed) APK from the project
page; keyboard activation steps are in
[docs/en/install.md](docs/en/install.md). iOS: no signed IPA or
App Store/TestFlight build exists — releases carry a labelled
simulator build only.

### Signing status & which file to install

| Platform | Signing | Install this |
|---|---|---|
| Android | Self-signed release keystore (SHA-256 cert fingerprint `77:5D:47:26:73:7B:BE:1A:DB:89:E4:70:73:9A:3F:EF:CE:AE:6D:05:15:4F:76:AB:64:6F:8A:3B:2D:1E:DB:50`) | The signed release APK linked from the [project page](https://4rsh14.github.io/avatype/), or the release's `-android-debug-installable-for-testing.apk` for testing. **Never an unsigned APK** — Android cannot install one ("invalid package"); releases no longer contain unsigned APK/AAB at all. CI signs automatically once the four `ANDROID_*` secrets are configured. |
| macOS | Ad-hoc signed (`-`), not notarized | The DMG for your CPU; first launch: right-click → Open (Gatekeeper). Notarization needs a paid Apple Developer account. |
| Windows | Unsigned (no fake self-signing) | MSI or NSIS setup; expect a SmartScreen warning (More info → Run anyway). Verify against `SHA256SUMS.txt`. |
| Linux | Unsigned | AppImage/DEB/RPM; verify against `SHA256SUMS.txt`. |
| iOS | No signed IPA (needs Apple Developer account) | Releases contain a labelled simulator build only. On a real device, sideload with AltStore/SideStore and a free Apple ID. |

Note: the debug APK and the signed release APK have different
signatures, so uninstall one before installing the other.

## 🏗️ How it works

```mermaid
flowchart LR
    Mic["🎤 Microphone<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>language ID"]
    LID --> ASR["TinyASR INT4<br/>streaming + final pass"]
    ASR --> Text["Punctuation · timestamps<br/>dictionary · normalization"]
    Text --> Out["⌨️ Insert into any app"]
    Models["📦 Model pack 36.6–46.3 MB<br/>pinned + SHA-256"] -.-> ASR
```

- **Engine:** TinyASR (vendored; upstream relicensed to Apache-2.0
  on 2026-12-29 — see the licence note below). Exactly one
  language per recognition; "auto" runs language identification first.
- **Models:** downloaded once from Hugging Face
  (`TelegramMessenger/TinyASR`), pinned to a commit in
  [`models/manifest.json`](models/manifest.json), resumable,
  checksum-verified, atomically installed. Manual/offline install
  from local files is supported.
- **Desktop:** global hotkey (Alt+Space) where the platform allows
  it, tray, insertion with clipboard fallback. On **Wayland** global
  shortcuts are compositor-controlled — bind a compositor shortcut
  to `avatype --toggle` instead. Wayland text insertion uses
  `wl-copy` (wl-clipboard), `wtype` or `ydotool` when present
  (Arch: `sudo pacman -S wl-clipboard wtype ydotool`); without
  them AvaType falls back to clipboard-only and shows a notice
  saying so.
- **Android:** native app plus a keyboard (IME) you select in
  system settings; live streaming partials via composing text,
  final text committed into any field on stop (batch fallback).
  0.5.0 adds the full QWERTY/Persian keyboard, clipboard, emoji,
  suggestions, and long/streaming recording.
- **iOS:** keyboard extensions cannot access the microphone (Apple
  restriction, never bypassed). Record in the AvaType app; the
  keyboard extension inserts the text via the shared App Group.

## 🚀 Build from source

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en pack
cargo run --release -p avatype-cli -- download-model de     # any of 38 packs
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (WebKitGTK needed on Linux, see platform notes)
cd apps/desktop && npm ci && npm run tauri dev
```

Android needs the NDK and `cargo-ndk`; iOS needs Xcode and XcodeGen.
See [architecture](docs/en/architecture.md) and
[platform notes](docs/en/platforms.md).

## 📚 Documentation

Full documentation in **all 73 languages** — open your language above,
or start with English. English and Persian are maintained; the other
translations are preliminary/machine translations and may lag.

- [Research: comparable projects](docs/en/research.md)
- [Architecture](docs/en/architecture.md)
- [TinyASR validation](docs/en/tinyasr-validation.md)
- [Platform notes and limitations](docs/en/platforms.md)
- [Privacy](docs/en/privacy.md)
- [Troubleshooting](docs/en/troubleshooting.md)
- [Engineering report](docs/en/engineering-report.md)
- [Install guide](docs/en/install.md)
- [Agent integration (avatype-agent / MCP)](docs/en/agent-integration/README.md)
- [Android keyboard](docs/en/android-keyboard.md)
- [Offline speech translation](docs/en/translation.md)
- [0.5.0 release notes](docs/en/release-notes-0.5.0.md)
- [Physical-device testing checklists](DEVICE_TESTING.md)

## 🔒 Privacy

No account, no cloud, no API keys, no telemetry or analytics, no
audio upload, no background networking. The only network activity is
the one-time model download you start. See [privacy](docs/en/privacy.md).

## 📄 Licence

Apache-2.0 for AvaType's own code from 0.5.1 (see
[LICENSE](LICENSE)); releases <=0.5.0 were GPL-3.0-or-later and
remain so for copies already distributed. Upstream TinyASR code
and model weights were relicensed to Apache-2.0 on 2026-12-29;
Silero VAD is MIT; TinyASR training data (YODAS v3) is CC BY 3.0.
Full attribution in [NOTICE](NOTICE), details in
[docs/en/licensing.md](docs/en/licensing.md).

## 🤝 Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Translation improvements for
any of the 73 languages are very welcome; platform claims need
labelled test evidence (compiled / unit / integration / emulator /
physical).
