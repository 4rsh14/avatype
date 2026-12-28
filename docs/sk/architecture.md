# Architektúra (záznam rozhodnutia, 2026-12-28)

## Rozhodnutie

- **Zdieľané jadro v Ruste** (`crates/`): abstrakcia ASR nad TinyASR, správca
  modelov, zvukový reťazec (prevzorkovanie/mono/kruhový vyrovnávací buffer),
  VAD/koniec prehovoru, následné spracovanie textu (slovník, medzery okolo
  interpunkcie fa/en), úložisko (nastavenia/história, len lokálne), vlastnosti
  platforiem.
- **Obal pre desktop + mobil: Tauri 2** s jedným používateľským rozhraním
  React + TypeScript (fa/en, RTL). Tauri poskytuje malé inštalátory (systémový
  WebView), systémovú lištu, globálne skratky, automatické spúšťanie a pluginy
  schránky na desktope a ciele Android/iOS z tej istej kódovej základne.
- **Natívne mosty tam, kam Tauri nemôže ísť**:
  - Android: klávesnica Kotlin `InputMethodService` + služba na popredí,
    volajúca jadro v Ruste prostredníctvom väzieb v štýle JNI/UniFFI.
  - iOS: obsahujúca aplikácia vo Swifte nahráva (mikrofón), rozšírenie
    klávesnice len vkladá text zdieľaný prostredníctvom App Group. Žiadny
    pokus obísť zdokumentovanú absenciu prístupu k mikrofónu v rozšíreniach
    klávesnice.
  - Linux Wayland: aplikácie nemôžu registrovať globálne skratky; aplikácia
    vystavuje diaľkové ovládanie cez CLI (`--toggle`, `--cancel`, v štýle
    Handy), aby si používatelia naň naviazali skratku kompozitora
    (Hyprland/KDE/GNOME). X11 používa plugin globálnej skratky. Vkladanie
    textu: schránka + syntetické vloženie tam, kde je to povolené, záložné
    riešenie len cez schránku, vždy zdokumentované pre danú reláciu.
- **Správca modelov**: verzionovaný manifest (`models/manifest.json`)
  s pripnutou revíziou Hugging Face, veľkosťou a SHA-256 pre každý balík,
  obnoviteľným sťahovaním, atomickou inštaláciou (stiahnuť → overiť →
  premenovať), zrušením, manuálnou/offline inštaláciou. Predvolený balík:
  `en-fa`. Len runtime balíky `.tzf.gz`, nikdy kontrolné body float32.
- **Licencia**: GPL-3.0-or-later pre celý produkt (kód+modely TinyASR).
  NOTICE nesie uvedenie autorstva TinyASR, Silero VAD (MIT) a YODAS v3
  (CC BY 3.0).

## Prečo nie alternatívy

- Electron (OpenWhispr): jeho stopa odporuje cieľu ľahkosti.
- Samostatné natívne aplikácie pre každú platformu: päť kódových základní,
  žiadne zdieľané jadro.
- Whisper.cpp: veľkosti modelov (≥148 MB) a slabší príbeh pre perzštinu než
  vyhradený balík fa 34 MiB; zostáva možný za abstrakciou ASR.

## Pravidlá poctivosti o platformách

- „Podporované“ znamená: skutočný vstupný bod + otestovaná integrácia,
  označené ako skompilované / jednotkovo otestované / integračne otestované /
  emulátor / fyzické zariadenie.
- iOS IPA len s podpisovými povereniami; inak archív pre simulátor/nepodpísaný
  archív, označený ako taký.
- Obmedzenia vkladania a klávesových skratiek na Waylande sú zdokumentované,
  nie skryté.

## Poradie zostavovania

1. Validovať TinyASR: zostaviť na Linuxe x86_64, prepísať vzorky fa+en,
   namerať RAM/latenciu/RTF.
2. Jadro v Ruste + správca modelov + dôkaz diktovania cez CLI.
3. Desktop Tauri (najprv Linux: Arch je systém správcu).
4. Aplikácia pre Android + IME.
5. Aplikácia pre iOS + rozšírenie klávesnice.
6. Matica CI, balenie, automatizácia vydaní, dokumentácia fa/en po celý čas.

---

_Tento preklad je počiatočný/strojový a jeho vylepšenia sú vítané._
