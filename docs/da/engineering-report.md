# Ingeniørrapport — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Ærlig tilstand for AvaType 0.2.0 (endnu ikke udgivet). Bevismærkater:
kompileret / enhed / integration / emulator / fysisk.

## Implementeret

- **Forskning** i Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  og TinyASR med licenser (`research.md`). Navnet blev ændret fra
  VoxType (kolliderede med ≥3 projekter) til AvaType.
- **Rust-kerne** (`avatype-core`): fastlåst modelmanifest,
  genoptagelige SHA-256-verificerede atomare modeldownloads
  (+ manuel offline-installation, håndtering af proxy/NO_PROXY),
  hjælpefunktioner til lydpipeline, fa/en-tekstnormalisering,
  tilpasset ordbog med genkendelses-bias, lokale
  indstillinger/historik, `AsrEngine`-trait + TinyASR-implementering
  med streamende sessioner og sprogdetektion.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binær på 4,1 MB.
- **Skrivebord** (Tauri 2 + React/TS, fa RTL + en): mikrofonoptagelse
  (cpal), streamende diktering med delresultater i realtid, automatisk
  sprog-ID, indsættelse med udklipsholderreserve, systembakke, global
  genvej Alt+Space, fjernstyring med én enkelt instans
  `--toggle`/`--cancel` til Wayland, historik.
- **Android** (Kotlin): app med modeldownload og diktering, ægte
  IME-stemmetastatur, der indsætter tekst i ethvert felt, over JNI FFI.
- **iOS** (SwiftUI + UIKit-udvidelse): den indeholdende app optager og
  transskriberer; tastaturudvidelsen indsætter via App Group
  (udvidelser har ingen mikrofonadgang — dokumenteret, ikke omgået).
- **FFI** (`avatype-ffi`): C ABI + JNI-bindinger over kernen.
- **CI/CD:** CI (fmt/clippy/test på Linux/Windows/macOS,
  frontendbygning, manifestvalidering), skrivebordspakker
  (AppImage/DEB/RPM, MSI/NSIS, DMG), mobil (APK/AAB via cargo-ndk, iOS
  simulator), taggede udgivelser med SHA256SUMS, workflows til
  kodekvalitet og sikkerhed, dependabot, skabeloner til issues/PR.
- **Dokumentation:** tosproget README, forskning, arkitektur,
  validering, platforme, privatliv, fejlfinding; CONTRIBUTING,
  SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Faktisk testet

| Test | Bevis |
|---|---|
| TinyASR fa/en-transskription, LID, streaming, tidsstempler | integration, Linux x86_64, syntetisk Piper-tale, ordperfekt |
| Modelmanifestets kontrolsummer mod ægte downloads | integration |
| Genoptagelse af download (Range), nyt forsøg ved kort læsning, afvisning ved kontrolsum, atomar installation | enhed (lokal HTTP-server) |
| Lyd mono/resampling/ringbuffer/stilhed, tekstordbog/mellemrum/RTL, lagringstur-retur | enhed (8 kernetest) |
| TinyASR's testsuite opstrøms | enhed (32 test) |
| CLI ende-til-ende: installer → doctor → transskriber fa/en auto | integration, Linux |
| Skrivebordsfrontendbygning (tsc + vite) | kompileret |
| Skrivebordets Rust-skal `cargo check` + udgivelsesbinær (21 MB) | kompileret, Linux |
| FFI-crate med JNI-funktion | kompileret, Linux |
| Gyldighed af workflow-YAML | parset |

## Målt ydelse (denne maskine: Linux x86_64 VM, 4 vCPU)

- fa 8,19 s: filgennemgang 318 ms (RTF 0,039); CLI ende-til-ende
  0,78–1,17 s vægur inklusive processtart + modelindlæsning;
  maks. RSS 96 MB.
- en 6,80 s: filgennemgang 383 ms (RTF 0,056); CLI 0,63–0,67 s;
  RSS ~91 MB.
- Streamende burst-RTF 0,30–0,39 med 20–23 delresultater pr. klip.
- LID ~105–114 ms, p ≈ 0,95 for begge sprog.
- Modelpakkedownload 36,6 MB; installeret 41 MB; indlæsning 0,3–0,9 s.
- Gentag med `benchmarks/run.sh`.

Forbehold: syntetisk ren TTS-tale. Nøjagtighed med ægte mikrofon,
støjende miljøer, lange optagelser og telefonvarme er umålt.

## Endnu ikke verificeret / ufuldstændigt

- **GitHub-push:** repositoriet `4rsh14/avatype` findes, men Muses
  GitHub-connector har i øjeblikket kun læseadgang (403 ved skrivning);
  intet er pushet endnu, så CI har aldrig kørt. Første push bliver den
  ægte kompileringsport for Windows/macOS/Android/iOS.
- **Android:** ikke kompileret lokalt (ingen SDK/NDK i
  udviklingsmiljøet); Kotlin + Gradle + JNI er skrevet mod
  dokumenterede API'er. Test på emulator og fysisk enhed (Galaxy A52s)
  udestår.
- **iOS:** ikke kompileret lokalt (ingen Xcode); usigneret
  simulatorbygning findes i CI. Signeret IPA kræver
  signeringshemmeligheder.
- **Ægte skrivebordsbrug:** mikrofonoptagelse, global genvej og
  tekstindsættelse har brug for fysisk test på Arch/Wayland, Windows og
  macOS. Overlayvindue og indstillinger pr. app er ikke bygget endnu;
  indstillingsgrænsefladen er minimal (sprog + historik).
- **Modeldownload over ægte HTTPS** blev ikke udøvet fra
  udviklingssandkassen (udgående proxy afviser HTTP-klienten); samme
  kodevej dækkes af genoptagelsestest mod lokal server og
  installationer med forberedte filer.
- **Fastlåsning af HF-revision:** manifestet låser kontrolsummer og
  `main`-revisionen fast; lås fast til en commit-SHA før første
  udgivelse.
- Brandingen er et genereret pladsholderikon; ingen skærmbilleder
  endnu.
- Ingen butiksudgivelse (Play/App Store) — efter design, kræver
  udtrykkelig autorisation og oplysninger.

## Licensforpligtelser

- Hele produktet GPL-3.0-or-later (TinyASR-kode + modeller kræver det).
- Indlejret TinyASR-kildekode er uændret bortset fra pakkefelter;
  `crates/tinyasr/VENDORED.md` protokollerer den fastlåste commit.
  Crates.io `tinyasr` 0.1.0 er API v9, deraf indlejring af API v10.
- NOTICE indeholder attribution til Silero VAD (MIT) og YODAS v3
  (CC BY 3.0). Afhængighedslicenser tjekkes i sikkerhedsworkflowet;
  output fra `cargo license` bør gennemgås pr. udgivelse.

---
*Dette er en første/maskinel oversættelse; forbedringer er velkomne.*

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
