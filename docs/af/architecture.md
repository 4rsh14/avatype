# Argitektuur (besluitrekord, 2026-12-28)

## Besluit

- **Gedeelde Rust-kern** (`crates/`): ASR-abstraksie oor TinyASR,
  modelbestuurder, klankpyplyn (hersteekproef/mono/ringbuffer),
  VAD/einde-van-uiting, teks-na-verwerking (woordeboek, fa/en
  leestekenspasie), berging (instellings/geskiedenis, slegs plaaslik),
  platformkenmerke (traits).
- **Rekenaar- + mobiele dop: Tauri 2** met een React + TypeScript-koppelvlak
  (fa/en, RTL). Tauri gee klein installeerders (stelsel-WebView),
  stelselbalk-, globale sneltoets-, outomatiese begin- en
  knipbord-inproppe op die rekenaar, en Android/iOS-teikens uit dieselfde
  kodebasis.
- **Inheemse brûe waar Tauri nie kan gaan nie**:
  - Android: Kotlin `InputMethodService`-sleutelbord + voorgronddiens,
    wat die Rust-kern deur JNI/UniFFI-styl bindings roep.
  - iOS: Swift-bevattende toepassing neem op (mikrofoon), sleutelbord-
    uitbreiding voeg slegs teks in wat deur 'n App Group gedeel word. Geen
    poging om die gedokumenteerde gebrek aan mikrofoontoegang in
    sleutelbord-uitbreidings te omseil nie.
  - Linux Wayland: globale sneltoetse kan nie deur toepassings geregistreer
    word nie; die toepassing bied CLI-afstandbeheer (`--toggle`, `--cancel`,
    Handy-styl) sodat gebruikers 'n compositor-sneltoets
    (Hyprland/KDE/GNOME) daaraan bind. X11 gebruik die
    globale-sneltoets-inprop. Teksinvoeging: knipbord + sintetiese plak
    waar toegelaat, slegs-knipbord-terugval, altyd per sessie gedokumenteer.
- **Modelbestuurder**: geversioneerde manifes (`models/manifest.json`) met
  vasgespelde Hugging Face-hersiening, grootte en SHA-256 per pakket,
  hervatbare aflaai, atomiese installasie (aflaai → verifieer →
  hernoem), kansellasie, handmatige/vanlyn installasie. Verstekpakket:
  `en-fa`. Slegs `.tzf.gz`-looptydpakkette, nooit float32-kontrolepunte nie.
- **Lisensie**: GPL-3.0-or-later vir die hele produk (TinyASR-kode+modelle).
  NOTICE dra TinyASR-, Silero VAD- (MIT) en YODAS v3- (CC BY 3.0)
  erkenning.

## Waarom nie die alternatiewe nie

- Electron (OpenWhispr): voetspoor weerspreek die liggewigdoel.
- Afsonderlike inheemse toepassings per platform: vyf kodebasisse, geen
  gedeelde kern nie.
- Whisper.cpp: modelgroottes (≥148 MB) en swakker Persiese verhaal as 'n
  toegewyde 34 MiB fa-pakket; word moontlik gehou agter die ASR-abstraksie.

## Platformeerlikheidsreëls

- "Ondersteun" beteken: werklike ingangspunt + getoetste integrasie,
  gemerk as saamgestel / eenheid-getoets / integrasie-getoets / emulator /
  fisiese toestel.
- iOS IPA slegs met tekenbewyse; andersins simulator/ongetekende argief,
  as sodanig gemerk.
- Wayland-invoeg- en sneltoetsbeperkings word gedokumenteer, nie weggesteek nie.

## Bouvolgorde

1. Valideer TinyASR: bou op Linux x86_64, transkribeer fa+en-monsters,
   meet RAM/latensie/RTF.
2. Rust-kern + modelbestuurder + CLI-dikteringsbewys.
3. Tauri-rekenaar (Linux eerste: Arch is die instandhouer se stelsel).
4. Android-toepassing + IME.
5. iOS-toepassing + sleutelbord-uitbreiding.
6. CI-matriks, verpakking, vrystellingsoutomatisering, dokumentasie fa/en deurgaans.

_Hierdie is 'n aanvanklike/masjienvertaling; verbeterings is welkom._
