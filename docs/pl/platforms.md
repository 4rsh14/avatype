# Uwagi o platformach i ograniczeniach

Dowody z testów są oznaczane: skompilowano / jednostkowe / integracyjne /
emulator / fizyczne urządzenie. Platforma jest „obsługiwana” tylko
z dowodami na deklarowanym poziomie.

## Linux (x86_64 przetestowano; ARM64 przez CI)

- Aplikacja desktopowa: Tauri 2 + WebKitGTK. Zależności do budowania
  (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: globalny skrót (Alt+Space) i syntetyczne pisanie działają.
- Wayland (Hyprland/KDE/GNOME): kompozytory kontrolują globalne skróty
  i syntetyczne wprowadzanie. Przypisz skrót kompozytora do
  `avatype-desktop --toggle` (pojedyncza instancja przekazuje go do
  działającej aplikacji). Wstawianie tekstu może przejść na schowek +
  wklejanie; niektóre kompozytory ograniczają nawet to — transkrypcja
  pozostaje widoczna w aplikacji i historii do ręcznego kopiowania. To
  ograniczenie platformy, udokumentowane, a nie obchodzone.
- Modele: `~/.local/share/avatype/models/`.

## Windows (x86_64 przez CI; ARM64 planowane)

- Globalny skrót, zasobnik, syntetyczne pisanie z awaryjnym schowkiem.
- Modele: `%LOCALAPPDATA%\AvaType\models\`.
- Pakiety MSI + NSIS z CI; niepodpisane do czasu skonfigurowania podpisywania.

## macOS (Apple Silicon + Intel przez CI)

- Globalny skrót, zasobnik na pasku menu. Syntetyczne pisanie wymaga
  uprawnienia Accessibility; bez niego używany jest awaryjny schowek.
- O uprawnienie do mikrofonu prosi się przy pierwszym dyktowaniu.
- Modele: `~/Library/Application Support/AvaType/models/`.
- DMG z CI; notaryzacja tylko przy skonfigurowanych sekretach podpisywania.

## Android (głównie ARM64; dołączono armv7 + x86_64)

- Natywna aplikacja Kotlin + prawdziwe IME (`InputMethodService`)
  wybieralne w Ustawienia → Języki i wprowadzanie → Klawiatura ekranowa.
- Wymagane uprawnienie do mikrofonu; model przechowywany w prywatnej
  pamięci aplikacji.
- Debug APK, release APK i AAB z CI. Podpisywanie wydania tylko
  z sekretami keystore; brak publikacji w Play Store bez wyraźnego
  upoważnienia.

## iOS / iPadOS (ARM64)

- Rozszerzenia klawiatury **nie mają dostępu do mikrofonu** (zasada Apple).
  AvaType tego nie obchodzi: nagrywaj w aplikacji zawierającej,
  transkrybuj na urządzeniu, a rozszerzenie klawiatury wstawia tekst ze
  współdzielonej App Group. Dołączono wariant awaryjny kopiuj/udostępnij.
- Klawiatura potrzebuje „Allow Full Access” (Zezwól na pełny dostęp) do
  przekazywania przez App Group.
- Niepodpisane buildy symulatora w CI; podpisane IPA tylko z sekretami
  podpisywania. Brak publikacji w App Store bez wyraźnego upoważnienia.

_To tłumaczenie jest wstępne/maszynowe, a jego ulepszenie jest mile widziane._
