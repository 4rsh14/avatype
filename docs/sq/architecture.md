# Arkitektura (regjistri i vendimit, 2026-12-28)

## Vendimi

- **Bërthamë e përbashkët Rust** (`crates/`): abstraksion ASR mbi
  TinyASR, menaxher modelesh, tubacion audioje (rikampionim/mono/
  bufer unazor), VAD/fundi i thënies, përpunim pasues i tekstit
  (fjalor, hapësirat e pikësimit fa/en), ruajtje (cilësime/histori,
  vetëm lokale), trait-e platforme.
- **Guaska për desktop + celular: Tauri 2** me një UI React +
  TypeScript (fa/en, RTL). Tauri jep instalues të vegjël (WebView i
  sistemit), tray, shkurtore globale, nisje automatike dhe plugin-e
  clipboard në desktop, dhe objektiva Android/iOS nga e njëjta bazë
  kodi.
- **Ura vendase aty ku Tauri nuk arrin**:
  - Android: tastierë Kotlin `InputMethodService` + shërbim në plan të
    parë, që thërret bërthamën Rust përmes lidhjeve në stilin
    JNI/UniFFI.
  - iOS: aplikacioni përmbajtës Swift regjistron (mikrofoni), zgjerimi
    i tastierës vetëm fut tekstin e ndarë përmes një App Group. Asnjë
    përpjekje për të anashkaluar mungesën e dokumentuar të qasjes në
    mikrofon në zgjerimet e tastierës.
  - Linux Wayland: shkurtoret globale nuk mund të regjistrohen nga
    aplikacionet; aplikacioni ekspozon kontroll në distancë me CLI
    (`--toggle`, `--cancel`, në stilin Handy) që përdoruesit të lidhin
    me të një shkurtore të kompozitorit (Hyprland/KDE/GNOME). X11
    përdor plugin-in e shkurtores globale. Futja e tekstit: clipboard +
    ngjitje sintetike aty ku lejohet, alternativë vetëm clipboard,
    gjithmonë e dokumentuar për çdo seancë.
- **Menaxheri i modeleve**: manifest i versionuar
  (`models/manifest.json`) me rishikim të fiksuar të Hugging Face,
  madhësi dhe SHA-256 për çdo paketë, shkarkim me mundësi rifillimi,
  instalim atomik (shkarko → verifiko → riemërto), anulim, instalim
  manual/jashtë linje. Paketa e parazgjedhur: `en-fa`. Vetëm paketa
  runtime `.tzf.gz`, kurrë checkpoint-e float32.
- **Licenca**: GPL-3.0-or-later për të gjithë produktin (kodi+modelet
  e TinyASR). NOTICE mban atribuimin për TinyASR, Silero VAD (MIT) dhe
  YODAS v3 (CC BY 3.0).

## Pse jo alternativat

- Electron (OpenWhispr): gjurma bie ndesh me synimin për lehtësi.
- Aplikacione vendase të veçanta për çdo platformë: pesë baza kodi,
  pa bërthamë të përbashkët.
- Whisper.cpp: madhësitë e modeleve (≥148 MB) dhe historia më e dobët
  për persishten sesa një paketë e dedikuar fa prej 34 MiB; mbahet e
  mundur pas abstraksionit ASR.

## Rregullat e ndershmërisë për platformat

- «E mbështetur» do të thotë: pikë hyrëse reale + integrim i testuar,
  i etiketuar si i përpiluar / i testuar me teste njësie / i testuar
  me teste integrimi / emulator / pajisje fizike.
- IPA iOS vetëm me kredenciale nënshkrimi; përndryshe arkiv
  simulatori/i panënshkruar, i etiketuar si i tillë.
- Kufijtë e futjes së tekstit dhe shkurtoreve në Wayland dokumentohen,
  nuk fshihen.

## Renditja e ndërtimit

1. Vlerësoni TinyASR: ndërtoni në Linux x86_64, transkriptoni mostra
   fa+en, matni RAM/vonesën/RTF.
2. Bërthama Rust + menaxheri i modeleve + prova e diktimit me CLI.
3. Desktop Tauri (Linux së pari: Arch është sistemi i mirëmbajtësit).
4. Aplikacioni Android + IME.
5. Aplikacioni iOS + zgjerimi i tastierës.
6. Matrica CI, paketimi, automatizimi i publikimeve, dokumentacioni
   fa/en gjatë gjithë kohës.

_Ky është një përkthim fillestar/makinor; përmirësimet e tij janë të mirëpritura._
