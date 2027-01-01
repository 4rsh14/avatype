<div align="center">

# 🎙️ AvaType

### Võrguühenduseta häälkirjutamine 73 keeles — tasuta, avatud lähtekoodiga, disainilt privaatne

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Kontot pole · Pilve pole · API-võtit pole · Tellimust pole · Telemeetriat pole**

Teie hääl ei lahku kunagi teie seadmest.

</div>

<details>
<summary>🌍 Lugege seda lehte oma keeles (73 keelt)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType on tasuta, avatud lähtekoodiga, **võrguühenduseta esikohal olev
häälkirjutamisrakendus** Linuxi, Windowsi, macOSi, Androidi ja iOSi jaoks,
mis töötab Telegrami [TinyASR](https://github.com/dkaraush/tinyasr) INT4
mudelitega. Valige oma keel, laadige selle mudelipakk üks kord alla
(**36.6–46.3 MB**, SHA-256-ga kontrollitud) ja dikteerige kõikjal — ilma
internetita, ilma kontota ja ilma jälgimiseta. Pärsia ja inglise keel
tarnitakse ühe ühise pakina ja on esiklassi keeled, täieliku RTL-toega.

## ✨ Esiletõstetud omadused

- **73 keelt, 38 mudelipakki** — pärsia ja araabia keelest jaapani,
  hindi, ukraina ja kantoni keelini. Alla laaditakse ainult valitud pakk.
- **Tõeliselt võrguühenduseta** — tuvastamine, hääle aktiivsuse
  tuvastamine, keele tuvastamine ja lõikudeks jagamine töötavad kõik
  seadmes protsessoril.
- **Kiire ja väike** — mõõdetud ~25× reaalajast sülearvuti protsessoril,
  80–95 MB RAM-i, 4 MB CLI, 21 MB töölauarakenduse binaarfail.
- **Süsteemiülene dikteerimine** — globaalne kiirklahv ja teksti
  sisestamine töölaual, tõeline hääleklaviatuur (IME) Androidis ning
  nõuetele vastav rakenduse ja klaviatuurilaienduse voog iOSis.
- **Reaalajas tekst** — voogedastusega osatulemused koos kirjavahemärkide,
  suurtähtedega alustamise, sõnade ajatemplite ja kõnevooru lõpu
  tuvastamisega.
- **Arhitektuurilt privaatne** — telemeetriat pole, analüütikat pole,
  heli üleslaadimist pole, vaikimisi püsivaid salvestisi pole.

## 📊 Mõõdetud jõudlus

Linux x86_64, sünteetiline puhas kõne (tegeliku mikrofoni täpsus on veel
mõõtmata — sünteetiline kõne on lihtsam):

| Test | Tulemus |
|---|---|
| Pärsia keel, 8.2 s klipp | sõnatäpne 318 ms-ga (RTF 0.039), keele tuvastus p = 0.955 |
| Inglise keel, 6.8 s klipp | sõnatäpne 383 ms-ga (RTF 0.056) |
| Mudeli laadimine | 0.3–0.9 s |
| Tipp-RAM (koos VAD + LID-iga) | 80–95 MB |
| Pärsia + inglise paki allalaadimine | kokku 36.6 MB |

TinyASR-i ülesvoolu võrdlustestid (mitte meie omad): pärsia keele FLEURS
WER 5.5, inglise keele FLEURS WER 7.8. Üksikasjad:
[TinyASR-i valideerimine](tinyasr-validation.md).

## 🖥️ Platvormid ja olek

Varajane arendus (0.2.0, avaldamata). Testitõendid on ausalt märgistatud —
kompileeritud ei ole sama mis füüsiliselt testitud.

| Osa | Olek |
|---|---|
| TinyASR-i mootori valideerimine (fa/en) | ✅ mõõdetud Linux x86_64-l |
| Rusti tuum (mudelihaldur, heli, tekst, salvestus) | ✅ ühiku- + integratsioonitestid |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ otsast lõpuni Linuxil |
| Töölauarakendus (Tauri 2, tume fa/en RTL kasutajaliides, kõigi keelte valik) | ✅ ehitub CI-s; tegeliku mikrofoni/sisestamise testimine ootel |
| Androidi rakendus + hääle-IME-klaviatuur | 🟡 kood valmis, CI kompileerimisvärav |
| iOSi rakendus + klaviatuurilaiendus | 🟡 kood valmis, allkirjastamata simulaatori ehitus CI-s |
| CI/CD (testid, paketid, APK/AAB, sildistatud väljalasked) | ✅ töövood töötavad |

Midagi pole avaldatud Google Plays ega App Store'is.

## 🏗️ Kuidas see töötab

```mermaid
flowchart LR
    Mic["🎤 Mikrofon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>keele tuvastus"]
    LID --> ASR["TinyASR INT4<br/>voogedastus + lõplik käik"]
    ASR --> Text["Kirjavahemärgid · ajatemplid<br/>sõnastik · normaliseerimine"]
    Text --> Out["⌨️ Sisestamine igasse rakendusse"]
    Models["📦 Mudelipakk 36.6–46.3 MB<br/>kinnitatud + SHA-256"] -.-> ASR
```

- **Mootor:** TinyASR (kaasa pandud, Apache-2.0). Täpselt üks keel
  iga tuvastuse kohta; „auto“ käivitab esmalt keele tuvastamise.
- **Mudelid:** laaditakse üks kord alla Hugging Face'ist
  (`TelegramMessenger/TinyASR`), kinnitatud versioonini failis
  [`models/manifest.json`](../../models/manifest.json), jätkatavad,
  kontrollsumma abil kontrollitud, aatomiliselt paigaldatud. Toetatud on
  ka käsitsi/võrguühenduseta paigaldamine kohalikest failidest.
- **Töölaud:** globaalne kiirklahv (Alt+Space), kus platvorm seda lubab,
  süsteemisalv, sisestamine lõikelaua varuvariandiga. **Waylandil**
  kontrollib globaalseid kiirklahve kompositor — siduge selle asemel
  kompositori kiirklahv käsuga `avatype --toggle`.
- **Android:** natiivne rakendus ja tõeline hääleklaviatuur, mille valite
  süsteemisätetes; dikteeritud tekst kinnitatakse igasse väljale.
- **iOS:** klaviatuurilaiendustel pole juurdepääsu mikrofonile (Apple'i
  piirang, mida kunagi ei mööduta). Salvestage AvaType'i rakenduses;
  klaviatuurilaiendus sisestab teksti jagatud App Groupi kaudu.

## 🚀 Lähtekoodist ehitamine

```sh
# Tuum + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en pakk
cargo run --release -p avatype-cli -- download-model de     # ükskõik milline 38 pakist
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Töölaud (Linuxil on vaja WebKitGTK-d, vaadake platvormimärkmeid)
cd apps/desktop && npm ci && npm run tauri dev
```

Android vajab NDK-d ja `cargo-ndk`-d; iOS vajab Xcode'i ja XcodeGen-i.
Vaadake [arhitektuuri](architecture.md) ja
[platvormimärkmeid](platforms.md).

## 📚 Dokumentatsioon

Täielik dokumentatsioon **kõigis 73 keeles** — avage oma keel ülal või
alustage inglise keelest:

- [Uuring: võrreldavad projektid](research.md)
- [Arhitektuur](architecture.md)
- [TinyASR-i valideerimine](tinyasr-validation.md)
- [Platvormimärkmed ja piirangud](platforms.md)
- [Privaatsus](privacy.md)
- [Veaotsing](troubleshooting.md)
- [Inseneriaruanne](engineering-report.md)

## 🔒 Privaatsus

Kontot pole, pilve pole, API-võtmeid pole, telemeetriat ega analüütikat
pole, heli üleslaadimist pole, taustavõrgutegevust pole. Ainus võrgutegevus
on ühekordne mudeli allalaadimine, mille ise alustate. Vaadake
[privaatsust](privacy.md).

## 📄 Litsents

Apache-2.0 (vaadake [LICENSE](../../LICENSE)). TinyASR-i kood ja
mudelid on Apache-2.0; Silero VAD on MIT; TinyASR-i treeningandmed
(YODAS v3) on CC BY 3.0. Täielik viitamine failis [NOTICE](../../NOTICE).

## 🤝 Kaastöö

Vaadake [CONTRIBUTING.md](../../CONTRIBUTING.md). Tõlkeparandused ükskõik
millise 73 keele jaoks on väga oodatud; platvormiväited vajavad märgistatud
testitõendeid (kompileeritud / ühik / integratsioon / emulaator /
füüsiline).

_See on esialgne/masintõlge ja selle parandamine on teretulnud._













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
