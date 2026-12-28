# Arhitektūra (lēmuma ieraksts, 2026-12-28)

## Lēmums

- **Kopīgais Rust kodols** (`crates/`): ASR abstrakcija virs TinyASR,
  modeļu pārvaldnieks, audio konveijers (pārēķināšana/mono/gredzena
  buferis), VAD/izteikuma beigas, teksta pēcapstrāde (vārdnīca, fa/en
  interpunkcijas atstarpes), krātuve (iestatījumi/vēsture, tikai
  vietēji), platformu iezīmes (traits).
- **Darbvirsmas + mobilais apvalks: Tauri 2** ar vienu React +
  TypeScript saskarni (fa/en, RTL). Tauri nodrošina mazus
  instalētājus (sistēmas WebView), sistēmas tekni, globālā
  īsinājumtaustiņa, automātiskās palaišanas un starpliktuves
  spraudņus darbvirsmā, kā arī Android/iOS mērķus no vienas un tās
  pašas koda bāzes.
- **Vietējie tilti tur, kur Tauri nevar aiziet**:
  - Android: Kotlin `InputMethodService` tastatūra + priekšplāna
    pakalpojums, kas izsauc Rust kodolu caur JNI/UniFFI stila
    saistījumiem.
  - iOS: Swift ietverošā lietotne ieraksta (mikrofons), tastatūras
    paplašinājums tikai ievieto tekstu, kas kopīgots caur App Group.
    Netiek mēģināts apiet dokumentēto mikrofona piekļuves trūkumu
    tastatūras paplašinājumos.
  - Linux Wayland: lietotnes nevar reģistrēt globālos
    īsinājumtaustiņus; lietotne nodrošina CLI tālvadību (`--toggle`,
    `--cancel`, Handy stilā), lai lietotāji tai piesaistītu
    kompozitora īsinājumtaustiņu (Hyprland/KDE/GNOME). X11 izmanto
    globālā īsinājumtaustiņa spraudni. Teksta ievietošana:
    starpliktuve + sintētiska ielīmēšana, kur atļauts, tikai
    starpliktuves rezerves variants, vienmēr dokumentēts katrai
    sesijai.
- **Modeļu pārvaldnieks**: versijots manifests (`models/manifest.json`)
  ar piespraustu Hugging Face revīziju, katras pakotnes izmēru un
  SHA-256, atsācamu lejupielādi, atomisku instalēšanu (lejupielāde →
  pārbaude → pārdēvēšana), atcelšanu, manuālu/bezsaistes instalēšanu.
  Noklusējuma pakotne: `en-fa`. Tikai `.tzf.gz` izpildlaika pakotnes,
  nekad float32 kontrolpunkti.
- **Licence**: GPL-3.0-or-later visam produktam (TinyASR kods+modeļi).
  NOTICE satur TinyASR, Silero VAD (MIT) un YODAS v3 (CC BY 3.0)
  atribūciju.

## Kāpēc ne alternatīvas

- Electron (OpenWhispr): nospiedums ir pretrunā ar viegluma mērķi.
- Atsevišķas vietējās lietotnes katrai platformai: piecas koda bāzes,
  nav kopīgā kodola.
- Whisper.cpp: modeļu izmēri (≥148 MB) un vājāks persiešu valodas
  stāsts nekā īpašai 34 MiB fa pakotnei; saglabāts kā iespējams aiz
  ASR abstrakcijas.

## Platformu godīguma noteikumi

- “Atbalstīts” nozīmē: īsts ieejas punkts + pārbaudīta integrācija,
  apzīmēta kā kompilēts / vienību testos pārbaudīts / integrācijas
  testos pārbaudīts / emulators / fiziska ierīce.
- iOS IPA tikai ar parakstīšanas akreditācijas datiem; citādi
  simulatora/neparakstīts arhīvs, tā arī apzīmēts.
- Wayland ievietošanas un īsinājumtaustiņu ierobežojumi ir
  dokumentēti, nevis slēpti.

## Būvēšanas secība

1. Validēt TinyASR: būvēt Linux x86_64 vidē, transkribēt fa+en
   paraugus, izmērīt RAM/latenci/RTF.
2. Rust kodols + modeļu pārvaldnieks + CLI diktēšanas pierādījums.
3. Tauri darbvirsma (vispirms Linux: Arch ir uzturētāja sistēma).
4. Android lietotne + IME.
5. iOS lietotne + tastatūras paplašinājums.
6. CI matrica, iepakošana, izlaidumu automatizācija, fa/en
   dokumentācija viscaur.

_Šis ir sākotnējs mašīntulkojums, un tā uzlabojumi ir ļoti gaidīti._
