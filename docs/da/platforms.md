# Platformnoter og begrænsninger

Testbevis mærkes: kompileret / enhed / integration / emulator / fysisk.
En platform "understøttes" kun med bevis på det niveau, der påstås.

## Linux (x86_64 testet; ARM64 via CI)

- Skrivebordsapp: Tauri 2 + WebKitGTK. Byggeafhængigheder
  (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: global genvej (Alt+Space) og syntetisk indskrivning virker.
- Wayland (Hyprland/KDE/GNOME): kompositorer styrer globale genveje og
  syntetisk input. Bind en kompositorgenvej til
  `avatype-desktop --toggle` (én enkelt instans videresender den til
  den kørende app). Tekstindsættelse kan falde tilbage til
  udklipsholder + indsættelse; nogle kompositorer begrænser selv det —
  transskriptionen forbliver synlig i appen og historikken til manuel
  kopiering. Dette er en platformgrænse, dokumenteret snarere end
  omgået.
- Modeller: `~/.local/share/avatype/models/`.

## Windows (x86_64 via CI; ARM64 planlagt)

- Global genvej, systembakke, syntetisk indskrivning med
  udklipsholderreserve.
- Modeller: `%LOCALAPPDATA%\AvaType\models\`.
- MSI- + NSIS-pakker fra CI; usignerede, indtil signering konfigureres.

## macOS (Apple Silicon + Intel via CI)

- Global genvej, systembakke i menulinjen. Syntetisk indskrivning
  kræver adgang til Tilgængelighed (Accessibility); uden den bruges
  udklipsholderreserve.
- Mikrofonadgang bedes om ved første diktering.
- Modeller: `~/Library/Application Support/AvaType/models/`.
- DMG fra CI; notarisering kun med konfigurerede signeringshemmeligheder.

## Android (ARM64 primær; armv7 + x86_64 inkluderet)

- Indbygget Kotlin-app + ægte IME (`InputMethodService`), der kan
  vælges i Indstillinger → Sprog og input → Skærmtastatur.
- Mikrofonadgang kræves; modellen lagres i app-privat lagring.
- Debug-APK, udgivelses-APK og AAB fra CI. Udgivelsessignering kun med
  keystore-hemmeligheder; ingen udgivelse på Play Store uden
  udtrykkelig autorisation.

## iOS / iPadOS (ARM64)

- Tastaturudvidelser har **ingen mikrofonadgang** (Apples regel).
  AvaType omgår ikke dette: optag i den indeholdende app, transskriber
  på enheden, og tastaturudvidelsen indsætter teksten fra den delte
  App Group. Reserve til kopiering/deling er inkluderet.
- Tastaturet har brug for "Tillad fuld adgang" (Allow Full Access) til
  App Group-overdragelsen.
- Usignerede simulatorbygninger i CI; signeret IPA kun med
  signeringshemmeligheder. Ingen udgivelse på App Store uden
  udtrykkelig autorisation.

---
*Dette er en første/maskinel oversættelse; forbedringer er velkomne.*
