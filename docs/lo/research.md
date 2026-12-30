# ການຄົ້ນຄວ້າ: ໂຄງການທີ່ມີຢູ່ ແລະ TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

ສະຖານະ: ການກວດສອບລະດັບແຫຼ່ງທີ່ມາຂອງ README ສາທາລະນະ, ໃບອະນຸຍາດ, ໂຄງສ້າງຄັງເກັບ (repository) ແລະ ລາຍການຂະບວນການເຮັດວຽກ. ບໍ່ມີໂຄ້ດຂອງພາກສ່ວນທີສາມໃດຖືກແລ່ນ ຫຼື ຄັດລອກ.

## ໂຄງການອ້າງອີງ

| ໂຄງການ | ສະແຕັກ | ແພລດຟອມ | ASR | ໃບອະນຸຍາດ | ສິ່ງທີ່ມັນພິສູດ / ຂໍ້ຈຳກັດ |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, ມືຖື + ເດສທັອບ + ວິສາຫະກິດ + CLI | macOS/Windows/Linux, ມືຖື | Whisper ໃນທ້ອງຖິ່ນ (GPU ເປັນທາງເລືອກ) ຫຼື ຜູ້ໃຫ້ບໍລິການຄລາວ, ການທຳຄວາມສະອາດດ້ວຍ AI, ການຊິງຄ໌ຄຳສັບ | AGPL-3.0 | ພື້ນຜິວຜະລິດຕະພັນເຕັມຮູບແບບມີຢູ່, ແຕ່ຂອບເຂດ (ວິສາຫະກິດ, ການຊິງຄ໌, ຄລາວ) ໜັກກວ່າເຄື່ອງມືອອບລາຍທີ່ເບົາຫຼາຍ. |
| Handy | Tauri (Rust + React), ການຫຸ້ມຫໍ່ Nix | ເດສທັອບ Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | ການອ້າງອີງ UX ເດສທັອບທີ່ໃກ້ຄຽງທີ່ສຸດ: ປຸ່ມລັດແບບກົດຄ້າງ/ສະຫຼັບ, ວາງເຂົ້າໃນທຸກຊ່ອງ, ທຸງ (flags) ການຄວບຄຸມໄລຍະໄກ CLI (`--toggle-transcription`, `--cancel`) — ຮູບແບບວິທີແກ້ໄຂ Wayland. ບໍ່ມີມືຖື, ໂມເດລມີຂະໜາດຫຼາຍຮ້ອຍ MB. |
| OpenWhispr | Electron + React, ມືຖື Expo | macOS/Windows/Linux, ມືຖື | Whisper/Parakeet/CoreML ໃນທ້ອງຖິ່ນ + ຄລາວ BYOK, ກອງປະຊຸມ, diarization, agents | MIT | ຊຸດຄຸນສົມບັດທີ່ກວ້າງທີ່ສຸດ ແລະ ມາຕຣິກການເປີດຕົວ (dmg/exe/AppImage/deb/rpm), ແຕ່ຮອຍຕີນ Electron ແລະ ຂອບເຂດຄລາວ/agent ຂັດກັບເປົ້າໝາຍທີ່ເບົາ. |
| JDrechsler/speech-to-text | Tauri (Svelte) | ເດສທັອບ macOS/Windows/Linux | Whisper ໃນທ້ອງຖິ່ນ (148 MB–1.6 GB) ຫຼື ຄລາວ BYOK, ການຂຽນໃໝ່ດ້ວຍ LLM, ໂປຣໄຟລ໌ຕໍ່ແອັບ | MIT | ຮູບແບບທີ່ດີ: ການໂຫລດໂມເດລເມື່ອກົດປຸ່ມລັດ/ຖອດອອກຫຼັງບໍ່ໃຊ້ງານ, ທາງສຳຮອງ clipboard ເມື່ອ Accessibility ຖືກປະຕິເສດ, ຕາຕະລາງ "ສຽງຂອງຂ້ອຍໄປໃສ" ທີ່ຊື່ສັດ. ບໍ່ມີມືຖື. |
| TinyASR (dkaraush) | ຫ້ອງສະໝຸດ Rust ທີ່ບໍ່ມີການເພິ່ງພາ, C API, WASM | ມືຖື/ເດສທັອບ/ບຣາວເຊີ (ອ້າງວ່າ) | INT4 Zipformer/Zapformer, 38 ຊຸດ / 75 ພາສາ, ການສະຕຣີມ + ຮອບທີສອງ, ເຄື່ອງໝາຍວັກຕອນ, ເວລາ, Silero VAD, tinylid LID, ວັກ tinypar | GPL-3.0-or-later (ໂຄ້ດ **ແລະ** ໂມເດລ) | ຕົວແຍກຄວາມແຕກຕ່າງ: ~30–38 MiB ຕໍ່ຊຸດ, RAM ~40–46 MB. ຊຸດພາສາເປີເຊຍມີຢູ່; ຊຸດລວມ `en-fa` ກໍມີຢູ່ເຊັ່ນກັນ. |

## ຂໍ້ເທັດຈິງ TinyASR ທີ່ກວດສອບຈາກແຫຼ່ງທາງການ

- crate Rust `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`, ຄຸນສົມບັດ `std` (ຄ່າເລີ່ມຕົ້ນ) ແລະ `c-api`, **ບໍ່ມີການເພິ່ງພາ**. ການສ້າງພື້ນເມືອງ: `cargo build --release --features c-api` → `libtinyasr.a`, ສ່ວນຫົວ `include/tinyasr.h`, `include/tinylid.h`.
- ແກນ SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. CPU ເທົ່ານັ້ນ.
- ໂມເດລໃນ Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz` (38 ຊຸດ), `tinylid.bin.gz` (~4 MiB, 78 ພາສາ), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. ຈຸດກວດສອບ Float32 ພາຍໃຕ້ `checkpoints/float32/` ຕ້ອງບໍ່ຖືກດາວໂຫລດໂດຍຜູ້ໃຊ້ສຸດທ້າຍເດັດຂາດ.
- ພາສາເປີເຊຍ: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (ເກນມາດຕະຖານຕົ້ນນ້ຳ, ຊຸດ 34.2 MiB). ພາສາອັງກິດ: 7.8/3.4 FLEURS, 13.5/6.6 CV17. ສິ່ງເຫຼົ່ານີ້ແມ່ນຕົວເລກຕົ້ນນ້ຳ, ບໍ່ແມ່ນການວັດແທກຂອງພວກເຮົາ.
- ຊຸດ `en-fa` ມີຢູ່, ດັ່ງນັ້ນການຕິດຕັ້ງພາສາເປີເຊຍ+ອັງກິດຕາມຄ່າເລີ່ມຕົ້ນສາມາດເປັນການດາວໂຫລດດຽວ ~35 MiB ແທນທີ່ຈະເປັນສອງຊຸດ.
- ໃບອະນຸຍາດ: GPL-3.0-or-later ສຳລັບຫ້ອງສະໝຸດ ແລະ ໂມເດລ; ຕົ້ນນ້ຳຂໍຢ່າງຊັດເຈນໃຫ້ຜູ້ແຈກຢາຍປ່ອຍແຫຼ່ງທີ່ມາຂອງແອັບ. Silero VAD ແມ່ນ MIT; ຂໍ້ມູນການຝຶກ YODAS v3 ແມ່ນ CC BY 3.0 (ຕ້ອງໃຫ້ເຄຣດິດ).

## ສິ່ງທີ່ໂຄງການນີ້ເຮັດແຕກຕ່າງ

1. TinyASR ເປັນຫຼັກແທນ Whisper: ຊຸດດຽວ ~35 MiB ກວມເອົາ fa+en, ທຽບກັບການດາວໂຫລດ Whisper 148 MB–1.6 GB ໃນການອ້າງອີງ.
2. ບໍ່ມີຄລາວ, ບໍ່ມີບັນຊີ, ບໍ່ມີ API key, ບໍ່ມີ telemetry — ເລີຍ, ບໍ່ແມ່ນເປັນໂໝດໜຶ່ງ.
3. ພາສາເປີເຊຍ/ອັງກິດເປັນຫຼັກ: UI RTL, ການພິມດ້ວຍສຽງປະສົມ fa/en, ວັດຈະນານຸກົມ fa.
4. IME Android ທີ່ແທ້ຈິງ (InputMethodService) ແລະ ການອອກແບບ iOS ທີ່ຖືກຕ້ອງຕາມກົດ (ສ່ວນຂະຫຍາຍແປ້ນພິມບໍ່ມີການເຂົ້າເຖິງໄມໂຄຣໂຟນ; ການບັນທຶກເກີດຂຶ້ນໃນແອັບທີ່ບັນຈຸ, ຂໍ້ຄວາມຖືກແຊກໂດຍສ່ວນຂະຫຍາຍຜ່ານ App Group).
5. GPL-3.0-or-later ສຳລັບຜະລິດຕະພັນທັງໝົດ, ກົງກັບພັນທະ TinyASR ແທນທີ່ຈະແອບອ້າງໃບອະນຸຍາດທີ່ອະນຸຍາດກວ່າ.

## ຄຳຖາມເປີດທີ່ຕ້ອງກວດສອບໂດຍການສ້າງ (ບໍ່ສົມມຸດ)

- ພື້ນຜິວ API Rust ທີ່ແນ່ນອນຂອງ `tinyasr` 0.1.0 (ປະເພດເຊດຊັນສະຕຣີມ, ຮູບແບບສຽງ: ອັດຕາການເກັບຕົວຢ່າງ/ຊ່ອງທີ່ຄາດຫວັງ, ໂມເດລ threading, ການຍົກເລີກ).
- ວ່າ crate ຖືກເຜີຍແຜ່ໃນ crates.io ຫຼື ຕ້ອງເປັນການເພິ່ງພາ git ທີ່ຕຶງໄວ້; ຕຶງໂດຍຄອມມິດໃນທັງສອງກໍລະນີ.
- ການໂຫລດໄຟລ໌ໂມເດລ: ການໂຫລດສະຕຣີມ `.tzf.gz` ທຽບກັບ `.tzf` ທີ່ຖອດການບີບອັດແລ້ວ.
- ພຶດຕິກຳໃນ Linux ARM64, Windows ARM64, macOS Intel (ທາງສຳຮອງ SIMD).
- ຂໍ້ຈຳກັດໜ່ວຍຄວາມຈຳຂອງສ່ວນຂະຫຍາຍແປ້ນພິມ iOS ທຽບກັບ RAM ໂມເດລ ~46 MB: ໂມເດລອາດຈະບໍ່ສາມາດຢູ່ໃນສ່ວນຂະຫຍາຍໄດ້; ມັນຕ້ອງຢູ່ໃນແອັບທີ່ບັນຈຸ.

## ຊື່

ຊື່ເຮັດວຽກດັ້ງເດີມ "VoxType" ຂັດກັບໂຄງການພິມດ້ວຍສຽງສາທາລະນະຢ່າງໜ້ອຍສາມໂຄງການ (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). ໂຄງການໄດ້ຖືກປ່ຽນຊື່ເປັນ **AvaType** (آواتایپ) ໃນວັນທີ 2026-12-28.

_ການແປນີ້ແມ່ນແປເບື້ອງຕົ້ນ/ໂດຍເຄື່ອງ ແລະ ການປັບປຸງມັນແມ່ນຍິນດີຕ້ອນຮັບ_
