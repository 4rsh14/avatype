<div align="center">

# 🎙️ AvaType

### Афлайн-галасавы ўвод для 73 моў — бясплатна, з адкрытым кодам, прыватна па сваёй канструкцыі

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Без уліковага запісу · Без воблака · Без API-ключа · Без падпіскі · Без тэлеметрыі**

Ваш голас ніколі не пакідае вашу прыладу.

</div>

<details>
<summary>🌍 Прачытайце гэтую старонку на вашай мове (73 мовы)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType — гэта бясплатны, з адкрытым зыходным кодам дадатак для
**галасавога ўводу, які ў першую чаргу працуе афлайн**, для Linux,
Windows, macOS, Android і iOS на аснове мадэляў INT4
[TinyASR](https://github.com/dkaraush/tinyasr) ад Telegram. Выберыце
вашу мову, адзін раз загрузіце яе пакет мадэлі (**36.6–46.3 МБ**, з праверкай
SHA-256) — і дыктуйце ўсюды, без інтэрнэту, без уліковага запісу і без
сачэння. Персідская і англійская мовы пастаўляюцца ў адным агульным
пакеце і маюць першачарговую падтрымку, у тым ліку поўную падтрымку RTL.

## ✨ Галоўныя магчымасці

- **73 мовы, 38 пакетаў мадэляў** — ад персідскай і арабскай да
  японскай, хіндзі, украінскай і кантонскай. Загружаецца толькі той
  пакет, які вы выбралі.
- **Сапраўды афлайн** — распазнаванне, выяўленне галасавой актыўнасці,
  вызначэнне мовы і разбіўка на абзацы працуюць на самой прыладзе, на CPU.
- **Хутка і кампактна** — вымерана ~25× рэальнага часу на працэсары
  ноўтбука, 80–95 МБ аператыўнай памяці, CLI на 4 МБ, настольны
  выканальны файл на 21 МБ.
- **Дыктоўка па ўсёй сістэме** — глабальная гарачая клавіша і ўстаўка
  тэксту на настольным камп'ютары, сапраўдная галасавая клавіятура
  (IME) на Android і карэктны сцэнарый «дадатак + пашырэнне клавіятуры»
  на iOS.
- **Тэкст у жывым рэжыме** — патоковыя частковыя вынікі з пунктуацыяй,
  вялікімі літарамі, часавымі меткамі слоў і выяўленнем канца рэплікі.
- **Прыватнасць па архітэктуры** — без тэлеметрыі, без аналітыкі, без
  загрузкі аўдыя на сервер, па змаўчанні без пастаянных запісаў.

## 📊 Вымераная прадукцыйнасць

Linux x86_64, сінтэтычнае чыстае маўленне (дакладнасць з рэальным
мікрафонам яшчэ трэба вымераць — сінтэтычнае маўленне лягчэйшае):

| Тэст | Вынік |
|---|---|
| Персідская, фрагмент 8,2 с | слова ў слова за 318 мс (RTF 0,039), вызначэнне мовы p = 0,955 |
| Англійская, фрагмент 6,8 с | слова ў слова за 383 мс (RTF 0,056) |
| Загрузка мадэлі | 0,3–0,9 с |
| Пікавае спажыванне аператыўнай памяці (уключаючы VAD + LID) | 80–95 МБ |
| Загрузка пакета «персідская + англійская» | 36,6 МБ усяго |

Бэнчмаркі TinyASR ад распрацоўшчыкаў (не нашы): персідская FLEURS
WER 5,5, англійская FLEURS WER 7,8. Падрабязнасці:
[Праверка TinyASR](tinyasr-validation.md).

## 🖥️ Платформы і статус

Рання распрацоўка (0,1.0, яшчэ не выпушчана). Доказы тэставання
пазначаны сумленна — «скампілявана» не азначае «праверавана фізічна».

| Кампанент | Стан |
|---|---|
| Праверка рухавіка TinyASR (fa/en) | ✅ вымерана на Linux x86_64 |
| Ядро на Rust (менеджар мадэляў, аўдыя, тэкст, сховішча) | ✅ модульныя + інтэграцыйныя тэсты |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ скразная праверка на Linux |
| Настольны дадатак (Tauri 2, цёмны інтэрфейс fa/en з RTL, выбар усіх моў) | ✅ збіраецца ў CI; тэставанне рэальнага мікрафона/устаўкі яшчэ наперадзе |
| Дадатак Android + галасавая клавіятура IME | 🟡 код завершаны, кампіляцыйны кантроль у CI |
| Дадатак iOS + пашырэнне клавіятуры | 🟡 код завершаны, непадпісаная зборка для сімулятара ў CI |
| CI/CD (тэсты, пакеты, APK/AAB, рэлізы з тэгамі) | ✅ працоўныя працэсы дзейнічаюць |

Нічога не апублікавана ў Google Play або App Store.

## 🏗️ Як гэта працуе

```mermaid
flowchart LR
    Mic["🎤 Мікрафон<br/>16 кГц, мона"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>вызначэнне мовы"]
    LID --> ASR["TinyASR INT4<br/>паток + фінальны праход"]
    ASR --> Text["Пунктуацыя · часавыя меткі<br/>слоўнік · нармалізацыя"]
    Text --> Out["⌨️ Устаўка ў любы дадатак"]
    Models["📦 Пакет мадэлі 36.6–46.3 МБ<br/>зафіксаваны + SHA-256"] -.-> ASR
```

- **Рухавік:** TinyASR (уключаны ў рэпазіторый, Apache-2.0).
  Дакладна адна мова на адно распазнаванне; рэжым «auto» спачатку
  запускае вызначэнне мовы.
- **Мадэлі:** адзін раз загружаюцца з Hugging Face
  (`TelegramMessenger/TinyASR`), зафіксаваны па коміце ў
  [`models/manifest.json`](../../models/manifest.json), з магчымасцю
  працягу загрузкі, праверкай кантрольнай сумы і атамнай устаноўкай.
  Падтрымліваецца ручная/афлайн-устаноўка з лакальных файлаў.
- **Настольны камп'ютар:** глабальная гарачая клавіша (Alt+Space), дзе
  платформа гэта дазваляе, сістэмны трэй, устаўка з рэзервовым
  варыянтам праз буфер абмену. У **Wayland** глабальныя спалучэнні
  кантралюе кампазітар — замест гэтага прывяжыце спалучэнне
  кампазітара да `avatype --toggle`.
- **Android:** натыўны дадатак плюс сапраўдная галасавая клавіятура,
  якую вы выбіраеце ў сістэмных наладах; прадыктаваны тэкст
  устаўляецца ў любое поле.
- **iOS:** пашырэнні клавіятуры не маюць доступу да мікрафона
  (абмежаванне Apple, якое ніколі не абыходзіцца). Запісвайце ў
  дадатку AvaType; пашырэнне клавіятуры ўстаўляе тэкст праз агульную
  App Group.

## 🚀 Зборка з зыходнага кода

```sh
# Ядро + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # пакет fa+en
cargo run --release -p avatype-cli -- download-model de     # любы з 38 пакетаў
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Настольны дадатак (на Linux патрэбен WebKitGTK, гл. заўвагі па платформах)
cd apps/desktop && npm ci && npm run tauri dev
```

Для Android патрэбны NDK і `cargo-ndk`; для iOS — Xcode і XcodeGen.
Гл. [архітэктуру](architecture.md) і
[заўвагі па платформах](platforms.md).

## 📚 Дакументацыя

Поўная дакументацыя на **ўсіх 73 мовах** — адкрыйце вашу мову вышэй
або пачніце з англійскай:

- [Даследаванне: параўнальныя праекты](research.md)
- [Архітэктура](architecture.md)
- [Праверка TinyASR](tinyasr-validation.md)
- [Заўвагі па платформах і абмежаванні](platforms.md)
- [Прыватнасць](privacy.md)
- [Вырашэнне праблем](troubleshooting.md)
- [Інжынерная справаздача](engineering-report.md)

## 🔒 Прыватнасць

Без уліковага запісу, без воблака, без API-ключоў, без тэлеметрыі і
аналітыкі, без загрузкі аўдыя на сервер, без фонавай сеткавай
актыўнасці. Адзіная сеткавая актыўнасць — аднаразовая загрузка
мадэлі, якую запускаеце вы самі. Гл. [прыватнасць](privacy.md).

## 📄 Ліцэнзія

Apache-2.0 (гл. [LICENSE](../../LICENSE)). Код і мадэлі TinyASR
распаўсюджваюцца па Apache-2.0; Silero VAD — па MIT; навучальныя
даныя TinyASR (YODAS v3) — па CC BY 3.0. Поўнае ўказанне аўтарства — у
[NOTICE](../../NOTICE).

## 🤝 Удзел у распрацоўцы

Гл. [CONTRIBUTING.md](../../CONTRIBUTING.md). Паляпшэнні перакладаў
для любой з 73 моў вельмі вітаюцца; сцвярджэнні пра платформы патрабуюць
пазначаных доказаў тэставання (скампілявана / модульна / інтэграцыйна /
эмулятар / фізічна).

_Гэта папярэдні/машынны пераклад; паляпшэнні вельмі вітаюцца._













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
