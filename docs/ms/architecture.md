# Seni bina (rekod keputusan, 2026-12-28)

## Keputusan

- **Teras Rust bersama** (`crates/`): pengabstrakan ASR di atas TinyASR, pengurus model, saluran audio (resample/mono/ring buffer), VAD/akhir ucapan, pascapemprosesan teks (kamus, jarak tanda baca fa/en), storan (tetapan/sejarah, tempatan sahaja), trait platform.
- **Shell desktop + mudah alih: Tauri 2** dengan satu UI React + TypeScript (fa/en, RTL). Tauri memberi pemasang kecil (WebView sistem), dulang, pintasan global, autostart dan plugin papan keratan di desktop, serta sasaran Android/iOS daripada codebase yang sama.
- **Jambatan natif di tempat Tauri tidak boleh**:
  - Android: papan kekunci Kotlin `InputMethodService` + perkhidmatan latar depan, memanggil teras Rust melalui pengikatan gaya JNI/UniFFI.
  - iOS: aplikasi penampung Swift merakam (mikrofon), sambungan papan kekunci hanya menyisipkan teks yang dikongsi melalui App Group. Tiada percubaan melewati ketiadaan akses mikrofon yang didokumenkan dalam sambungan papan kekunci.
  - Linux Wayland: pintasan global tidak boleh didaftarkan aplikasi; aplikasi mendedahkan kawalan jauh CLI (`--toggle`, `--cancel`, gaya Handy) supaya pengguna mengikat pintasan compositor (Hyprland/KDE/GNOME) kepadanya. X11 menggunakan plugin pintasan global. Penyisipan teks: papan keratan + tampal sintetik di tempat dibenarkan, sandaran papan keratan sahaja, sentiasa didokumenkan setiap sesi.
- **Pengurus model**: manifes berversi (`models/manifest.json`) dengan semakan Hugging Face terpin, saiz dan SHA-256 setiap pakej, muat turun boleh disambung, pemasangan atomik (muat turun → sahkan → nama semula), pembatalan, pemasangan manual/luar talian. Pakej lalai: `en-fa`. Hanya pakej runtime `.tzf.gz`, tidak pernah checkpoint float32.
- **Lesen**: GPL-3.0-or-later untuk seluruh produk (kod+model TinyASR). NOTICE membawa atribusi TinyASR, Silero VAD (MIT) dan YODAS v3 (CC BY 3.0).

## Mengapa bukan alternatif

- Electron (OpenWhispr): jejaknya bercanggah dengan matlamat ringan.
- Aplikasi natif berasingan setiap platform: lima codebase, tiada teras bersama.
- Whisper.cpp: saiz model (≥148 MB) dan cerita Parsi lebih lemah daripada pakej fa khusus 34 MiB; dikekalkan mungkin di sebalik pengabstrakan ASR.

## Peraturan kejujuran platform

- "Disokong" bermaksud: titik masuk sebenar + integrasi teruji, dilabel terkompil / teruji unit / teruji integrasi / emulator / peranti fizikal.
- IPA iOS hanya dengan kelayakan tandatangan; jika tidak, arkib simulator/tanpa tandatangan, dilabel sedemikian.
- Had penyisipan dan hotkey Wayland didokumenkan, tidak disembunyikan.

## Susunan binaan

1. Sahkan TinyASR: bina di Linux x86_64, transkripsikan sampel fa+en, ukur RAM/latensi/RTF.
2. Teras Rust + pengurus model + bukti dikte CLI.
3. Desktop Tauri (Linux dahulu: Arch ialah sistem penyelenggara).
4. Aplikasi Android + IME.
5. Aplikasi iOS + sambungan papan kekunci.
6. Matriks CI, pembungkusan, automasi keluaran, dokumen fa/en sepanjang jalan.


_Terjemahan ini ialah terjemahan awal/mesin; sumbangan untuk memperbaikinya amat dialu-alukan._
