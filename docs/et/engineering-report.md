# Inseneriaruanne — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 (avaldamata) aus olek. Tõendite märgised:
kompileeritud / ühik / integratsioon / emulaator / füüsiline.

## Rakendatud

- **Uuring** projektide Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  ja TinyASR kohta koos litsentsidega (`docs/en/research.md`). Nimi muudeti
  VoxType'ist (põrkus ≥3 projektiga) AvaType'iks.
- **Rusti tuum** (`avatype-core`): kinnitatud mudeli manifest, jätkatavad
  SHA-256-ga kontrollitud aatomilised mudeli allalaadimised (+ käsitsi
  võrguühenduseta paigaldus, puhverserveri/NO_PROXY käsitlemine), heli
  torujuhe abivahendid, fa/en teksti normaliseerimine, kohandatud sõnastik
  tuvastuse kallutamisega, kohalikud sätted/ajalugu, `AsrEngine` tunnus +
  TinyASR-i rakendus voogedastusseansside ja keele tuvastamisega.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB binaarfail.
- **Töölaud** (Tauri 2 + React/TS, fa RTL + en): mikrofoni hõive (cpal),
  voogedastusega dikteerimine reaalajas osadega, automaatne keele tuvastus,
  sisestamine lõikelaua varuvariandiga, süsteemisalv, Alt+Space globaalne
  kiirklahv, `--toggle`/`--cancel` üksiku eksemplari kaugjuhtimine Waylandi
  jaoks, ajalugu.
- **Android** (Kotlin): rakendus mudeli allalaadimise ja dikteerimisega,
  tõeline IME hääleklaviatuur, mis kinnitab teksti igasse väljale, JNI FFI kaudu.
- **iOS** (SwiftUI + UIKit laiendus): sisaldav rakendus salvestab ja
  transkribeerib; klaviatuurilaiendus sisestab App Groupi kaudu (laiendustel
  pole juurdepääsu mikrofonile — dokumenteeritud, mitte möödutud).
- **FFI** (`avatype-ffi`): C ABI + JNI sidumised tuuma kohal.
- **CI/CD:** CI (fmt/clippy/testid Linuxil/Windowsil/macOSil, esiosa ehitus,
  manifesti valideerimine), töölaua paketid (AppImage/DEB/RPM, MSI/NSIS, DMG),
  mobiil (APK/AAB cargo-ndk kaudu, iOS simulaator), sildistatud väljalasked
  SHA256SUMS-iga, koodikvaliteedi ja turvalisuse töövood, dependabot,
  issue/PR mallid.
- **Dokumendid:** kakskeelne README, uuring, arhitektuur, valideerimine,
  platvormid, privaatsus, veaotsing; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Tegelikult testitud

| Test | Tõend |
|---|---|
| TinyASR-i fa/en transkriptsioon, LID, voogedastus, ajatemplid | integratsioon, Linux x86_64, sünteetiline Piperi kõne, sõnatäpne |
| Mudeli manifesti kontrollsummad tegelike allalaadimiste vastu | integratsioon |
| Allalaadimise jätkamine (Range), lühikese lugemise kordus, kontrollsumma tagasilükkamine, aatomiline paigaldus | ühik (kohalik HTTP-server) |
| Heli mono/ümberdiskreetimine/ringpuhver/vaikus, teksti sõnastik/tühikud/RTL, salvestuse edasi-tagasi | ühik (8 tuuma testi) |
| TinyASR-i ülesvoolu testikomplekt | ühik (32 testi) |
| CLI otsast lõpuni: paigaldus → doctor → transkribeeri fa/en auto | integratsioon, Linux |
| Töölaua esiosa ehitus (tsc + vite) | kompileeritud |
| Töölaua Rusti kesta `cargo check` + väljalaske binaarfail (21 MB) | kompileeritud, Linux |
| FFI crate JNI funktsiooniga | kompileeritud, Linux |
| Töövoo YAML-i kehtivus | parsitud |

## Mõõdetud jõudlus (see masin: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: failikäik 318 ms (RTF 0.039); CLI otsast lõpuni 0.78–1.17 s
  seinaaega, sealhulgas protsessi käivitamine + mudeli laadimine; max RSS 96 MB.
- en 6.80 s: failikäik 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Voogedastuse puhangu RTF 0.30–0.39 koos 20–23 osaga klipi kohta.
- LID ~105–114 ms, p ≈ 0.95 mõlemas keeles.
- Mudelipaki allalaadimine 36.6 MB; paigaldatuna 41 MB; laadimine 0.3–0.9 s.
- Korrake käsuga `benchmarks/run.sh`.

Hoiatus: sünteetiline puhas TTS-kõne. Tegelikku mikrofoni täpsus, mürarikkad
keskkonnad, pikad salvestised ja telefoni termika on mõõtmata.

## Veel kontrollimata / mittetäielik

- **GitHubi push:** repositoorium `4rsh14/avatype` on olemas, kuid Muse'i
  GitHubi ühendusel on praegu ainult lugemisjuurdepääs (403 kirjutamisel);
  midagi pole veel pushitud, seega CI pole kunagi töötanud. Esimene push on
  tõeline kompileerimisvärav Windowsi/macOSi/Androidi/iOSi jaoks.
- **Android:** pole kohalikult kompileeritud (arenduskeskkonnas pole SDK/NDK-d);
  Kotlin + Gradle + JNI on kirjutatud dokumenteeritud API-de vastu. Emulaatori
  ja füüsilise (Galaxy A52s) testimine on ootel.
- **iOS:** pole kohalikult kompileeritud (Xcode'i pole); allkirjastamata
  simulaatori ehitus on CI-s. Allkirjastatud IPA nõuab allkirjastamissaladusi.
- **Töölaua tegelik kasutamine:** mikrofoni hõive, globaalne kiirklahv ja
  teksti sisestamine vajavad füüsilist testimist Arch/Waylandil, Windowsil ja
  macOSil. Ülekateaken ja rakendusepõhised sätted pole veel ehitatud; sätete
  kasutajaliides on minimaalne (keel + ajalugu).
- **Mudeli allalaadimine tegeliku HTTPS-i kaudu** ei olnud arenduse liivakastist
  kasutatud (väljumise puhverserver lükkab HTTP-kliendi tagasi); sama
  kooditeed katavad kohaliku serveri jätkamistestid ja eelpaigutatud failide
  paigaldused.
- **HF-i revisjoni kinnitamine:** manifest kinnitab kontrollsummad ja `main`
  revisjoni; kinnitage enne esimest väljalaset commit'i SHA külge.
- Bränding on genereeritud kohatäiteikoon; ekraanipilte veel pole.
- Poe avaldamist (Play/App Store) pole — disaini järgi, vajab selgesõnalist
  luba ja mandaate.

## Litsentsikohustused

- Kogu toode GPL-3.0-or-later (TinyASR-i kood + mudelid nõuavad seda).
- Kaasa pandud TinyASR-i lähtekood on muutmata, välja arvatud pakendamisväljad;
  `crates/tinyasr/VENDORED.md` protokollib kinnitatud commit'i. Crates.io
  `tinyasr` 0.1.0 on API v9, seega kaasa pandud API v10.
- NOTICE sisaldab Silero VAD-i (MIT) ja YODAS v3 (CC BY 3.0) viitamist.
  Sõltuvuste litsentse kontrollitakse turvalisuse töövoos; `cargo license`
  väljund tuleks iga väljalaske korral üle vaadata.

_See on esialgne/masintõlge ja selle parandamine on teretulnud._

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
