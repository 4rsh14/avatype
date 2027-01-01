<div align="center">

# 🎙️ AvaType

### Офлайн голосове введення для 73 мов — безкоштовно, з відкритим кодом, приватність за задумом

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Без облікового запису · Без хмари · Без ключа API · Без підписки · Без телеметрії**

Ваш голос ніколи не покидає ваш пристрій.

</div>

<details>
<summary>🌍 Читайте цю сторінку своєю мовою (73 мови)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType — безкоштовний застосунок з відкритим кодом для **голосового
введення з пріоритетом офлайн-роботи** для Linux, Windows, macOS,
Android та iOS, що працює на моделях INT4
[TinyASR](https://github.com/dkaraush/tinyasr) від Telegram. Виберіть
свою мову, один раз завантажте її пакет моделей (**36.6–46.3 МБ**,
перевірено за SHA-256) і диктуйте будь-де — без інтернету, без
облікового запису та без стеження. Перська й англійська постачаються
в одному об'єднаному пакеті та підтримуються першочергово, з повною
підтримкою RTL.

## ✨ Головне

- **73 мови, 38 пакетів моделей** — від перської та арабської до
  японської, гінді, української та кантонської. Завантажується лише
  той пакет, який ви вибрали.
- **Справді офлайн** — розпізнавання, виявлення голосової активності,
  визначення мови та поділ на абзаци — усе працює на пристрої, на CPU.
- **Швидко й компактно** — виміряно приблизно у 25 разів швидше за
  реальний час на процесорі ноутбука, 80–95 МБ RAM, 4 МБ CLI,
  21 МБ бінарний файл настільної версії.
- **Диктування в усій системі** — глобальна гаряча клавіша та
  вставлення тексту на комп'ютері, справжня голосова клавіатура (IME)
  на Android і відповідний вимогам сценарій «застосунок +
  розширення клавіатури» на iOS.
- **Текст у реальному часі** — потокові проміжні результати з
  пунктуацією, великими літерами, часовими мітками слів і виявленням
  кінця репліки.
- **Приватність за архітектурою** — жодної телеметрії, жодної
  аналітики, жодного завантаження аудіо, жодних постійних записів за
  замовчуванням.

## 📊 Виміряна продуктивність

Linux x86_64, синтетичне чисте мовлення (точність із реальним
мікрофоном ще належить виміряти — синтетичне мовлення простіше):

| Тест | Результат |
|---|---|
| Перська, кліп 8.2 с | без жодної помилки у словах за 318 мс (RTF 0.039), визначення мови p = 0.955 |
| Англійська, кліп 6.8 с | без жодної помилки у словах за 383 мс (RTF 0.056) |
| Завантаження моделі | 0.3–0.9 с |
| Пікове споживання RAM (включно з VAD + LID) | 80–95 МБ |
| Завантаження пакета «перська + англійська» | 36.6 МБ загалом |

Бенчмарки TinyASR від розробників вище за течією (не наші): перська
FLEURS WER 5.5, англійська FLEURS WER 7.8. Подробиці:
[валідація TinyASR](tinyasr-validation.md).

## 🖥️ Платформи та статус

Рання розробка (0.2.0, ще не випущено). Докази тестування позначено
чесно — «скомпільовано» не означає «перевірено фізично».

| Компонент | Стан |
|---|---|
| Валідація рушія TinyASR (fa/en) | ✅ виміряно на Linux x86_64 |
| Ядро на Rust (менеджер моделей, аудіо, текст, сховище) | ✅ модульні та інтеграційні тести |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ наскрізно на Linux |
| Настільний застосунок (Tauri 2, темний інтерфейс fa/en з RTL, вибір усіх мов) | ✅ збирається в CI; тестування з реальним мікрофоном/вставленням ще попереду |
| Застосунок Android + голосова клавіатура IME | 🟡 код завершено, компіляція — контрольний етап CI |
| Застосунок iOS + розширення клавіатури | 🟡 код завершено, непідписана збірка для симулятора в CI |
| CI/CD (тести, пакети, APK/AAB, релізи з тегами) | ✅ робочі процеси запущено |

Нічого не опубліковано в Google Play чи App Store.

## 🏗️ Як це працює

```mermaid
flowchart LR
    Mic["🎤 Мікрофон<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>визначення мови"]
    LID --> ASR["TinyASR INT4<br/>потокова обробка + фінальний прохід"]
    ASR --> Text["Пунктуація · часові мітки<br/>словник · нормалізація"]
    Text --> Out["⌨️ Вставлення в будь-який застосунок"]
    Models["📦 Пакет моделей 36.6–46.3 МБ<br/>зафіксовано + SHA-256"] -.-> ASR
```

- **Рушій:** TinyASR (вендорений, Apache-2.0). Рівно одна мова
  на одне розпізнавання; режим «auto» спочатку запускає визначення
  мови.
- **Моделі:** один раз завантажуються з Hugging Face
  (`TelegramMessenger/TinyASR`), зафіксовані на певному коміті у
  файлі [`models/manifest.json`](../../models/manifest.json), із
  можливістю відновлення завантаження, перевіркою контрольної суми та
  атомарним встановленням. Підтримується ручне/офлайн-встановлення з
  локальних файлів.
- **Комп'ютер:** глобальна гаряча клавіша (Alt+Space), де платформа
  це дозволяє, системний трей, вставлення із запасним варіантом через
  буфер обміну. У **Wayland** глобальні скорочення контролює
  композитор — натомість прив'яжіть скорочення композитора до
  `avatype --toggle`.
- **Android:** нативний застосунок плюс справжня голосова клавіатура,
  яку ви вибираєте в системних налаштуваннях; продиктований текст
  вставляється в будь-яке поле.
- **iOS:** розширення клавіатури не можуть отримати доступ до
  мікрофона (обмеження Apple, яке ніколи не обходиться). Записуйте в
  застосунку AvaType; розширення клавіатури вставить текст через
  спільну App Group.

## 🚀 Збірка з вихідного коду

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en pack
cargo run --release -p avatype-cli -- download-model de     # any of 38 packs
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (WebKitGTK needed on Linux, see platform notes)
cd apps/desktop && npm ci && npm run tauri dev
```

Для Android потрібні NDK і `cargo-ndk`; для iOS — Xcode та XcodeGen.
Див. [архітектуру](architecture.md) та
[нотатки щодо платформ](platforms.md).

## 📚 Документація

Повна документація **усіма 73 мовами** — відкрийте свою мову вище
або почніть з англійської: [English](../../README.md).

- [Дослідження: порівнянні проєкти](research.md)
- [Архітектура](architecture.md)
- [Валідація TinyASR](tinyasr-validation.md)
- [Нотатки щодо платформ та обмеження](platforms.md)
- [Приватність](privacy.md)
- [Усунення несправностей](troubleshooting.md)
- [Інженерний звіт](engineering-report.md)

## 🔒 Приватність

Без облікового запису, без хмари, без ключів API, без телеметрії чи
аналітики, без завантаження аудіо, без фонової мережевої активності.
Єдина мережева активність — одноразове завантаження моделі, яке
запускаєте ви самі. Див. [приватність](privacy.md).

## 📄 Ліцензія

Apache-2.0 (див. [LICENSE](../../LICENSE)). Код і моделі
TinyASR поширюються за Apache-2.0; Silero VAD — за MIT; дані
для навчання TinyASR (YODAS v3) — за CC BY 3.0. Повні відомості про
авторство — у файлі [NOTICE](../../NOTICE).

## 🤝 Участь у розробці

Див. [CONTRIBUTING.md](../../CONTRIBUTING.md). Покращення перекладів
будь-якою з 73 мов дуже вітаються; твердження про платформи мають
супроводжуватися позначеними доказами тестування (compiled / unit /
integration / emulator / physical).

_Це початковий/машинний переклад; покращення вітаються._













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
