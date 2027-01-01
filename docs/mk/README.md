<div align="center">

# 🎙️ AvaType

### Офлајн гласовно пишување за 73 јазици — бесплатно, со отворен код, приватно по дизајн

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Без сметка · Без облак · Без API-клуч · Без претплата · Без телеметрија**

Вашиот глас никогаш не го напушта вашиот уред.

</div>

<details>
<summary>🌍 Прочитајте ја оваа страница на вашиот јазик (73 јазици)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType е бесплатна апликација со отворен код за **офлајн гласовно пишување** за
Linux, Windows, macOS, Android и iOS, заснована на INT4 моделите
[TinyASR](https://github.com/dkaraush/tinyasr) на Telegram. Изберете го вашиот
јазик, преземете го неговиот пакет со модел еднаш (**36.6–46.3 MB**, проверено со SHA-256),
и диктирајте секаде — без интернет, без сметка и без следење.
Персискиот и англискиот се испорачуваат во еден комбиниран пакет и се целосно
поддржани, со целосна поддршка за RTL.

## ✨ Главни одлики

- **73 јазици, 38 пакети со модели** — од персиски и арапски до
  јапонски, хинди, украински и кантонски. Се презема само пакетот што ќе го изберете.
- **Вистински офлајн** — препознавањето, детекцијата на гласовна активност,
  идентификацијата на јазикот и поделбата на пасуси работат на уредот, на CPU.
- **Брзо и мало** — измерено ~25× побрзо од реално време на CPU на лаптоп,
  80–95 MB RAM, 4 MB CLI, 21 MB извршна датотека за десктоп.
- **Диктирање низ целиот систем** — глобална кратенка и внесување текст на
  десктоп, вистинска гласовна тастатура (IME) на Android и усогласен
  тек на апликација + екстензија за тастатура на iOS.
- **Текст во живо** — делумни резултати во текот на говорот, со интерпункција,
  големи букви, временски ознаки за зборовите и детекција на крај на исказ.
- **Приватно по архитектура** — без телеметрија, без аналитика, без испраќање
  аудио, без трајни снимки по основно поставување.

## 📊 Измерени перформанси

Linux x86_64, синтетички чист говор (точноста со вистински микрофон сè уште
треба да се измери — синтетичкиот говор е полесен):

| Тест | Резултат |
|---|---|
| Персиски, клип од 8.2 s | без грешка во зборовите за 318 ms (RTF 0.039), идентификација на јазикот p = 0.955 |
| Англиски, клип од 6.8 s | без грешка во зборовите за 383 ms (RTF 0.056) |
| Вчитување на моделот | 0.3–0.9 s |
| Врвна потрошувачка на RAM (вклучувајќи VAD + LID) | 80–95 MB |
| Преземање на пакетот персиски + англиски | вкупно 36.6 MB |

Оригинални споредбени тестови на TinyASR (не се наши): персиски FLEURS WER 5.5,
англиски FLEURS WER 7.8. Детали:
[Валидација на TinyASR](tinyasr-validation.md).

## 🖥️ Платформи и статус

Ран развој (0.2.0, сè уште не е објавено). Доказите од тестирањето се означени
чесно — компајлирано не е исто што и физички тестирано.

| Дел | Состојба |
|---|---|
| Валидација на моторот TinyASR (fa/en) | ✅ измерено на Linux x86_64 |
| Јадро во Rust (управување со модели, аудио, текст, складирање) | ✅ единечни + интеграциски тестови |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ од почеток до крај на Linux |
| Десктоп апликација (Tauri 2, темен fa/en RTL интерфејс, избор на сите јазици) | ✅ се гради во CI; тестирањето со вистински микрофон/внесување е во тек |
| Android апликација + гласовна IME тастатура | 🟡 кодот е завршен, CI проверка на компајлирањето |
| iOS апликација + екстензија за тастатура | 🟡 кодот е завршен, непотпишана градба за симулатор во CI |
| CI/CD (тестови, пакети, APK/AAB, означени изданија) | ✅ работните текови се активни |

Ништо не е објавено на Google Play или на App Store.

## 🏗️ Како работи

```mermaid
flowchart LR
    Mic["🎤 Микрофон<br/>16 kHz моно"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>идентификација на јазик"]
    LID --> ASR["TinyASR INT4<br/>стриминг + завршен премин"]
    ASR --> Text["Интерпункција · временски ознаки<br/>речник · нормализација"]
    Text --> Out["⌨️ Внесување во која било апликација"]
    Models["📦 Пакет со модел 36.6–46.3 MB<br/>фиксиран + SHA-256"] -.-> ASR
```

- **Мотор:** TinyASR (вграден во репозиториумот, Apache-2.0). Точно еден
  јазик по препознавање; „auto“ прво ја извршува идентификацијата на јазикот.
- **Модели:** се преземаат еднаш од Hugging Face
  (`TelegramMessenger/TinyASR`), фиксирани на комит во
  [`models/manifest.json`](../../models/manifest.json), со можност за продолжување,
  проверка на контролната сума и атомска инсталација. Поддржана е и
  рачна/офлајн инсталација од локални датотеки.
- **Десктоп:** глобална кратенка (Alt+Space) каде што платформата го дозволува
  тоа, системска лента и внесување со резервно користење на таблата со исечоци. На **Wayland**
  глобалните кратенки ги контролира композиторот — наместо тоа, поврзете
  кратенка на композиторот со `avatype --toggle`.
- **Android:** изворна апликација плус вистинска гласовна тастатура што ја избирате во
  поставките на системот; диктираниот текст се внесува во кое било поле.
- **iOS:** екстензиите за тастатура не можат да пристапат до микрофонот (ограничување
  на Apple, никогаш не се заобиколува). Снимајте во апликацијата AvaType; екстензијата
  за тастатура го внесува текстот преку споделената App Group.

## 🚀 Градење од изворен код

```sh
# Јадро + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # пакет fa+en
cargo run --release -p avatype-cli -- download-model de     # кој било од 38-те пакети
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Десктоп (на Linux е потребен WebKitGTK, видете ги белешките за платформите)
cd apps/desktop && npm ci && npm run tauri dev
```

За Android се потребни NDK и `cargo-ndk`; за iOS се потребни Xcode и XcodeGen.
Видете [архитектура](architecture.md) и
[белешки за платформите](platforms.md).

## 📚 Документација

Целосна документација на **сите 73 јазици** — отворете го вашиот јазик погоре,
или започнете со англискиот:

- [Истражување: споредливи проекти](research.md)
- [Архитектура](architecture.md)
- [Валидација на TinyASR](tinyasr-validation.md)
- [Белешки и ограничувања за платформите](platforms.md)
- [Приватност](privacy.md)
- [Решавање проблеми](troubleshooting.md)
- [Инженерски извештај](engineering-report.md)

## 🔒 Приватност

Без сметка, без облак, без API-клучеви, без телеметрија или аналитика, без
испраќање аудио, без мрежна активност во заднина. Единствената мрежна активност е
еднократното преземање на моделот што вие го започнувате. Видете [приватност](privacy.md).

## 📄 Лиценца

Apache-2.0 (видете [LICENSE](../../LICENSE)). Кодот и моделите на TinyASR
се под Apache-2.0; Silero VAD е MIT; податоците за обука на TinyASR
(YODAS v3) се CC BY 3.0. Целосното наведување на авторството е во [NOTICE](../../NOTICE).

## 🤝 Придонесување

Видете [CONTRIBUTING.md](../../CONTRIBUTING.md). Подобрувањата на преводите за
кој било од 73-те јазици се многу добредојдени; тврдењата за платформите бараат
означени докази од тестирање (компајлирано / единечно / интеграциско / емулатор /
физички уред).

_Овој превод е почетен/машински превод; подобрувањата се добредојдени._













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
