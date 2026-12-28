# Validación de TinyASR (2026-12-28, VM Linux x86_64, 4 vCPU)

Motor: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, versión de API 10, cero dependencias, edición 2024. Compilado con rustc 1.101.0: `cargo build --release --features c-api` en 29,5 s, `libtinyasr.a` 29 MB. También usado directamente como dependencia de ruta de Rust.

## API tal como se verificó desde el código fuente

- Audio: mono f32 [-1,1] a 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` lee el .tzf en streaming desde el disco; `Models::load(Files{asr, vad})` desde bytes. El host debe descomprimir (gunzip) el `.tzf.gz`.
- Exactamente un idioma por reconocimiento (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); elige con tinylid (`lid::Model::detect(audio, &models.langs())`) cuando se desconoce.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` es un iterador de piezas `Vec<Word>`.
- `Word { text, start, end, join }` — puntuación incluida, marcas de tiempo en s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (sesgo de diccionario), `set_para(tinypar)` para párrafos, `Options { beam, low_cpu, .. }`.
- Fragmento de streaming de 320 ms para en-fa. `langs()` = ["en", "fa"].

## Medido (habla sintética limpia: Piper fa_IR-ganji / en_US-lessac)

| | Persa 8,19 s | Inglés 6,80 s |
|---|---|---|
| LID | fa, p=0,955, 114 ms | en, p=0,952, 105 ms |
| Pasada de archivo, 4 hilos | 318 ms, RTF 0,039 | 383 ms, RTF 0,056 |
| Pasada de archivo, 1 hilo | 362 ms, RTF 0,044 | — |
| Streaming (envío en ráfaga) | 3,18 s, RTF 0,39, 23 parciales | 2,04 s, RTF 0,30, 20 parciales |
| Carga del modelo | 0,33–0,87 s | |
| RSS tras la carga | ~50 MB | |
| RSS durante/después de ASR+LID | 79–95 MB | |

La transcripción fue palabra por palabra en ambas muestras, incluido el ZWNJ persa (می‌خواهم), la puntuación y las mayúsculas. Advertencia: el habla TTS sintética es más fácil que el habla real con micrófono; la precisión en grabaciones reales fa/en y en hardware físico Android/escritorio aún debe medirse.

El RSS es mayor que la afirmación upstream de ~46 MB una vez incluidos VAD + LID + búferes de ejecución; presupuesta ~100 MB de máximo en escritorio, mide de nuevo en Android.

## Archivos de modelo (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Archivo | Bytes | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30.111.631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1.936.861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3.877.996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714.826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Instalación por defecto fa+en ≈ 36,6 MB de descarga total. Fija la revisión HF y estas sumas de comprobación en `models/manifest.json`; vuelve a verificar en cada actualización del manifiesto.

_Esta traducción es una traducción inicial/automática; las mejoras son bienvenidas._
