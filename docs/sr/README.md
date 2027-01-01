<div align="center">

# 🎙️ AvaType

### Гласовно куцање без интернета за 73 језика — бесплатно, отвореног кода, приватно по дизајну

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Без налога · Без облака · Без API кључа · Без претплате · Без телеметрије**

Ваш глас никада не напушта ваш уређај.

</div>

<details>
<summary>🌍 Прочитајте ову страницу на свом језику (73 језика)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType је бесплатна апликација отвореног кода за **гласовно куцање са првенством рада без интернета** за Linux, Windows, macOS, Android и iOS, покретана Telegram-овим [TinyASR](https://github.com/dkaraush/tinyasr) INT4 моделима. Изаберите свој језик, једном преузмите његов пакет модела (**36.6–46.3 MB**, проверено SHA-256 збиром) и диктирајте било где — без интернета, без налога и без праћења. Персијски и енглески испоручују се у једном комбинованом пакету и подржани су као првокласни, са пуном RTL подршком.

## ✨ Најважније карактеристике

- **73 језика, 38 пакета модела** — од персијског и арапског до јапанског, хиндија, украјинског и кантонског. Преузима се само пакет који изаберете.
- **Заиста без интернета** — препознавање, детекција гласовне активности, идентификација језика и подела на пасусе све ради на уређају, на CPU-у.
- **Брзо и мало** — измерено ~25× брже од реалног времена на CPU-у лаптопа, 80–95 MB RAM-а, CLI од 4 MB, бинарна датотека за десктоп од 21 MB.
- **Диктирање у целом систему** — глобална пречица и уметање текста на десктопу, права гласовна тастатура (IME) на Android-у и усклађен ток апликације и проширења тастатуре на iOS-у.
- **Текст уживо** — делимични резултати у стримовању са интерпункцијом, великим словима, временским ознакама речи и детекцијом краја исказа.
- **Приватно по архитектури** — без телеметрије, без аналитике, без отпремања звука, без трајних снимака по подразумеваној вредности.

## 📊 Измерене перформансе

Linux x86_64, синтетички чист говор (тачност са правим микрофоном тек треба измерити — синтетички говор је лакши):

| Тест | Резултат |
|---|---|
| Персијски, снимак од 8.2 s | савршено по речима за 318 ms (RTF 0.039), идентификација језика p = 0.955 |
| Енглески, снимак од 6.8 s | савршено по речима за 383 ms (RTF 0.056) |
| Учитавање модела | 0.3–0.9 s |
| Вршна потрошња RAM-а (укључујући VAD + LID) | 80–95 MB |
| Преузимање пакета персијски + енглески | укупно 36.6 MB |

Узводни TinyASR бенчмарци (нису наши): персијски FLEURS WER 5.5, енглески FLEURS WER 7.8. Детаљи: [Валидација TinyASR-а](tinyasr-validation.md).

## 🖥️ Платформе и статус

Рани развој (0.2.0, још није објављено). Докази о тестирању означени су поштено — компајлирано није исто што и физички тестирано.

| Део | Стање |
|---|---|
| Валидација TinyASR мотора (fa/en) | ✅ измерено на Linux x86_64 |
| Rust језгро (менаџер модела, звук, текст, складиште) | ✅ јединични + интеграциони тестови |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ од почетка до краја на Linux-у |
| Десктоп апликација (Tauri 2, тамни fa/en RTL интерфејс, бирач свих језика) | ✅ гради се у CI-у; право тестирање микрофона/уметања на чекању |
| Android апликација + гласовна IME тастатура | 🟡 код завршен, CI капија за компајлирање |
| iOS апликација + проширење тастатуре | 🟡 код завршен, непотписана градња за симулатор у CI-у |
| CI/CD (тестови, пакети, APK/AAB, означена издања) | ✅ токови рада су активни |

Ништа није објављено на Google Play-у или App Store-у.

## 🏗️ Како ради

```mermaid
flowchart LR
    Mic["🎤 Микрофон<br/>16 kHz моно"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>идентификација језика"]
    LID --> ASR["TinyASR INT4<br/>стримовање + завршни пролаз"]
    ASR --> Text["Интерпункција · временске ознаке<br/>речник · нормализација"]
    Text --> Out["⌨️ Уметање у било коју апликацију"]
    Models["📦 Пакет модела 36.6–46.3 MB<br/>фиксиран + SHA-256"] -.-> ASR
```

- **Мотор:** TinyASR (уграђен у репозиторијум, Apache-2.0). Тачно један језик по препознавању; „auto“ прво покреће идентификацију језика.
- **Модели:** преузимају се једном са Hugging Face-а (`TelegramMessenger/TinyASR`), фиксирани на комит у [`models/manifest.json`](../../models/manifest.json), са могућношћу наставка, провером контролног збира и атомском инсталацијом. Подржана је и ручна/офлајн инсталација из локалних датотека.
- **Десктоп:** глобална пречица (Alt+Space) где платформа то дозвољава, системска трака (tray), уметање са резервним копирањем у clipboard. На **Wayland-у** глобалне пречице контролише композитор — уместо тога повежите пречицу композитора са `avatype --toggle`.
- **Android:** нативна апликација плус права гласовна тастатура коју бирате у системским подешавањима; диктирани текст уписује се у било које поље.
- **iOS:** проширења тастатуре не могу да приступе микрофону (Apple-ово ограничење, никада се не заобилази). Снимајте у AvaType апликацији; проширење тастатуре умеће текст преко дељене App Group.

## 🚀 Градња из изворног кода

```sh
# Језгро + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en пакет
cargo run --release -p avatype-cli -- download-model de     # било који од 38 пакета
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Десктоп (на Linux-у је потребан WebKitGTK, погледајте белешке о платформама)
cd apps/desktop && npm ci && npm run tauri dev
```

Android-у су потребни NDK и `cargo-ndk`; iOS-у су потребни Xcode и XcodeGen. Погледајте [архитектуру](architecture.md) и [белешке о платформама](platforms.md).

## 📚 Документација

Потпуна документација на **свих 73 језика** — отворите свој језик изнад или почните од енглеског:

- [Истраживање: упоредиви пројекти](research.md)
- [Архитектура](architecture.md)
- [Валидација TinyASR-а](tinyasr-validation.md)
- [Белешке о платформама и ограничења](platforms.md)
- [Приватност](privacy.md)
- [Решавање проблема](troubleshooting.md)
- [Инжењерски извештај](engineering-report.md)

## 🔒 Приватност

Без налога, без облака, без API кључева, без телеметрије или аналитике, без отпремања звука, без умрежавања у позадини. Једина мрежна активност је једнократно преузимање модела које ви покрећете. Погледајте [приватност](privacy.md).

## 📄 Лиценца

Apache-2.0 (погледајте [LICENSE](../../LICENSE)). TinyASR код и модели су Apache-2.0; Silero VAD је MIT; подаци за обуку TinyASR-а (YODAS v3) су CC BY 3.0. Потпуно навођење аутора у [NOTICE](../../NOTICE).

## 🤝 Доприношење

Погледајте [CONTRIBUTING.md](../../CONTRIBUTING.md). Побољшања превода за било који од 73 језика веома су добродошла; тврдње о платформама захтевају означене доказе о тестирању (компајлирано / јединично / интеграционо / емулатор / физички уређај).

_Овај превод је почетни/машински превод и побољшања су добродошла._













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
