# Penyelesaian masalah

**Muat turun model gagal**
Periksa sambungan dan cuba lagi — muat turun disambung dari tempat berhenti dan disahkan checksum. Di belakang proksi, tetapkan `HTTPS_PROXY`. Alternatif luar talian: salin fail `.gz` daripada `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` ke mesin lain dan pasang secara tempatan; checksum dalam `models/manifest.json` mesti sepadan.

**`avatype doctor` berkata MISSING**
Jalankan `avatype download-model`. Direktori model yang dicetaknya ialah tempat fail mesti berada (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Hotkey tidak berbuat apa-apa di Linux**
Anda mungkin di Wayland. Ikat pintasan compositor kepada `avatype-desktop --toggle`. Di X11, periksa tiada yang lain memiliki Alt+Space.

**Teks tidak disisipkan**
Sesetengah aplikasi/compositor menyekat input sintetik. AvaType jatuh kepada papan keratan + tampal; jika itu juga disekat, salin daripada tetingkap aplikasi atau sejarah. Di macOS, berikan kebenaran Accessibility.

**Bahasa salah dalam mod auto**
Klip sangat pendek sukar dikenal pasti. Sebut ayat penuh, atau pilih فارسی / English secara eksplisit.

**Papan kekunci Android tidak muncul**
Dayakan AvaType dalam Tetapan → Bahasa & input → Papan kekunci pada skrin, kemudian tukar papan kekunci dengan kekunci glob. Buka aplikasi AvaType sekali dahulu supaya model dimuat turun.

**Papan kekunci iOS tidak boleh merakam**
Betul — Apple tidak membenarkan sambungan papan kekunci menggunakan mikrofon. Rakam dalam aplikasi AvaType, kemudian sisipkan daripada papan kekunci. Dayakan "Benarkan Akses Penuh" supaya serahan berfungsi.


_Terjemahan ini ialah terjemahan awal/mesin; sumbangan untuk memperbaikinya amat dialu-alukan._
