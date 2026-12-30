# Entwicklungsbericht — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Ehrlicher Zustand von AvaType 0.2.0 (nicht veröffentlicht). Nachweiskennzeichnungen: kompiliert / Unit / Integration / Emulator / physisch.

## Implementiert

- **Recherche** zu Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text und TinyASR mit Lizenzen ([research.md](research.md)). Name von VoxType (kollidierte mit ≥3 Projekten) in AvaType geändert.
- **Rust-Kern** (`avatype-core`): fixiertes Modell-Manifest, fortsetzbare, SHA-256-verifizierte, atomare Modelldownloads (+ manuelle Offline-Installation, Proxy/NO_PROXY-Behandlung), Audio-Pipeline-Helfer, fa/en-Textnormalisierung, benutzerdefiniertes Wörterbuch mit Erkennungs-Bias, lokale Einstellungen/Verlauf, `AsrEngine`-Trait + TinyASR-Implementierung mit Streaming-Sitzungen und Spracherkennung.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4,1-MB-Binärdatei.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): Mikrofonaufnahme (cpal), Streaming-Diktat mit Live-Teiltexten, automatische Sprach-ID, Einfügen mit Zwischenablage-Fallback, Tray, globales Alt+Space-Kürzel, `--toggle`/`--cancel`-Einzelinstanz-Fernsteuerung für Wayland, Verlauf.
- **Android** (Kotlin): App mit Modelldownload und Diktat, echte IME-Sprachtastatur, die Text in jedes Feld übernimmt, über JNI-FFI.
- **iOS** (SwiftUI + UIKit-Erweiterung): Die enthaltende App nimmt auf und transkribiert; die Tastaturerweiterung fügt über die App Group ein (Erweiterungen haben keinen Mikrofonzugriff — dokumentiert, nicht umgangen).
- **FFI** (`avatype-ffi`): C-ABI- + JNI-Bindings über dem Kern.
- **CI/CD:** CI (fmt/clippy/Tests unter Linux/Windows/macOS, Frontend-Build, Manifest-Validierung), Desktop-Bundles (AppImage/DEB/RPM, MSI/NSIS, DMG), Mobil (APK/AAB über cargo-ndk, iOS-Simulator), getaggte Releases mit SHA256SUMS, Codequalitäts- und Sicherheits-Workflows, Dependabot, Issue/PR-Vorlagen.
- **Dokumentation:** zweisprachige README, Recherche, Architektur, Validierung, Plattformen, Datenschutz, Fehlerbehebung; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Tatsächlich getestet

| Test | Nachweis |
|---|---|
| TinyASR-fa/en-Transkription, LID, Streaming, Zeitstempel | Integration, Linux x86_64, synthetische Piper-Sprache, wortgenau |
| Prüfsummen des Modell-Manifests gegenüber echten Downloads | Integration |
| Download-Fortsetzung (Range), Wiederholung bei kurzem Lesen, Prüfsummenablehnung, atomare Installation | Unit (lokaler HTTP-Server) |
| Audio Mono/Resample/Ringpuffer/Stille, Textwörterbuch/Abstände/RTL, Speicher-Roundtrip | Unit (8 Kerntests) |
| TinyASR-Upstream-Testsuite | Unit (32 Tests) |
| CLI Ende-zu-Ende: installieren → doctor → fa/en auto transkribieren | Integration, Linux |
| Desktop-Frontend-Build (tsc + vite) | kompiliert |
| Desktop-Rust-Hülle `cargo check` + Release-Binärdatei (21 MB) | kompiliert, Linux |
| FFI-Crate mit JNI-Feature | kompiliert, Linux |
| Gültigkeit des Workflow-YAML | geparst |

## Gemessene Leistung (diese Maschine: Linux-x86_64-VM, 4 vCPU)

- fa 8,19 s: Dateidurchlauf 318 ms (RTF 0,039); CLI Ende-zu-Ende 0,78–1,17 s Wandzeit einschließlich Prozessstart + Modellladen; max. RSS 96 MB.
- en 6,80 s: Dateidurchlauf 383 ms (RTF 0,056); CLI 0,63–0,67 s; RSS ~91 MB.
- Streaming-Burst-RTF 0,30–0,39 mit 20–23 Teiltexten pro Clip.
- LID ~105–114 ms, p ≈ 0,95 in beiden Sprachen.
- Modellpaket-Download 36,6 MB; installiert 41 MB; Laden 0,3–0,9 s.
- Wiederholen mit `benchmarks/run.sh`.

Einschränkung: synthetische saubere TTS-Sprache. Genauigkeit mit echtem Mikrofon, laute Umgebungen, lange Aufnahmen und Telefon-Thermik sind nicht gemessen.

## Noch nicht verifiziert / unvollständig

- **GitHub-Push:** Das Repository `4rsh14/avatype` existiert, aber der Muse-GitHub-Connector hat derzeit nur Lesezugriff (403 beim Schreiben); noch nichts ist gepusht, sodass CI nie gelaufen ist. Der erste Push wird die echte Kompilierprüfung für Windows/macOS/Android/iOS sein.
- **Android:** nicht lokal kompiliert (kein SDK/NDK in der Entwicklungsumgebung); Kotlin + Gradle + JNI sind gegen dokumentierte APIs geschrieben. Emulator- und physische Tests (Galaxy A52s) stehen aus.
- **iOS:** nicht lokal kompiliert (kein Xcode); unsignierter Simulator-Build ist in CI. Signierte IPA erfordert Signaturgeheimnisse.
- **Echte Desktop-Nutzung:** Mikrofonaufnahme, globales Kürzel und Texteingabe brauchen physische Tests unter Arch/Wayland, Windows und macOS. Overlay-Fenster und Einstellungen pro App sind noch nicht gebaut; die Einstellungsoberfläche ist minimal (Sprache + Verlauf).
- **Modelldownload über echtes HTTPS** wurde aus der Entwicklungs-Sandbox nicht ausgeübt (Egress-Proxy lehnt den HTTP-Client ab); derselbe Codepfad ist durch Fortsetzungstests mit lokalem Server und Installationen mit bereitgestellten Dateien abgedeckt.
- **HF-Revisionsfixierung:** Das Manifest fixiert Prüfsummen und die Revision `main`; vor dem ersten Release auf eine Commit-SHA fixieren.
- Das Branding ist ein generiertes Platzhalter-Icon; noch keine Screenshots.
- Keine Store-Veröffentlichung (Play/App Store) — absichtlich, erfordert ausdrückliche Genehmigung und Zugangsdaten.

## Lizenzpflichten

- Gesamtes Produkt GPL-3.0-or-later (TinyASR-Code + Modelle erfordern es).
- Der vendorte TinyASR-Quellcode ist außer Paketierungsfeldern unverändert; `crates/tinyasr/VENDORED.md` verzeichnet den fixierten Commit. Crates.io `tinyasr` 0.1.0 ist API v9, daher wird API v10 vendort.
- NOTICE enthält die Namensnennung für Silero VAD (MIT) und YODAS v3 (CC BY 3.0). Abhängigkeitslizenzen werden im Sicherheits-Workflow geprüft; die Ausgabe von `cargo license` sollte pro Release geprüft werden.

_Diese Übersetzung ist eine vorläufige/maschinelle Übersetzung; Verbesserungen sind willkommen._

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
