# Raporti inxhinierik — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Gjendja e ndershme e AvaType 0.2.0 (ende i papublikuar). Etiketat e
dëshmive: i përpiluar / njësie / integrimi / emulator / fizik.

## Të zbatuara

- **Kërkimi** i Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  dhe TinyASR me licenca ([research.md](research.md)). Emri u ndryshua
  nga VoxType (përplasej me ≥3 projekte) në AvaType.
- **Bërthama Rust** (`avatype-core`): manifest modelesh i fiksuar,
  shkarkime modelesh atomike, me mundësi rifillimi dhe të verifikuara
  me SHA-256 (+ instalim manual jashtë linje, trajtim proxy/NO_PROXY),
  ndihmës të tubacionit të audios, normalizim teksti fa/en, fjalor i
  personalizuar me anësi njohjeje, cilësime/histori lokale, trait-i
  `AsrEngine` + zbatimi TinyASR me seanca transmetimi dhe zbulim gjuhe.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binari 4.1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): kapje mikrofoni
  (cpal), diktim në transmetim me rezultate të pjesshme të
  drejtpërdrejta, ID automatike e gjuhës, futje teksti me alternativë
  clipboard, tray, shkurtore globale Alt+Space, kontroll në distancë
  me instance të vetme `--toggle`/`--cancel` për Wayland, histori.
- **Android** (Kotlin): aplikacion me shkarkim modeli dhe diktim,
  tastierë zanore IME e vërtetë që vendos tekst në çdo fushë, mbi
  JNI FFI.
- **iOS** (zgjerim SwiftUI + UIKit): aplikacioni përmbajtës regjistron
  dhe transkripton; zgjerimi i tastierës fut tekst përmes App Group
  (zgjerimet nuk kanë qasje në mikrofon — e dokumentuar, jo e
  anashkaluar).
- **FFI** (`avatype-ffi`): C ABI + lidhje JNI mbi bërthamën.
- **CI/CD:** CI (fmt/clippy/teste në Linux/Windows/macOS, ndërtimi i
  frontend-it, vlefshmëria e manifestit), paketa desktop
  (AppImage/DEB/RPM, MSI/NSIS, DMG), celular (APK/AAB përmes
  cargo-ndk, simulator iOS), publikime me etiketë me SHA256SUMS,
  rrjedha pune për cilësinë e kodit dhe sigurinë, dependabot, shabllone
  issue/PR.
- **Dokumentacioni:** README dygjuhësh, kërkimi, arkitektura,
  vlerësimi, platformat, privatësia, zgjidhja e problemeve;
  CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Të testuara vërtet

| Testi | Dëshmia |
|---|---|
| Transkriptimi fa/en i TinyASR, LID, transmetimi, vulat kohore | integrimi, Linux x86_64, të folur sintetik Piper, pa gabim fjale |
| Checksum-et e manifestit të modeleve kundrejt shkarkimeve reale | integrimi |
| Rifillimi i shkarkimit (Range), riprovimi pas leximit të shkurtër, refuzimi i checksum-it, instalimi atomik | njësie (server lokal HTTP) |
| Audio mono/rikampionim/bufer unazor/heshtje, fjalori/hapësirat/RTL e tekstit, vajtje-ardhje e ruajtjes | njësie (8 teste bërthame) |
| Bashkësia e testeve të rrjedhës së sipërme të TinyASR | njësie (32 teste) |
| CLI nga fillimi në fund: instalim → doctor → transkriptim fa/en auto | integrimi, Linux |
| Ndërtimi i frontend-it për desktop (tsc + vite) | i përpiluar |
| Guaska Rust për desktop `cargo check` + binari release (21 MB) | i përpiluar, Linux |
| Crate FFI me veçorinë JNI | i përpiluar, Linux |
| Vlefshmëria e YAML të rrjedhave të punës | e analizuar (parsed) |

## Performanca e matur (kjo makinë: VM Linux x86_64, 4 vCPU)

- fa 8.19 s: kalimi i skedarit 318 ms (RTF 0.039); CLI nga fillimi në
  fund 0.78–1.17 s kohë muri, përfshirë nisjen e procesit + ngarkimin
  e modelit; RSS maksimale 96 MB.
- en 6.80 s: kalimi i skedarit 383 ms (RTF 0.056); CLI 0.63–0.67 s;
  RSS ~91 MB.
- RTF e transmetimit në shpërthim 0.30–0.39 me 20–23 rezultate të
  pjesshme për klip.
- LID ~105–114 ms, p ≈ 0.95 në të dy gjuhët.
- Shkarkimi i paketës së modelit 36.6 MB; i instaluar 41 MB; ngarkimi
  0.3–0.9 s.
- Përsëriteni me `benchmarks/run.sh`.

Paralajmërim: të folur sintetik i pastër TTS. Saktësia me mikrofon
real, mjediset me zhurmë, regjistrimet e gjata dhe termikat e
telefonit janë të pamatura.

## Ende të paverifikuara / të paplota

- **Dërgimi në GitHub:** repo-ja `4rsh14/avatype` ekziston, por
  lidhësi Muse i GitHub aktualisht ka qasje vetëm për lexim (403 në
  shkrim); asgjë nuk është dërguar ende, kështu që CI nuk ka ekzekutuar
  kurrë. Dërgimi i parë do të jetë porta reale e përpilimit për
  Windows/macOS/Android/iOS.
- **Android:** nuk është përpiluar lokalisht (pa SDK/NDK në mjedisin e
  zhvillimit); Kotlin + Gradle + JNI janë shkruar kundrejt API-ve të
  dokumentuara. Testimi në emulator dhe fizik (Galaxy A52s) në pritje.
- **iOS:** nuk është përpiluar lokalisht (pa Xcode); ndërtimi i
  panënshkruar për simulator është në CI. IPA e nënshkruar kërkon
  sekretet e nënshkrimit.
- **Përdorimi real në desktop:** kapja e mikrofonit, shkurtorja
  globale dhe futja e tekstit kanë nevojë për testim fizik në
  Arch/Wayland, Windows dhe macOS. Dritarja mbivendosëse (overlay) dhe
  cilësimet për çdo aplikacion nuk janë ndërtuar ende; UI e
  cilësimeve është minimale (gjuha + historia).
- **Shkarkimi i modelit mbi HTTPS reale** nuk u ushtrua nga sandbox-i i
  zhvillimit (proxy-ja e daljes e refuzon klientin HTTP); e njëjta
  rrugë kodi mbulohet nga testet e rifillimit me server lokal dhe
  instalimet me skedarë të parapërgatitur.
- **Fiksimi i rishikimit HF:** manifesti fikson checksum-et dhe
  rishikimin `main`; fiksojeni në një SHA commit-i para publikimit të
  parë.
- Marka është një ikonë placeholder e gjeneruar; ende pa pamje ekrani.
- Pa publikim në dyqane (Play/App Store) — sipas projektimit, ka
  nevojë për autorizim të shprehur dhe kredenciale.

## Detyrimet e licencimit

- I gjithë produkti GPL-3.0-or-later (kodi + modelet e TinyASR e
  kërkojnë).
- Kodi burimor i përfshirë i TinyASR është i pandryshuar përveç
  fushave të paketimit; `crates/tinyasr/VENDORED.md` regjistron
  commit-in e fiksuar. `tinyasr` 0.1.0 në crates.io është API v9,
  prandaj përfshirja e API v10.
- NOTICE mban atribuimin për Silero VAD (MIT) dhe YODAS v3 (CC BY 3.0).
  Licencat e varësive kontrollohen në rrjedhën e punës së sigurisë;
  dalja e `cargo license` duhet shqyrtuar për çdo publikim.

_Ky është një përkthim fillestar/makinor; përmirësimet e tij janë të mirëpritura._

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
