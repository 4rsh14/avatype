# Architektur (Entscheidungsprotokoll, 2026-12-28)

## Entscheidung

- **Gemeinsamer Rust-Kern** (`crates/`): ASR-Abstraktion über TinyASR, Modellverwaltung, Audio-Pipeline (Resample/Mono/Ringpuffer), VAD/Ende der Äußerung, Textnachbearbeitung (Wörterbuch, fa/en-Zeichensetzungsabstände), Speicher (Einstellungen/Verlauf, nur lokal), Plattform-Traits.
- **Desktop- + Mobil-Hülle: Tauri 2** mit einer React- + TypeScript-Oberfläche (fa/en, RTL). Tauri bietet kleine Installer (System-WebView), Tray-, Global-Shortcut-, Autostart- und Zwischenablage-Plugins auf dem Desktop sowie Android/iOS-Ziele aus derselben Codebasis.
- **Native Brücken, wo Tauri nicht hinkommt**:
  - Android: Kotlin-`InputMethodService`-Tastatur + Vordergrunddienst, der den Rust-Kern über JNI/UniFFI-ähnliche Bindings aufruft.
  - iOS: Die enthaltende Swift-App nimmt auf (Mikrofon), die Tastaturerweiterung fügt nur Text ein, der über eine App Group geteilt wird. Kein Versuch, den dokumentierten fehlenden Mikrofonzugriff in Tastaturerweiterungen zu umgehen.
  - Linux Wayland: Globale Kürzel können von Apps nicht registriert werden; die App bietet CLI-Fernsteuerung (`--toggle`, `--cancel`, Handy-Stil), sodass Nutzer ein Compositor-Kürzel (Hyprland/KDE/GNOME) daran binden. X11 nutzt das Global-Shortcut-Plugin. Texteingabe: Zwischenablage + synthetisches Einfügen, wo erlaubt, Nur-Zwischenablage-Fallback, stets pro Sitzung dokumentiert.
- **Modellverwaltung**: versioniertes Manifest (`models/manifest.json`) mit fixierter Hugging-Face-Revision, Größe und SHA-256 pro Paket, fortsetzbarem Download, atomarer Installation (Download → Verifizieren → Umbenennen), Abbruch, manueller/Offline-Installation. Standardpaket: `en-fa`. Nur `.tzf.gz`-Laufzeitpakete, niemals Float32-Checkpoints.
- **Lizenz**: GPL-3.0-or-later für das gesamte Produkt (TinyASR-Code+Modelle). NOTICE enthält die Namensnennung für TinyASR, Silero VAD (MIT) und YODAS v3 (CC BY 3.0).

## Warum nicht die Alternativen

- Electron (OpenWhispr): Der Fußabdruck widerspricht dem Leichtgewichtig-Ziel.
- Separate native Apps pro Plattform: fünf Codebasen, kein gemeinsamer Kern.
- Whisper.cpp: Modellgrößen (≥148 MB) und schwächere Persisch-Geschichte als ein dediziertes 34-MiB-fa-Paket; hinter der ASR-Abstraktion weiterhin möglich gehalten.

## Ehrlichkeitsregeln für Plattformen

- „Unterstützt“ bedeutet: echter Einstiegspunkt + getestete Integration, gekennzeichnet als kompiliert / Unit-getestet / integrationstestet / Emulator / physisches Gerät.
- iOS-IPA nur mit Signaturzugangsdaten; andernfalls Simulator/unsigniertes Archiv, als solches gekennzeichnet.
- Wayland-Einfüge- und Kürzelgrenzen werden dokumentiert, nicht versteckt.

## Baureihenfolge

1. TinyASR validieren: unter Linux x86_64 bauen, fa+en-Beispiele transkribieren, RAM/Latenz/RTF messen.
2. Rust-Kern + Modellverwaltung + CLI-Diktatnachweis.
3. Tauri-Desktop (Linux zuerst: Arch ist das System des Maintainers).
4. Android-App + IME.
5. iOS-App + Tastaturerweiterung.
6. CI-Matrix, Paketierung, Release-Automatisierung, durchgehend fa/en-Dokumentation.

_Diese Übersetzung ist eine vorläufige/maschinelle Übersetzung; Verbesserungen sind willkommen._
