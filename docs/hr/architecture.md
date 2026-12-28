# Arhitektura (zapis o odluci, 2026-12-28)

## Odluka

- **Zajednička jezgra u Rustu** (`crates/`): apstrakcija ASR-a nad
  TinyASR-om, upravitelj modela, zvučni cjevovod
  (ponovno uzorkovanje/mono/kružni međuspremnik),
  VAD/kraj iskaza, naknadna obrada teksta (rječnik, razmaci oko
  interpunkcije fa/en), pohrana (postavke/povijest, samo lokalno),
  svojstva platforme.
- **Ljuska za stolna i mobilna računala: Tauri 2** s jednim
  korisničkim sučeljem u Reactu + TypeScriptu (fa/en, RTL). Tauri daje
  male instalacijske programe (sistemski WebView), sistemsku traku,
  dodatke za globalne prečace, automatsko pokretanje i međuspremnik
  na stolnim računalima te ciljeve Android/iOS iz iste baze koda.
- **Izvorni mostovi gdje Tauri ne može doprijeti**:
  - Android: Kotlin tipkovnica `InputMethodService` + usluga u prvom
    planu, koja poziva jezgru u Rustu putem povezivanja u stilu
    JNI/UniFFI.
  - iOS: Swift aplikacija koja sadrži proširenje snima (mikrofon),
    proširenje tipkovnice samo umeće tekst dijeljen putem App Group.
    Bez pokušaja zaobilaženja dokumentiranog nedostatka pristupa
    mikrofonu u proširenjima tipkovnice.
  - Linux Wayland: aplikacije ne mogu registrirati globalne prečace;
    aplikacija izlaže daljinsko upravljanje CLI-jem (`--toggle`,
    `--cancel`, u stilu Handyja) kako bi korisnici s njim povezali
    prečac kompozitora (Hyprland/KDE/GNOME). X11 koristi dodatak za
    globalne prečace. Umetanje teksta: međuspremnik + sintetičko
    lijepljenje gdje je dopušteno, pričuvno rješenje samo s
    međuspremnikom, uvijek dokumentirano po sesiji.
- **Upravitelj modela**: manifest s verzijama (`models/manifest.json`)
  s pričvršćenom revizijom Hugging Facea, veličinom i SHA-256 po
  paketu, preuzimanje s mogućnošću nastavka, atomska instalacija
  (preuzmi → provjeri → preimenuj), otkazivanje, ručna/izvanmrežna
  instalacija. Zadani paket: `en-fa`. Samo paketi za izvođenje
  `.tzf.gz`, nikada float32 kontrolne točke.
- **Licenca**: GPL-3.0-or-later za cijeli proizvod (kôd+modeli
  TinyASR-a). NOTICE sadrži navođenje izvora za TinyASR, Silero VAD
  (MIT) i YODAS v3 (CC BY 3.0).

## Zašto ne alternative

- Electron (OpenWhispr): otisak proturječi cilju lakoće.
- Odvojene izvorne aplikacije po platformi: pet baza koda, bez
  zajedničke jezgre.
- Whisper.cpp: veličine modela (≥148 MB) i slabija perzijska priča od
  namjenskog fa paketa od 34 MiB; ostaje moguć iza apstrakcije ASR-a.

## Pravila poštenja o platformama

- „Podržano" znači: prava ulazna točka + testirana integracija,
  označeno kao kompilirano / jedinično testirano / integracijski
  testirano / emulator / fizički uređaj.
- IPA za iOS samo s vjerodajnicama za potpisivanje; inače
  simulator/nepotpisana arhiva, označeno kao takvo.
- Ograničenja umetanja i prečaca na Waylandu dokumentiraju se, ne
  skrivaju.

## Redoslijed gradnje

1. Validirati TinyASR: graditi na Linuxu x86_64, transkribirati
   uzorke fa+en, izmjeriti RAM/latenciju/RTF.
2. Jezgra u Rustu + upravitelj modela + dokaz diktiranja CLI-jem.
3. Tauri za stolna računala (najprije Linux: Arch je sustav
   održavatelja).
4. Aplikacija za Android + IME.
5. Aplikacija za iOS + proširenje tipkovnice.
6. CI matrica, pakiranje, automatizacija izdanja, dokumentacija fa/en
   tijekom cijelog rada.

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._
