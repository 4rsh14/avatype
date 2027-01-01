<div align="center">

# 🎙️ AvaType

### Гласово писане офлайн на 73 езика — безплатно, с отворен код, поверително по дизайн

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Без акаунт · Без облак · Без API ключ · Без абонамент · Без телеметрия**

Гласът ви никога не напуска устройството ви.

</div>

<details>
<summary>🌍 Прочетете тази страница на вашия език (73 езика)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · **Български** · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType е безплатно приложение с отворен код за **гласово писане с приоритет на офлайн работата** за Linux, Windows, macOS, Android и iOS, задвижвано от INT4 моделите [TinyASR](https://github.com/dkaraush/tinyasr) на Telegram. Изберете езика си, изтеглете неговия пакет с модели веднъж (**36.6–46.3 MB**, проверен с SHA-256) и диктувайте навсякъде — без интернет, без акаунт и без проследяване. Персийският и английският се доставят в един комбиниран пакет и са първокласни, с пълна поддръжка на RTL.

## ✨ Акценти

- **73 езика, 38 пакета с модели** — от персийски и арабски до японски, хинди, украински и кантонски. Изтегля се само пакетът, който изберете.
- **Наистина офлайн** — разпознаването, откриването на гласова активност, идентификацията на езика и разделянето на абзаци работят на устройството, на CPU.
- **Бързо и малко** — измерено ~25× реално време на лаптоп CPU, 80–95 MB RAM, 4 MB CLI, 21 MB десктоп изпълним файл.
- **Диктуване в цялата система** — глобална клавишна комбинация и вмъкване на текст на десктоп, истинска гласова клавиатура (IME) на Android и съвместим поток приложение + разширение за клавиатура на iOS.
- **Текст на живо** — поточни частични резултати с пунктуация, главни букви, времеви отметки за думите и откриване на край на репликата.
- **Поверително по архитектура** — без телеметрия, без аналитика, без качване на аудио, без постоянни записи по подразбиране.

## 📊 Измерена производителност

Linux x86_64, синтетична чиста реч (точността с реален микрофон все още предстои да се измери — синтетичната реч е по-лесна):

| Тест | Резултат |
|---|---|
| Персийски, клип 8,2 s | без грешка в думите за 318 ms (RTF 0,039), езикова идентификация p = 0,955 |
| Английски, клип 6,8 s | без грешка в думите за 383 ms (RTF 0,056) |
| Зареждане на модела | 0,3–0,9 s |
| Пикова RAM (вкл. VAD + LID) | 80–95 MB |
| Изтегляне на пакета персийски + английски | общо 36,6 MB |

Бенчмаркове на TinyASR от upstream (не наши): персийски FLEURS WER 5,5, английски FLEURS WER 7,8. Подробности: [Валидация на TinyASR](tinyasr-validation.md).

## 🖥️ Платформи и състояние

Ранна разработка (0.2.0, все още не е издадена). Доказателствата от тестове са обозначени честно — компилирано не е същото като физически тествано.

| Част | Състояние |
|---|---|
| Валидация на двигателя TinyASR (fa/en) | ✅ измерено на Linux x86_64 |
| Rust ядро (мениджър на модели, аудио, текст, хранилище) | ✅ unit + интеграционни тестове |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ от край до край на Linux |
| Десктоп приложение (Tauri 2, тъмен fa/en RTL интерфейс, избор на всички езици) | ✅ компилира се в CI; тестването с реален микрофон/вмъкване предстои |
| Android приложение + гласова IME клавиатура | 🟡 кодът е завършен, проверка на компилацията в CI |
| iOS приложение + разширение за клавиатура | 🟡 кодът е завършен, неподписана симулаторна компилация в CI |
| CI/CD (тестове, пакети, APK/AAB, издания с тагове) | ✅ работните потоци са активни |

Нищо не е публикувано в Google Play или App Store.

## 🏗️ Как работи

```mermaid
flowchart LR
    Mic["🎤 Микрофон<br/>16 kHz моно"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>идентификация на езика"]
    LID --> ASR["TinyASR INT4<br/>поточно + финален проход"]
    ASR --> Text["Пунктуация · времеви отметки<br/>речник · нормализация"]
    Text --> Out["⌨️ Вмъкване във всяко приложение"]
    Models["📦 Пакет с модели 36.6–46.3 MB<br/>фиксиран + SHA-256"] -.-> ASR
```

- **Двигател:** TinyASR (вграден, Apache-2.0). Точно един език на разпознаване; „auto“ първо изпълнява идентификация на езика.
- **Модели:** изтеглят се веднъж от Hugging Face (`TelegramMessenger/TinyASR`), фиксирани към commit в [`models/manifest.json`](../../models/manifest.json), с възможност за продължаване, проверка на контролната сума и атомарна инсталация. Поддържа се ръчна/офлайн инсталация от локални файлове.
- **Десктоп:** глобална клавишна комбинация (Alt+Space), където платформата го позволява, системен трей, вмъкване с резервен вариант през клипборда. При **Wayland** глобалните комбинации се управляват от композитора — вместо това свържете комбинация на композитора с `avatype --toggle`.
- **Android:** нативно приложение плюс истинска гласова клавиатура, която избирате в системните настройки; диктуваният текст се записва във всяко поле.
- **iOS:** разширенията за клавиатура не могат да достъпват микрофона (ограничение на Apple, никога не се заобикаля). Записвайте в приложението AvaType; разширението за клавиатура вмъква текста чрез споделената App Group.

## 🚀 Компилиране от изходен код

```sh
# Ядро + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # пакет fa+en
cargo run --release -p avatype-cli -- download-model de     # всеки от 38-те пакета
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Десктоп (нужен е WebKitGTK на Linux, вижте бележките за платформите)
cd apps/desktop && npm ci && npm run tauri dev
```

За Android са нужни NDK и `cargo-ndk`; за iOS са нужни Xcode и XcodeGen. Вижте [архитектура](architecture.md) и [бележки за платформите](platforms.md).

## 📚 Документация

Пълна документация на **всички 73 езика** — отворете езика си по-горе или започнете с английския: [../../README.md](../../README.md)

- [Изследване: сравними проекти](research.md)
- [Архитектура](architecture.md)
- [Валидация на TinyASR](tinyasr-validation.md)
- [Бележки и ограничения за платформите](platforms.md)
- [Поверителност](privacy.md)
- [Отстраняване на проблеми](troubleshooting.md)
- [Инженерен доклад](engineering-report.md)

## 🔒 Поверителност

Без акаунт, без облак, без API ключове, без телеметрия или аналитика, без качване на аудио, без мрежова активност във фонов режим. Единствената мрежова активност е еднократното изтегляне на модела, което вие стартирате. Вижте [поверителност](privacy.md).

## 📄 Лиценз

Apache-2.0 (вижте [LICENSE](../../LICENSE)). Кодът и моделите на TinyASR са Apache-2.0; Silero VAD е MIT; данните за обучение на TinyASR (YODAS v3) са CC BY 3.0. Пълно приписване в [NOTICE](../../NOTICE).

## 🤝 Принос

Вижте [CONTRIBUTING.md](../../CONTRIBUTING.md). Подобрения на превода за всеки от 73-те езика са много добре дошли; твърденията за платформите се нуждаят от обозначени доказателства от тестове (компилирано / unit / интеграционно / емулатор / физическо устройство).

_Това е първоначален/машинен превод; подобрения са добре дошли._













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
