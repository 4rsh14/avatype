# Arkitektur (beslutningsprotokol, 2026-12-28)

## Beslutning

- **Delt Rust-kerne** (`crates/`): ASR-abstraktion over TinyASR,
  modelhåndtering, lydpipeline (resampling/mono/ringbuffer),
  VAD/slutning på ytring, tekstefterbehandling (ordbog,
  tegnsætningsmellemrum til fa/en), lagring (indstillinger/historik,
  kun lokalt), platformegenskaber (traits).
- **Skrivebords- + mobilskal: Tauri 2** med én React +
  TypeScript-grænseflade (fa/en, RTL). Tauri giver små
  installationsprogrammer (systemets WebView), systembakke, global
  genvej, autostart og udklipsholderplugin på skrivebordet samt
  Android/iOS-mål fra samme kodebase.
- **Indbyggede broer, hvor Tauri ikke når frem**:
  - Android: Kotlin-`InputMethodService`-tastatur + forgrundstjeneste,
    som kalder Rust-kernen via JNI/UniFFI-lignende bindinger.
  - iOS: Swift-appen, der indeholder udvidelsen, optager (mikrofon),
    tastaturudvidelsen indsætter kun tekst, der deles via en App
    Group. Intet forsøg på at omgå den dokumenterede mangel på
    mikrofonadgang i tastaturudvidelser.
  - Linux Wayland: globale genveje kan ikke registreres af apps;
    appen eksponerer CLI-fjernstyring (`--toggle`, `--cancel`, i
    Handy-stil), så brugere binder en kompositorgenvej
    (Hyprland/KDE/GNOME) til den. X11 bruger pluginet til global
    genvej. Tekstindsættelse: udklipsholder + syntetisk indsættelse,
    hvor det er tilladt, reserve med kun udklipsholder, altid
    dokumenteret pr. session.
- **Modelhåndtering**: versionsstyret manifest (`models/manifest.json`)
  med fastlåst Hugging Face-revision, størrelse og SHA-256 pr. pakke,
  download, der kan genoptages, atomar installation (download →
  verificer → omdøb), annullering, manuel/offline-installation.
  Standardpakke: `en-fa`. Kun `.tzf.gz`-kørselspakker, aldrig
  float32-checkpoints.
- **Licens**: GPL-3.0-or-later til hele produktet (TinyASR-kode +
  modeller). NOTICE indeholder attribution til TinyASR, Silero VAD
  (MIT) og YODAS v3 (CC BY 3.0).

## Hvorfor ikke alternativerne

- Electron (OpenWhispr): fodaftrykket modsiger letvægtsmålet.
- Separate indbyggede apps pr. platform: fem kodebaser, ingen delt
  kerne.
- Whisper.cpp: modelstørrelser (≥148 MB) og svagere persisk historie
  end en dedikeret fa-pakke på 34 MiB; holdes mulig bag
  ASR-abstraktionen.

## Ærlighedsregler for platforme

- "Understøttes" betyder: ægte indgangspunkt + testet integration,
  mærket som kompileret / enhedstestet / integrationstestet / emulator /
  fysisk enhed.
- iOS-IPA kun med signeringsoplysninger; ellers simulator/usigneret
  arkiv, mærket som sådan.
- Waylands indsættelses- og genvejsgrænser dokumenteres, skjules ikke.

## Byggerækkefølge

1. Valider TinyASR: byg på Linux x86_64, transskriber fa+en-prøver,
   mål RAM/latens/RTF.
2. Rust-kerne + modelhåndtering + CLI-dikteringsbevis.
3. Tauri-skrivebord (Linux først: Arch er vedligeholderens system).
4. Android-app + IME.
5. iOS-app + tastaturudvidelse.
6. CI-matrix, pakning, udgivelsesautomatisering, dokumentation fa/en
   gennemgående.

---
*Dette er en første/maskinel oversættelse; forbedringer er velkomne.*
