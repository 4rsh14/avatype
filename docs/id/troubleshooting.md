# Pemecahan masalah

**Unduhan model gagal**
Periksa koneksi dan coba lagi — unduhan dilanjutkan dari tempat berhenti dan terverifikasi checksum. Di balik proxy, atur `HTTPS_PROXY`. Alternatif offline: salin berkas `.gz` dari `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` ke mesin lain dan pasang secara lokal; checksum di `models/manifest.json` harus cocok.

**`avatype doctor` mengatakan MISSING**
Jalankan `avatype download-model`. Direktori model yang dicetaknya adalah tempat berkas harus berada (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Hotkey tidak melakukan apa pun di Linux**
Anda mungkin di Wayland. Ikat pintasan compositor ke `avatype-desktop --toggle`. Di X11, periksa tidak ada yang lain memiliki Alt+Space.

**Teks tidak disisipkan**
Sebagian aplikasi/compositor memblokir masukan sintetis. AvaType jatuh ke clipboard + tempel; jika itu juga diblokir, salin dari jendela aplikasi atau riwayat. Di macOS, berikan izin Accessibility.

**Bahasa salah dalam mode auto**
Klip sangat pendek sulit diidentifikasi. Ucapkan kalimat lengkap, atau pilih فارسی / English secara eksplisit.

**Keyboard Android tidak muncul**
Aktifkan AvaType di Pengaturan → Bahasa & masukan → Keyboard di layar, lalu ganti keyboard dengan tombol globe. Buka aplikasi AvaType sekali dulu agar model terunduh.

**Keyboard iOS tidak dapat merekam**
Benar — Apple tidak mengizinkan ekstensi keyboard menggunakan mikrofon. Rekam di aplikasi AvaType, lalu sisipkan dari keyboard. Aktifkan "Izinkan Akses Penuh" agar serah terima bekerja.


_Terjemahan ini adalah terjemahan awal/mesin; kontribusi untuk memperbaikinya sangat diterima._
