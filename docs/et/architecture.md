# Arhitektuur (otsuse protokoll, 2026-12-28)

## Otsus

- **Jagatud Rusti tuum** (`crates/`): ASR-abstraktsioon TinyASR-i kohal,
  mudelihaldur, heli torujuhe (ümberdiskreetimine/mono/ringpuhver),
  VAD/kõne lõpu tuvastamine, teksti järel töötlemine (sõnastik, fa/en
  kirjavahemärkide tühikud), salvestus (sätted/ajalugu, ainult kohalik),
  platvormitunnused.
- **Töölaua + mobiili kest: Tauri 2** ühe React + TypeScripti
  kasutajaliidesega (fa/en, RTL). Tauri annab väikesed paigaldajad (süsteemi
  WebView), süsteemisalve, globaalse kiirklahvi, automaatse käivituse ja
  lõikelaua pistikprogrammid töölaual ning Androidi/iOSi sihtmärgid samast
  koodibaasist.
- **Natiivsed sillad seal, kuhu Tauri ei ulatu**:
  - Android: Kotlin `InputMethodService` klaviatuur + esiplaani teenus,
    mis kutsub Rusti tuuma JNI/UniFFI-stiilis sidumiste kaudu.
  - iOS: Swift sisaldav rakendus salvestab (mikrofon), klaviatuurilaiendus
    sisestab ainult App Groupi kaudu jagatud teksti. Ei mingit katset mööduda
    dokumenteeritud mikrofonijuurdepääsu puudumisest klaviatuurilaiendustes.
  - Linux Wayland: rakendused ei saa globaalseid kiirklahve registreerida;
    rakendus pakub CLI kaugjuhtimist (`--toggle`, `--cancel`, Handy stiilis),
    et kasutajad saaksid sellega siduda kompositori kiirklahvi
    (Hyprland/KDE/GNOME). X11 kasutab globaalse kiirklahvi pistikprogrammi.
    Teksti sisestamine: lõikelaud + sünteetiline kleepimine, kus lubatud,
    ainult lõikelaua varuvariant, alati dokumenteeritud seansi kaupa.
- **Mudelihaldur**: versioonitud manifest (`models/manifest.json`)
  kinnitatud Hugging Face'i revisjoni, pakipõhise suuruse ja SHA-256-ga,
  jätkatav allalaadimine, aatomiline paigaldus (allalaadimine → kontroll →
  ümbernimetamine), tühistamine, käsitsi/võrguühenduseta paigaldus.
  Vaikepakett: `en-fa`. Ainult `.tzf.gz` käitusaja pakid, mitte kunagi
  float32 kontrollpunktid.
- **Litsents**: GPL-3.0-or-later kogu tootele (TinyASR-i kood+mudelid).
  NOTICE sisaldab TinyASR-i, Silero VAD-i (MIT) ja YODAS v3 (CC BY 3.0)
  viitamist.

## Miks mitte alternatiivid

- Electron (OpenWhispr): jalajälg on vastuolus kerge eesmärgiga.
- Eraldi natiivsed rakendused platvormi kaupa: viis koodibaasi, jagatud
  tuuma pole.
- Whisper.cpp: mudelite suurused (≥148 MB) ja nõrgem pärsia keele lugu kui
  spetsiaalsel 34 MiB fa pakil; jäetud võimalikuks ASR-abstraktsiooni taha.

## Platvormi aususe reeglid

- „Toetatud“ tähendab: tõeline sisenemispunkt + testitud integratsioon,
  märgistatud kui kompileeritud / ühiktestitud / integratsioonitestitud /
  emulaator / füüsiline seade.
- iOS IPA ainult allkirjastamise mandaatidega; muidu simulaatori/allkirjastamata
  arhiiv, sellisena märgistatud.
- Waylandi sisestamise ja kiirklahvi piirangud on dokumenteeritud, mitte
  varjatud.

## Ehitamise järjekord

1. Valideerige TinyASR: ehitage Linux x86_64-l, transkribeerige fa+en
   näidised, mõõtke RAM-i/latentsust/RTF-i.
2. Rusti tuum + mudelihaldur + CLI dikteerimise tõestus.
3. Tauri töölaud (esmalt Linux: Arch on hooldaja süsteem).
4. Androidi rakendus + IME.
5. iOSi rakendus + klaviatuurilaiendus.
6. CI maatriks, pakendamine, väljalaske automatiseerimine, dokumendid
   fa/en kogu aeg.

_See on esialgne/masintõlge ja selle parandamine on teretulnud._
