# Technisch rapport — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Eerlijke status van AvaType 0.2.0 (niet uitgebracht). Bewijslabels:
gecompileerd / unit / integratie / emulator / fysiek.

## Geïmplementeerd

- **Onderzoek** naar Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  en TinyASR met licenties (`docs/en/research.md`). Naam gewijzigd van
  VoxType (botste met ≥3 projecten) naar AvaType.
- **Rust-kern** (`avatype-core`): vastgepind modelmanifest, hervatbare
  SHA-256-geverifieerde atomaire modeldownloads (+ handmatige offline installatie,
  proxy/NO_PROXY-afhandeling), audiopipeline-helpers, fa/en-tekst-
  normalisatie, aangepast woordenboek met herkenningsbias, lokale
  instellingen/geschiedenis, `AsrEngine`-trait + TinyASR-implementatie met
  streaming-sessies en taaldetectie.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binary van 4.1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): microfoonopname (cpal),
  streaming dicteren met live deelresultaten, automatische taal-ID, invoegen
  met klembord-fallback, systeemvak, globale sneltoets Alt+Space,
  `--toggle`/`--cancel` single-instance-afstandsbediening voor Wayland, geschiedenis.
- **Android** (Kotlin): app met modeldownload en dicteren, echt
  IME-stemtoetsenbord dat tekst in elk veld invoegt, via JNI-FFI.
- **iOS** (SwiftUI + UIKit-extensie): bevattende app neemt op en
  transcribeert; toetsenbord-extensie voegt in via App Group (extensies
  hebben geen microfoontoegang — gedocumenteerd, niet omzeild).
- **FFI** (`avatype-ffi`): C-ABI + JNI-bindings over de kern.
- **CI/CD:** CI (fmt/clippy/tests op Linux/Windows/macOS, frontend-
  build, manifestvalidatie), desktop-bundels (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobiel (APK/AAB via cargo-ndk, iOS-simulator),
  releases met tags en SHA256SUMS, codekwaliteit- en beveiligings-
  workflows, dependabot, issue/PR-sjablonen.
- **Documentatie:** tweetalige README, onderzoek, architectuur, validatie,
  platforms, privacy, problemen oplossen; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Werkelijk getest

| Test | Bewijs |
|---|---|
| TinyASR fa/en-transcriptie, LID, streaming, tijdstempels | integratie, Linux x86_64, synthetische Piper-spraak, woordperfect |
| Checksums modelmanifest versus echte downloads | integratie |
| Download hervatten (Range), retry bij korte lezing, checksum-afwijzing, atomaire installatie | unit (lokale HTTP-server) |
| Audio mono/resample/ringbuffer/stilte, tekstwoordenboek/spatiëring/RTL, opslag-roundtrip | unit (8 kerntests) |
| Upstream-testsuite van TinyASR | unit (32 tests) |
| CLI end-to-end: installeren → doctor → transcriberen fa/en auto | integratie, Linux |
| Desktop-frontendbuild (tsc + vite) | gecompileerd |
| Desktop Rust-shell `cargo check` + release-binary (21 MB) | gecompileerd, Linux |
| FFI-crate met JNI-feature | gecompileerd, Linux |
| YAML-geldigheid van workflows | geparset |

## Gemeten prestaties (deze machine: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: bestandspassage 318 ms (RTF 0.039); CLI end-to-end 0.78–1.17 s
  wandtijd inclusief processtart + model laden; max RSS 96 MB.
- en 6.80 s: bestandspassage 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Streaming-burst-RTF 0.30–0.39 met 20–23 deelresultaten per clip.
- LID ~105–114 ms, p ≈ 0.95 beide talen.
- Modelpakket-download 36.6 MB; geïnstalleerd 41 MB; laden 0.3–0.9 s.
- Herhaal met `benchmarks/run.sh`.

Kanttekening: synthetische schone TTS-spraak. Nauwkeurigheid met echte microfoon, lawaaierige
omgevingen, lange opnames en telefoonthermiek zijn ongemeten.

## Nog niet geverifieerd / incompleet

- **GitHub-push:** repository `4rsh14/avatype` bestaat maar de Muse-
  GitHub-connector heeft momenteel alleen-lezen toegang (403 bij schrijven);
  er is nog niets gepusht, dus CI heeft nooit gedraaid. De eerste push wordt de
  echte compileerpoort voor Windows/macOS/Android/iOS.
- **Android:** niet lokaal gecompileerd (geen SDK/NDK in ontwikkelomgeving);
  Kotlin + Gradle + JNI zijn geschreven tegen gedocumenteerde API's. Emulator-
  en fysieke (Galaxy A52s) tests in afwachting.
- **iOS:** niet lokaal gecompileerd (geen Xcode); ongesigneerde simulator-build
  zit in CI. Gesigneerde IPA vereist signeergeheimen.
- **Echt desktopgebruik:** microfoonopname, globale sneltoets en tekst-
  invoeging vereisen fysieke tests op Arch/Wayland, Windows en macOS.
  Overlay-venster en instellingen per app zijn nog niet gebouwd; instellingen-UI
  is minimaal (taal + geschiedenis).
- **Modeldownload over echte HTTPS** is niet uitgeoefend vanuit de dev-
  sandbox (egress-proxy weigert de HTTP-client); hetzelfde codepad
  wordt gedekt door lokale-server-hervattingstests en installaties met vooraf geplaatste bestanden.
- **HF-revisie vastpinnen:** manifest pint checksums en `main`-revisie;
  pin op een commit-SHA vóór de eerste release.
- Branding is een gegenereerd placeholder-icoon; nog geen screenshots.
- Geen store-publicatie (Play/App Store) — bewust, vereist expliciete
  toestemming en referenties.

## Licentieverplichtingen

- Hele product GPL-3.0-or-later (TinyASR-code + modellen vereisen het).
- Gevendordde TinyASR-broncode is ongewijzigd behalve packaging-velden;
  `crates/tinyasr/VENDORED.md` registreert de vastgepinde commit. Crates.io
  `tinyasr` 0.1.0 is API v9, vandaar het vendoren van API v10.
- NOTICE bevat attributie voor Silero VAD (MIT) en YODAS v3 (CC BY 3.0).
  Afhankelijkheidslicenties worden gecontroleerd in de beveiligings-
  workflow; `cargo license`-output moet per release worden beoordeeld.

_Dit is een eerste/automatische vertaling; verbeteringen zijn welkom._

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
