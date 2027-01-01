<div align="center">

# 🎙️ AvaType

### Talinnsláttur án nets á 73 tungumálum — ókeypis, opinn hugbúnaður, friðhelgi innbyggð í hönnunina

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Enginn reikningur · Ekkert ský · Enginn API-lykill · Engin áskrift · Engin fjarvöktun (telemetry)**

Röddin þín fer aldrei af tækinu þínu.

</div>

<details>
<summary>🌍 Lestu þessa síðu á þínu tungumáli (73 tungumál)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType er ókeypis forrit með opnum frumkóða fyrir **talinnslátt sem virkar fyrst og fremst án nets** á Linux, Windows, macOS, Android og iOS, knúið af [TinyASR](https://github.com/dkaraush/tinyasr) INT4-líkönum Telegram. Veldu tungumálið þitt, sæktu líkanapakka þess einu sinni (**36.6–46.3 MB**, staðfestur með SHA-256) og dikteraðu hvar sem er — án internets, án reiknings og án rakningar. Persneska og enska fylgja í einum sameinuðum pakka og njóta fulls forgangs, með fullum stuðningi við RTL (texta frá hægri til vinstri).

## ✨ Helstu eiginleikar

- **73 tungumál, 38 líkanapakkar** — frá persnesku og arabísku til japönsku, hindí, úkraínsku og kantónísku. Aðeins pakkinn sem þú velur er sóttur.
- **Raunverulega án nets** — talgreining, greining talvirkni (VAD), tungumálagreining og skipting í málsgreinar keyra allt á tækinu sjálfu, á örgjörvanum.
- **Hratt og lítið** — mælt um það bil 25× rauntími á fartölvuörgjörva, 80–95 MB vinnsluminni (RAM), 4 MB CLI, 21 MB skjáborðsforrit.
- **Uppskrift alls staðar í kerfinu** — almennur flýtilykill og textainnsetning á skjáborði, raunverulegt tal-lyklaborð (IME) á Android og samhæft flæði með forriti og lyklaborðsviðbót á iOS.
- **Texti í rauntíma** — streymandi bráðabirgðaniðurstöður með greinarmerkjum, hástöfum, tímasetningum orða og greiningu á lokum tals.
- **Friðhelgi samkvæmt uppbyggingu** — engin fjarvöktun, engin greiningartól, engin hljóðupphleðsla, engar varanlegar upptökur sjálfgefið.

## 📊 Mæld afköst

Linux x86_64, tilbúið hreint tal (nákvæmni með raunverulegum hljóðnema á eftir að mæla — tilbúið tal er auðveldara):

| Próf | Niðurstaða |
|---|---|
| Persneska, 8.2 s klippa | orðrétt á 318 ms (RTF 0.039), tungumálagreining p = 0.955 |
| Enska, 6.8 s klippa | orðrétt á 383 ms (RTF 0.056) |
| Hleðsla líkans | 0.3–0.9 s |
| Hámarksvinnsluminni (þ.m.t. VAD + LID) | 80–95 MB |
| Niðurhal persnesks + ensks pakka | 36.6 MB samtals |

Viðmið TinyASR hjá upprunaaðila (ekki okkar): persneska FLEURS WER 5.5, enska FLEURS WER 7.8. Nánar: [Staðfesting á TinyASR](tinyasr-validation.md).

## 🖥️ Kerfi og staða

Snemma í þróun (0.2.0, ekki enn gefið út). Prófunargögn eru merkt af hreinskilni — það að kóði þýðist (compiles) er ekki það sama og að hann hafi verið prófaður á raunverulegum búnaði.

| Hluti | Staða |
|---|---|
| Staðfesting á TinyASR-vélinni (fa/en) | ✅ mælt á Linux x86_64 |
| Rust-kjarni (líkanastjóri, hljóð, texti, geymsla) | ✅ eininga- og samþættingarpróf |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ heildarpróf (end-to-end) á Linux |
| Skjáborðsforrit (Tauri 2, dökkt fa/en RTL-viðmót, tungumálaval fyrir öll tungumál) | ✅ byggist í CI; prófun með raunverulegum hljóðnema/innsetningu eftir |
| Android-forrit + tal-IME-lyklaborð | 🟡 kóði tilbúinn, þýðingarhlið í CI |
| iOS-forrit + lyklaborðsviðbót | 🟡 kóði tilbúinn, óundirrituð hermibygging í CI |
| CI/CD (próf, pakkar, APK/AAB, merktar útgáfur) | ✅ vinnuflæði virk |

Ekkert er gefið út á Google Play eða App Store.

## 🏗️ Hvernig þetta virkar

```mermaid
flowchart LR
    Mic["🎤 Hljóðnemi<br/>16 kHz einhljóma"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>tungumálagreining"]
    LID --> ASR["TinyASR INT4<br/>streymi + lokaumferð"]
    ASR --> Text["Greinarmerki · tímasetningar<br/>orðabók · stöðlun"]
    Text --> Out["⌨️ Setja inn í hvaða forrit sem er"]
    Models["📦 Líkanapakki 36.6–46.3 MB<br/>fastur + SHA-256"] -.-> ASR
```

- **Vél:** TinyASR (innifalið í verkefninu, Apache-2.0). Nákvæmlega eitt tungumál í hverri greiningu; „auto“ keyrir tungumálagreiningu fyrst.
- **Líkön:** sótt einu sinni frá Hugging Face (`TelegramMessenger/TinyASR`), fest við ákveðna endurskoðun í [`models/manifest.json`](../../models/manifest.json), hægt að halda áfram niðurhali, staðfest með gátsummu og sett upp á atómískan hátt. Handvirk uppsetning án nets úr staðbundnum skrám er studd.
- **Skjáborð:** almennur flýtilykill (Alt+Space) þar sem kerfið leyfir, bakki (tray) og innsetning með klippiborði sem varaúrræði. Á **Wayland** eru almennir flýtivísar stjórnaðir af gluggastjóranum (compositor) — bindu þá flýtivís gluggastjórans við `avatype --toggle` í staðinn.
- **Android:** innbyggt forrit auk raunverulegs tal-lyklaborðs sem þú velur í kerfisstillingum; dikteraður texti fer inn í hvaða reit sem er.
- **iOS:** lyklaborðsviðbætur geta ekki notað hljóðnemann (takmörkun Apple, aldrei sniðgengin). Taktu upp í AvaType-forritinu; lyklaborðsviðbótin setur textann inn í gegnum sameiginlegan App Group.

## 🚀 Byggja úr frumkóða

```sh
# Kjarni + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en pakki
cargo run --release -p avatype-cli -- download-model de     # einhver af 38 pökkum
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Skjáborð (WebKitGTK þarf á Linux, sjá athugasemdir um kerfi)
cd apps/desktop && npm ci && npm run tauri dev
```

Android þarf NDK og `cargo-ndk`; iOS þarf Xcode og XcodeGen. Sjá [uppbyggingu](architecture.md) og [athugasemdir um kerfi](platforms.md).

## 📚 Skjöl

Full skjöl á **öllum 73 tungumálunum** — opnaðu tungumálið þitt hér að ofan, eða byrjaðu á ensku:

- [Rannsókn: sambærileg verkefni](research.md)
- [Uppbygging](architecture.md)
- [Staðfesting á TinyASR](tinyasr-validation.md)
- [Athugasemdir um kerfi og takmarkanir](platforms.md)
- [Friðhelgi](privacy.md)
- [Úrræðaleit](troubleshooting.md)
- [Verkfræðiskýrsla](engineering-report.md)

## 🔒 Friðhelgi

Enginn reikningur, ekkert ský, engir API-lyklar, engin fjarvöktun eða greiningartól, engin hljóðupphleðsla, engin netvirkni í bakgrunni. Eina netvirknin er einu sinni niðurhal líkansins sem þú ræsir sjálf/ur. Sjá [friðhelgi](privacy.md).

## 📄 Leyfi

Apache-2.0 (sjá [LICENSE](../../LICENSE)). Kóði og líkön TinyASR eru Apache-2.0; Silero VAD er MIT; þjálfunargögn TinyASR (YODAS v3) eru CC BY 3.0. Fullar heimildatilvísanir í [NOTICE](../../NOTICE).

## 🤝 Framlög

Sjá [CONTRIBUTING.md](../../CONTRIBUTING.md). Úrbætur á þýðingum fyrir eitthvert af 73 tungumálunum eru mjög velkomnar; fullyrðingar um kerfi þurfa merkt prófunargögn (þýtt / eininga / samþættingar / hermi / raunverulegur búnaður).

_Þessi þýðing er upphafleg/vélþýdd; tillögur til úrbóta eru velkomnar._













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
