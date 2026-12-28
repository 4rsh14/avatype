# Arkitektur (beslutsprotokoll, 2026-12-28)

## Beslut

- **Delad Rust-kärna** (`crates/`): ASR-abstraktion över TinyASR,
  modellhanterare, ljudpipeline (omsampling/mono/ringbuffert),
  VAD/slut på yttrande, textefterbearbetning (ordbok,
  interpunktionsteckenavstånd för fa/en), lagring
  (inställningar/historik, endast lokalt), plattformsegenskaper
  (traits).
- **Skrivbords- + mobilskal: Tauri 2** med ett React +
  TypeScript-gränssnitt (fa/en, RTL). Tauri ger små installerare
  (systemets WebView), systemfält, global genväg, autostart och
  urklippsplugin på skrivbordet, samt Android/iOS-mål från samma
  kodbas.
- **Inbyggda bryggor där Tauri inte når fram**:
  - Android: Kotlin-`InputMethodService`-tangentbord +
    förgrundstjänst, som anropar Rust-kärnan via JNI/UniFFI-liknande
    bindningar.
  - iOS: Swift-appen som innehåller tillägget spelar in (mikrofon),
    tangentbordstillägget infogar endast text som delas via en App
    Group. Inget försök att kringgå den dokumenterade avsaknaden av
    mikrofonåtkomst i tangentbordstillägg.
  - Linux Wayland: globala genvägar kan inte registreras av appar;
    appen exponerar CLI-fjärrstyrning (`--toggle`, `--cancel`, i
    Handy-stil) så att användare binder en kompositörgenväg
    (Hyprland/KDE/GNOME) till den. X11 använder pluginen för global
    genväg. Textinfogning: urklipp + syntetisk inklistring där det är
    tillåtet, reserv med endast urklipp, alltid dokumenterad per
    session.
- **Modellhanterare**: versionshanterat manifest
  (`models/manifest.json`) med fastnålad Hugging Face-revision,
  storlek och SHA-256 per paket, återupptagbar nedladdning, atomär
  installation (ladda ned → verifiera → byt namn), avbrytning,
  manuell/offline-installation. Standardpaket: `en-fa`. Endast
  `.tzf.gz`-körtidspaket, aldrig float32-kontrollpunkter.
- **Licens**: GPL-3.0-or-later för hela produkten (TinyASR-kod +
  modeller). NOTICE innehåller attribution för TinyASR, Silero VAD
  (MIT) och YODAS v3 (CC BY 3.0).

## Varför inte alternativen

- Electron (OpenWhispr): fotavtrycket motsäger lättviktsmålet.
- Separata inbyggda appar per plattform: fem kodbaser, ingen delad
  kärna.
- Whisper.cpp: modellstorlekar (≥148 MB) och svagare persisk berättelse
  än ett dedikerat fa-paket på 34 MiB; hålls möjligt bakom
  ASR-abstraktionen.

## Ärlighetsregler för plattformar

- "Stöds" betyder: riktig ingångspunkt + testad integration, märkt som
  kompilerad / enhetstestad / integrationstestad / emulator / fysisk
  enhet.
- iOS-IPA endast med signeringsuppgifter; annars simulator/osignerat
  arkiv, märkt som sådant.
- Waylands infognings- och genvägsgränser dokumenteras, döljs inte.

## Byggordning

1. Validera TinyASR: bygg på Linux x86_64, transkribera fa+en-prover,
   mät RAM/latens/RTF.
2. Rust-kärna + modellhanterare + CLI-dikteringsbevis.
3. Tauri-skrivbord (Linux först: Arch är underhållarens system).
4. Android-app + IME.
5. iOS-app + tangentbordstillägg.
6. CI-matris, paketering, releaseautomatisering, dokumentation fa/en
   genomgående.

---
*Detta är en första/maskinell översättning; förbättringar är välkomna.*
