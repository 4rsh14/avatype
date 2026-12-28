# Architectuur (beslissingsrecord, 2026-12-28)

## Beslissing

- **Gedeelde Rust-kern** (`crates/`): ASR-abstractie over TinyASR,
  modelbeheer, audiopipeline (resample/mono/ringbuffer), VAD/einde-van-
  uiting, tekst-nabewerking (woordenboek, fa/en-interpunctiespatiëring),
  opslag (instellingen/geschiedenis, alleen lokaal), platform-traits.
- **Desktop- + mobiele shell: Tauri 2** met één React + TypeScript-UI
  (fa/en, RTL). Tauri geeft kleine installers (systeem-WebView), systeemvak,
  globale sneltoets, autostart en klembord-plugins op desktop, en Android/
  iOS-doelen vanuit dezelfde codebase.
- **Native bruggen waar Tauri niet kan komen**:
  - Android: Kotlin `InputMethodService`-toetsenbord + foreground-service,
    die de Rust-kern aanroept via JNI/UniFFI-achtige bindings.
  - iOS: Swift-bevattende app neemt op (microfoon), toetsenbord-extensie
    voegt alleen tekst in die via een App Group wordt gedeeld. Geen poging
    om het gedocumenteerde gebrek aan microfoontoegang in toetsenbord-
    extensies te omzeilen.
  - Linux Wayland: globale sneltoetsen kunnen niet door apps worden
    geregistreerd; de app biedt CLI-afstandsbediening (`--toggle`,
    `--cancel`, Handy-stijl) zodat gebruikers er een compositor-sneltoets
    (Hyprland/KDE/GNOME) aan binden. X11 gebruikt de global-shortcut-plugin.
    Tekstinvoeging: klembord + synthetisch plakken waar toegestaan, alleen-
    klembord-fallback, altijd per sessie gedocumenteerd.
- **Modelbeheer**: geversioneerd manifest (`models/manifest.json`) met
  vastgepinde Hugging Face-revisie, grootte en SHA-256 per pakket,
  hervatbare download, atomaire installatie (downloaden → verifiëren →
  hernoemen), annulering, handmatige/offline installatie. Standaardpakket:
  `en-fa`. Alleen `.tzf.gz`-runtimepakketten, nooit float32-checkpoints.
- **Licentie**: GPL-3.0-or-later voor het hele product (TinyASR-code+
  modellen). NOTICE bevat attributie voor TinyASR, Silero VAD (MIT) en
  YODAS v3 (CC BY 3.0).

## Waarom niet de alternatieven

- Electron (OpenWhispr): voetafdruk spreekt het lichtgewichtdoel tegen.
- Aparte native apps per platform: vijf codebases, geen gedeelde kern.
- Whisper.cpp: modelgroottes (≥148 MB) en zwakker Perzisch verhaal dan een
  toegewijd fa-pakket van 34 MiB; mogelijk gehouden achter de ASR-abstractie.

## Eerlijkheidsregels voor platforms

- "Ondersteund" betekent: echt ingangspunt + geteste integratie, gelabeld
  als gecompileerd / unit-getest / integratie-getest / emulator / fysiek
  apparaat.
- iOS-IPA alleen met signeerreferenties; anders simulator/ongesigneerd
  archief, als zodanig gelabeld.
- Wayland-invoeg- en sneltoetslimieten worden gedocumenteerd, niet verborgen.

## Bouwvolgorde

1. TinyASR valideren: bouwen op Linux x86_64, fa+en-samples transcriberen,
   RAM/latentie/RTF meten.
2. Rust-kern + modelbeheer + CLI-dicteerbewijs.
3. Tauri-desktop (Linux eerst: Arch is het systeem van de maintainer).
4. Android-app + IME.
5. iOS-app + toetsenbord-extensie.
6. CI-matrix, packaging, release-automatisering, fa/en-documentatie
   gedurende het hele traject.

_Dit is een eerste/automatische vertaling; verbeteringen zijn welkom._
