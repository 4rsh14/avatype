<div align="center">

# 🎙️ AvaType

### Neprisijungus veikiantis balso rašymas 73 kalbomis — nemokamas, atvirojo kodo, privatus pagal savo sandarą

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Jokios paskyros · Jokios debesijos · Jokio API rakto · Jokios prenumeratos · Jokios telemetrijos**

Jūsų balsas niekada nepalieka jūsų įrenginio.

</div>

<details>
<summary>🌍 Skaitykite šį puslapį savo kalba (73 kalbos)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType yra nemokama, atvirojo kodo, **pirmiausia neprisijungus veikianti balso rašymo** programėlė, skirta Linux, Windows, macOS, Android ir iOS sistemoms, naudojanti Telegram [TinyASR](https://github.com/dkaraush/tinyasr) INT4 modelius. Pasirinkite savo kalbą, vieną kartą atsisiųskite jos modelio paketą (**36.6–46.3 MB**, patikrintą SHA-256) ir diktuokite bet kur — be interneto, be paskyros ir be sekimo. Persų ir anglų kalbos pateikiamos viename bendrame pakete ir yra pirmailės, su visapusišku RTL palaikymu.

## ✨ Svarbiausios savybės

- **73 kalbos, 38 modelių paketai** — nuo persų ir arabų iki japonų, hindi, ukrainiečių ir kantoniečių kalbų. Atsisiunčiamas tik jūsų pasirinktas paketas.
- **Iš tiesų neprisijungus** — atpažinimas, balso aktyvumo aptikimas, kalbos identifikavimas ir skirstymas pastraipomis vyksta įrenginyje, naudojant CPU.
- **Greita ir maža** — išmatuota ~25× realaus laiko sparta nešiojamojo kompiuterio CPU, 80–95 MB RAM, 4 MB CLI, 21 MB darbalaukio dvejetainis failas.
- **Diktavimas visoje sistemoje** — visuotinis spartusis klavišas ir teksto įterpimas darbalaukyje, tikra balso klaviatūra (IME) Android sistemoje ir reikalavimus atitinkantis programėlės + klaviatūros plėtinio srautas iOS sistemoje.
- **Tekstas gyvai** — srautiniai daliniai rezultatai su skyryba, didžiosiomis raidėmis, žodžių laiko žymomis ir pasisakymo pabaigos aptikimu.
- **Privatu pagal architektūrą** — jokios telemetrijos, jokios analitikos, jokio garso įkėlimo, pagal numatytuosius nustatymus jokių išsaugomų įrašų.

## 📊 Išmatuotas našumas

Linux x86_64, sintetinė švari kalba (tikslumas su tikru mikrofonu dar turi būti išmatuotas — sintetinė kalba yra lengvesnė):

| Testas | Rezultatas |
|---|---|
| Persų kalba, 8.2 s įrašas | be klaidų per 318 ms (RTF 0.039), kalbos ID p = 0.955 |
| Anglų kalba, 6.8 s įrašas | be klaidų per 383 ms (RTF 0.056) |
| Modelio įkėlimas | 0.3–0.9 s |
| Didžiausias RAM naudojimas (įsk. VAD + LID) | 80–95 MB |
| Persų + anglų paketo atsisiuntimas | iš viso 36.6 MB |

TinyASR kūrėjų testai (ne mūsų): persų FLEURS WER 5.5, anglų FLEURS WER 7.8. Išsamiau: [TinyASR patikrinimas](tinyasr-validation.md).

## 🖥️ Platformos ir būsena

Ankstyvas kūrimas (0.2.0, dar neišleista). Testų įrodymai žymimi sąžiningai — sukompiliuota nėra tas pats, kas fiziškai išbandyta.

| Dalis | Būsena |
|---|---|
| TinyASR variklio patikrinimas (fa/en) | ✅ išmatuota Linux x86_64 sistemoje |
| Rust branduolys (modelių tvarkyklė, garsas, tekstas, saugykla) | ✅ vienetų + integravimo testai |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ nuo pradžios iki galo Linux sistemoje |
| Darbalaukio programėlė (Tauri 2, tamsi fa/en RTL sąsaja, visų kalbų pasirinkimas) | ✅ kompiliuojama CI; tikro mikrofono / įterpimo bandymai dar laukia |
| Android programėlė + balso IME klaviatūra | 🟡 kodas baigtas, CI kompiliavimo vartai |
| iOS programėlė + klaviatūros plėtinys | 🟡 kodas baigtas, nepasirašyta simuliatoriaus versija CI |
| CI/CD (testai, paketai, APK/AAB, žymėtos laidos) | ✅ darbo eigų procesai veikia |

Nieko nepaskelbta Google Play ar App Store parduotuvėse.

## 🏗️ Kaip tai veikia

```mermaid
flowchart LR
    Mic["🎤 Mikrofonas<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>kalbos ID"]
    LID --> ASR["TinyASR INT4<br/>srautinis + galutinis apdorojimas"]
    ASR --> Text["Skyryba · laiko žymos<br/>žodynas · normalizavimas"]
    Text --> Out["⌨️ Įterpti į bet kurią programėlę"]
    Models["📦 Modelio paketas 36.6–46.3 MB<br/>užfiksuotas + SHA-256"] -.-> ASR
```

- **Variklis:** TinyASR (įtrauktas į repozitoriją, Apache-2.0). Vienam atpažinimui — lygiai viena kalba; režimas „auto“ pirmiausia atlieka kalbos identifikavimą.
- **Modeliai:** vieną kartą atsisiunčiami iš Hugging Face (`TelegramMessenger/TinyASR`), užfiksuoti pagal commit'ą faile [`models/manifest.json`](../../models/manifest.json), atsisiuntimą galima tęsti, kontrolinė suma patikrinama, diegiama atomiškai. Palaikomas rankinis / neprisijungus atliekamas diegimas iš vietinių failų.
- **Darbalaukis:** visuotinis spartusis klavišas (Alt+Space), kur platforma tai leidžia, sistemos dėklas, įterpimas su iškarpinės atsarginiu variantu. **Wayland** aplinkoje visuotinius sparčiuosius klavišus valdo kompozitorius — vietoj to susiekite kompozitoriaus spartųjį klavišą su `avatype --toggle`.
- **Android:** natyvi programėlė ir tikra balso klaviatūra, kurią pasirenkate sistemos nustatymuose; padiktuotas tekstas įrašomas į bet kurį lauką.
- **iOS:** klaviatūros plėtiniai negali pasiekti mikrofono (Apple apribojimas, niekada neapeinamas). Įrašykite AvaType programėlėje; klaviatūros plėtinys įterpia tekstą per bendrą App Group.

## 🚀 Kūrimas iš šaltinio kodo

```sh
# Branduolys + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en paketas
cargo run --release -p avatype-cli -- download-model de     # bet kuris iš 38 paketų
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Darbalaukis (Linux sistemoje reikalingas WebKitGTK, žr. platformų pastabas)
cd apps/desktop && npm ci && npm run tauri dev
```

Android sistemai reikia NDK ir `cargo-ndk`; iOS sistemai reikia Xcode ir XcodeGen. Žr. [architektūrą](architecture.md) ir [platformų pastabas](platforms.md).

## 📚 Dokumentacija

Visa dokumentacija **visomis 73 kalbomis** — atidarykite savo kalbą aukščiau arba pradėkite nuo anglų kalbos:

- [Tyrimas: palyginami projektai](research.md)
- [Architektūra](architecture.md)
- [TinyASR patikrinimas](tinyasr-validation.md)
- [Platformų pastabos ir apribojimai](platforms.md)
- [Privatumas](privacy.md)
- [Problemų sprendimas](troubleshooting.md)
- [Inžinerinė ataskaita](engineering-report.md)

## 🔒 Privatumas

Jokios paskyros, jokios debesijos, jokių API raktų, jokios telemetrijos ar analitikos, jokio garso įkėlimo, jokio tinklo naudojimo fone. Vienintelė tinklo veikla — vienkartinis modelio atsisiuntimas, kurį pradedate jūs. Žr. [privatumą](privacy.md).

## 📄 Licencija

Apache-2.0 (žr. [LICENSE](../../LICENSE)). TinyASR kodas ir modeliai platinami pagal Apache-2.0; Silero VAD — pagal MIT; TinyASR mokymo duomenys (YODAS v3) — pagal CC BY 3.0. Visas priskyrimas faile [NOTICE](../../NOTICE).

## 🤝 Prisidėjimas

Žr. [CONTRIBUTING.md](../../CONTRIBUTING.md). Bet kurios iš 73 kalbų vertimo patobulinimai labai laukiami; teiginiams apie platformas reikia pažymėtų testų įrodymų (sukompiliuota / vienetų / integravimo / emuliatorius / fizinis įrenginys).

---

_Tai preliminarus / mašininis vertimas; patobulinimai labai laukiami._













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
