# Inženierijas ziņojums — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Godīgais AvaType 0.2.0 stāvoklis (vēl nav izlaista). Pierādījumu
apzīmējumi: kompilēts / vienību / integrācijas / emulators / fizisks.

## Ieviests

- **Pētījums** par Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  un TinyASR ar licencēm (`docs/en/research.md`). Nosaukums mainīts no
  VoxType (sadūrās ar ≥3 projektiem) uz AvaType.
- **Rust kodols** (`avatype-core`): piesprausts modeļu manifests,
  atsākamas, ar SHA-256 pārbaudītas atomiskas modeļu lejupielādes
  (+ manuāla bezsaistes instalēšana, proxy/NO_PROXY apstrāde), audio
  konveijera palīgi, fa/en teksta normalizēšana, pielāgota vārdnīca ar
  atpazīšanas novirzi, vietējie iestatījumi/vēsture, `AsrEngine`
  iezīme (trait) + TinyASR implementācija ar straumēšanas sesijām un
  valodas noteikšanu.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB binārais fails.
- **Darbvirsma** (Tauri 2 + React/TS, fa RTL + en): mikrofona
  uztveršana (cpal), straumēta diktēšana ar daļējiem rezultātiem
  reāllaikā, automātiska valodas ID, ievietošana ar starpliktuves
  rezerves variantu, sistēmas tekne, Alt+Space globālais
  īsinājumtaustiņš, `--toggle`/`--cancel` vienas instances tālvadība
  Wayland videi, vēsture.
- **Android** (Kotlin): lietotne ar modeļa lejupielādi un diktēšanu,
  īsta IME balss tastatūra, kas ievada tekstu jebkurā laukā, caur JNI
  FFI.
- **iOS** (SwiftUI + UIKit paplašinājums): ietverošā lietotne ieraksta
  un transkribē; tastatūras paplašinājums ievieto caur App Group
  (paplašinājumiem nav piekļuves mikrofonam — dokumentēts, nevis
  apiets).
- **FFI** (`avatype-ffi`): C ABI + JNI saistījumi virs kodola.
- **CI/CD:** CI (fmt/clippy/testi Linux/Windows/macOS vidē,
  priekšgala būvējums, manifesta validācija), darbvirsmas pakotnes
  (AppImage/DEB/RPM, MSI/NSIS, DMG), mobilais (APK/AAB caur cargo-ndk,
  iOS simulators), atzīmēti izlaidumi ar SHA256SUMS, koda kvalitātes
  un drošības darbplūsmas, dependabot, issue/PR veidnes.
- **Dokumentācija:** divvalodu README, pētījums, arhitektūra,
  validācija, platformas, privātums, problēmu novēršana;
  CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Patiešām pārbaudīts

| Tests | Pierādījums |
|---|---|
| TinyASR fa/en transkripcija, LID, straumēšana, laika zīmogi | integrācijas, Linux x86_64, sintētiska Piper runa, vārds vārdā pareizi |
| Modeļu manifesta kontrolsummas pret īstām lejupielādēm | integrācijas |
| Lejupielādes atsākšana (Range), īsas nolasīšanas atkārtošana, kontrolsummas noraidīšana, atomiska instalēšana | vienību (vietējais HTTP serveris) |
| Audio mono/pārēķināšana/gredzena buferis/klusums, teksta vārdnīca/atstarpes/RTL, krātuves apļveida pārbaude | vienību (8 kodola testi) |
| TinyASR augšupējais testu komplekts | vienību (32 testi) |
| CLI no gala līdz galam: instalēšana → doctor → fa/en auto transkribēšana | integrācijas, Linux |
| Darbvirsmas priekšgala būvējums (tsc + vite) | kompilēts |
| Darbvirsmas Rust apvalks `cargo check` + izlaiduma binārais fails (21 MB) | kompilēts, Linux |
| FFI crate ar JNI funkciju | kompilēts, Linux |
| Darbplūsmu YAML derīgums | parsēts |

## Izmērītā veiktspēja (šis dators: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: faila kārta 318 ms (RTF 0.039); CLI no gala līdz galam
  0.78–1.17 s sienas laiks, ieskaitot procesa palaišanu + modeļa
  ielādi; maksimālā RSS 96 MB.
- en 6.80 s: faila kārta 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS
  ~91 MB.
- Straumēšanas straujās padeves RTF 0.30–0.39 ar 20–23 daļējiem
  rezultātiem katrā klipā.
- LID ~105–114 ms, p ≈ 0.95 abās valodās.
- Modeļa pakotnes lejupielāde 36.6 MB; instalēta 41 MB; ielāde
  0.3–0.9 s.
- Atkārtojiet ar `benchmarks/run.sh`.

Brīdinājums: sintētiska tīra TTS runa. Precizitāte ar īstu mikrofonu,
trokšņainas vides, gari ieraksti un tālruņu termiskā uzvedība nav
izmērīti.

## Vēl nav verificēts / nepabeigts

- **GitHub augšupielāde:** krātuve `4rsh14/avatype` pastāv, bet Muse
  GitHub savienotājam pašlaik ir tikai lasīšanas piekļuve (403
  rakstot); nekas vēl nav augšupielādēts, tāpēc CI nekad nav
  darbojies. Pirmā augšupielāde būs īstie kompilācijas vārti
  Windows/macOS/Android/iOS platformām.
- **Android:** nav kompilēts vietēji (izstrādes vidē nav SDK/NDK);
  Kotlin + Gradle + JNI ir rakstīti pret dokumentētajiem API.
  Emulatora un fiziskā (Galaxy A52s) pārbaude gaida.
- **iOS:** nav kompilēts vietēji (nav Xcode); neparakstīts simulatora
  būvējums ir CI. Parakstītam IPA nepieciešami parakstīšanas
  noslēpumi.
- **Darbvirsmas īsta lietošana:** mikrofona uztveršanai, globālajam
  īsinājumtaustiņam un teksta ievietošanai nepieciešama fiziska
  pārbaude Arch/Wayland, Windows un macOS vidē. Pārklājuma logs un
  iestatījumi katrai lietotnei vēl nav uzbūvēti; iestatījumu
  saskarne ir minimāla (valoda + vēsture).
- **Modeļa lejupielāde caur īstu HTTPS** netika izmēģināta no
  izstrādes smilškastes (izejas starpniekserveris noraida HTTP
  klientu); to pašu koda ceļu aptver vietējā servera atsākšanas testi
  un iepriekš ieliktu failu instalācijas.
- **HF revīzijas piespraušana:** manifests piesprauž kontrolsummas un
  `main` revīziju; pirms pirmā izlaiduma piespraudiet pie komita SHA.
- Zīmols ir ģenerēta viettura ikona; ekrānuzņēmumu vēl nav.
- Bez veikalu publicēšanas (Play/App Store) — pēc dizaina, nepieciešama
  skaidra atļauja un akreditācijas dati.

## Licencēšanas saistības

- Viss produkts GPL-3.0-or-later (TinyASR kods + modeļi to prasa).
- Iekļautais TinyASR pirmkods ir nemainīts, izņemot iepakošanas
  laukus; `crates/tinyasr/VENDORED.md` reģistrē piesprausto komitu.
  Crates.io `tinyasr` 0.1.0 ir API v9, tāpēc tiek iekļauts API v10.
- NOTICE satur Silero VAD (MIT) un YODAS v3 (CC BY 3.0) atribūciju.
  Atkarību licences tiek pārbaudītas drošības darbplūsmā; `cargo license`
  izvade jāpārskata katrā izlaidumā.

_Šis ir sākotnējs mašīntulkojums, un tā uzlabojumi ir ļoti gaidīti._

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
