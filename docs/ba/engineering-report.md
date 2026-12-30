# Инженерлыҡ хисабы — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 намыҫлы хәле (сығарылмаған). Дәлил билдәләре: компиляцияланған / берәмек / интеграция / эмулятор / физик.

## Ғәмәлгә ашырылды

- Лицензиялары менән Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text һәм TinyASR **тикшеренеүе** (`research.md`). Атамаһы VoxType-тан (≥3 проект менән бәрелеште) AvaType-ҡа үҙгәртелде.
- **Rust үҙәге** (`avatype-core`): беркетелгән модель манифесты, дауам иттерелә торған SHA-256 тикшерелгән атомлы модель йөкләүҙәре (+ ҡул менән офлайн урынлаштырыу, proxy/NO_PROXY эшкәртеү), аудио торбаһы ярҙамсылары, fa/en текст нормалаштырыу, таныу яҡлылығы бар көйләнә торған һүҙлек, урындағы көйләүҙәр/тарих, `AsrEngine` трейты + ағым сессиялары һәм тел асыҡлауы бар TinyASR ғәмәлгә ашырыуы.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4.1 MB икелек файл.
- **Эш өҫтәле** (Tauri 2 + React/TS, fa RTL + en): микрофон тартыу (cpal), тере аралаштары бар ағымлы диктовка, авто тел асыҡлау, алмашыу буферы альтернативаһы менән индереү, табаҡ, Alt+Space глобаль ярлығы, Wayland өсөн `--toggle`/`--cancel` бер нөсхә алыҫтан идара итеү, тарих.
- **Android** (Kotlin): модель йөкләү һәм диктовкаһы бар ҡушымта, теләһә ниндәй ҡырға текст индерә торған ысын IME тауыш клавиатураһы, JNI FFI аша.
- **iOS** (SwiftUI + UIKit киңәйтелеше): эстәлегендәге ҡушымта яҙа һәм транскрипциялай; клавиатура киңәйтелеше App Group аша индерә (киңәйтелештәрҙең микрофонға кереүе юҡ — документләнгән, әйләнеп үтелмәгән).
- **FFI** (`avatype-ffi`): үҙәк өҫтөндәге C ABI + JNI бәйләнештәре.
- **CI/CD:** CI (Linux/Windows/macOS-та fmt/clippy/тесттар, алғы өлөштө төҙөү, манифест валидацияһы), эш өҫтәле пакеттары (AppImage/DEB/RPM, MSI/NSIS, DMG), мобиль (cargo-ndk аша APK/AAB, iOS симуляторы), SHA256SUMS бар билдәләнгән сығарылыштар, код сифаты һәм хәүефһеҙлек эш ағымдары, dependabot, проблема/PR ҡалыптары.
- **Документтар:** ике телле README, тикшеренеү, архитектура, валидация, платформалар, шәхсилек, проблемаларҙы сисеү; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Ысынлап тестланды

| Тест | Дәлил |
|---|---|
| TinyASR fa/en транскрипцияһы, LID, ағым, ваҡыт билдәләре | интеграция, Linux x86_64, синтетик Piper һөйләүе, һүҙгә-һүҙ камил |
| Модель манифесты тикшереү суммалары һәм ысын йөкләүҙәр | интеграция |
| Йөкләүҙе дауам иттереү (Range), ҡыҫҡа уҡыуҙы ҡабатлау, тикшереү суммаһын ҡабул итмәү, атомлы урынлаштырыу | берәмек (урындағы HTTP серверы) |
| Аудио mono/яңынан үрнәкләү/боҗра буферы/тынлыҡ, текст һүҙлеге/аралыҡ/RTL, һаҡлау әйләнеше | берәмек (8 үҙәк тесты) |
| TinyASR юғары ағым тест йыйылмаһы | берәмек (32 тест) |
| CLI осонан осона: урынлаштырыу → doctor → fa/en auto транскрипциялау | интеграция, Linux |
| Эш өҫтәле алғы өлөшөн төҙөү (tsc + vite) | компиляцияланған |
| Эш өҫтәле Rust ҡабығы `cargo check` + сығарылыш икелек файлы (21 MB) | компиляцияланған, Linux |
| JNI мөмкинлеге бар FFI crate | компиляцияланған, Linux |
| Эш ағымы YAML яраҡлылығы | анализланды |

## Үлсәнгән эшсәнлек (был машина: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: файл үтеү 318 ms (RTF 0.039); CLI осонан осона процесс эшләтеп ебәреү + модель йөкләүҙе лә индереп 0.78–1.17 s диуар; максималь RSS 96 MB.
- en 6.80 s: файл үтеү 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Клипҡа 20–23 аралаш менән ағым шартлауы RTF 0.30–0.39.
- LID ~105–114 ms, ике телдә лә p ≈ 0.95.
- Модель пакетын йөкләү 36.6 MB; урынлаштырылған 41 MB; йөкләү 0.3–0.9 s.
- `benchmarks/run.sh` аша ҡабатлағыҙ.

Иҫкәрмә: синтетик таҙа TTS һөйләүе. Ысын микрофон теүәллеге, шау-шыулы мөхиттәр, оҙон яҙмалар һәм телефон йылылығы үлсәнмәгән.

## Әле тикшерелмәгән / тулы түгел

- **GitHub этеү:** `4rsh14/avatype` репозиторийы бар, ләкин Muse GitHub тоташтырғысы хәҙер уҡыуға ғына керә (яҙыуҙа 403); әле бер ни ҙә этелмәгән, шуға күрә CI бер ҡасан да эшләмәгән. Беренсе этеү Windows/macOS/Android/iOS өсөн ысын компиляция ҡапҡаһы буласаҡ.
- **Android:** урындағы компиляцияланмаған (эшләү мөхитендә SDK/NDK юҡ); Kotlin + Gradle + JNI документләнгән API-ларға ҡаршы яҙылды. Эмулятор һәм физик (Galaxy A52s) тестлау көтөлә.
- **iOS:** урындағы компиляцияланмаған (Xcode юҡ); ҡул ҡуйылмаған симулятор төҙөлөшө CI-ҙа. Ҡул ҡуйылған IPA ҡул ҡуйыу серҙарын талап итә.
- **Эш өҫтәлен ысын ҡулланыу:** микрофон тартыу, глобаль ярлыҡ һәм текст индереү Arch/Wayland, Windows һәм macOS-та физик тестлауҙы талап итә. Ҡаплау тәҙрәһе һәм ҡушымтаға арналған көйләүҙәр әле төҙөлмәгән; көйләүҙәр UI минималь (тел + тарих).
- **Ысын HTTPS аша модель йөкләү** эшләү sandbox-ынан башҡарылмаған (сығыу проксиһы HTTP клиентны ҡабул итмәй); шул код юлы урындағы серверҙы дауам иттереү тесттары һәм сәселгән файл урынлаштырыуҙары менән ҡапланған.
- **HF ревизияһын беркетеү:** манифест тикшереү суммаларын һәм `main` ревизияһын беркетә; беренсе сығарылышҡа тиклем commit SHA-ға беркетегеҙ.
- Брендинг — яһалған урын тултырыусы билдә; әле скриншоттар юҡ.
- Кибет баҫтырыу юҡ (Play/App Store) — проектлау буйынса, асыҡ рөхсәт һәм ышаныс ҡағыҙҙары кәрәк.

## Лицензиялау йөкләмәләре

- Бөтә продукт GPL-3.0-or-later (TinyASR коды + моделдәре талап итә).
- Кертелгән TinyASR башлапҡы коды төргәкләү ҡырҙарынан башҡа үҙгәртелмәгән; `crates/tinyasr/VENDORED.md` беркетелгән commit-ны яҙа. Crates.io `tinyasr` 0.1.0 — API v9, шуға күрә API v10 кертелде.
- NOTICE Silero VAD (MIT) һәм YODAS v3 (CC BY 3.0) атрибуцияһын үҙ эсенә ала. Бәйлелек лицензиялары хәүефһеҙлек эш ағымында тикшерелә; `cargo license` сығышы сығарылыш һайын ҡаралырға тейеш.

_Был башлапҡы/машина тәржемәһе һәм уны яҡшыртыу хуш киләһегеҙ._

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
