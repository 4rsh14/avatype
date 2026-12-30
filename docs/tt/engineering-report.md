# Инженерлык хисабы — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 намуслы хәле (чыгарылмаган). Дәлил билгеләре: компиляцияланган / берәмлек / интеграция / эмулятор / физик.

## Гамәлгә ашырылды

- Лицензиялары белән Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text һәм TinyASR **тикшеренүе** (`research.md`). Атамасы VoxType-тан (≥3 проект белән бәрелеште) AvaType-ка үзгәртелде.
- **Rust үзәге** (`avatype-core`): беркетелгән модель манифесты, дәвам иттерелә торган SHA-256 тикшерелгән атомлы модель йөкләүләре (+ кул белән офлайн урнаштыру, proxy/NO_PROXY эшкәртү), аудио торбасы ярдәмчеләре, fa/en текст нормалаштыру, тану яклылыгы бар көйләнә торган сүзлек, җирле көйләүләр/тарих, `AsrEngine` трейты + агым сессияләре һәм тел ачыклавы бар TinyASR гамәлгә ашыруы.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4.1 MB икелек файл.
- **Эш өстәле** (Tauri 2 + React/TS, fa RTL + en): микрофон тарту (cpal), тере арадашлары бар агымлы диктовка, авто тел ачыклау, алмашу буферы альтернативасы белән кертү, табак, Alt+Space глобаль ярлыгы, Wayland өчен `--toggle`/`--cancel` бер нөсхә ерактан идарә итү, тарих.
- **Android** (Kotlin): модель йөкләү һәм диктовкасы бар кушымта, теләсә кайсы кырга текст кертә торган чын IME тавыш клавиатурасы, JNI FFI аша.
- **iOS** (SwiftUI + UIKit киңәйтелеше): эчтәлегендәге кушымта яза һәм транскрипцияли; клавиатура киңәйтелеше App Group аша кертә (киңәйтелешләрнең микрофонга керүе юк — документләнгән, әйләнеп үтелмәгән).
- **FFI** (`avatype-ffi`): үзәк өстендәге C ABI + JNI бәйләнешләре.
- **CI/CD:** CI (Linux/Windows/macOS-та fmt/clippy/тестлар, алгы өлешне төзү, манифест валидациясе), эш өстәле пакетлары (AppImage/DEB/RPM, MSI/NSIS, DMG), мобиль (cargo-ndk аша APK/AAB, iOS симуляторы), SHA256SUMS бар билгеләнгән чыгарылышлар, код сыйфаты һәм куркынычсызлык эш агымнары, dependabot, проблема/PR калыплары.
- **Документлар:** ике телле README, тикшеренү, архитектура, валидация, платформалар, шәхсилек, проблемаларны чишү; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Чыннан да тестләнде

| Тест | Дәлил |
|---|---|
| TinyASR fa/en транскрипциясе, LID, агым, вакыт билгеләре | интеграция, Linux x86_64, синтетик Piper сөйләве, сүзгә-сүз камил |
| Модель манифесты тикшерү суммалары һәм чын йөкләүләр | интеграция |
| Йөкләүне дәвам иттерү (Range), кыска укуны кабатлау, тикшерү суммасын кабул итмәү, атомлы урнаштыру | берәмлек (җирле HTTP серверы) |
| Аудио mono/яңадан үрнәкләү/боҗра буферы/тынлык, текст сүзлеге/аралык/RTL, саклау әйләнеше | берәмлек (8 үзәк тесты) |
| TinyASR югары агым тест җыелмасы | берәмлек (32 тест) |
| CLI очыннан очына: урнаштыру → doctor → fa/en auto транскрипцияләү | интеграция, Linux |
| Эш өстәле алгы өлешен төзү (tsc + vite) | компиляцияланган |
| Эш өстәле Rust кабыгы `cargo check` + чыгарылыш икелек файлы (21 MB) | компиляцияланган, Linux |
| JNI мөмкинлеге бар FFI crate | компиляцияланган, Linux |
| Эш агымы YAML яраклылыгы | анализланды |

## Үлчәнгән эшчәнлек (бу машина: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: файл үтү 318 ms (RTF 0.039); CLI очыннан очына процесс эшләтеп җибәрү + модель йөкләүне дә кертеп 0.78–1.17 s дивар; максималь RSS 96 MB.
- en 6.80 s: файл үтү 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Клипка 20–23 арадаш белән агым шартлавы RTF 0.30–0.39.
- LID ~105–114 ms, ике телдә дә p ≈ 0.95.
- Модель пакетын йөкләү 36.6 MB; урнаштырылган 41 MB; йөкләү 0.3–0.9 s.
- `benchmarks/run.sh` аша кабатлагыз.

Искәрмә: синтетик чиста TTS сөйләве. Чын микрофон төгәллеге, шау-шулы мохитләр, озын язмалар һәм телефон җылылыгы үлчәнмәгән.

## Әле тикшерелмәгән / тулы түгел

- **GitHub этү:** `4rsh14/avatype` репозиторийы бар, ләкин Muse GitHub тоташтыргычы хәзер укуга гына керә (язуда 403); әле берни дә этелмәгән, шуңа күрә CI беркайчан эшләмәгән. Беренче этү Windows/macOS/Android/iOS өчен чын компиляция капкасы булачак.
- **Android:** җирле компиляцияланмаган (эшләү мохитендә SDK/NDK юк); Kotlin + Gradle + JNI документләнгән API-ларга каршы язылды. Эмулятор һәм физик (Galaxy A52s) тестләү көтелә.
- **iOS:** җирле компиляцияланмаган (Xcode юк); кул куелмаган симулятор төзелеше CI-да. Кул куелган IPA кул кую серларын таләп итә.
- **Эш өстәлен чын куллану:** микрофон тарту, глобаль ярлык һәм текст кертү Arch/Wayland, Windows һәм macOS-та физик тестләүне таләп итә. Каплау тәрәзәсе һәм кушымтага арналган көйләүләр әле төзелмәгән; көйләүләр UI минималь (тел + тарих).
- **Чын HTTPS аша модель йөкләү** эшләү sandbox-ыннан башкарылмаган (чыгу проксисе HTTP клиентны кабул итми); шул код юлы җирле серверны дәвам иттерү тестлары һәм чәчелгән файл урнаштырулары белән капланган.
- **HF ревизиясен беркетү:** манифест тикшерү суммаларын һәм `main` ревизиясен беркетә; беренче чыгарылышка кадәр commit SHA-га беркетегез.
- Брендинг — ясалган урын тутыручы билге; әле скриншотлар юк.
- Кибет бастыру юк (Play/App Store) — проектлау буенча, ачык рөхсәт һәм ышаныч кәгазьләре кирәк.

## Лицензиялау йөкләмәләре

- Бөтен продукт GPL-3.0-or-later (TinyASR коды + модельләре таләп итә).
- Кертелгән TinyASR башлангыч коды төргәкләү кырларыннан башка үзгәртелмәгән; `crates/tinyasr/VENDORED.md` беркетелгән commit-ны яза. Crates.io `tinyasr` 0.1.0 — API v9, шуңа күрә API v10 кертелде.
- NOTICE Silero VAD (MIT) һәм YODAS v3 (CC BY 3.0) атрибуциясен үз эченә ала. Бәйлелек лицензиялары куркынычсызлык эш агымында тикшерелә; `cargo license` чыгышы чыгарылыш саен каралырга тиеш.

_Бу башлангыч/машина тәрҗемәсе һәм аны яхшырту хуш киләсез._

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
