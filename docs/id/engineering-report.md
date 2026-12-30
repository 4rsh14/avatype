# Laporan rekayasa — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Keadaan jujur AvaType 0.2.0 (belum dirilis). Label bukti: terkompilasi / unit / integrasi / emulator / fisik.

## Terimplementasi

- **Riset** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text, dan TinyASR beserta lisensi (`docs/en/research.md`). Nama diubah dari VoxType (bertabrakan dengan ≥3 proyek) menjadi AvaType.
- **Inti Rust** (`avatype-core`): manifes model terpin, unduhan model atomik terverifikasi SHA-256 yang dapat dilanjutkan (+ instalasi offline manual, penanganan proxy/NO_PROXY), pembantu pipeline audio, normalisasi teks fa/en, kamus kustom dengan bias pengenalan, pengaturan/riwayat lokal, trait `AsrEngine` + implementasi TinyASR dengan sesi streaming dan deteksi bahasa.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. Biner 4,1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): tangkapan mikrofon (cpal), dikte streaming dengan parsial langsung, ID bahasa otomatis, penyisipan dengan fallback clipboard, tray, pintasan global Alt+Space, remote instans tunggal `--toggle`/`--cancel` untuk Wayland, riwayat.
- **Android** (Kotlin): aplikasi dengan unduhan model dan dikte, keyboard suara IME asli yang memasukkan teks ke bidang apa pun, melalui FFI JNI.
- **iOS** (SwiftUI + ekstensi UIKit): aplikasi penampung merekam dan mentranskripsi; ekstensi keyboard menyisipkan melalui App Group (ekstensi tidak punya akses mikrofon — terdokumentasi, tidak dilewati).
- **FFI** (`avatype-ffi`): C ABI + binding JNI di atas inti.
- **CI/CD:** CI (fmt/clippy/tes di Linux/Windows/macOS, build frontend, validasi manifes), bundel desktop (AppImage/DEB/RPM, MSI/NSIS, DMG), seluler (APK/AAB melalui cargo-ndk, simulator iOS), rilis bertanda dengan SHA256SUMS, workflow kualitas kode dan keamanan, dependabot, templat issue/PR.
- **Dokumen:** README dwibahasa, riset, arsitektur, validasi, platform, privasi, pemecahan masalah; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Benar-benar teruji

| Tes | Bukti |
|---|---|
| Transkripsi TinyASR fa/en, LID, streaming, cap waktu | integrasi, Linux x86_64, ucapan Piper sintetis, sempurna per kata |
| Checksum manifes model vs unduhan asli | integrasi |
| Lanjutan unduhan (Range), coba lagi baca pendek, penolakan checksum, instalasi atomik | unit (server HTTP lokal) |
| Audio mono/resample/ring buffer/hening, kamus/spasi/RTL teks, bolak-balik penyimpanan | unit (8 tes inti) |
| Rangkaian tes hulu TinyASR | unit (32 tes) |
| CLI ujung-ke-ujung: pasang → doctor → transkripsi fa/en auto | integrasi, Linux |
| Build frontend desktop (tsc + vite) | terkompilasi |
| Shell Rust desktop `cargo check` + biner rilis (21 MB) | terkompilasi, Linux |
| Crate FFI dengan fitur JNI | terkompilasi, Linux |
| Validitas YAML workflow | terparse |

## Kinerja terukur (mesin ini: VM Linux x86_64, 4 vCPU)

- fa 8,19 dtk: putaran berkas 318 ms (RTF 0,039); CLI ujung-ke-ujung 0,78–1,17 dtk waktu dinding termasuk mulai proses + muat model; RSS maks 96 MB.
- en 6,80 dtk: putaran berkas 383 ms (RTF 0,056); CLI 0,63–0,67 dtk; RSS ~91 MB.
- RTF burst streaming 0,30–0,39 dengan 20–23 parsial per klip.
- LID ~105–114 ms, p ≈ 0,95 kedua bahasa.
- Unduhan paket model 36,6 MB; terpasang 41 MB; muat 0,3–0,9 dtk.
- Ulangi dengan `benchmarks/run.sh`.

Peringatan: ucapan TTS bersih sintetis. Akurasi mikrofon asli, lingkungan bising, rekaman panjang, dan termal ponsel belum terukur.

## Belum terverifikasi / belum lengkap

- **Push GitHub:** repositori `4rsh14/avatype` ada tetapi konektor GitHub Muse saat ini punya akses hanya-baca (403 saat menulis); belum ada yang ter-push, jadi CI belum pernah berjalan. Push pertama akan menjadi gerbang kompilasi asli untuk Windows/macOS/Android/iOS.
- **Android:** tidak terkompilasi lokal (tanpa SDK/NDK di lingkungan dev); Kotlin + Gradle + JNI ditulis terhadap API terdokumentasi. Tes emulator dan fisik (Galaxy A52s) menunggu.
- **iOS:** tidak terkompilasi lokal (tanpa Xcode); build simulator tanpa tanda tangan ada di CI. IPA bertanda tangan memerlukan rahasia penandatanganan.
- **Penggunaan desktop asli:** tangkapan mikrofon, pintasan global, dan penyisipan teks memerlukan tes fisik di Arch/Wayland, Windows, dan macOS. Jendela overlay dan pengaturan per aplikasi belum dibangun; UI pengaturan minimal (bahasa + riwayat).
- **Unduhan model melalui HTTPS asli** tidak dijalankan dari sandbox dev (proxy keluar menolak klien HTTP); jalur kode yang sama tercakup tes lanjutan server lokal dan instalasi berkas terseed.
- **Pin revisi HF:** manifes mempin checksum dan revisi `main`; pin ke SHA commit sebelum rilis pertama.
- Branding adalah ikon placeholder hasil generasi; belum ada tangkapan layar.
- Tanpa publikasi toko (Play/App Store) — menurut desain, memerlukan otorisasi eksplisit dan kredensial.

## Kewajiban lisensi

- Seluruh produk GPL-3.0-or-later (kode + model TinyASR mengharuskannya).
- Sumber TinyASR tervendor tidak diubah kecuali bidang pengemasan; `crates/tinyasr/VENDORED.md` mencatat commit terpin. Crates.io `tinyasr` 0.1.0 adalah API v9, karena itu memvendor API v10.
- NOTICE memuat atribusi Silero VAD (MIT) dan YODAS v3 (CC BY 3.0). Lisensi dependensi diperiksa di workflow keamanan; keluaran `cargo license` harus ditinjau per rilis.


_Terjemahan ini adalah terjemahan awal/mesin; kontribusi untuk memperbaikinya sangat diterima._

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
