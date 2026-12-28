# ການກວດສອບ TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

ເຄື່ອງຈັກ: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, ເວີຊັນ API 10, ບໍ່ມີການເພິ່ງພາ, edition 2024. ສ້າງດ້ວຍ rustc 1.101.0: `cargo build --release --features c-api` ໃນ 29.5 s, `libtinyasr.a` 29 MB. ຍັງໃຊ້ໂດຍກົງເປັນການເພິ່ງພາເສັ້ນທາງ Rust ອີກດ້ວຍ.

## API ຕາມທີ່ກວດສອບຈາກແຫຼ່ງທີ່ມາ

- ສຽງ: mono f32 [-1,1] ທີ່ 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` ສະຕຣີມ .tzf ຈາກແຜ່ນ; `Models::load(Files{asr, vad})` ຈາກໄບຕ໌. ໂຮສຕ໌ຕ້ອງ gunzip `.tzf.gz`.
- ໜຶ່ງພາສາຕໍ່ການຮັບຮູ້ໜຶ່ງຄັ້ງເທົ່ານັ້ນ (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); ເລືອກດ້ວຍ tinylid (`lid::Model::detect(audio, &models.langs())`) ເມື່ອບໍ່ຮູ້.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` ແມ່ນຕົວວົນ (iterator) ຂອງຊິ້ນສ່ວນ `Vec<Word>`.
- `Word { text, start, end, join }` — ລວມເຄື່ອງໝາຍວັກຕອນ, ເວລາເປັນ s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (ຄວາມລຳອຽງວັດຈະນານຸກົມ), `set_para(tinypar)` ສຳລັບວັກ, `Options { beam, low_cpu, .. }`.
- ຊິ້ນສະຕຣີມ 320 ms ສຳລັບ en-fa. `langs()` = ["en", "fa"].

## ວັດແທກໄດ້ (ສຽງເວົ້າສັງເຄາະທີ່ສະອາດ: Piper fa_IR-ganji / en_US-lessac)

| | ພາສາເປີເຊຍ 8.19 s | ພາສາອັງກິດ 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| ຮອບໄຟລ໌, 4 threads | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| ຮອບໄຟລ໌, 1 thread | 362 ms, RTF 0.044 | — |
| ການສະຕຣີມ (ການສົ່ງແບບລະເບີດ) | 3.18 s, RTF 0.39, 23 ສ່ວນບາງສ່ວນ | 2.04 s, RTF 0.30, 20 ສ່ວນບາງສ່ວນ |
| ການໂຫລດໂມເດລ | 0.33–0.87 s | |
| RSS ຫຼັງການໂຫລດ | ~50 MB | |
| RSS ໃນລະຫວ່າງ/ຫຼັງ ASR+LID | 79–95 MB | |

ການຖອດຂໍ້ຄວາມຖືກຕ້ອງທຸກຄຳໃນທັງສອງຕົວຢ່າງ, ລວມທັງ ZWNJ ພາສາເປີເຊຍ (می‌خواهم), ເຄື່ອງໝາຍວັກຕອນ ແລະ ການໃສ່ຕົວພິມໃຫຍ່. ຂໍ້ຄວນລະວັງ: ສຽງເວົ້າ TTS ສັງເຄາະງ່າຍກວ່າສຽງໄມໂຄຣໂຟນແທ້; ຄວາມຖືກຕ້ອງໃນການບັນທຶກ fa/en ແທ້ ແລະ ໃນຮາດແວ Android/ເດສທັອບທາງກາຍະພາບຍັງຕ້ອງໄດ້ວັດແທກ.

RSS ສູງກວ່າການອ້າງ ~46 MB ຂອງຕົ້ນນ້ຳເມື່ອລວມ VAD + LID + ບັບເຟີເວລາແລ່ນ; ງົບປະມານ ~100 MB ສູງສຸດໃນເດສທັອບ, ວັດແທກອີກຄັ້ງໃນ Android.

## ໄຟລ໌ໂມເດລ (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| ໄຟລ໌ | ໄບຕ໌ | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

ການຕິດຕັ້ງ fa+en ຕາມຄ່າເລີ່ມຕົ້ນ ≈ ການດາວໂຫລດທັງໝົດ 36.6 MB. ຕຶງການປັບປຸງ HF ແລະ checksum ເຫຼົ່ານີ້ໄວ້ໃນ `models/manifest.json`; ກວດສອບອີກຄັ້ງໃນທຸກການປັບ manifest.

_ການແປນີ້ແມ່ນແປເບື້ອງຕົ້ນ/ໂດຍເຄື່ອງ ແລະ ການປັບປຸງມັນແມ່ນຍິນດີຕ້ອນຮັບ_
