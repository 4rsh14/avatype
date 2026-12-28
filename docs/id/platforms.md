# Catatan platform dan batasan

Bukti tes diberi label: terkompilasi / unit / integrasi / emulator / fisik. Platform hanya "didukung" dengan bukti pada tingkat yang diklaim.

## Linux (x86_64 teruji; ARM64 melalui CI)

- Aplikasi desktop: Tauri 2 + WebKitGTK. Dependensi build (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: pintasan global (Alt+Space) dan pengetikan sintetis bekerja.
- Wayland (Hyprland/KDE/GNOME): compositor mengendalikan pintasan global dan masukan sintetis. Ikat pintasan compositor ke `avatype-desktop --toggle` (instans tunggal meneruskannya ke aplikasi yang berjalan). Penyisipan teks dapat jatuh ke clipboard + tempel; sebagian compositor bahkan membatasi itu — transkrip tetap terlihat di aplikasi dan riwayat untuk salin manual. Ini batas platform, terdokumentasi alih-alih dilewati.
- Model: `~/.local/share/avatype/models/`.

## Windows (x86_64 melalui CI; ARM64 direncanakan)

- Pintasan global, tray, pengetikan sintetis dengan fallback clipboard.
- Model: `%LOCALAPPDATA%\AvaType\models\`.
- Bundel MSI + NSIS dari CI; tanpa tanda tangan sampai penandatanganan dikonfigurasi.

## macOS (Apple Silicon + Intel melalui CI)

- Pintasan global, tray bilah menu. Pengetikan sintetis memerlukan izin Accessibility; tanpanya, fallback clipboard digunakan.
- Izin mikrofon diminta pada dikte pertama.
- Model: `~/Library/Application Support/AvaType/models/`.
- DMG dari CI; notarisasi hanya dengan rahasia penandatanganan terkonfigurasi.

## Android (ARM64 utama; armv7 + x86_64 termasuk)

- Aplikasi Kotlin native + IME asli (`InputMethodService`) yang dapat dipilih di Pengaturan → Bahasa & masukan → Keyboard di layar.
- Izin mikrofon diperlukan; model disimpan di penyimpanan privat aplikasi.
- APK debug, APK rilis, dan AAB dari CI. Penandatanganan rilis hanya dengan rahasia keystore; tanpa publikasi Play Store tanpa otorisasi eksplisit.

## iOS / iPadOS (ARM64)

- Ekstensi keyboard **tidak punya akses mikrofon** (aturan Apple). AvaType tidak melewatinya: rekam di aplikasi penampung, transkripsikan di perangkat, dan ekstensi keyboard menyisipkan teks dari App Group bersama. Fallback salin/bagikan termasuk.
- Keyboard memerlukan "Izinkan Akses Penuh" untuk serah terima App Group.
- Build simulator tanpa tanda tangan di CI; IPA bertanda tangan hanya dengan rahasia penandatanganan. Tanpa publikasi App Store tanpa otorisasi eksplisit.


_Terjemahan ini adalah terjemahan awal/mesin; kontribusi untuk memperbaikinya sangat diterima._
