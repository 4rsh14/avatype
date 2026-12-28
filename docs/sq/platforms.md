# Shënime për platformat dhe kufizimet

Dëshmitë e testimit etiketohen: i përpiluar / njësie / integrimi /
emulator / fizik. Një platformë është «e mbështetur» vetëm me dëshmi në
nivelin e pretenduar.

## Linux (x86_64 i testuar; ARM64 përmes CI)

- Aplikacioni për desktop: Tauri 2 + WebKitGTK. Varësitë e ndërtimit
  (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: shkurtorja globale (Alt+Space) dhe shkrimi sintetik funksionojnë.
- Wayland (Hyprland/KDE/GNOME): kompozitorët kontrollojnë shkurtoret
  globale dhe hyrjen sintetike. Lidhni një shkurtore të kompozitorit
  me `avatype-desktop --toggle` (instance e vetme ia përcjell
  aplikacionit në ekzekutim). Futja e tekstit mund të bjerë në
  clipboard + ngjitje; disa kompozitorë e kufizojnë edhe këtë —
  transkripti mbetet i dukshëm në aplikacion dhe në histori për
  kopjim manual. Ky është një kufi i platformës, i dokumentuar në vend
  që të anashkalohet.
- Modelet: `~/.local/share/avatype/models/`.

## Windows (x86_64 përmes CI; ARM64 i planifikuar)

- Shkurtore globale, tray, shkrim sintetik me alternativë clipboard.
- Modelet: `%LOCALAPPDATA%\AvaType\models\`.
- Paketa MSI + NSIS nga CI; të panënshkruara derisa të konfigurohet
  nënshkrimi.

## macOS (Apple Silicon + Intel përmes CI)

- Shkurtore globale, tray në shiritin e menusë. Shkrimi sintetik
  kërkon lejen Accessibility; pa të, përdoret alternativa clipboard.
- Leja për mikrofonin kërkohet në diktimin e parë.
- Modelet: `~/Library/Application Support/AvaType/models/`.
- DMG nga CI; notarizimi vetëm me sekretet e nënshkrimit të
  konfiguruara.

## Android (ARM64 kryesor; përfshihen armv7 + x86_64)

- Aplikacion vendas Kotlin + IME e vërtetë (`InputMethodService`) e
  zgjedhshme në Settings → Languages & input → On-screen keyboard.
- Kërkohet leja për mikrofonin; modeli ruhet në ruajtjen private të
  aplikacionit.
- APK debug, APK release dhe AAB nga CI. Nënshkrimi i publikimit vetëm
  me sekretet e keystore-it; pa publikim në Play Store pa autorizim të
  shprehur.

## iOS / iPadOS (ARM64)

- Zgjerimet e tastierës **nuk kanë qasje në mikrofon** (rregull i
  Apple). AvaType nuk e anashkalon këtë: regjistroni në aplikacionin
  përmbajtës, transkriptoni në pajisje dhe zgjerimi i tastierës e fut
  tekstin nga App Group i përbashkët. Përfshihet alternativa
  kopjim/ndarje.
- Tastiera ka nevojë për «Allow Full Access» për dorëzimin përmes
  App Group.
- Ndërtime të panënshkruara për simulator në CI; IPA e nënshkruar vetëm
  me sekretet e nënshkrimit. Pa publikim në App Store pa autorizim të
  shprehur.

_Ky është një përkthim fillestar/makinor; përmirësimet e tij janë të mirëpritura._
