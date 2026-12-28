# Arsitektur (catatan keputusan, 2026-12-28)

## Keputusan

- **Inti Rust bersama** (`crates/`): abstraksi ASR di atas TinyASR, manajer model, pipeline audio (resample/mono/ring buffer), VAD/akhir ucapan, pascapemrosesan teks (kamus, spasi tanda baca fa/en), penyimpanan (pengaturan/riwayat, hanya lokal), trait platform.
- **Shell desktop + seluler: Tauri 2** dengan satu UI React + TypeScript (fa/en, RTL). Tauri memberi penginstal kecil (WebView sistem), tray, pintasan global, autostart, dan plugin clipboard di desktop, serta target Android/iOS dari codebase yang sama.
- **Jembatan native di tempat Tauri tidak bisa**:
  - Android: keyboard Kotlin `InputMethodService` + layanan latar depan, memanggil inti Rust melalui binding gaya JNI/UniFFI.
  - iOS: aplikasi penampung Swift merekam (mikrofon), ekstensi keyboard hanya menyisipkan teks yang dibagikan melalui App Group. Tidak ada upaya melewati ketiadaan akses mikrofon yang terdokumentasi pada ekstensi keyboard.
  - Linux Wayland: pintasan global tidak dapat didaftarkan aplikasi; aplikasi mengekspos kendali jarak jauh CLI (`--toggle`, `--cancel`, gaya Handy) sehingga pengguna mengikat pintasan compositor (Hyprland/KDE/GNOME) padanya. X11 menggunakan plugin pintasan global. Penyisipan teks: clipboard + tempel sintetis di tempat diizinkan, fallback hanya clipboard, selalu terdokumentasi per sesi.
- **Manajer model**: manifes berversi (`models/manifest.json`) dengan revisi Hugging Face terpin, ukuran dan SHA-256 per paket, unduhan dapat dilanjutkan, instalasi atomik (unduh → verifikasi → ganti nama), pembatalan, instalasi manual/offline. Paket bawaan: `en-fa`. Hanya paket runtime `.tzf.gz`, tidak pernah checkpoint float32.
- **Lisensi**: GPL-3.0-or-later untuk seluruh produk (kode+model TinyASR). NOTICE memuat atribusi TinyASR, Silero VAD (MIT), dan YODAS v3 (CC BY 3.0).

## Mengapa bukan alternatifnya

- Electron (OpenWhispr): jejaknya bertentangan dengan tujuan ringan.
- Aplikasi native terpisah per platform: lima codebase, tanpa inti bersama.
- Whisper.cpp: ukuran model (≥148 MB) dan cerita Persia yang lebih lemah daripada paket fa khusus 34 MiB; tetap dimungkinkan di balik abstraksi ASR.

## Aturan kejujuran platform

- "Didukung" berarti: titik masuk asli + integrasi teruji, diberi label terkompilasi / teruji unit / teruji integrasi / emulator / perangkat fisik.
- IPA iOS hanya dengan kredensial penandatanganan; jika tidak, arsip simulator/tanpa tanda tangan, diberi label demikian.
- Batas penyisipan dan hotkey Wayland terdokumentasi, tidak disembunyikan.

## Urutan build

1. Validasi TinyASR: bangun di Linux x86_64, transkripsikan sampel fa+en, ukur RAM/latensi/RTF.
2. Inti Rust + manajer model + bukti dikte CLI.
3. Desktop Tauri (Linux dulu: Arch adalah sistem pemelihara).
4. Aplikasi Android + IME.
5. Aplikasi iOS + ekstensi keyboard.
6. Matriks CI, pengemasan, otomatisasi rilis, dokumen fa/en sepanjang jalan.


_Terjemahan ini adalah terjemahan awal/mesin; kontribusi untuk memperbaikinya sangat diterima._
