# Ingenjörsrapport — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Ärligt tillstånd för AvaType 0.2.0 (ännu inte släppt). Bevisetiketter:
kompilerad / enhet / integration / emulator / fysisk.

## Implementerat

- **Forskning** om Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  och TinyASR med licenser (`research.md`). Namnet ändrades från
  VoxType (kolliderade med ≥3 projekt) till AvaType.
- **Rust-kärna** (`avatype-core`): fastnålat modellmanifest,
  återupptagbara SHA-256-verifierade atomära modellnedladdningar
  (+ manuell offline-installation, hantering av proxy/NO_PROXY),
  hjälpfunktioner för ljudpipeline, fa/en-textnormalisering, anpassad
  ordbok med igenkänningsbias, lokala inställningar/historik,
  `AsrEngine`-trait + TinyASR-implementation med strömmande sessioner
  och språkdetektering.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binär på 4,1 MB.
- **Skrivbord** (Tauri 2 + React/TS, fa RTL + en): mikrofonfångst
  (cpal), strömmande diktering med live-delresultat, automatisk
  språk-ID, infogning med urklippsreserv, systemfält, global genväg
  Alt+Space, fjärrstyrning med en enda instans `--toggle`/`--cancel`
  för Wayland, historik.
- **Android** (Kotlin): app med modellnedladdning och diktering, riktigt
  IME-rösttangentbord som infogar text i vilket fält som helst, över
  JNI FFI.
- **iOS** (SwiftUI + UIKit-tillägg): den innehållande appen spelar in
  och transkriberar; tangentbordstillägget infogar via App Group
  (tillägg har ingen mikrofonåtkomst — dokumenterat, inte kringgånget).
- **FFI** (`avatype-ffi`): C ABI + JNI-bindningar över kärnan.
- **CI/CD:** CI (fmt/clippy/tester på Linux/Windows/macOS,
  frontendbyggnad, manifestvalidering), skrivbordspaket
  (AppImage/DEB/RPM, MSI/NSIS, DMG), mobil (APK/AAB via cargo-ndk, iOS
  simulator), taggade releaser med SHA256SUMS, arbetsflöden för
  kodkvalitet och säkerhet, dependabot, mallar för issues/PR.
- **Dokumentation:** tvåspråkig README, forskning, arkitektur,
  validering, plattformar, integritet, felsökning; CONTRIBUTING,
  SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Faktiskt testat

| Test | Bevis |
|---|---|
| TinyASR fa/en-transkription, LID, strömning, tidsstämplar | integration, Linux x86_64, syntetiskt Piper-tal, ordperfekt |
| Modellmanifestets kontrollsummor mot verkliga nedladdningar | integration |
| Nedladdningsåterupptagning (Range), omförsök vid kort läsning, avvisande vid kontrollsumma, atomär installation | enhet (lokal HTTP-server) |
| Ljud mono/omsampling/ringbuffert/tystnad, textordbok/avstånd/RTL, lagringsrundtur | enhet (8 kärntester) |
| TinyASR:s testsvit uppströms | enhet (32 tester) |
| CLI änd-till-änd: installera → doctor → transkribera fa/en auto | integration, Linux |
| Skrivbordsfrontendbyggnad (tsc + vite) | kompilerad |
| Skrivbordets Rust-skal `cargo check` + releasebinär (21 MB) | kompilerad, Linux |
| FFI-crate med JNI-funktion | kompilerad, Linux |
| Giltighet för arbetsflödes-YAML | parsad |

## Uppmätt prestanda (denna maskin: Linux x86_64 VM, 4 vCPU)

- fa 8,19 s: filpassage 318 ms (RTF 0,039); CLI änd-till-änd
  0,78–1,17 s väggklocka inklusive processstart + modellinläsning;
  max RSS 96 MB.
- en 6,80 s: filpassage 383 ms (RTF 0,056); CLI 0,63–0,67 s;
  RSS ~91 MB.
- Strömmande burst-RTF 0,30–0,39 med 20–23 delresultat per klipp.
- LID ~105–114 ms, p ≈ 0,95 för båda språken.
- Modellpaketnedladdning 36,6 MB; installerat 41 MB; inläsning
  0,3–0,9 s.
- Upprepa med `benchmarks/run.sh`.

Förbehåll: syntetiskt rent TTS-tal. Noggrannhet med verklig mikrofon,
bullriga miljöer, långa inspelningar och telefonvärme är omätta.

## Ännu inte verifierat / ofullständigt

- **GitHub-push:** repositoryt `4rsh14/avatype` finns men Muse:s
  GitHub-connector har för närvarande endast läsåtkomst (403 vid
  skrivning); ingenting är pushat ännu, så CI har aldrig körts. Första
  pushen blir den verkliga kompileringsgrinden för
  Windows/macOS/Android/iOS.
- **Android:** inte kompilerad lokalt (ingen SDK/NDK i
  utvecklingsmiljön); Kotlin + Gradle + JNI är skrivna mot
  dokumenterade API:er. Testning på emulator och fysisk enhet (Galaxy
  A52s) återstår.
- **iOS:** inte kompilerad lokalt (ingen Xcode); osignerad
  simulatorbyggnad finns i CI. Signerad IPA kräver
  signeringshemligheter.
- **Verklig skrivbordsanvändning:** mikrofonfångst, global genväg och
  textinfogning behöver fysisk testning på Arch/Wayland, Windows och
  macOS. Överläggsfönster och inställningar per app är inte byggda
  ännu; inställningsgränssnittet är minimalt (språk + historik).
- **Modellnedladdning över verklig HTTPS** utövades inte från
  utvecklingssandlådan (utgående proxy avvisar HTTP-klienten); samma
  kodväg täcks av återupptagningstester mot lokal server och
  installationer med förberedda filer.
- **Fastnålning av HF-revision:** manifestet nålar fast kontrollsummor
  och `main`-revisionen; nåla fast vid en commit-SHA före första
  releasen.
- Varumärket är en genererad platshållarikon; inga skärmbilder ännu.
- Ingen butikspublicering (Play/App Store) — av design, kräver
  uttrycklig auktorisering och uppgifter.

## Licensskyldigheter

- Hela produkten GPL-3.0-or-later (TinyASR-kod + modeller kräver det).
- Inbäddad TinyASR-källkod är oförändrad förutom paketeringsfält;
  `crates/tinyasr/VENDORED.md` protokollför den fastnålade commiten.
  Crates.io `tinyasr` 0.1.0 är API v9, därav inbäddning av API v10.
- NOTICE innehåller attribution för Silero VAD (MIT) och YODAS v3
  (CC BY 3.0). Beroendelicenser kontrolleras i säkerhetsarbetsflödet;
  utdata från `cargo license` bör granskas per release.

---
*Detta är en första/maskinell översättning; förbättringar är välkomna.*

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
