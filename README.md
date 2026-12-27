# AvaType — آواتایپ

**English** | [فارسی](README.fa.md)

[Afrikaans](README.af.md) · [አማርኛ](README.am.md) · [العربية](README.ar.md) · [অসমীয়া](README.as.md) · [Azərbaycan](README.az.md) · [Башҡорт](README.ba.md) · [Беларуская](README.be.md) · [Български](README.bg.md) · [বাংলা](README.bn.md) · [Bosanski](README.bs.md) · [Čeština](README.cs.md) · [Dansk](README.da.md) · [Deutsch](README.de.md) · [Ελληνικά](README.el.md) · [English](README.md) · [Español](README.es.md) · [Eesti](README.et.md) · [فارسی](README.fa.md) · [Suomi](README.fi.md) · [Français](README.fr.md) · [ગુજરાતી](README.gu.md) · [עברית](README.he.md) · [हिन्दी](README.hi.md) · [Hrvatski](README.hr.md) · [Magyar](README.hu.md) · [Հայերեն](README.hy.md) · [Bahasa Indonesia](README.id.md) · [Íslenska](README.is.md) · [Italiano](README.it.md) · [日本語](README.ja.md) · [ქართული](README.ka.md) · [Қазақша](README.kk.md) · [ខ្មែរ](README.km.md) · [ಕನ್ನಡ](README.kn.md) · [한국어](README.ko.md) · [کوردی](README.ku.md) · [Кыргызча](README.ky.md) · [ລາວ](README.lo.md) · [Lietuvių](README.lt.md) · [Latviešu](README.lv.md) · [Македонски](README.mk.md) · [മലയാളം](README.ml.md) · [Монгол](README.mn.md) · [मराठी](README.mr.md) · [Bahasa Melayu](README.ms.md) · [မြန်မာ](README.my.md) · [Nederlands](README.nl.md) · [Norsk](README.no.md) · [ଓଡ଼ିଆ](README.or.md) · [ਪੰਜਾਬੀ](README.pa.md) · [Polski](README.pl.md) · [Português](README.pt.md) · [Română](README.ro.md) · [Русский](README.ru.md) · [සිංහල](README.si.md) · [Slovenčina](README.sk.md) · [Slovenščina](README.sl.md) · [Shqip](README.sq.md) · [Српски](README.sr.md) · [Svenska](README.sv.md) · [தமிழ்](README.ta.md) · [తెలుగు](README.te.md) · [Тоҷикӣ](README.tg.md) · [ไทย](README.th.md) · [Türkmen](README.tk.md) · [Türkçe](README.tr.md) · [Татарча](README.tt.md) · [Українська](README.uk.md) · [اردو](README.ur.md) · [Oʻzbek](README.uz.md) · [Tiếng Việt](README.vi.md) · [粵語](README.yue.md) · [中文](README.zh.md)


Free, open-source, **offline-first voice typing** for Linux, Windows,
macOS, Android and iOS. Persian and English are first-class. Powered by
Telegram's TinyASR INT4 models: the whole Persian + English pack —
recognizer, voice activity detection, language identification and
paragraphing — is a **36.6 MB** one-time download. After that,
everything works offline.

No account. No cloud. No API key. No subscription. No telemetry.
Your voice never leaves your device.

## Status

Early development (0.1.0, unreleased). What exists today, with test
evidence labelled honestly:

| Piece | State |
|---|---|
| TinyASR engine validation (fa/en) | ✅ measured on Linux x86_64 — [report](docs/en/tinyasr-validation.md) |
| Rust core (model manager, audio, text, storage) | ✅ unit + integration tests |
| CLI (`download-model`, `transcribe`, `doctor`) | ✅ end-to-end on Linux |
| Desktop app (Tauri 2, fa/en RTL) | ✅ frontend builds, Rust compiles, Linux release binary built; real mic/insertion testing pending |
| Android app + voice IME keyboard | 🟡 code complete, compile gate is CI (no SDK in dev env yet) |
| iOS app + keyboard extension | 🟡 code complete, unsigned simulator build in CI |
| CI/CD (tests, bundles, APK/AAB, releases) | ✅ workflows written |

Nothing is published to Google Play or the App Store.

## How it works

- **Engine:** TinyASR (vendored, GPL-3.0-or-later), streaming sessions
  with live partial text, end-of-turn detection, punctuation,
  capitalization and word timestamps. Exactly one language per
  recognition; "auto" runs tinylid language identification first.
- **Models:** downloaded once from Hugging Face
  (`TelegramMessenger/TinyASR`), pinned in `models/manifest.json`,
  SHA-256 verified, resumable, atomically installed. Manual/offline
  install from local `.gz` files is supported.
- **Desktop:** global hotkey (Alt+Space) where the platform allows it,
  tray, text insertion with clipboard fallback. On **Wayland** global
  shortcuts and synthetic input are compositor-controlled, so bind a
  compositor shortcut to `avatype --toggle` instead.
- **Android:** native app plus a real voice keyboard (IME) you can
  select in system settings; dictated text commits into any field.
- **iOS:** keyboard extensions cannot access the microphone (Apple
  restriction, not bypassed). You record in the AvaType app; the
  keyboard extension inserts the text via the shared App Group.
  Copy/share fallback included.

## Measured performance (Linux x86_64, synthetic clean speech)

- Persian 8.2 s clip: transcribed word-perfectly in 318 ms
  (RTF 0.039, ~25× real time), language ID p = 0.955.
- English 6.8 s clip: word-perfect, 383 ms (RTF 0.056).
- Model load 0.3–0.9 s; peak RSS 80–95 MB including VAD + LID.
- CLI binary 4.1 MB; desktop binary 21 MB.

Real-microphone accuracy and phone performance are still to be
measured; synthetic speech is easier than real speech. Upstream
TinyASR benchmarks (not ours): Persian FLEURS WER 5.5.

## Build from source

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- download-model
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (needs WebKitGTK on Linux, see docs)
cd apps/desktop && npm ci && npm run tauri dev
```

Android needs the NDK and `cargo-ndk`; iOS needs Xcode and XcodeGen.
See [architecture](docs/en/architecture.md) and
[platform notes](docs/en/platforms.md).

## Documentation

- [Research: comparable projects](docs/en/research.md)
- [Architecture](docs/en/architecture.md)
- [TinyASR validation](docs/en/tinyasr-validation.md)
- [Platform notes and limitations](docs/en/platforms.md)
- [Privacy](docs/en/privacy.md)
- [Troubleshooting](docs/en/troubleshooting.md)

## Licence

GPL-3.0-or-later (see [LICENSE](LICENSE)). TinyASR code and models are
GPL-3.0-or-later; Silero VAD is MIT; TinyASR training data (YODAS v3)
is CC BY 3.0. Full attribution in [NOTICE](NOTICE).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Documentation ships in English
and Persian together; platform claims need labelled test evidence.
