# TinyASR-Validierung (2026-12-28, Linux-x86_64-VM, 4 vCPU)

Engine: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, Crate `tinyasr` 0.1.0, API-Version 10, null Abhängigkeiten, Edition 2024. Gebaut mit rustc 1.101.0: `cargo build --release --features c-api` in 29,5 s, `libtinyasr.a` 29 MB. Auch direkt als Rust-Pfadabhängigkeit verwendet.

## API, wie aus dem Quellcode verifiziert

- Audio: Mono f32 [-1,1] bei 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` streamt die .tzf von der Festplatte; `Models::load(Files{asr, vad})` aus Bytes. Der Host muss `.tzf.gz` entpacken (gunzip).
- Genau eine Sprache pro Erkennung (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); bei unbekannter Sprache mit tinylid wählen (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` ist ein Iterator über `Vec<Word>`-Stücke.
- `Word { text, start, end, join }` — Zeichensetzung enthalten, Zeitstempel in s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (Wörterbuch-Bias), `set_para(tinypar)` für Absätze, `Options { beam, low_cpu, .. }`.
- Streaming-Chunk 320 ms für en-fa. `langs()` = ["en", "fa"].

## Gemessen (synthetische saubere Sprache: Piper fa_IR-ganji / en_US-lessac)

| | Persisch 8,19 s | Englisch 6,80 s |
|---|---|---|
| LID | fa, p=0,955, 114 ms | en, p=0,952, 105 ms |
| Dateidurchlauf, 4 Threads | 318 ms, RTF 0,039 | 383 ms, RTF 0,056 |
| Dateidurchlauf, 1 Thread | 362 ms, RTF 0,044 | — |
| Streaming (Burst-Push) | 3,18 s, RTF 0,39, 23 Teiltexte | 2,04 s, RTF 0,30, 20 Teiltexte |
| Modellladen | 0,33–0,87 s | |
| RSS nach dem Laden | ~50 MB | |
| RSS während/nach ASR+LID | 79–95 MB | |

Die Transkription war bei beiden Beispielen wortgenau, einschließlich persischem ZWNJ (می‌خواهم), Zeichensetzung und Großschreibung. Einschränkung: Synthetische TTS-Sprache ist einfacher als echte Mikrofonsprache; die Genauigkeit bei echten fa/en-Aufnahmen und auf physischer Android-/Desktop-Hardware muss noch gemessen werden.

RSS ist höher als die Upstream-Behauptung von ~46 MB, sobald VAD + LID + Laufzeitpuffer enthalten sind; planen Sie ~100 MB Spitze auf dem Desktop ein und messen Sie auf Android erneut.

## Modelldateien (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Datei | Bytes | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30.111.631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1.936.861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3.877.996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714.826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Standardinstallation fa+en ≈ 36,6 MB Download insgesamt. Fixieren Sie die HF-Revision und diese Prüfsummen in `models/manifest.json`; verifizieren Sie bei jeder Manifest-Aktualisierung erneut.

_Diese Übersetzung ist eine vorläufige/maschinelle Übersetzung; Verbesserungen sind willkommen._
