# Bilješke o platformama i ograničenja

Dokazi o testiranju označeni su: kompilirano / jedinično /
integracijsko / emulator / fizički uređaj. Platforma je „podržana"
samo s dokazima na navedenoj razini.

## Linux (x86_64 testirano; ARM64 putem CI-ja)

- Aplikacija za stolna računala: Tauri 2 + WebKitGTK. Ovisnosti za
  gradnju (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: globalni prečac (Alt+Space) i sintetičko tipkanje rade.
- Wayland (Hyprland/KDE/GNOME): kompozitori upravljaju globalnim
  prečacima i sintetičkim unosom. Povežite prečac kompozitora s
  `avatype-desktop --toggle` (jedna instanca prosljeđuje ga pokrenutoj
  aplikaciji). Umetanje teksta može se vratiti na međuspremnik +
  lijepljenje; neki kompozitori ograničavaju čak i to — transkript
  ostaje vidljiv u aplikaciji i povijesti za ručno kopiranje. To je
  ograničenje platforme, dokumentirano umjesto zaobilaženo.
- Modeli: `~/.local/share/avatype/models/`.

## Windows (x86_64 putem CI-ja; ARM64 planiran)

- Globalni prečac, sistemska traka, sintetičko tipkanje s pričuvnim
  kopiranjem u međuspremnik.
- Modeli: `%LOCALAPPDATA%\AvaType\models\`.
- Paketi MSI + NSIS iz CI-ja; nepotpisani dok se potpisivanje ne
  konfigurira.

## macOS (Apple Silicon + Intel putem CI-ja)

- Globalni prečac, sistemska traka u traci izbornika. Sintetičko
  tipkanje zahtijeva dopuštenje pristupačnosti; bez njega koristi se
  pričuvno kopiranje u međuspremnik.
- Dopuštenje za mikrofon traži se pri prvom diktiranju.
- Modeli: `~/Library/Application Support/AvaType/models/`.
- DMG iz CI-ja; notarizacija samo s konfiguriranim tajnama za
  potpisivanje.

## Android (ARM64 primarno; uključeni armv7 + x86_64)

- Izvorna aplikacija u Kotlinu + pravi IME (`InputMethodService`)
  koji se može odabrati u Postavke → Jezici i unos → Tipkovnica na
  zaslonu.
- Potrebno dopuštenje za mikrofon; model pohranjen u privatnoj
  pohrani aplikacije.
- Debug APK, release APK i AAB iz CI-ja. Potpisivanje izdanja samo s
  tajnama keystorea; bez objavljivanja na Play Storeu bez izričitog
  odobrenja.

## iOS / iPadOS (ARM64)

- Proširenja tipkovnice **nemaju pristup mikrofonu** (Appleovo
  pravilo). AvaType to ne zaobilazi: snimajte u aplikaciji koja
  sadrži proširenje, transkribirajte na uređaju, a proširenje
  tipkovnice umeće tekst iz zajedničke App Group. Uključeno je
  pričuvno kopiranje/dijeljenje.
- Tipkovnici je potreban „Allow Full Access" za prijenos putem App
  Group.
- Nepotpisane gradnje za simulator u CI-ju; potpisani IPA samo s
  tajnama za potpisivanje. Bez objavljivanja u App Storeu bez
  izričitog odobrenja.

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._
