<div align="center">

# 🎙️ AvaType

### Offline stemtypen voor 73 talen — gratis, open source, privé door ontwerp

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Geen account · Geen cloud · Geen API-sleutel · Geen abonnement · Geen telemetrie**

Je stem verlaat je apparaat nooit.

</div>

<details>
<summary>🌍 Lees deze pagina in je eigen taal (73 talen)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType is een gratis, open-source **offline-first stemtype**-app voor
Linux, Windows, macOS, Android en iOS, aangedreven door de INT4-modellen
van Telegram's [TinyASR](https://github.com/dkaraush/tinyasr). Kies je
taal, download het modelpakket één keer (**36.6–46.3 MB**, SHA-256-geverifieerd)
en dicteer overal — zonder internet, zonder account en zonder tracking.
Perzisch en Engels worden in één gecombineerd pakket geleverd en zijn
volwaardig ondersteund, met volledige RTL-ondersteuning.

## ✨ Hoogtepunten

- **73 talen, 38 modelpakketten** — van Perzisch en Arabisch tot Japans,
  Hindi, Oekraïens en Kantonees. Alleen het pakket dat je kiest wordt
  gedownload.
- **Echt offline** — herkenning, spraakactiviteitsdetectie,
  taalidentificatie en alinea-indeling draaien allemaal op het apparaat op
  de CPU.
- **Snel en klein** — gemeten ~25× realtime op een laptop-CPU, 80–95 MB
  RAM, 4 MB CLI, 21 MB desktop-binary.
- **Systeembreed dicteren** — globale sneltoets en tekstinvoeging op
  desktop, een echt stemtoetsenbord (IME) op Android en een conforme
  app + toetsenbord-extensieflow op iOS.
- **Live tekst** — streaming deelresultaten met interpunctie, hoofdletters,
  woord-tijdstempels en detectie van het einde van een spreekbeurt.
- **Privé door architectuur** — geen telemetrie, geen analytics, geen
  audio-upload, standaard geen persistente opnames.

## 📊 Gemeten prestaties

Linux x86_64, synthetische schone spraak (nauwkeurigheid met echte
microfoon moet nog worden gemeten — synthetische spraak is makkelijker):

| Test | Resultaat |
|---|---|
| Perzisch, clip van 8.2 s | woordperfect in 318 ms (RTF 0.039), taal-ID p = 0.955 |
| Engels, clip van 6.8 s | woordperfect in 383 ms (RTF 0.056) |
| Model laden | 0.3–0.9 s |
| Piek-RAM (incl. VAD + LID) | 80–95 MB |
| Download pakket Perzisch + Engels | 36.6 MB totaal |

Upstream TinyASR-benchmarks (niet van ons): Perzisch FLEURS WER 5.5,
Engels FLEURS WER 7.8. Details:
[TinyASR-validatie](tinyasr-validation.md).

## 🖥️ Platforms en status

Vroege ontwikkeling (0.2.0, niet uitgebracht). Testbewijs wordt eerlijk
gelabeld — gecompileerd is niet hetzelfde als fysiek getest.

| Onderdeel | Status |
|---|---|
| Validatie TinyASR-engine (fa/en) | ✅ gemeten op Linux x86_64 |
| Rust-kern (modelbeheer, audio, tekst, opslag) | ✅ unit- + integratietests |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ end-to-end op Linux |
| Desktop-app (Tauri 2, donkere fa/en RTL-UI, kiezer voor alle talen) | ✅ bouwt in CI; echte microfoon-/invoegtests in afwachting |
| Android-app + stem-IME-toetsenbord | 🟡 code compleet, CI-compileerpoort |
| iOS-app + toetsenbord-extensie | 🟡 code compleet, ongesigneerde simulator-build in CI |
| CI/CD (tests, bundels, APK/AAB, releases met tags) | ✅ workflows actief |

Niets is gepubliceerd in Google Play of de App Store.

## 🏗️ Hoe het werkt

```mermaid
flowchart LR
    Mic["🎤 Microfoon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>taal-ID"]
    LID --> ASR["TinyASR INT4<br/>streaming + eindpassage"]
    ASR --> Text["Interpunctie · tijdstempels<br/>woordenboek · normalisatie"]
    Text --> Out["⌨️ Invoegen in elke app"]
    Models["📦 Modelpakket 36.6–46.3 MB<br/>vastgepind + SHA-256"] -.-> ASR
```

- **Engine:** TinyASR (gevendord, Apache-2.0). Precies één taal per
  herkenning; "auto" voert eerst taalidentificatie uit.
- **Modellen:** één keer gedownload van Hugging Face
  (`TelegramMessenger/TinyASR`), vastgepind op een commit in
  [`models/manifest.json`](../../models/manifest.json), hervatbaar,
  checksum-geverifieerd, atomair geïnstalleerd. Handmatige/offline
  installatie uit lokale bestanden wordt ondersteund.
- **Desktop:** globale sneltoets (Alt+Space) waar het platform dat toestaat,
  systeemvak, invoegen met klembord-fallback. Op **Wayland** worden globale
  sneltoetsen door de compositor beheerd — bind in plaats daarvan een
  compositor-sneltoets aan `avatype --toggle`.
- **Android:** native app plus een echt stemtoetsenbord dat je in de
  systeeminstellingen kiest; gedicteerde tekst wordt in elk veld ingevoegd.
- **iOS:** toetsenbord-extensies hebben geen toegang tot de microfoon
  (Apple-beperking, nooit omzeild). Neem op in de AvaType-app; de
  toetsenbord-extensie voegt de tekst in via de gedeelde App Group.

## 🚀 Bouwen vanuit broncode

```sh
# Kern + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en-pakket
cargo run --release -p avatype-cli -- download-model de     # een van de 38 pakketten
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (WebKitGTK nodig op Linux, zie platformnotities)
cd apps/desktop && npm ci && npm run tauri dev
```

Android heeft de NDK en `cargo-ndk` nodig; iOS heeft Xcode en XcodeGen
nodig. Zie [architectuur](architecture.md) en
[platformnotities](platforms.md).

## 📚 Documentatie

Volledige documentatie in **alle 73 talen** — open je taal hierboven, of
begin met Engels:

- [Onderzoek: vergelijkbare projecten](research.md)
- [Architectuur](architecture.md)
- [TinyASR-validatie](tinyasr-validation.md)
- [Platformnotities en beperkingen](platforms.md)
- [Privacy](privacy.md)
- [Problemen oplossen](troubleshooting.md)
- [Technisch rapport](engineering-report.md)

## 🔒 Privacy

Geen account, geen cloud, geen API-sleutels, geen telemetrie of analytics,
geen audio-upload, geen netwerkactiviteit op de achtergrond. De enige
netwerkactiviteit is de eenmalige modeldownload die jij start. Zie
[privacy](privacy.md).

## 📄 Licentie

Apache-2.0 (zie [LICENSE](../../LICENSE)). TinyASR-code en -modellen
zijn Apache-2.0; Silero VAD is MIT; TinyASR-trainingsdata
(YODAS v3) is CC BY 3.0. Volledige attributie in [NOTICE](../../NOTICE).

## 🤝 Bijdragen

Zie [CONTRIBUTING.md](../../CONTRIBUTING.md). Vertaalverbeteringen voor elk
van de 73 talen zijn zeer welkom; platformclaims vereisen gelabeld
testbewijs (gecompileerd / unit / integratie / emulator / fysiek).

_Dit is een eerste/automatische vertaling; verbeteringen zijn welkom._













---

> **AvaType 0.6.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.9 is the current published release**
> (Apache-2.0) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.6.0 is in
> development** (not yet published): TinyTranslate any-to-any
> offline speech translation — speak one language, type another,
> direct among all 73 speech languages (82 languages with modular
> shared packs; first direction ~47 MB, each extra language
> ~10 MB, pinned SHA-256, finalized segments only, original text
> as fallback), with Mozilla Bergamot fa<->en kept as the
> light/fast fallback (~15 MB per direction)
> (docs/en/translation.md). 0.5.9: offline speech translation
> fa<->en with Bergamot. 0.5.8: shift types uppercase again in the
> Cyrillic/Greek/Armenian/Georgian keyboards (effectively
> lowercase-only in 0.5.7), and media/subtitle transcription
> misses less speech (inner/outer VAD match, gain
> normalization, suspicious-gap recovery). AvaType is
> not Persian-specific; Persian is a strength, not the
> boundary. 0.5.7: Android keyboard redesign — mic in the
> toolbar instead of oversized voice bars, rebuilt Persian
> layout, and a typeable layout for every one of the 73
> voice-supported languages (globe tap cycles, long-press
> picks; Chinese/Cantonese are Latin layouts without a
> candidate engine yet). 0.5.6: in-app updater — Android checks version.json on
> launch (6h throttle, opt-out), downloads the signed APK
> in-app, verifies SHA-256 and the signing certificate, and
> hands off to Android's native update prompt; desktop
> AppImage/Windows/macOS update via the minisign-verified
> Tauri updater (deb/rpm get verified-download guidance);
> iOS shows an honest notice. 0.5.5: a voice-typing experience
> release — core prefix-diff text synchronization (minimal range
> updates, user-edit freeze/protection, recognized text never
> silently discarded) wired into the Android IME with a
> pure-Kotlin fallback, labelled dictation states with live
> preview and best-partial recovery, session/VAD/decode
> configuration with a configurable final beam, deterministic
> paragraph segmentation, model download/resume/storage
> management, and a Persian regression suite. 0.5.4: dictation
> performance — a smart thread budget on desktop/Android/iOS
> (auto/low/balanced/max, big-core aware on Android), a parallel
> long-dictation final pass on Android, efficiency tuning and an
> official benchmark page. 0.5.3 features: a
> faster media pipeline — parallel speech-segment transcription
> with a smart thread budget, Silero VAD silence skipping,
> streaming bounded-memory decode — plus honest GPU work: a
> feasibility study, runtime GPU detection and backend selection
> in `avatype-agent` (`gpu` CLI, MCP `gpu_status`, 32 tools) with
> explicit CPU fallback until a GPU kernel is measured on real
> hardware, and Android backup/migration export-import. 0.5.2:
> pure-black premium theme system and themes as data (validated
> JSON theme format, `avatype-agent theme` CLI, MCP theme tools).
> 0.5.1: Apache-2.0 licensing after upstream TinyASR relicensed,
> Android debug builds as a separate testing app
> (`app.avatype.debug`) so signed updates install in place,
> Gboard-grade keyboard. Earlier: multilingual model packs
> registered once for all their languages (73 language codes
> across 38 packs), mixed Persian/English code-switching
> preserved, intent-aware local formatting (no cloud LLM), a full
> Android keyboard with voice dictation primary, long/streaming
> recording, and `avatype-agent`, a standalone no-GUI binary
> exposing AvaType over MCP (stdio) and a CLI for AI agents.
> Honest limits: recognition quality is not claimed equal for
> all 73 languages; GPU execution does not exist yet (detection/
> reporting only); iOS ships as a labelled simulator build only
> and its keyboard extension cannot access the microphone (Apple
> restriction) or import custom themes; Android's signed APK is
> self-signed and hosted on the project page; macOS is ad-hoc
> signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
