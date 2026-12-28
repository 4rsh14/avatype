# Arkitektur (beslutningsprotokoll, 2026-12-28)

## Beslutning

- **Delt Rust-kjerne** (`crates/`): ASR-abstraksjon over TinyASR,
  modellbehandler, lydpipeline (resampling/mono/ringbuffer),
  VAD/slutt på ytring, tekstetterbehandling (ordbok,
  tegnsettingsmellomrom for fa/en), lagring (innstillinger/historikk,
  kun lokalt), plattformegenskaper (traits).
- **Skrivebords- + mobilskall: Tauri 2** med ett React +
  TypeScript-grensesnitt (fa/en, RTL). Tauri gir små installasjons-
  programmer (systemets WebView), systemkurv, global hurtigtast,
  autostart og utklippstavleplugin på skrivebordet, samt Android/iOS-mål
  fra samme kodebase.
- **Innebygde broer der Tauri ikke når fram**:
  - Android: Kotlin-`InputMethodService`-tastatur + forgrunnstjeneste,
    som kaller Rust-kjernen via JNI/UniFFI-lignende bindinger.
  - iOS: Swift-appen som inneholder utvidelsen tar opp (mikrofon),
    tastaturutvidelsen setter kun inn tekst som deles via en App
    Group. Ingen forsøk på å omgå den dokumenterte mangelen på
    mikrofongang i tastaturutvidelser.
  - Linux Wayland: globale hurtigtaster kan ikke registreres av apper;
    appen eksponerer CLI-fjernstyring (`--toggle`, `--cancel`, i
    Handy-stil) slik at brukere binder en kompositorhurtigtast
    (Hyprland/KDE/GNOME) til den. X11 bruker pluginen for global
    hurtigtast. Tekstinnsetting: utklippstavle + syntetisk innliming der
    det er tillatt, reserve med kun utklippstavle, alltid dokumentert
    per økt.
- **Modellbehandler**: versjonert manifest (`models/manifest.json`) med
  festet Hugging Face-revisjon, størrelse og SHA-256 per pakke,
  nedlasting som kan gjenopptas, atomær installasjon (last ned →
  verifiser → gi nytt navn), avbryting, manuell/offline-installasjon.
  Standardpakke: `en-fa`. Kun `.tzf.gz`-kjøretidspakker, aldri
  float32-sjekkpunkter.
- **Lisens**: GPL-3.0-or-later for hele produktet (TinyASR-kode +
  modeller). NOTICE inneholder attribusjon for TinyASR, Silero VAD
  (MIT) og YODAS v3 (CC BY 3.0).

## Hvorfor ikke alternativene

- Electron (OpenWhispr): fotavtrykket motsier lettvektsmålet.
- Separate innebygde apper per plattform: fem kodebaser, ingen delt
  kjerne.
- Whisper.cpp: modellstørrelser (≥148 MB) og svakere persisk historie
  enn en dedikert fa-pakke på 34 MiB; holdes mulig bak
  ASR-abstraksjonen.

## Ærlighetsregler for plattformer

- «Støttes» betyr: ekte inngangspunkt + testet integrasjon, merket som
  kompilert / enhetstestet / integrasjonstestet / emulator / fysisk
  enhet.
- iOS-IPA kun med signeringsopplysninger; ellers simulator/usignert
  arkiv, merket som det.
- Waylands innsettings- og hurtigtastgrenser dokumenteres, skjules
  ikke.

## Byggerekkefølge

1. Valider TinyASR: bygg på Linux x86_64, transkriber fa+en-prøver,
   mål RAM/latens/RTF.
2. Rust-kjerne + modellbehandler + CLI-dikteringsbevis.
3. Tauri-skrivebord (Linux først: Arch er vedlikeholderens system).
4. Android-app + IME.
5. iOS-app + tastaturutvidelse.
6. CI-matrise, pakking, utgivelsesautomatisering, dokumentasjon fa/en
   gjennomgående.

---
*Dette er en første/maskinell oversettelse; forbedringer er velkomne.*
