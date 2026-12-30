# Riset: proyek yang ada dan TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: pemeriksaan tingkat sumber atas README publik, lisensi, struktur repositori, dan daftar workflow. Tidak ada kode pihak ketiga yang dijalankan atau disalin.

## Proyek referensi

| Proyek | Stack | Platform | ASR | Lisensi | Yang dibuktikan / batasan |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, seluler + desktop + enterprise + CLI | macOS/Windows/Linux, seluler | Whisper lokal (GPU opsional) atau penyedia cloud, pembersihan AI, sinkronisasi glosarium | AGPL-3.0 | Permukaan produk lengkap ada, tetapi cakupannya (enterprise, sinkronisasi, cloud) jauh lebih berat daripada alat offline ringan. |
| Handy | Tauri (Rust + React), pengemasan Nix | Desktop Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Referensi UX desktop terdekat: hotkey tahan/alih, tempel ke bidang apa pun, flag kendali jarak jauh CLI (`--toggle-transcription`, `--cancel`) — pola jalan pintas Wayland. Tanpa seluler, model ratusan MB. |
| OpenWhispr | Electron + React, seluler Expo | macOS/Windows/Linux, seluler | Whisper/Parakeet/CoreML lokal + cloud BYOK, rapat, diarization, agen | MIT | Set fitur dan matriks rilis terluas (dmg/exe/AppImage/deb/rpm), tetapi jejak Electron dan cakupan cloud/agen bertentangan dengan tujuan ringan. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Desktop macOS/Windows/Linux | Whisper lokal (148 MB–1,6 GB) atau cloud BYOK, penulisan ulang LLM, profil per aplikasi | MIT | Pola bagus: model dimuat saat hotkey/dibongkar setelah idle, fallback clipboard saat Accessibility ditolak, tabel jujur "ke mana suara Anda pergi". Tanpa seluler. |
| TinyASR (dkaraush) | Pustaka Rust tanpa dependensi, C API, WASM | Seluler/desktop/browser (diklaim) | INT4 Zipformer/Zapformer, 38 paket / 75 bahasa, streaming + putaran kedua, tanda baca, cap waktu, Silero VAD, tinylid LID, paragraf tinypar | GPL-3.0-or-later (kode **dan** model) | Pembeda: ~30–38 MiB per paket, RAM ~40–46 MB. Paket Persia ada; paket gabungan `en-fa` juga ada. |

## Fakta TinyASR yang diverifikasi dari sumber resmi

- Crate Rust `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`, fitur `std` (bawaan) dan `c-api`, **tanpa dependensi**. Build native: `cargo build --release --features c-api` → `libtinyasr.a`, header `include/tinyasr.h`, `include/tinylid.h`.
- Kernel SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. Hanya CPU.
- Model di Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz` (38 paket), `tinylid.bin.gz` (~4 MiB, 78 bahasa), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Checkpoint float32 di bawah `checkpoints/float32/` tidak boleh diunduh pengguna akhir.
- Persia: FLEURS WER/CER 5,5/1,9, Common Voice 17 11,7/3,1 (benchmark hulu, paket 34,2 MiB). Inggris: 7,8/3,4 FLEURS, 13,5/6,6 CV17. Ini angka hulu, bukan pengukuran kami.
- Paket `en-fa` ada, jadi instalasi Persia+Inggris bawaan bisa berupa satu unduhan ~35 MiB alih-alih dua paket.
- Lisensi: GPL-3.0-or-later untuk pustaka dan model; hulu secara eksplisit meminta distributor merilis sumber aplikasi. Silero VAD adalah MIT; data pelatihan YODAS v3 adalah CC BY 3.0 (atribusi diperlukan).

## Yang dilakukan proyek ini secara berbeda

1. TinyASR-utama alih-alih Whisper: satu paket ~35 MiB mencakup fa+en, versus unduhan Whisper 148 MB–1,6 GB pada referensi.
2. Tanpa cloud, tanpa akun, tanpa kunci API, tanpa telemetri — sama sekali, bukan sebagai mode.
3. Persia/Inggris kelas utama: UI RTL, dikte fa/en campuran, kamus fa.
4. IME Android asli (InputMethodService) dan desain iOS yang patuh (ekstensi keyboard tidak punya akses mikrofon; perekaman terjadi di aplikasi penampung, teks disisipkan ekstensi melalui App Group).
5. GPL-3.0-or-later untuk seluruh produk, mencocokkan kewajiban TinyASR alih-alih berpura-pura lisensi permisif.

## Pertanyaan terbuka untuk divalidasi dengan membangun (tidak diasumsikan)

- Permukaan API Rust persis `tinyasr` 0.1.0 (tipe sesi streaming, format audio: laju sampel/saluran yang diharapkan, model threading, pembatalan).
- Apakah crate diterbitkan di crates.io atau harus dependensi git terpin; pin berdasarkan commit bagaimanapun.
- Pemuatan berkas model: pemuatan streaming `.tzf.gz` vs `.tzf` terdekompresi.
- Perilaku di Linux ARM64, Windows ARM64, macOS Intel (fallback SIMD).
- Batas memori ekstensi keyboard iOS vs RAM model ~46 MB: model kemungkinan tidak bisa tinggal di ekstensi; harus tinggal di aplikasi penampung.

## Nama

Nama kerja asli "VoxType" bertabrakan dengan setidaknya tiga proyek pengetikan suara publik (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). Proyek diganti nama menjadi **AvaType** (آواتایپ) pada 2026-12-28.


_Terjemahan ini adalah terjemahan awal/mesin; kontribusi untuk memperbaikinya sangat diterima._
