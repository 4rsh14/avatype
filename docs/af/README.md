<div align="center">

# 🎙️ AvaType

### Vanlyn stemtik vir 73 tale — gratis, oopbron, privaat volgens ontwerp

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Geen rekening · Geen wolk · Geen API-sleutel · Geen intekening · Geen telemetrie**

Jou stem verlaat nooit jou toestel nie.

</div>

<details>
<summary>🌍 Lees hierdie bladsy in jou taal (73 tale)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType is 'n gratis, oopbron-, **vanlyn-eerste stemtik**-toepassing vir
Linux, Windows, macOS, Android en iOS, aangedryf deur Telegram se
[TinyASR](https://github.com/dkaraush/tinyasr) INT4-modelle. Kies jou
taal, laai sy modelpakket een keer af (**36.6–46.3 MB**, SHA-256-geverifieer),
en dikteer oral — sonder internet, sonder rekening en sonder nasporing.
Persies en Engels word in 'n enkele gekombineerde pakket gelewer en is
eersteklas, met volledige RTL-ondersteuning.

## ✨ Hoogtepunte

- **73 tale, 38 modelpakkette** — van Persies en Arabies tot
  Japannees, Hindi, Oekraïens en Kantonees. Slegs die pakket wat jy kies,
  word afgelaai.
- **Werklik vanlyn** — herkenning, stemaktiwiteitsopsporing,
  taalidentifikasie en paragraafvorming loop almal op die toestel op die CPU.
- **Vinnig en klein** — gemeet teen ~25× intyds op 'n skootrekenaar-CPU,
  80–95 MB RAM, 4 MB CLI, 21 MB rekenaarprogram.
- **Stelselwye diktering** — globale sneltoets en teksinvoeging op die
  rekenaar, 'n werklike stemsleutelbord (IME) op Android, en 'n
  reëlgehoorsame toepassing + sleutelbord-uitbreidingsvloei op iOS.
- **Lewendige teks** — stromende gedeeltelike resultate met leestekens,
  hoofletters, woordtydstempels en einde-van-beurt-opsporing.
- **Privaat volgens argitektuur** — geen telemetrie, geen analise, geen
  oplaai van klank, geen blywende opnames as verstek nie.

## 📊 Gemete werkverrigting

Linux x86_64, sintetiese skoon spraak (akkuraatheid met 'n werklike
mikrofoon moet nog gemeet word — sintetiese spraak is makliker):

| Toets | Resultaat |
|---|---|
| Persies, 8.2 s-snippet | woordperfek in 318 ms (RTF 0.039), taal-ID p = 0.955 |
| Engels, 6.8 s-snippet | woordperfek in 383 ms (RTF 0.056) |
| Model laai | 0.3–0.9 s |
| Piek-RAM (insl. VAD + LID) | 80–95 MB |
| Persies + Engels-pakketaflaai | 36.6 MB totaal |

Stroomop-TinyASR-maatstawwe (nie ons s'n nie): Persies FLEURS WER 5.5,
Engels FLEURS WER 7.8. Besonderhede:
[TinyASR-validasie](tinyasr-validation.md).

## 🖥️ Platforms en status

Vroeë ontwikkeling (0.2.0, nie vrygestel nie). Toetsbewyse word eerlik
gemerk — saamgestel is nie dieselfde as fisies getoets nie.

| Onderdeel | Toestand |
|---|---|
| TinyASR-enjinvalidasie (fa/en) | ✅ gemeet op Linux x86_64 |
| Rust-kern (modelbestuurder, klank, teks, berging) | ✅ eenheid- + integrasietoetse |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ end-tot-end op Linux |
| Rekenaartoepassing (Tauri 2, donker fa/en RTL-koppelvlak, keurder vir alle tale) | ✅ bou in CI; werklike mikrofoon-/invoegtoetsing hangende |
| Android-toepassing + stem-IME-sleutelbord | 🟡 kode volledig, CI-samestellingshek |
| iOS-toepassing + sleutelbord-uitbreiding | 🟡 kode volledig, ongetekende simulatorbou in CI |
| CI/CD (toetse, bondels, APK/AAB, gemerkte vrystellings) | ✅ werkstrome lewendig |

Niks is op Google Play of die App Store gepubliseer nie.

## 🏗️ Hoe dit werk

```mermaid
flowchart LR
    Mic["🎤 Mikrofoon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>taal-ID"]
    LID --> ASR["TinyASR INT4<br/>stroming + finale deurgang"]
    ASR --> Text["Leestekens · tydstempels<br/>woordeboek · normalisering"]
    Text --> Out["⌨️ Voeg in enige toepassing in"]
    Models["📦 Modelpakket 36.6–46.3 MB<br/>vasgespeld + SHA-256"] -.-> ASR
```

- **Enjin:** TinyASR (ingebed, Apache-2.0). Presies een
  taal per herkenning; "auto" voer eers taalidentifikasie uit.
- **Modelle:** een keer afgelaai van Hugging Face
  (`TelegramMessenger/TinyASR`), vasgespeld aan 'n commit in
  [`models/manifest.json`](../../models/manifest.json), hervatbaar,
  kontrolesom-geverifieer, atomies geïnstalleer. Handmatige/vanlyn
  installasie vanaf plaaslike lêers word ondersteun.
- **Rekenaar:** globale sneltoets (Alt+Space) waar die platform dit
  toelaat, stelselbalk, invoeging met knipbord-terugval. Op **Wayland**
  word globale sneltoetse deur die compositor beheer — bind eerder 'n
  compositor-sneltoets aan `avatype --toggle`.
- **Android:** inheemse toepassing plus 'n werklike stemsleutelbord wat jy
  in stelselinstellings kies; gedikteerde teks word in enige veld ingevoer.
- **iOS:** sleutelbord-uitbreidings kan nie toegang tot die mikrofoon kry
  nie (Apple-beperking, nooit omseil nie). Neem in die AvaType-toepassing
  op; die sleutelbord-uitbreiding voeg die teks via die gedeelde App Group in.

## 🚀 Bou uit bronkode

```sh
# Kern + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en-pakket
cargo run --release -p avatype-cli -- download-model de     # enige van 38 pakkette
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Rekenaar (WebKitGTK nodig op Linux, sien platformnotas)
cd apps/desktop && npm ci && npm run tauri dev
```

Android het die NDK en `cargo-ndk` nodig; iOS het Xcode en XcodeGen nodig.
Sien [argitektuur](architecture.md) en
[platformnotas](platforms.md).

## 📚 Dokumentasie

Volledige dokumentasie in **al 73 tale** — maak jou taal hierbo oop,
of begin met Engels:

- [Navorsing: vergelykbare projekte](research.md)
- [Argitektuur](architecture.md)
- [TinyASR-validasie](tinyasr-validation.md)
- [Platformnotas en beperkings](platforms.md)
- [Privaatheid](privacy.md)
- [Probleemoplossing](troubleshooting.md)
- [Ingenieursverslag](engineering-report.md)

## 🔒 Privaatheid

Geen rekening, geen wolk, geen API-sleutels, geen telemetrie of analise,
geen oplaai van klank, geen agtergrondnetwerk nie. Die enigste
netwerkaktiwiteit is die eenmalige modelaflaai wat jy begin. Sien
[privaatheid](privacy.md).

## 📄 Lisensie

Apache-2.0 (sien [LICENSE](../../LICENSE)). TinyASR-kode en -modelle
is Apache-2.0; Silero VAD is MIT; TinyASR-opleidingsdata
(YODAS v3) is CC BY 3.0. Volledige erkenning in [NOTICE](../../NOTICE).

## 🤝 Bydraes

Sien [CONTRIBUTING.md](../../CONTRIBUTING.md). Vertalingsverbeterings vir
enige van die 73 tale is baie welkom; platformbewerings het gemerkte
toetsbewyse nodig (saamgestel / eenheid / integrasie / emulator /
fisies).

_Hierdie is 'n aanvanklike/masjienvertaling; verbeterings is welkom._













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
