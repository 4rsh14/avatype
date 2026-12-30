# Penyelidikan: projek sedia ada dan TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: pemeriksaan peringkat sumber README awam, lesen, struktur repositori dan senarai aliran kerja. Tiada kod pihak ketiga dijalankan atau disalin.

## Projek rujukan

| Projek | Stack | Platform | ASR | Lesen | Apa yang dibuktikan / batasan |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, mudah alih + desktop + enterprise + CLI | macOS/Windows/Linux, mudah alih | Whisper tempatan (GPU pilihan) atau penyedia cloud, pembersihan AI, penyegerakan glosari | AGPL-3.0 | Permukaan produk penuh wujud, tetapi skopnya (enterprise, penyegerakan, cloud) jauh lebih berat daripada alat luar talian ringan. |
| Handy | Tauri (Rust + React), pembungkusan Nix | Desktop Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Rujukan UX desktop terdekat: hotkey tahan/togol, tampal ke mana-mana medan, bendera kawalan jauh CLI (`--toggle-transcription`, `--cancel`) — corak jalan pintas Wayland. Tiada mudah alih, model ratusan MB. |
| OpenWhispr | Electron + React, mudah alih Expo | macOS/Windows/Linux, mudah alih | Whisper/Parakeet/CoreML tempatan + cloud BYOK, mesyuarat, diarization, ejen | MIT | Set ciri dan matriks keluaran terluas (dmg/exe/AppImage/deb/rpm), tetapi jejak Electron dan skop cloud/ejen bercanggah dengan matlamat ringan. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Desktop macOS/Windows/Linux | Whisper tempatan (148 MB–1.6 GB) atau cloud BYOK, penulisan semula LLM, profil setiap aplikasi | MIT | Corak bagus: model dimuat semasa hotkey/dinyahmuat selepas melahu, sandaran papan keratan apabila Accessibility ditolak, jadual jujur "ke mana suara anda pergi". Tiada mudah alih. |
| TinyASR (dkaraush) | Pustaka Rust tanpa kebergantungan, C API, WASM | Mudah alih/desktop/pelayar (didakwa) | INT4 Zipformer/Zapformer, 38 pakej / 75 bahasa, penstriman + laluan kedua, tanda baca, cap masa, Silero VAD, tinylid LID, perenggan tinypar | GPL-3.0-or-later (kod **dan** model) | Pembeza: ~30–38 MiB setiap pakej, RAM ~40–46 MB. Pakej Parsi wujud; pakej gabungan `en-fa` juga wujud. |

## Fakta TinyASR disahkan daripada sumber rasmi

- Crate Rust `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`, ciri `std` (lalai) dan `c-api`, **tanpa kebergantungan**. Binaan natif: `cargo build --release --features c-api` → `libtinyasr.a`, pengepala `include/tinyasr.h`, `include/tinylid.h`.
- Kernel SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. CPU sahaja.
- Model di Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz` (38 pakej), `tinylid.bin.gz` (~4 MiB, 78 bahasa), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Checkpoint float32 di bawah `checkpoints/float32/` tidak boleh dimuat turun pengguna akhir.
- Parsi: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (penanda aras hulu, pakej 34.2 MiB). Inggeris: 7.8/3.4 FLEURS, 13.5/6.6 CV17. Ini nombor hulu, bukan pengukuran kami.
- Pakej `en-fa` wujud, jadi pemasangan Parsi+Inggeris lalai boleh menjadi satu muat turun ~35 MiB berbanding dua pakej.
- Lesen: GPL-3.0-or-later untuk pustaka dan model; hulu secara eksplisit meminta pengedar mengeluarkan sumber aplikasi. Silero VAD ialah MIT; data latihan YODAS v3 ialah CC BY 3.0 (atribusi diperlukan).

## Apa yang projek ini lakukan secara berbeza

1. TinyASR-utama berbanding Whisper: satu pakej ~35 MiB meliputi fa+en, berbanding muat turun Whisper 148 MB–1.6 GB dalam rujukan.
2. Tiada cloud, tiada akaun, tiada kunci API, tiada telemetri — langsung, bukan sebagai mod.
3. Parsi/Inggeris kelas utama: UI RTL, dikte fa/en campuran, kamus fa.
4. IME Android sebenar (InputMethodService) dan reka bentuk iOS yang patuh (sambungan papan kekunci tiada akses mikrofon; rakaman berlaku dalam aplikasi penampung, teks disisipkan sambungan melalui App Group).
5. GPL-3.0-or-later untuk seluruh produk, memadankan kewajipan TinyASR berbanding berpura-pura lesen permisif.

## Soalan terbuka untuk disahkan dengan membina (tidak diandaikan)

- Permukaan API Rust tepat `tinyasr` 0.1.0 (jenis sesi penstriman, format audio: kadar sampel/saluran dijangka, model threading, pembatalan).
- Sama ada crate diterbitkan di crates.io atau mesti kebergantungan git terpin; pin mengikut commit walau apa pun.
- Pemuatan fail model: pemuatan penstriman `.tzf.gz` vs `.tzf` nyahmampat.
- Tingkah laku di Linux ARM64, Windows ARM64, macOS Intel (sandaran SIMD).
- Had memori sambungan papan kekunci iOS vs RAM model ~46 MB: model mungkin tidak boleh tinggal dalam sambungan; ia mesti tinggal dalam aplikasi penampung.

## Nama

Nama kerja asal "VoxType" bertembung dengan sekurang-kurangnya tiga projek penaipan suara awam (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). Projek dinamakan semula **AvaType** (آواتایپ) pada 2026-12-28.


_Terjemahan ini ialah terjemahan awal/mesin; sumbangan untuk memperbaikinya amat dialu-alukan._
