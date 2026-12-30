# Recherche: bestehende Projekte und TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: Prüfung öffentlicher READMEs, Lizenzen, Repository-Struktur und Workflow-Listen auf Quellcodeebene. Kein Code Dritter wurde ausgeführt oder kopiert.

## Referenzprojekte

| Projekt | Stack | Plattformen | ASR | Lizenz | Was es beweist / Grenzen |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript Monorepo, mobil + Desktop + Enterprise + CLI | macOS/Windows/Linux, mobil | Lokales Whisper (optionale GPU) oder Cloud-Anbieter, KI-Bereinigung, Glossar-Sync | AGPL-3.0 | Eine vollständige Produktoberfläche existiert, aber der Umfang (Enterprise, Sync, Cloud) ist weit schwerer als ein leichtgewichtiges Offline-Werkzeug. |
| Handy | Tauri (Rust + React), Nix-Paketierung | Windows/macOS/Linux Desktop | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Nächste Desktop-UX-Referenz: Halten/Umschalten per Kürzel, Einfügen in jedes Feld, CLI-Fernsteuerungs-Flags (`--toggle-transcription`, `--cancel`) — das Wayland-Umgehungmuster. Kein Mobilgerät, Modelle sind Hunderte MB groß. |
| OpenWhispr | Electron + React, Expo mobil | macOS/Windows/Linux, mobil | Lokales Whisper/Parakeet/CoreML + Cloud BYOK, Meetings, Diarisierung, Agenten | MIT | Breitester Funktionsumfang und Release-Matrix (dmg/exe/AppImage/deb/rpm), aber Electron-Fußabdruck und Cloud-/Agenten-Umfang widersprechen dem Leichtgewichtig-Ziel. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux Desktop | Lokales Whisper (148 MB–1,6 GB) oder Cloud BYOK, LLM-Umschreibung, Profile pro App | MIT | Gute Muster: Modell bei Kürzel laden / nach Leerlauf entladen, Zwischenablage-Fallback bei verweigerter Barrierefreiheit, ehrliche Tabelle „wohin geht meine Stimme“. Kein Mobilgerät. |
| TinyASR (dkaraush) | Rust-Bibliothek ohne Abhängigkeiten, C API, WASM | Mobil/Desktop/Browser (behauptet) | INT4 Zipformer/Zapformer, 38 Pakete / 75 Sprachen, Streaming + zweiter Durchlauf, Zeichensetzung, Zeitstempel, Silero VAD, tinylid LID, tinypar Absätze | GPL-3.0-or-later (Code **und** Modelle) | Der Unterscheidungsfaktor: ~30–38 MiB pro Paket, ~40–46 MB RAM. Persisches Paket existiert; ein kombiniertes `en-fa`-Paket existiert ebenfalls. |

## Aus offiziellen Quellen verifizierte TinyASR-Fakten

- Rust-Crate `tinyasr` 0.1.0, Edition 2024, `crate-type = ["rlib", "staticlib"]`, Features `std` (Standard) und `c-api`, **null Abhängigkeiten**. Nativer Build: `cargo build --release --features c-api` → `libtinyasr.a`, Header `include/tinyasr.h`, `include/tinylid.h`.
- SIMD-Kernel: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. Nur CPU.
- Modelle auf Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz` (38 Pakete), `tinylid.bin.gz` (~4 MiB, 78 Sprachen), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Float32-Checkpoints unter `checkpoints/float32/` dürfen von Endnutzern nie heruntergeladen werden.
- Persisch: FLEURS WER/CER 5,5/1,9, Common Voice 17 11,7/3,1 (Upstream-Benchmark, Paket 34,2 MiB). Englisch: 7,8/3,4 FLEURS, 13,5/6,6 CV17. Dies sind Upstream-Zahlen, nicht unsere Messungen.
- Ein `en-fa`-Paket existiert, sodass die Standardinstallation Persisch+Englisch ein einziger ~35-MiB-Download statt zwei Pakete sein kann.
- Lizenz: GPL-3.0-or-later für Bibliothek und Modelle; Upstream bittet Verteiler ausdrücklich, den App-Quellcode zu veröffentlichen. Silero VAD ist MIT; Trainingsdaten YODAS v3 sind CC BY 3.0 (Namensnennung erforderlich).

## Was dieses Projekt anders macht

1. TinyASR-zuerst statt Whisper: Ein ~35-MiB-Paket deckt fa+en ab, gegenüber 148 MB–1,6 GB Whisper-Downloads in den Referenzen.
2. Keine Cloud, kein Konto, kein API-Schlüssel, keine Telemetrie — überhaupt nicht, nicht als Modus.
3. Persisch/Englisch erstklassig: RTL-Oberfläche, gemischtes fa/en-Diktat, fa-Wörterbuch.
4. Echte Android-IME (InputMethodService) und ein konformes iOS-Design (Tastaturerweiterungen haben keinen Mikrofonzugriff; die Aufnahme erfolgt in der enthaltenden App, der Text wird von der Erweiterung über die App Group eingefügt).
5. GPL-3.0-or-later für das gesamte Produkt, entsprechend den TinyASR-Pflichten, statt eine permissive Lizenz vorzutäuschen.

## Offene Fragen, die durch Bauen zu validieren sind (nicht angenommen)

- Genaue Rust-API-Oberfläche von `tinyasr` 0.1.0 (Streaming-Sitzungstyp, Audioformat: erwartete Abtastrate/Kanäle, Threading-Modell, Abbruch).
- Ob die Crate auf crates.io veröffentlicht ist oder eine fixierte Git-Abhängigkeit sein muss; in jedem Fall per Commit fixieren.
- Laden von Modelldateien: Streaming-Laden von `.tzf.gz` gegenüber dekomprimiertem `.tzf`.
- Verhalten unter Linux ARM64, Windows ARM64, macOS Intel (SIMD-Fallbacks).
- Speichergrenzen der iOS-Tastaturerweiterung gegenüber ~46 MB Modell-RAM: Das Modell kann wahrscheinlich nicht in der Erweiterung leben; es muss in der enthaltenden App leben.

## Name

Der ursprüngliche Arbeitsname „VoxType“ kollidiert mit mindestens drei öffentlichen Sprachdiktat-Projekten (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). Das Projekt wurde am 2026-12-28 in **AvaType** (آواتایپ) umbenannt.

_Diese Übersetzung ist eine vorläufige/maschinelle Übersetzung; Verbesserungen sind willkommen._
