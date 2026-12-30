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

> **AvaType 0.5.1 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.0 is the current published release**
> (2026-12-30, GPL-3.0-or-later) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.5.1 is in
> development** (not yet published): it relicenses AvaType to
> Apache-2.0 after upstream TinyASR relicensed its code and model
> weights, makes Android debug builds a separate testing app
> (`app.avatype.debug`) so they never block signed updates, and
> redesigns the Android keyboard and project page with a premium
> Material-3-aligned design system. 0.5.0 features: multilingual
> model packs registered once for all their languages (73 language
> codes across 38 packs, 36.6-46.3 MB per pack), mixed
> Persian/English code-switching preserved in one sentence,
> intent-aware local formatting (no cloud LLM), a full Android
> keyboard (English QWERTY + Persian layout, clipboard, emoji,
> suggestions) with voice dictation still primary, long/streaming
> recording without the old fixed 120-second cap, and
> `avatype-agent`, a standalone no-GUI binary exposing AvaType
> over MCP (stdio) and a CLI for AI agents. Desktop installs get
> three paths on the download page: a copyable AI-agent install
> prompt, a verified one-line installer, and direct release
> downloads with SHA-256 checksums. Honest limits: recognition
> quality is not claimed equal for all 73 languages (measured
> evidence covers Persian/English synthetic speech); iOS keyboard
> extensions cannot access the microphone (Apple restriction) and
> iOS ships as a labelled simulator build only; Android's signed
> APK is self-signed and hosted on the project page; macOS is
> ad-hoc signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
