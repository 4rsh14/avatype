# Ingeniørrapport — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Ærlig tilstand for AvaType 0.2.0 (ikke utgitt ennå). Bevisetiketter:
kompilert / enhet / integrasjon / emulator / fysisk.

## Implementert

- **Forskning** på Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  og TinyASR med lisenser (`research.md`). Navnet ble endret fra
  VoxType (kolliderte med ≥3 prosjekter) til AvaType.
- **Rust-kjerne** (`avatype-core`): festet modellmanifest,
  gjenopptakbare SHA-256-verifiserte atomære modellnedlastinger
  (+ manuell offline-installasjon, håndtering av proxy/NO_PROXY),
  hjelpefunksjoner for lydpipeline, fa/en-tekstnormalisering, tilpasset
  ordbok med gjenkjenningsbias, lokale innstillinger/historikk,
  `AsrEngine`-trait + TinyASR-implementasjon med strømmende økter og
  språkdeteksjon.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binær på 4,1 MB.
- **Skrivebord** (Tauri 2 + React/TS, fa RTL + en): mikrofonfangst
  (cpal), strømmende diktering med delresultater i sanntid, automatisk
  språk-ID, innsetting med utklippstavlereserve, systemkurv, global
  hurtigtast Alt+Space, fjernstyring med én enkelt instans
  `--toggle`/`--cancel` for Wayland, historikk.
- **Android** (Kotlin): app med modellnedlasting og diktering, ekte
  IME-taletastatur som setter inn tekst i ethvert felt, over JNI FFI.
- **iOS** (SwiftUI + UIKit-utvidelse): den inneholdende appen tar opp og
  transkriberer; tastaturutvidelsen setter inn via App Group
  (utvidelser har ingen mikrofongang — dokumentert, ikke omgått).
- **FFI** (`avatype-ffi`): C ABI + JNI-bindinger over kjernen.
- **CI/CD:** CI (fmt/clippy/tester på Linux/Windows/macOS,
  frontendbygg, manifestvalidering), skrivebordspakker
  (AppImage/DEB/RPM, MSI/NSIS, DMG), mobil (APK/AAB via cargo-ndk, iOS
  simulator), taggede utgivelser med SHA256SUMS, arbeidsflyter for
  kodekvalitet og sikkerhet, dependabot, maler for issues/PR.
- **Dokumentasjon:** tospråklig README, forskning, arkitektur,
  validering, plattformer, personvern, feilsøking; CONTRIBUTING,
  SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Faktisk testet

| Test | Bevis |
|---|---|
| TinyASR fa/en-transkripsjon, LID, strømming, tidsstempler | integrasjon, Linux x86_64, syntetisk Piper-tale, ordperfekt |
| Modellmanifestets sjekksummer mot ekte nedlastinger | integrasjon |
| Gjenopptakelse av nedlasting (Range), nytt forsøk ved kort lesing, avvisning ved sjekksum, atomær installasjon | enhet (lokal HTTP-server) |
| Lyd mono/resampling/ringbuffer/stillhet, tekstordbok/mellomrom/RTL, lagringsrundtur | enhet (8 kjernetester) |
| TinyASRs testsett oppstrøms | enhet (32 tester) |
| CLI ende-til-ende: installer → doctor → transkriber fa/en auto | integrasjon, Linux |
| Skrivebordsfrontendbygg (tsc + vite) | kompilert |
| Skrivebordets Rust-skall `cargo check` + utgivelsesbinær (21 MB) | kompilert, Linux |
| FFI-crate med JNI-funksjon | kompilert, Linux |
| Gyldighet for arbeidsflyt-YAML | parset |

## Målt ytelse (denne maskinen: Linux x86_64 VM, 4 vCPU)

- fa 8,19 s: filpassering 318 ms (RTF 0,039); CLI ende-til-ende
  0,78–1,17 s veggklokke inkludert prosessstart + modelllasting;
  maks RSS 96 MB.
- en 6,80 s: filpassering 383 ms (RTF 0,056); CLI 0,63–0,67 s;
  RSS ~91 MB.
- Strømmende burst-RTF 0,30–0,39 med 20–23 delresultater per klipp.
- LID ~105–114 ms, p ≈ 0,95 for begge språk.
- Modellpakkenedlasting 36,6 MB; installert 41 MB; lasting 0,3–0,9 s.
- Gjenta med `benchmarks/run.sh`.

Forbehold: syntetisk ren TTS-tale. Nøyaktighet med ekte mikrofon,
støyende miljøer, lange opptak og telefonvarme er umålt.

## Ennå ikke verifisert / ufullstendig

- **GitHub-push:** repositoriet `4rsh14/avatype` finnes, men Muses
  GitHub-connector har for øyeblikket kun lesetilgang (403 ved
  skriving); ingenting er pushet ennå, så CI har aldri kjørt. Første
  push blir den ekte kompileringsporten for Windows/macOS/Android/iOS.
- **Android:** ikke kompilert lokalt (ingen SDK/NDK i
  utviklingsmiljøet); Kotlin + Gradle + JNI er skrevet mot
  dokumenterte API-er. Testing på emulator og fysisk enhet (Galaxy
  A52s) gjenstår.
- **iOS:** ikke kompilert lokalt (ingen Xcode); usignert simulatorbygg
  finnes i CI. Signert IPA krever signeringshemmeligheter.
- **Ekte skrivebordsbruk:** mikrofonfangst, global hurtigtast og
  tekstinnsetting trenger fysisk testing på Arch/Wayland, Windows og
  macOS. Overleggsvindu og innstillinger per app er ikke bygd ennå;
  innstillingsgrensesnittet er minimalt (språk + historikk).
- **Modellnedlasting over ekte HTTPS** ble ikke utøvd fra
  utviklingssandkassen (utgående proxy avviser HTTP-klienten); samme
  kodevei dekkes av gjenopptakelsestester mot lokal server og
  installasjoner med forberedte filer.
- **Festing av HF-revisjon:** manifestet fester sjekksummer og
  `main`-revisjonen; fest til en commit-SHA før første utgivelse.
- Merkevaren er et generert plassholderikon; ingen skjermbilder ennå.
- Ingen butikkpublisering (Play/App Store) — etter design, krever
  uttrykkelig autorisering og opplysninger.

## Lisensforpliktelser

- Hele produktet GPL-3.0-or-later (TinyASR-kode + modeller krever det).
- Innebygd TinyASR-kildekode er uendret bortsett fra pakkefelt;
  `crates/tinyasr/VENDORED.md` protokollfører den festede commiten.
  Crates.io `tinyasr` 0.1.0 er API v9, derav innebygging av API v10.
- NOTICE inneholder attribusjon for Silero VAD (MIT) og YODAS v3
  (CC BY 3.0). Avhengighetslisenser sjekkes i sikkerhetsarbeidsflyten;
  utdata fra `cargo license` bør gjennomgås per utgivelse.

---
*Dette er en første/maskinell oversettelse; forbedringer er velkomne.*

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
