# AvaType — آواتایپ

[English](../../README.md) | [فارسی](../fa/README.md)

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · **Deutsch** · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

Kostenloses, quelloffenes, **Offline-first-Sprachdiktat** für Linux, Windows, macOS, Android und iOS. Persisch und Englisch werden erstklassig unterstützt. Angetrieben von den TinyASR-INT4-Modellen von Telegram: Das gesamte Persisch- + Englisch-Paket — Erkenner, Sprachaktivitätserkennung, Spracherkennung und Absatzgliederung — ist ein einmaliger Download von **36,6 MB**. Danach funktioniert alles offline.

Kein Konto. Keine Cloud. Kein API-Schlüssel. Kein Abonnement. Keine Telemetrie. Ihre Stimme verlässt Ihr Gerät nie.

## Status

Frühe Entwicklung (0.2.0, nicht veröffentlicht). Was heute existiert, mit ehrlich gekennzeichneten Testnachweisen:

| Teil | Zustand |
|---|---|
| Validierung der TinyASR-Engine (fa/en) | ✅ gemessen unter Linux x86_64 — [Bericht](tinyasr-validation.md) |
| Rust-Kern (Modellverwaltung, Audio, Text, Speicher) | ✅ Unit- + Integrationstests |
| CLI (`download-model`, `transcribe`, `doctor`) | ✅ Ende-zu-Ende unter Linux |
| Desktop-App (Tauri 2, fa/en RTL) | ✅ Frontend baut, Rust kompiliert, Linux-Release-Binärdatei gebaut; echte Mikrofon-/Einfügetests stehen aus |
| Android-App + Sprach-IME-Tastatur | 🟡 Code vollständig, Kompilierprüfung ist CI (noch kein SDK in der Entwicklungsumgebung) |
| iOS-App + Tastaturerweiterung | 🟡 Code vollständig, unsignierter Simulator-Build in CI |
| CI/CD (Tests, Bundles, APK/AAB, Releases) | ✅ Workflows geschrieben |

Nichts ist bei Google Play oder im App Store veröffentlicht.

## Funktionsweise

- **Engine:** TinyASR (vendored, Apache-2.0), Streaming-Sitzungen mit Live-Teiltext, Erkennung des Redeendes, Zeichensetzung, Großschreibung und Wort-Zeitstempeln. Genau eine Sprache pro Erkennung; „auto“ führt zuerst die Spracherkennung mit tinylid aus.
- **Modelle:** einmalig von Hugging Face heruntergeladen (`TelegramMessenger/TinyASR`), in `models/manifest.json` fixiert, SHA-256-verifiziert, fortsetzbar, atomar installiert. Manuelle/Offline-Installation aus lokalen `.gz`-Dateien wird unterstützt.
- **Desktop:** globales Tastaturkürzel (Alt+Space), wo die Plattform es erlaubt, Tray, Texteingabe mit Zwischenablage-Fallback. Unter **Wayland** werden globale Kürzel und synthetische Eingaben vom Compositor gesteuert; binden Sie stattdessen ein Compositor-Kürzel an `avatype --toggle`.
- **Android:** native App plus eine echte Sprachtastatur (IME), die Sie in den Systemeinstellungen auswählen können; diktierter Text wird in jedes Feld übernommen.
- **iOS:** Tastaturerweiterungen können nicht auf das Mikrofon zugreifen (Apple-Einschränkung, nicht umgangen). Sie nehmen in der AvaType-App auf; die Tastaturerweiterung fügt den Text über die gemeinsame App Group ein. Kopier-/Teilen-Fallback enthalten.

## Gemessene Leistung (Linux x86_64, synthetische saubere Sprache)

- Persischer 8,2-s-Clip: wortgenau in 318 ms transkribiert (RTF 0,039, ~25× Echtzeit), Sprach-ID p = 0,955.
- Englischer 6,8-s-Clip: wortgenau, 383 ms (RTF 0,056).
- Modellladen 0,3–0,9 s; Spitzen-RSS 80–95 MB einschließlich VAD + LID.
- CLI-Binärdatei 4,1 MB; Desktop-Binärdatei 21 MB.

Genauigkeit mit echtem Mikrofon und Leistung auf Telefonen müssen noch gemessen werden; synthetische Sprache ist einfacher als echte Sprache. Upstream-TinyASR-Benchmarks (nicht unsere): Persisch FLEURS WER 5,5.

## Aus dem Quellcode bauen

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- download-model
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (needs WebKitGTK on Linux, see docs)
cd apps/desktop && npm ci && npm run tauri dev
```

Android benötigt das NDK und `cargo-ndk`; iOS benötigt Xcode und XcodeGen. Siehe [Architektur](architecture.md) und [Plattformhinweise](platforms.md).

## Dokumentation

- [Recherche: vergleichbare Projekte](research.md)
- [Architektur](architecture.md)
- [TinyASR-Validierung](tinyasr-validation.md)
- [Plattformhinweise und Einschränkungen](platforms.md)
- [Datenschutz](privacy.md)
- [Fehlerbehebung](troubleshooting.md)

## Lizenz

Apache-2.0 (siehe [LICENSE](../../LICENSE)). TinyASR-Code und -Modelle sind Apache-2.0; Silero VAD ist MIT; TinyASR-Trainingsdaten (YODAS v3) sind CC BY 3.0. Vollständige Namensnennung in [NOTICE](../../NOTICE).

## Mitwirken

Siehe [CONTRIBUTING.md](../../CONTRIBUTING.md). Die Dokumentation erscheint gemeinsam auf Englisch und Persisch; Plattformbehauptungen brauchen gekennzeichnete Testnachweise.

_Diese Übersetzung ist eine vorläufige/maschinelle Übersetzung; Verbesserungen sind willkommen._













---

> **AvaType 0.6.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.9 is the current published release**
> (Apache-2.0) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.6.0 is in
> development** (not yet published): TinyTranslate any-to-any
> offline speech translation — speak one language, type another,
> direct among all 73 speech languages (82 languages with modular
> shared packs; first direction ~47 MB, each extra language
> ~10 MB, pinned SHA-256, finalized segments only, original text
> as fallback), with Mozilla Bergamot fa<->en kept as the
> light/fast fallback (~15 MB per direction)
> (docs/en/translation.md). 0.5.9: offline speech translation
> fa<->en with Bergamot. 0.5.8: shift types uppercase again in the
> Cyrillic/Greek/Armenian/Georgian keyboards (effectively
> lowercase-only in 0.5.7), and media/subtitle transcription
> misses less speech (inner/outer VAD match, gain
> normalization, suspicious-gap recovery). AvaType is
> not Persian-specific; Persian is a strength, not the
> boundary. 0.5.7: Android keyboard redesign — mic in the
> toolbar instead of oversized voice bars, rebuilt Persian
> layout, and a typeable layout for every one of the 73
> voice-supported languages (globe tap cycles, long-press
> picks; Chinese/Cantonese are Latin layouts without a
> candidate engine yet). 0.5.6: in-app updater — Android checks version.json on
> launch (6h throttle, opt-out), downloads the signed APK
> in-app, verifies SHA-256 and the signing certificate, and
> hands off to Android's native update prompt; desktop
> AppImage/Windows/macOS update via the minisign-verified
> Tauri updater (deb/rpm get verified-download guidance);
> iOS shows an honest notice. 0.5.5: a voice-typing experience
> release — core prefix-diff text synchronization (minimal range
> updates, user-edit freeze/protection, recognized text never
> silently discarded) wired into the Android IME with a
> pure-Kotlin fallback, labelled dictation states with live
> preview and best-partial recovery, session/VAD/decode
> configuration with a configurable final beam, deterministic
> paragraph segmentation, model download/resume/storage
> management, and a Persian regression suite. 0.5.4: dictation
> performance — a smart thread budget on desktop/Android/iOS
> (auto/low/balanced/max, big-core aware on Android), a parallel
> long-dictation final pass on Android, efficiency tuning and an
> official benchmark page. 0.5.3 features: a
> faster media pipeline — parallel speech-segment transcription
> with a smart thread budget, Silero VAD silence skipping,
> streaming bounded-memory decode — plus honest GPU work: a
> feasibility study, runtime GPU detection and backend selection
> in `avatype-agent` (`gpu` CLI, MCP `gpu_status`, 32 tools) with
> explicit CPU fallback until a GPU kernel is measured on real
> hardware, and Android backup/migration export-import. 0.5.2:
> pure-black premium theme system and themes as data (validated
> JSON theme format, `avatype-agent theme` CLI, MCP theme tools).
> 0.5.1: Apache-2.0 licensing after upstream TinyASR relicensed,
> Android debug builds as a separate testing app
> (`app.avatype.debug`) so signed updates install in place,
> Gboard-grade keyboard. Earlier: multilingual model packs
> registered once for all their languages (73 language codes
> across 38 packs), mixed Persian/English code-switching
> preserved, intent-aware local formatting (no cloud LLM), a full
> Android keyboard with voice dictation primary, long/streaming
> recording, and `avatype-agent`, a standalone no-GUI binary
> exposing AvaType over MCP (stdio) and a CLI for AI agents.
> Honest limits: recognition quality is not claimed equal for
> all 73 languages; GPU execution does not exist yet (detection/
> reporting only); iOS ships as a labelled simulator build only
> and its keyboard extension cannot access the microphone (Apple
> restriction) or import custom themes; Android's signed APK is
> self-signed and hosted on the project page; macOS is ad-hoc
> signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
