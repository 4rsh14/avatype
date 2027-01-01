<div align="center">

# 🎙️ AvaType

### Офлайн голосовой ввод для 73 языков — бесплатно, с открытым исходным кодом, приватно по замыслу

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Без аккаунта · Без облака · Без ключа API · Без подписки · Без телеметрии**

Ваш голос никогда не покидает ваше устройство.

</div>

<details>
<summary>🌍 Прочитайте эту страницу на вашем языке (73 языка)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType — бесплатное приложение с открытым исходным кодом для
**офлайн голосового ввода** на Linux, Windows, macOS, Android и iOS,
работающее на моделях INT4 [TinyASR](https://github.com/dkaraush/tinyasr)
от Telegram. Выберите свой язык, один раз скачайте его пакет модели
(**36.6–46.3 МБ**, с проверкой SHA-256) — и диктуйте где угодно: без
интернета, без аккаунта и без слежки. Персидский и английский
поставляются в одном объединённом пакете и поддерживаются в первую
очередь, с полной поддержкой RTL.

## ✨ Главные особенности

- **73 языка, 38 пакетов моделей** — от персидского и арабского до
  японского, хинди, украинского и кантонского. Скачивается только
  выбранный вами пакет.
- **По-настоящему офлайн** — распознавание, определение голосовой
  активности, определение языка и разбивка на абзацы выполняются на
  устройстве, на CPU.
- **Быстро и компактно** — измерено: ~25× реального времени на CPU
  ноутбука, 80–95 МБ RAM, CLI — 4 МБ, настольный бинарник — 21 МБ.
- **Диктовка по всей системе** — глобальное сочетание клавиш и
  вставка текста на десктопе, настоящая голосовая клавиатура (IME)
  на Android и соответствующий правилам сценарий «приложение +
  расширение клавиатуры» на iOS.
- **Живой текст** — потоковые промежуточные результаты с
  пунктуацией, заглавными буквами, временными метками слов и
  определением конца реплики.
- **Приватность по архитектуре** — никакой телеметрии, никакой
  аналитики, никакой загрузки аудио, никаких постоянных записей по
  умолчанию.

## 📊 Измеренная производительность

Linux x86_64, синтетическая чистая речь (точность с реальным
микрофоном ещё предстоит измерить — синтетическая речь легче):

| Тест | Результат |
|---|---|
| Персидский, клип 8.2 с | дословно точно за 318 мс (RTF 0.039), определение языка p = 0.955 |
| Английский, клип 6.8 с | дословно точно за 383 мс (RTF 0.056) |
| Загрузка модели | 0.3–0.9 с |
| Пиковая RAM (включая VAD + LID) | 80–95 МБ |
| Скачивание пакета «персидский + английский» | 36.6 МБ всего |

Бенчмарки TinyASR от разработчиков выше по цепочке (не наши):
персидский FLEURS WER 5.5, английский FLEURS WER 7.8. Подробности:
[валидация TinyASR](tinyasr-validation.md).

## 🖥️ Платформы и статус

Ранняя разработка (0.2.0, ещё не выпущено). Свидетельства
тестирования честно помечены — «скомпилировано» не то же самое, что
«проверено на физическом устройстве».

| Компонент | Состояние |
|---|---|
| Валидация движка TinyASR (fa/en) | ✅ измерено на Linux x86_64 |
| Ядро на Rust (менеджер моделей, аудио, текст, хранилище) | ✅ модульные + интеграционные тесты |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ сквозной тест на Linux |
| Настольное приложение (Tauri 2, тёмный интерфейс fa/en с RTL, выбор любого языка) | ✅ собирается в CI; тестирование с реальным микрофоном/вставкой ещё предстоит |
| Приложение Android + голосовая клавиатура IME | 🟡 код завершён, компиляция проверяется в CI |
| Приложение iOS + расширение клавиатуры | 🟡 код завершён, неподписанная сборка для симулятора в CI |
| CI/CD (тесты, бандлы, APK/AAB, релизы по тегам) | ✅ воркфлоу работают |

Ничего не опубликовано в Google Play или App Store.

## 🏗️ Как это работает

```mermaid
flowchart LR
    Mic["🎤 Микрофон<br/>16 кГц, моно"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>определение языка"]
    LID --> ASR["TinyASR INT4<br/>потоковый + финальный проход"]
    ASR --> Text["Пунктуация · временные метки<br/>словарь · нормализация"]
    Text --> Out["⌨️ Вставка в любое приложение"]
    Models["📦 Пакет модели 36.6–46.3 МБ<br/>закреплён + SHA-256"] -.-> ASR
```

- **Движок:** TinyASR (вендоренный, Apache-2.0). Ровно один
  язык на одно распознавание; режим «auto» сначала запускает
  определение языка.
- **Модели:** один раз скачиваются с Hugging Face
  (`TelegramMessenger/TinyASR`), закреплены за коммитом в
  [`models/manifest.json`](../../models/manifest.json), с
  докачкой, проверкой контрольной суммы и атомарной установкой.
  Поддерживается ручная/офлайн установка из локальных файлов.
- **Десктоп:** глобальное сочетание клавиш (Alt+Space) там, где
  платформа это позволяет, трей, вставка с запасным вариантом через
  буфер обмена. В **Wayland** глобальные сочетания контролирует
  композитор — вместо этого привяжите сочетание композитора к
  `avatype --toggle`.
- **Android:** нативное приложение плюс настоящая голосовая
  клавиатура, которую вы выбираете в системных настройках;
  надиктованный текст вставляется в любое поле.
- **iOS:** расширения клавиатуры не могут обращаться к микрофону
  (ограничение Apple, никогда не обходится). Записывайте в
  приложении AvaType; расширение клавиатуры вставит текст через
  общую App Group.

## 🚀 Сборка из исходного кода

```sh
# Ядро + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # пакет fa+en
cargo run --release -p avatype-cli -- download-model de     # любой из 38 пакетов
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Десктоп (на Linux нужен WebKitGTK, см. заметки о платформах)
cd apps/desktop && npm ci && npm run tauri dev
```

Для Android нужны NDK и `cargo-ndk`; для iOS — Xcode и XcodeGen.
См. [архитектуру](architecture.md) и
[заметки о платформах](platforms.md).

## 📚 Документация

Полная документация на **всех 73 языках** — откройте свой язык выше
или начните с английского:

- [Исследование: сопоставимые проекты](research.md)
- [Архитектура](architecture.md)
- [Валидация TinyASR](tinyasr-validation.md)
- [Заметки о платформах и ограничениях](platforms.md)
- [Конфиденциальность](privacy.md)
- [Устранение неполадок](troubleshooting.md)
- [Инженерный отчёт](engineering-report.md)

## 🔒 Конфиденциальность

Без аккаунта, без облака, без ключей API, без телеметрии и
аналитики, без загрузки аудио, без фоновой сетевой активности.
Единственная сетевая активность — одноразовое скачивание модели,
которое запускаете вы. См. [конфиденциальность](privacy.md).

## 📄 Лицензия

Apache-2.0 (см. [LICENSE](../../LICENSE)). Код и модели
TinyASR распространяются по Apache-2.0; Silero VAD — по MIT;
обучающие данные TinyASR (YODAS v3) — по CC BY 3.0. Полное указание
авторства — в [NOTICE](../../NOTICE).

## 🤝 Участие в разработке

См. [CONTRIBUTING.md](../../CONTRIBUTING.md). Улучшения перевода для
любого из 73 языков очень приветствуются; утверждения о платформах
нуждаются в помеченных свидетельствах тестирования (скомпилировано /
модульное / интеграционное / эмулятор / физическое устройство).

---

_Этот перевод — начальный/машинный, и его улучшение приветствуется._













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
