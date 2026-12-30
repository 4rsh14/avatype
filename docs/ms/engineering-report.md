# Laporan kejuruteraan — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Keadaan jujur AvaType 0.2.0 (belum dikeluarkan). Label bukti: terkompil / unit / integrasi / emulator / fizikal.

## Dilaksanakan

- **Penyelidikan** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text dan TinyASR beserta lesen (`docs/en/research.md`). Nama ditukar daripada VoxType (bertembung dengan ≥3 projek) kepada AvaType.
- **Teras Rust** (`avatype-core`): manifes model terpin, muat turun model atomik disahkan SHA-256 boleh disambung (+ pemasangan luar talian manual, pengendalian proksi/NO_PROXY), pembantu saluran audio, penormalan teks fa/en, kamus tersuai dengan bias pengecaman, tetapan/sejarah tempatan, trait `AsrEngine` + pelaksanaan TinyASR dengan sesi penstriman dan pengesanan bahasa.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. Binari 4.1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): tangkapan mikrofon (cpal), dikte penstriman dengan separa langsung, ID bahasa automatik, penyisipan dengan sandaran papan keratan, dulang, pintasan global Alt+Space, jauh instans tunggal `--toggle`/`--cancel` untuk Wayland, sejarah.
- **Android** (Kotlin): aplikasi dengan muat turun model dan dikte, papan kekunci suara IME sebenar memasukkan teks ke mana-mana medan, melalui FFI JNI.
- **iOS** (SwiftUI + sambungan UIKit): aplikasi penampung merakam dan mentranskripsi; sambungan papan kekunci menyisipkan melalui App Group (sambungan tiada akses mikrofon — didokumenkan, tidak dilewati).
- **FFI** (`avatype-ffi`): C ABI + pengikatan JNI di atas teras.
- **CI/CD:** CI (fmt/clippy/ujian di Linux/Windows/macOS, binaan frontend, pengesahan manifes), berkas desktop (AppImage/DEB/RPM, MSI/NSIS, DMG), mudah alih (APK/AAB melalui cargo-ndk, simulator iOS), keluaran bertag dengan SHA256SUMS, aliran kerja kualiti kod dan keselamatan, dependabot, templat isu/PR.
- **Dokumen:** README dwibahasa, penyelidikan, seni bina, pengesahan, platform, privasi, penyelesaian masalah; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Benar-benar teruji

| Ujian | Bukti |
|---|---|
| Transkripsi TinyASR fa/en, LID, penstriman, cap masa | integrasi, Linux x86_64, pertuturan Piper sintetik, sempurna sepatah kata |
| Checksum manifes model vs muat turun sebenar | integrasi |
| Sambungan muat turun (Range), cuba semula baca pendek, penolakan checksum, pemasangan atomik | unit (pelayan HTTP tempatan) |
| Audio mono/resample/ring buffer/senyap, kamus/jarak/RTL teks, storan pergi-balik | unit (8 ujian teras) |
| Suit ujian hulu TinyASR | unit (32 ujian) |
| CLI hujung-ke-hujung: pasang → doctor → transkripsi fa/en auto | integrasi, Linux |
| Binaan frontend desktop (tsc + vite) | terkompil |
| Shell Rust desktop `cargo check` + binari keluaran (21 MB) | terkompil, Linux |
| Crate FFI dengan ciri JNI | terkompil, Linux |
| Kesahihan YAML aliran kerja | terparse |

## Prestasi diukur (mesin ini: VM Linux x86_64, 4 vCPU)

- fa 8.19 saat: laluan fail 318 ms (RTF 0.039); CLI hujung-ke-hujung 0.78–1.17 saat masa dinding termasuk mula proses + muat model; RSS maks 96 MB.
- en 6.80 saat: laluan fail 383 ms (RTF 0.056); CLI 0.63–0.67 saat; RSS ~91 MB.
- RTF burst penstriman 0.30–0.39 dengan 20–23 separa setiap klip.
- LID ~105–114 ms, p ≈ 0.95 kedua-dua bahasa.
- Muat turun pakej model 36.6 MB; dipasang 41 MB; muat 0.3–0.9 saat.
- Ulangi dengan `benchmarks/run.sh`.

Amaran: pertuturan TTS bersih sintetik. Ketepatan mikrofon sebenar, persekitaran bising, rakaman panjang dan terma telefon belum diukur.

## Belum disahkan / belum lengkap

- **Push GitHub:** repositori `4rsh14/avatype` wujud tetapi penyambung GitHub Muse kini mempunyai akses baca sahaja (403 semasa menulis); belum ada yang dipush, jadi CI belum pernah berjalan. Push pertama akan menjadi pintu kompilasi sebenar untuk Windows/macOS/Android/iOS.
- **Android:** tidak terkompil tempatan (tiada SDK/NDK dalam persekitaran dev); Kotlin + Gradle + JNI ditulis terhadap API didokumenkan. Ujian emulator dan fizikal (Galaxy A52s) menunggu.
- **iOS:** tidak terkompil tempatan (tiada Xcode); binaan simulator tanpa tandatangan ada di CI. IPA bertandatangan memerlukan rahsia tandatangan.
- **Penggunaan desktop sebenar:** tangkapan mikrofon, pintasan global dan penyisipan teks memerlukan ujian fizikal di Arch/Wayland, Windows dan macOS. Tetingkap overlay dan tetapan setiap aplikasi belum dibina; UI tetapan minimum (bahasa + sejarah).
- **Muat turun model melalui HTTPS sebenar** tidak dijalankan daripada sandbox dev (proksi keluar menolak klien HTTP); laluan kod sama diliputi ujian sambungan pelayan tempatan dan pemasangan fail terseed.
- **Pin semakan HF:** manifes mempin checksum dan semakan `main`; pin kepada SHA commit sebelum keluaran pertama.
- Penjenamaan ialah ikon pemegang tempat terjana; belum ada tangkapan skrin.
- Tiada penerbitan gedung (Play/App Store) — mengikut reka bentuk, memerlukan kebenaran eksplisit dan kelayakan.

## Kewajipan lesen

- Seluruh produk GPL-3.0-or-later (kod + model TinyASR memerlukannya).
- Sumber TinyASR tervendor tidak diubah kecuali medan pembungkusan; `crates/tinyasr/VENDORED.md` merekodkan commit terpin. Crates.io `tinyasr` 0.1.0 ialah API v9, sebab itu memvendor API v10.
- NOTICE membawa atribusi Silero VAD (MIT) dan YODAS v3 (CC BY 3.0). Lesen kebergantungan disemak dalam aliran kerja keselamatan; output `cargo license` patut disemak setiap keluaran.


_Terjemahan ini ialah terjemahan awal/mesin; sumbangan untuk memperbaikinya amat dialu-alukan._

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
