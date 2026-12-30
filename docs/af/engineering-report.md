# Ingenieursverslag — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Eerlike toestand van AvaType 0.2.0 (nie vrygestel nie). Bewysmerke:
saamgestel / eenheid / integrasie / emulator / fisies.

## Geïmplementeer

- **Navorsing** van Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  en TinyASR met lisensies (`docs/en/research.md`). Naam verander van
  VoxType (het met ≥3 projekte gebots) na AvaType.
- **Rust-kern** (`avatype-core`): vasgespelde modelmanifes, hervatbare
  SHA-256-geverifieerde atomiese modelaflaaie (+ handmatige vanlyn installasie,
  proxy/NO_PROXY-hantering), klankpyplynhelpers, fa/en
  teksnormalisering, pasgemaakte woordeboek met herkenningsbevooroordeling,
  plaaslike instellings/geskiedenis, `AsrEngine`-kenmerk (trait) +
  TinyASR-implementering met stromingsessies en taalopsporing.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB program.
- **Rekenaar** (Tauri 2 + React/TS, fa RTL + en): mikrofoonvaslegging (cpal),
  stromende diktering met lewendige gedeeltelikes, outomatiese taal-ID,
  invoeging met knipbord-terugval, stelselbalk, Alt+Space globale sneltoets,
  `--toggle`/`--cancel` enkel-instansie-afstandbeheer vir Wayland, geskiedenis.
- **Android** (Kotlin): toepassing met modelaflaai en diktering, werklike
  IME-stemsleutelbord wat teks in enige veld invoer, oor JNI FFI.
- **iOS** (SwiftUI + UIKit-uitbreiding): bevattende toepassing neem op en
  transkribeer; sleutelbord-uitbreiding voeg via App Group in (uitbreidings
  het geen mikrofoontoegang nie — gedokumenteer, nie omseil nie).
- **FFI** (`avatype-ffi`): C ABI + JNI-bindings oor die kern.
- **CI/CD:** CI (fmt/clippy/toetse op Linux/Windows/macOS, voorkant-
  bou, manifesvalidasie), rekenaarbondels (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobiel (APK/AAB via cargo-ndk, iOS-simulator),
  gemerkte vrystellings met SHA256SUMS, kodekwaliteit- en
  sekuriteitswerkstrome, dependabot, issue/PR-sjablone.
- **Dokumentasie:** tweetalige README, navorsing, argitektuur, validasie,
  platforms, privaatheid, probleemoplossing; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Werklik getoets

| Toets | Bewyse |
|---|---|
| TinyASR fa/en-transkripsie, LID, stroming, tydstempels | integrasie, Linux x86_64, sintetiese Piper-spraak, woordperfek |
| Modelmanifes-kontrolesomme teenoor werklike aflaaie | integrasie |
| Aflaai-hervatting (Range), kort-lees-herprobeer, kontrolesom-verwerping, atomiese installasie | eenheid (plaaslike HTTP-bediener) |
| Klank mono/hersteekproef/ringbuffer/stilte, tekswoordeboek/spasie/RTL, berging heen-en-weer | eenheid (8 kerntoetse) |
| TinyASR stroomop-toetsstel | eenheid (32 toetse) |
| CLI end-tot-end: installeer → doctor → transkribeer fa/en auto | integrasie, Linux |
| Rekenaar-voorkantbou (tsc + vite) | saamgestel |
| Rekenaar-Rust-dop `cargo check` + vrystellingsprogram (21 MB) | saamgestel, Linux |
| FFI-crate met JNI-kenmerk | saamgestel, Linux |
| Werkstroom-YAML-geldigheid | ontleed (parsed) |

## Gemete werkverrigting (hierdie masjien: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: lêerdeurgang 318 ms (RTF 0.039); CLI end-tot-end 0.78–1.17 s
  muurtyd insluitend prosesbegin + model laai; maks RSS 96 MB.
- en 6.80 s: lêerdeurgang 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Stromingsbars-RTF 0.30–0.39 met 20–23 gedeeltelikes per snippet.
- LID ~105–114 ms, p ≈ 0.95 albei tale.
- Modelpakket-aflaai 36.6 MB; geïnstalleer 41 MB; laai 0.3–0.9 s.
- Herhaal met `benchmarks/run.sh`.

Waarskuwing: sintetiese skoon TTS-spraak. Werklike-mikrofoon-akkuraatheid,
lawaaierige omgewings, lang opnames en foontermiek is ongemeet.

## Nog nie geverifieer / onvolledig

- **GitHub-stoot (push):** bewaarplek `4rsh14/avatype` bestaan, maar die Muse
  GitHub-koppelaar het tans slegs-lees-toegang (403 op skryf);
  niks is nog gestoot nie, dus het CI nog nooit geloop nie. Die eerste stoot
  sal die werklike samestellingshek vir Windows/macOS/Android/iOS wees.
- **Android:** nie plaaslik saamgestel nie (geen SDK/NDK in ontwikkelomgewing);
  Kotlin + Gradle + JNI is teen gedokumenteerde API's geskryf. Emulator-
  en fisiese (Galaxy A52s) toetsing hangende.
- **iOS:** nie plaaslik saamgestel nie (geen Xcode); ongetekende
  simulatorbou is in CI. Getekende IPA vereis tekengeheime.
- **Werklike rekenaargebruik:** mikrofoonvaslegging, globale sneltoets en
  teksinvoeging het fisiese toetsing op Arch/Wayland, Windows en macOS nodig.
  Oorlegvenster en instellings per toepassing is nog nie gebou nie;
  instellings-koppelvlak is minimaal (taal + geskiedenis).
- **Modelaflaai oor werklike HTTPS** is nie uit die ontwikkel-
  sandkas uitgeoefen nie (uitgangs-proxy verwerp die HTTP-kliënt); dieselfde
  kodepad word gedek deur plaaslike-bediener-hervattingstoetse en
  gesaaide-lêerinstallasies.
- **HF-hersiening-vaspelding:** manifes speld kontrolesomme en `main`-
  hersiening vas; speld aan 'n commit-SHA vas voor die eerste vrystelling.
- Handelsmerk is 'n gegenereerde plekhouer-ikoon; nog geen skermkiekies nie.
- Geen winkelpublikasie (Play/App Store) — volgens ontwerp, het uitdruklike
  magtiging en bewyse nodig.

## Lisensiëringsverpligtinge

- Hele produk GPL-3.0-or-later (TinyASR-kode + modelle vereis dit).
- Ingebedde TinyASR-bronkode is ongewysig behalwe verpakkingsvelde;
  `crates/tinyasr/VENDORED.md` teken die vasgespelde commit aan. Crates.io
  `tinyasr` 0.1.0 is API v9, vandaar die inbedding van API v10.
- NOTICE dra Silero VAD (MIT) en YODAS v3 (CC BY 3.0)
  erkenning. Afhanklikheidslisensies word in die sekuriteits-
  werkstroom gekontroleer; `cargo license`-uitset moet per vrystelling hersien word.

_Hierdie is 'n aanvanklike/masjienvertaling; verbeterings is welkom._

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
