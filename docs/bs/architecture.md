# Arhitektura (zapis odluke, 2026-12-28)

## Odluka

- **Dijeljeno Rust jezgro** (`crates/`): ASR apstrakcija nad TinyASR-om, upravitelj
  modela, cjevovod zvuka (ponovno uzorkovanje/mono/prstenasti međuspremnik), VAD/kraj izgovora,
  naknadna obrada teksta (rječnik, fa/en razmaci oko interpunkcije), pohrana
  (postavke/historija, samo lokalno), traitovi platforme.
- **Desktop + mobilna ljuska: Tauri 2** s jednim React + TypeScript korisničkim interfejsom
  (fa/en, RTL). Tauri daje male instalatore (sistemski WebView), sistemsku traku,
  globalne prečice, automatsko pokretanje i dodatke za međuspremnik na desktopu, te
  Android/iOS ciljeve iz iste kodne baze.
- **Izvorni (native) mostovi tamo gdje Tauri ne može**:
  - Android: Kotlin `InputMethodService` tastatura + servis u prvom planu,
    koji poziva Rust jezgro putem povezivanja u stilu JNI/UniFFI.
  - iOS: Swift matična aplikacija snima (mikrofon), proširenje tastature samo
    umeće tekst dijeljen putem App Group. Bez pokušaja zaobilaženja
    dokumentiranog nedostatka pristupa mikrofonu u proširenjima tastature.
  - Linux Wayland: aplikacije ne mogu registrirati globalne prečice; aplikacija
    izlaže CLI daljinsko upravljanje (`--toggle`, `--cancel`, u stilu Handyja) tako da
    korisnici povežu prečicu kompozitora (Hyprland/KDE/GNOME) s njim. X11 koristi
    dodatak za globalne prečice. Umetanje teksta: međuspremnik + sintetičko lijepljenje
    gdje je dopušteno, rezervno rješenje samo s međuspremnikom, uvijek dokumentirano po sesiji.
- **Upravitelj modela**: manifest s verzijama (`models/manifest.json`) s fiksiranom
  revizijom Hugging Facea, veličinom i SHA-256 po paketu, preuzimanjem koje se može nastaviti,
  atomskom instalacijom (preuzmi → provjeri → preimenuj), otkazivanjem, ručnom/offline
  instalacijom. Zadani paket: `en-fa`. Samo runtime paketi `.tzf.gz`, nikada
  float32 kontrolne tačke.
- **Licenca**: GPL-3.0-or-later za cijeli proizvod (kod+modeli TinyASR-a).
  NOTICE sadrži navođenje zasluga za TinyASR, Silero VAD (MIT) i YODAS v3 (CC BY 3.0).

## Zašto ne alternative

- Electron (OpenWhispr): otisak protivrječi cilju lakoće.
- Odvojene izvorne aplikacije po platformi: pet kodnih baza, bez dijeljenog jezgra.
- Whisper.cpp: veličine modela (≥148 MB) i slabija priča za perzijski od
  namjenskog fa paketa od 34 MiB; ostaje moguć iza ASR apstrakcije.

## Pravila poštenja o platformama

- „Podržano“ znači: prava ulazna tačka + testirana integracija, označeno kao
  kompilirano / jedinično testirano / integraciono testirano / emulator / fizički uređaj.
- iOS IPA samo s vjerodajnicama za potpisivanje; inače arhiva za simulator/nepotpisana,
  označena kao takva.
- Ograničenja umetanja i prečica na Waylandu dokumentirana su, a ne skrivena.

## Redoslijed izgradnje

1. Validirati TinyASR: izgraditi na Linuxu x86_64, transkribirati fa+en uzorke,
   izmjeriti RAM/latenciju/RTF.
2. Rust jezgro + upravitelj modela + CLI dokaz diktiranja.
3. Tauri desktop (prvo Linux: Arch je sistem održavatelja).
4. Android aplikacija + IME.
5. iOS aplikacija + proširenje tastature.
6. CI matrica, pakiranje, automatizacija izdanja, dokumentacija fa/en sve vrijeme.

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._
