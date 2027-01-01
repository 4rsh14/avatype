<div align="center">

# 🎙️ AvaType

### 73 тілге арналған офлайн дауыстық теру — тегін, ашық бастапқы код, жеке өмір әдепкі бойынша

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Аккаунт жоқ · Бұлт жоқ · API кілті жоқ · Жазылым жоқ · Телеметрия жоқ**

Даусыңыз құрылғыңыздан ешқашан шықпайды.

</div>

<details>
<summary>🌍 Бұл бетті өз тіліңізде оқыңыз (73 тіл)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · **Қазақша** · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType — Linux, Windows, macOS, Android және iOS үшін Telegram-ның [TinyASR](https://github.com/dkaraush/tinyasr) INT4 модельдеріне негізделген тегін, ашық бастапқы кодты, **офлайнға басымдық беретін дауыстық теру** қолданбасы. Тіліңізді таңдаңыз, оның модель пакетін бір рет жүктеп алыңыз (**36.6–46.3 MB**, SHA-256 тексерілген) және кез келген жерде диктовка жасаңыз — интернетсіз, аккаунтсыз және бақылаусыз. Парсы және ағылшын тілдері бір біріктірілген пакетте жеткізіледі және басымдыққа ие, толық RTL қолдауымен.

## ✨ Негізгі мүмкіндіктер

- **73 тіл, 38 модель пакеті** — парсы және араб тілдерінен жапон, хинди, украин және кантон тілдеріне дейін. Тек таңдаған пакетіңіз жүктеледі.
- **Шынымен офлайн** — тану, дауыстық белсенділікті анықтау, тілді анықтау және абзацтарға бөлу барлығы құрылғыда CPU-да жұмыс істейді.
- **Жылдам және шағын** — ноутбук CPU-сында нақты уақыттан ~25× жылдам өлшенді, 80–95 MB RAM, 4 MB CLI, 21 MB жұмыс үстелі екілік файлы.
- **Жүйе бойынша диктовка** — жұмыс үстелінде жаһандық жылдам перне және мәтін енгізу, Android-да нақты дауыстық пернетақта (IME) және iOS-та сәйкес қолданба + пернетақта кеңейтімі ағыны.
- **Тірі мәтін** — тыныс белгілері, бас әріптер, сөз уақыт белгілері және реплика аяқталуын анықтау бар ағындық аралық нәтижелер.
- **Архитектура бойынша жеке** — телеметрия жоқ, аналитика жоқ, аудио жүктеу жоқ, әдепкі бойынша тұрақты жазбалар жоқ.

## 📊 Өлшенген өнімділік

Linux x86_64, синтетикалық таза сөйлеу (нақты микрофон дәлдігі әлі өлшенуі керек — синтетикалық сөйлеу оңайырақ):

| Тест | Нәтиже |
|---|---|
| Парсы, 8,2 s клип | 318 ms ішінде сөзбе-сөз мінсіз (RTF 0.039), тілді анықтау p = 0.955 |
| Ағылшын, 6,8 s клип | 383 ms ішінде сөзбе-сөз мінсіз (RTF 0.056) |
| Модель жүктеу | 0.3–0.9 s |
| Шың RAM (VAD + LID қоса) | 80–95 MB |
| Парсы + ағылшын пакетін жүктеу | барлығы 36.6 MB |

TinyASR-дың жоғары ағындық бенчмарктері (біздікі емес): парсы FLEURS WER 5.5, ағылшын FLEURS WER 7.8. Толығырақ: [TinyASR валидациясы](tinyasr-validation.md).

## 🖥️ Платформалар мен күй

Ерте әзірлеу (0.2.0, шығарылмаған). Тест дәлелдері адал белгіленеді — компиляция физикалық тестілеумен бірдей емес.

| Бөлік | Күй |
|---|---|
| TinyASR қозғалтқышын валидациялау (fa/en) | ✅ Linux x86_64-та өлшенді |
| Rust өзегі (модель менеджері, аудио, мәтін, сақтау) | ✅ бірлік + интеграциялық тесттер |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ Linux-та ұшынан ұшына |
| Жұмыс үстелі қолданбасы (Tauri 2, қараңғы fa/en RTL UI, барлық тілдерді таңдау) | ✅ CI-да құрылады; нақты микрофон/енгізу тестілеуі күтілуде |
| Android қолданбасы + дауыстық IME пернетақтасы | 🟡 код дайын, CI компиляция қақпасы |
| iOS қолданбасы + пернетақта кеңейтімі | 🟡 код дайын, CI-да қол қойылмаған симулятор құрылысы |
| CI/CD (тесттер, пакеттер, APK/AAB, белгіленген шығарылымдар) | ✅ жұмыс ағындары іске қосылды |

Google Play немесе App Store-ға ештеңе жарияланбайды.

## 🏗️ Қалай жұмыс істейді

```mermaid
flowchart LR
    Mic["🎤 Микрофон<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>тілді анықтау"]
    LID --> ASR["TinyASR INT4<br/>ағын + соңғы өту"]
    ASR --> Text["Тыныс белгілері · уақыт белгілері<br/>сөздік · нормалау"]
    Text --> Out["⌨️ Кез келген қолданбаға енгізу"]
    Models["📦 Модель пакеті 36.6–46.3 MB<br/>бекітілген + SHA-256"] -.-> ASR
```

- **Қозғалтқыш:** TinyASR (енгізілген, Apache-2.0). Әр тануға дәл бір тіл; «auto» алдымен тілді анықтауды іске қосады.
- **Модельдер:** Hugging Face-тен (`TelegramMessenger/TinyASR`) бір рет жүктеледі, [`models/manifest.json`](../../models/manifest.json) ішінде commit-ке бекітілген, жалғастырылатын, бақылау сомасы тексерілген, атомдық орнатылған. Жергілікті файлдардан қолмен/офлайн орнату қолданылады.
- **Жұмыс үстелі:** платформа рұқсат еткен жерде жаһандық жылдам перне (Alt+Space), науа, алмасу буфері баламасымен енгізу. **Wayland**-да жаһандық таңбашаларды композитор басқарады — композитор таңбашасын `avatype --toggle` ішіне байлаңыз.
- **Android:** жергілікті қолданба және жүйе параметрлерінде таңдайтын нақты дауыстық пернетақта; диктовка мәтіні кез келген өріске енгізіледі.
- **iOS:** пернетақта кеңейтімдері микрофонға қол жеткізе алмайды (Apple шектеуі, ешқашан айналып өтпейді). AvaType қолданбасында жазыңыз; пернетақта кеңейтімі мәтінді ортақ App Group арқылы енгізеді.

## 🚀 Бастапқы кодтан құру

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en пакеті
cargo run --release -p avatype-cli -- download-model de     # 38 пакеттің кез келгені
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Жұмыс үстелі (Linux-та WebKitGTK керек, платформа жазбаларын қараңыз)
cd apps/desktop && npm ci && npm run tauri dev
```

Android-ға NDK және `cargo-ndk` керек; iOS-қа Xcode және XcodeGen керек. [Архитектураны](architecture.md) және [платформа жазбаларын](platforms.md) қараңыз.

## 📚 Құжаттама

Барлық **73 тілде** толық құжаттама — жоғарыда тіліңізді ашыңыз немесе қазақшадан бастаңыз:

- [Зерттеу: салыстырмалы жобалар](research.md)
- [Архитектура](architecture.md)
- [TinyASR валидациясы](tinyasr-validation.md)
- [Платформа жазбалары мен шектеулер](platforms.md)
- [Жеке өмір](privacy.md)
- [Ақаулықтарды жою](troubleshooting.md)
- [Инженерлік есеп](engineering-report.md)

## 🔒 Жеке өмір

Аккаунт жоқ, бұлт жоқ, API кілттері жоқ, телеметрия немесе аналитика жоқ, аудио жүктеу жоқ, фондық желі жоқ. Жалғыз желі әрекеті — сіз бастаған бір реттік модель жүктеу. [Жеке өмірді](privacy.md) қараңыз.

## 📄 Лицензия

Apache-2.0 ([LICENSE](../../LICENSE) қараңыз). TinyASR коды мен модельдері Apache-2.0; Silero VAD — MIT; TinyASR оқыту деректері (YODAS v3) — CC BY 3.0. Толық атрибуция [NOTICE](../../NOTICE) ішінде.

## 🤝 Үлес қосу

[CONTRIBUTING.md](../../CONTRIBUTING.md) қараңыз. 73 тілдің кез келгені үшін аударманы жақсарту өте қош келдіңіз; платформа мәлімдемелеріне белгіленген тест дәлелдері керек (компиляцияланған / бірлік / интеграция / эмулятор / физикалық).

_Бұл бастапқы/машиналық аударма және оны жақсарту қош келдіңіз._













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
