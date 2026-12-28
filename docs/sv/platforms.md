# Plattformanteckningar och begränsningar

Testbevis märks: kompilerad / enhet / integration / emulator / fysisk.
En plattform "stöds" endast med bevis på den nivå som påstås.

## Linux (x86_64 testad; ARM64 via CI)

- Skrivbordsapp: Tauri 2 + WebKitGTK. Byggberoenden (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: global genväg (Alt+Space) och syntetisk inskrivning fungerar.
- Wayland (Hyprland/KDE/GNOME): kompositörer styr globala genvägar och
  syntetisk inmatning. Bind en kompositörgenväg till
  `avatype-desktop --toggle` (en enda instans vidarebefordrar den till
  den körande appen). Textinfogning kan falla tillbaka till urklipp +
  inklistring; vissa kompositörer begränsar även det — transkriptet
  förblir synligt i appen och historiken för manuell kopiering. Detta
  är en plattformsgräns, dokumenterad snarare än kringgången.
- Modeller: `~/.local/share/avatype/models/`.

## Windows (x86_64 via CI; ARM64 planerad)

- Global genväg, systemfält, syntetisk inskrivning med urklippsreserv.
- Modeller: `%LOCALAPPDATA%\AvaType\models\`.
- MSI- + NSIS-paket från CI; osignerade tills signering konfigureras.

## macOS (Apple Silicon + Intel via CI)

- Global genväg, systemfält i menyraden. Syntetisk inskrivning kräver
  behörighet för Hjälpmedel (Accessibility); utan den används
  urklippsreserv.
- Mikrofonbehörighet begärs vid första dikteringen.
- Modeller: `~/Library/Application Support/AvaType/models/`.
- DMG från CI; notarisering endast med konfigurerade
  signeringshemligheter.

## Android (ARM64 primär; armv7 + x86_64 ingår)

- Inbyggd Kotlin-app + riktig IME (`InputMethodService`) valbar i
  Inställningar → Språk och inmatning → Skärmtangentbord.
- Mikrofonbehörighet krävs; modellen lagras i appprivat lagring.
- Debug-APK, release-APK och AAB från CI. Release-signering endast med
  keystore-hemligheter; ingen publicering på Play Store utan uttrycklig
  auktorisering.

## iOS / iPadOS (ARM64)

- Tangentbordstillägg har **ingen mikrofonåtkomst** (Apples regel).
  AvaType kringgår inte detta: spela in i den innehållande appen,
  transkribera på enheten, och tangentbordstillägget infogar texten
  från den delade App Groupen. Reserv för kopiering/delning ingår.
- Tangentbordet behöver "Tillåt full åtkomst" (Allow Full Access) för
  App Group-överlämningen.
- Osignerade simulatorbyggnader i CI; signerad IPA endast med
  signeringshemligheter. Ingen publicering på App Store utan
  uttrycklig auktorisering.

---
*Detta är en första/maskinell översättning; förbättringar är välkomna.*
