# Pengesahan TinyASR (2026-12-28, VM Linux x86_64, 4 vCPU)

Enjin: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, versi API 10, tanpa kebergantungan, edition 2024. Dibina dengan rustc 1.101.0: `cargo build --release --features c-api` dalam 29.5 saat, `libtinyasr.a` 29 MB. Juga digunakan terus sebagai kebergantungan laluan Rust.

## API sebagaimana disahkan daripada sumber

- Audio: mono f32 [-1,1] pada 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` menstrim .tzf daripada cakera; `Models::load(Files{asr, vad})` daripada bait. Hos mesti gunzip `.tzf.gz`.
- Tepat satu bahasa setiap pengecaman (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); pilih dengan tinylid (`lid::Model::detect(audio, &models.langs())`) apabila tidak diketahui.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` ialah iterator kepingan `Vec<Word>`.
- `Word { text, start, end, join }` — tanda baca termasuk, cap masa dalam saat.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (bias kamus), `set_para(tinypar)` untuk perenggan, `Options { beam, low_cpu, .. }`.
- Ketulan penstriman 320 ms untuk en-fa. `langs()` = ["en", "fa"].

## Diukur (pertuturan bersih sintetik: Piper fa_IR-ganji / en_US-lessac)

| | Parsi 8.19 saat | Inggeris 6.80 saat |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Laluan fail, 4 thread | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Laluan fail, 1 thread | 362 ms, RTF 0.044 | — |
| Penstriman (tolak burst) | 3.18 saat, RTF 0.39, 23 separa | 2.04 saat, RTF 0.30, 20 separa |
| Pemuatan model | 0.33–0.87 saat | |
| RSS selepas muat | ~50 MB | |
| RSS semasa/selepas ASR+LID | 79–95 MB | |

Transkripsi sempurna sepatah kata pada kedua-dua sampel, termasuk ZWNJ Parsi (می‌خواهم), tanda baca dan huruf besar. Amaran: pertuturan TTS sintetik lebih mudah daripada pertuturan mikrofon sebenar; ketepatan pada rakaman fa/en sebenar dan perkakasan Android/desktop fizikal masih perlu diukur.

RSS lebih tinggi daripada dakwaan hulu ~46 MB selepas VAD + LID + penimbal runtime dimasukkan; bajet puncak ~100 MB di desktop, ukur semula di Android.

## Fail model (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fail | Bait | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Pemasangan fa+en lalai ≈ jumlah muat turun 36.6 MB. Pin semakan HF dan checksum ini dalam `models/manifest.json`; sahkan semula pada setiap kenaikan manifes.


_Terjemahan ini ialah terjemahan awal/mesin; sumbangan untuk memperbaikinya amat dialu-alukan._
