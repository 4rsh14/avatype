# Bilješke o platformama i ograničenja

Dokazi iz testiranja označeni su: kompilirano / jedinično / integraciono / emulator /
fizičko. Platforma je „podržana“ samo uz dokaze na nivou koji se tvrdi.

## Linux (x86_64 testiran; ARM64 putem CI-ja)

- Desktop aplikacija: Tauri 2 + WebKitGTK. Zavisnosti za izgradnju (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: globalna prečica (Alt+Space) i sintetičko tipkanje rade.
- Wayland (Hyprland/KDE/GNOME): kompozitori kontroliraju globalne prečice
  i sintetički unos. Povežite prečicu kompozitora s naredbom
  `avatype-desktop --toggle` (jedna instanca je prosljeđuje aplikaciji
  koja radi). Umetanje teksta može se vratiti na međuspremnik + lijepljenje;
  neki kompozitori ograničavaju čak i to — transkript ostaje vidljiv
  u aplikaciji i historiji za ručno kopiranje. To je ograničenje platforme,
  dokumentirano umjesto zaobilaženo.
- Modeli: `~/.local/share/avatype/models/`.

## Windows (x86_64 putem CI-ja; ARM64 planiran)

- Globalna prečica, sistemska traka, sintetičko tipkanje s rezervnim rješenjem putem međuspremnika.
- Modeli: `%LOCALAPPDATA%\AvaType\models\`.
- MSI + NSIS paketi iz CI-ja; nepotpisani dok se potpisivanje ne konfigurira.

## macOS (Apple Silicon + Intel putem CI-ja)

- Globalna prečica, traka menija (menu-bar tray). Sintetičko tipkanje zahtijeva
  dozvolu za pristupačnost (Accessibility); bez nje se koristi rezervno rješenje putem međuspremnika.
- Dozvola za mikrofon traži se pri prvom diktiranju.
- Modeli: `~/Library/Application Support/AvaType/models/`.
- DMG iz CI-ja; notarizacija samo s konfiguriranim tajnama za potpisivanje.

## Android (ARM64 primarno; armv7 + x86_64 uključeni)

- Izvorna Kotlin aplikacija + prava IME (`InputMethodService`) koja se može odabrati u
  Postavke → Jezici i unos → Tastatura na ekranu.
- Potrebna je dozvola za mikrofon; model se pohranjuje u privatnu pohranu aplikacije.
- Debug APK, release APK i AAB iz CI-ja. Potpisivanje izdanja samo s
  tajnama keystorea; bez objavljivanja na Play Store bez izričitog
  odobrenja.

## iOS / iPadOS (ARM64)

- Proširenja tastature **nemaju pristup mikrofonu** (Appleovo pravilo).
  AvaType to ne zaobilazi: snimajte u matičnoj aplikaciji,
  transkribirajte na uređaju, a proširenje tastature umeće tekst
  iz dijeljene App Group. Uključeno je i rezervno rješenje kopiranje/dijeljenje.
- Tastaturi je potreban „Allow Full Access“ (Dozvoli puni pristup) za primopredaju putem App Group.
- Nepotpisane izgradnje za simulator u CI-ju; potpisana IPA samo s tajnama za
  potpisivanje. Bez objavljivanja u App Store bez izričitog odobrenja.

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._
