# Plattformnotater og begrensninger

Testbevis merkes: kompilert / enhet / integrasjon / emulator / fysisk.
En plattform «støttes» kun med bevis på det nivået som påstås.

## Linux (x86_64 testet; ARM64 via CI)

- Skrivebordsapp: Tauri 2 + WebKitGTK. Byggeavhengigheter
  (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: global hurtigtast (Alt+Space) og syntetisk innskriving fungerer.
- Wayland (Hyprland/KDE/GNOME): kompositorer styrer globale
  hurtigtaster og syntetisk inndata. Bind en kompositorhurtigtast til
  `avatype-desktop --toggle` (én enkelt instans videresender den til
  den kjørende appen). Tekstinnsetting kan falle tilbake til
  utklippstavle + innliming; noen kompositorer begrenser selv det —
  transkripsjonen forblir synlig i appen og historikken for manuell
  kopiering. Dette er en plattformgrense, dokumentert snarere enn
  omgått.
- Modeller: `~/.local/share/avatype/models/`.

## Windows (x86_64 via CI; ARM64 planlagt)

- Global hurtigtast, systemkurv, syntetisk innskriving med
  utklippstavlereserve.
- Modeller: `%LOCALAPPDATA%\AvaType\models\`.
- MSI- + NSIS-pakker fra CI; usignerte til signering konfigureres.

## macOS (Apple Silicon + Intel via CI)

- Global hurtigtast, systemkurv i menylinjen. Syntetisk innskriving
  krever tilgang for Tilgjengelighet (Accessibility); uten den brukes
  utklippstavlereserve.
- Mikrofontilgang bes om ved første diktering.
- Modeller: `~/Library/Application Support/AvaType/models/`.
- DMG fra CI; notarisering kun med konfigurerte signeringshemmeligheter.

## Android (ARM64 primær; armv7 + x86_64 inkludert)

- Innebygd Kotlin-app + ekte IME (`InputMethodService`) som kan velges
  i Innstillinger → Språk og inndata → Skjermtastatur.
- Mikrofontilgang kreves; modellen lagres i app-privat lagring.
- Debug-APK, utgivelses-APK og AAB fra CI. Utgivelsessignering kun med
  keystore-hemmeligheter; ingen publisering på Play Store uten
  uttrykkelig autorisering.

## iOS / iPadOS (ARM64)

- Tastaturutvidelser har **ingen mikrofongang** (Apples regel).
  AvaType omgår ikke dette: ta opp i den inneholdende appen,
  transkriber på enheten, og tastaturutvidelsen setter inn teksten fra
  den delte App Group-en. Reserve for kopiering/deling er inkludert.
- Tastaturet trenger «Tillat full tilgang» (Allow Full Access) for
  App Group-overleveringen.
- Usignerte simulatorbygg i CI; signert IPA kun med
  signeringshemmeligheter. Ingen publisering på App Store uten
  uttrykkelig autorisering.

---
*Dette er en første/maskinell oversettelse; forbedringer er velkomne.*
