# Nota platform dan batasan

Bukti ujian dilabel: terkompil / unit / integrasi / emulator / fizikal. Platform hanya "disokong" dengan bukti pada tahap yang didakwa.

## Linux (x86_64 teruji; ARM64 melalui CI)

- Aplikasi desktop: Tauri 2 + WebKitGTK. Kebergantungan binaan (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: pintasan global (Alt+Space) dan penaipan sintetik berfungsi.
- Wayland (Hyprland/KDE/GNOME): compositor mengawal pintasan global dan input sintetik. Ikat pintasan compositor kepada `avatype-desktop --toggle` (instans tunggal memajukannya kepada aplikasi berjalan). Penyisipan teks mungkin jatuh kepada papan keratan + tampal; sesetengah compositor mengehadkan itu pun — transkrip kekal kelihatan dalam aplikasi dan sejarah untuk salin manual. Ini had platform, didokumenkan berbanding dilewati.
- Model: `~/.local/share/avatype/models/`.

## Windows (x86_64 melalui CI; ARM64 dirancang)

- Pintasan global, dulang, penaipan sintetik dengan sandaran papan keratan.
- Model: `%LOCALAPPDATA%\AvaType\models\`.
- Berkas MSI + NSIS daripada CI; tanpa tandatangan sehingga tandatangan dikonfigurasi.

## macOS (Apple Silicon + Intel melalui CI)

- Pintasan global, dulang bar menu. Penaipan sintetik memerlukan kebenaran Accessibility; tanpanya, sandaran papan keratan digunakan.
- Kebenaran mikrofon diminta pada dikte pertama.
- Model: `~/Library/Application Support/AvaType/models/`.
- DMG daripada CI; penotarian hanya dengan rahsia tandatangan dikonfigurasi.

## Android (ARM64 utama; armv7 + x86_64 termasuk)

- Aplikasi Kotlin natif + IME sebenar (`InputMethodService`) boleh dipilih dalam Tetapan → Bahasa & input → Papan kekunci pada skrin.
- Kebenaran mikrofon diperlukan; model disimpan dalam storan peribadi aplikasi.
- APK nyahpepijat, APK keluaran dan AAB daripada CI. Tandatangan keluaran hanya dengan rahsia keystore; tiada penerbitan Play Store tanpa kebenaran eksplisit.

## iOS / iPadOS (ARM64)

- Sambungan papan kekunci **tiada akses mikrofon** (peraturan Apple). AvaType tidak melewatinya: rakam dalam aplikasi penampung, transkripsikan pada peranti, dan sambungan papan kekunci menyisipkan teks daripada App Group bersama. Sandaran salin/kongsi termasuk.
- Papan kekunci memerlukan "Benarkan Akses Penuh" untuk serahan App Group.
- Binaan simulator tanpa tandatangan di CI; IPA bertandatangan hanya dengan rahsia tandatangan. Tiada penerbitan App Store tanpa kebenaran eksplisit.


_Terjemahan ini ialah terjemahan awal/mesin; sumbangan untuk memperbaikinya amat dialu-alukan._
