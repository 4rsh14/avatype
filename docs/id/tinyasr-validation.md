# Validasi TinyASR (2026-12-28, VM Linux x86_64, 4 vCPU)

Mesin: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, versi API 10, tanpa dependensi, edition 2024. Dibangun dengan rustc 1.101.0: `cargo build --release --features c-api` dalam 29,5 dtk, `libtinyasr.a` 29 MB. Juga digunakan langsung sebagai dependensi jalur Rust.

## API sebagaimana diverifikasi dari sumber

- Audio: mono f32 [-1,1] pada 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` mengalirkan .tzf dari disk; `Models::load(Files{asr, vad})` dari byte. Host harus men-gunzip `.tzf.gz`.
- Tepat satu bahasa per pengenalan (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); pilih dengan tinylid (`lid::Model::detect(audio, &models.langs())`) bila tidak diketahui.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` adalah iterator potongan `Vec<Word>`.
- `Word { text, start, end, join }` — tanda baca termasuk, cap waktu dalam detik.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (bias kamus), `set_para(tinypar)` untuk paragraf, `Options { beam, low_cpu, .. }`.
- Potongan streaming 320 ms untuk en-fa. `langs()` = ["en", "fa"].

## Terukur (ucapan bersih sintetis: Piper fa_IR-ganji / en_US-lessac)

| | Persia 8,19 dtk | Inggris 6,80 dtk |
|---|---|---|
| LID | fa, p=0,955, 114 ms | en, p=0,952, 105 ms |
| Putaran berkas, 4 thread | 318 ms, RTF 0,039 | 383 ms, RTF 0,056 |
| Putaran berkas, 1 thread | 362 ms, RTF 0,044 | — |
| Streaming (dorong burst) | 3,18 dtk, RTF 0,39, 23 parsial | 2,04 dtk, RTF 0,30, 20 parsial |
| Pemuatan model | 0,33–0,87 dtk | |
| RSS setelah muat | ~50 MB | |
| RSS selama/setelah ASR+LID | 79–95 MB | |

Transkripsi sempurna per kata pada kedua sampel, termasuk ZWNJ Persia (می‌خواهم), tanda baca, dan kapitalisasi. Peringatan: ucapan TTS sintetis lebih mudah daripada ucapan mikrofon asli; akurasi pada rekaman fa/en asli dan perangkat keras Android/desktop fisik masih harus diukur.

RSS lebih tinggi daripada klaim hulu ~46 MB setelah VAD + LID + buffer runtime dimasukkan; anggarkan puncak ~100 MB di desktop, ukur lagi di Android.

## Berkas model (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Berkas | Byte | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30.111.631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1.936.861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3.877.996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714.826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Instalasi fa+en bawaan ≈ total unduhan 36,6 MB. Pin revisi HF dan checksum ini di `models/manifest.json`; verifikasi ulang pada setiap kenaikan manifes.


_Terjemahan ini adalah terjemahan awal/mesin; kontribusi untuk memperbaikinya sangat diterima._
