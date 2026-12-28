# Architektúra (döntési feljegyzés, 2026-12-28)

## Döntés

- **Közös Rust-mag** (`crates/`): ASR-absztrakció a TinyASR fölött,
  modellkezelő, hangfeldolgozó lánc (újramintavételezés/mono/gyűrűpuffer),
  VAD/megnyilatkozás-vége, szöveg-utófeldolgozás (szótár, fa/en
  írásjel-térköz), tárolás (beállítások/előzmények, csak helyben),
  platformtrait-ek.
- **Asztali + mobil héj: Tauri 2** egyetlen React + TypeScript felülettel
  (fa/en, RTL). A Tauri kis telepítőket ad (rendszer-WebView), tálcát,
  globális gyorsbillentyűt, automatikus indítást és vágólapbővítményeket
  asztali gépen, valamint Android/iOS célokat ugyanabból a kódbázisból.
- **Natív hidak, ahová a Tauri nem ér el**:
  - Android: Kotlin `InputMethodService` billentyűzet + előtérszolgáltatás,
    amely JNI/UniFFI-stílusú kötéseken keresztül hívja a Rust-magot.
  - iOS: a Swift befoglaló alkalmazás vesz fel (mikrofon), a
    billentyűzetbővítmény csak az App Groupon keresztül megosztott szöveget
    illeszti be. Semmilyen kísérlet nem történik a billentyűzetbővítményekben
    dokumentált mikrofonhozzáférés-hiány megkerülésére.
  - Linux Wayland: a globális gyorsbillentyűket az alkalmazások nem
    regisztrálhatják; az alkalmazás CLI-távirányítást tesz elérhetővé
    (`--toggle`, `--cancel`, Handy-stílusban), hogy a felhasználók
    compositor-gyorsbillentyűt (Hyprland/KDE/GNOME) köthessenek hozzá. Az X11
    a global-shortcut bővítményt használja. Szövegbeillesztés: vágólap +
    szintetikus beillesztés, ahol megengedett, csak vágólapos tartalék,
    mindig dokumentálva munkamenetenként.
- **Modellkezelő**: verziózott manifest (`models/manifest.json`) rögzített
  Hugging Face revízióval, csomagonkénti mérettel és SHA-256-tal,
  folytatható letöltéssel, atomi telepítéssel (letöltés → ellenőrzés →
  átnevezés), megszakítással, kézi/offline telepítéssel. Alapértelmezett
  csomag: `en-fa`. Csak `.tzf.gz` futásidejű csomagok, soha float32
  ellenőrzőpontok.
- **Licenc**: GPL-3.0-or-later az egész termékre (TinyASR kód+modellek).
  A NOTICE tartalmazza a TinyASR, a Silero VAD (MIT) és a YODAS v3
  (CC BY 3.0) attribúcióját.

## Miért nem az alternatívák

- Electron (OpenWhispr): a lábnyom ellentmond a könnyű célkitűzésnek.
- Külön natív alkalmazások platformonként: öt kódbázis, nincs közös mag.
- Whisper.cpp: modellméretek (≥148 MB) és gyengébb perzsa történet egy
  dedikált 34 MiB-os fa csomaghoz képest; az ASR-absztrakció mögött
  lehetséges marad.

## Platformőszinteségi szabályok

- A „támogatott” azt jelenti: valódi belépési pont + tesztelt integráció,
  felcímkézve: lefordítva / egységtesztelt / integrációsan tesztelt /
  emulátor / fizikai eszköz.
- iOS IPA csak aláíró hitelesítő adatokkal; egyébként szimulátor/aláíratlan
  archívum, így felcímkézve.
- A Wayland beillesztési és gyorsbillentyű-korlátai dokumentáltak, nem
  elrejtettek.

## Építési sorrend

1. A TinyASR validálása: fordítás Linux x86_64-en, fa+en minták átírása,
   RAM/késleltetés/RTF mérése.
2. Rust-mag + modellkezelő + CLI diktálási bizonyíték.
3. Tauri asztali (először Linux: az Arch a karbantartó rendszere).
4. Android-alkalmazás + IME.
5. iOS-alkalmazás + billentyűzetbővítmény.
6. CI-mátrix, csomagolás, kiadásautomatizálás, fa/en dokumentáció végig.

_Ez egy kezdeti/gépi fordítás; a javítására tett hozzájárulásokat szívesen fogadjuk._
