# Инжењерски извештај — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Поштено стање AvaType-а 0.2.0 (још није објављено). Ознаке доказа: компајлирано / јединично / интеграционо / емулатор / физички.

## Имплементирано

- **Истраживање** Voquill-а, Handy-ја, OpenWhispr-а, JDrechsler/speech-to-text-а и TinyASR-а са лиценцама (`docs/en/research.md`). Назив промењен из VoxType (сударао се са ≥3 пројекта) у AvaType.
- **Rust језгро** (`avatype-core`): фиксирани манифест модела, атомска преузимања модела са могућношћу наставка и SHA-256 провером (+ ручна офлајн инсталација, руковање проксијем/NO_PROXY), помоћне функције цевовода звука, fa/en нормализација текста, прилагођени речник са пристрасношћу препознавања, локална подешавања/историја, особина `AsrEngine` + TinyASR имплементација са сесијама стримовања и детекцијом језика.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. Бинарна датотека од 4.1 MB.
- **Десктоп** (Tauri 2 + React/TS, fa RTL + en): снимање са микрофона (cpal), диктирање у стримовању са делимичним резултатима уживо, аутоматска идентификација језика, уметање са резервним clipboard-ом, системска трака, глобална пречица Alt+Space, даљинско управљање једном инстанцом `--toggle`/`--cancel` за Wayland, историја.
- **Android** (Kotlin): апликација са преузимањем модела и диктирањем, права IME гласовна тастатура која уписује текст у било које поље, преко JNI FFI-ја.
- **iOS** (SwiftUI + UIKit проширење): апликација која садржи проширење снима и транскрибује; проширење тастатуре умеће преко App Group (проширења немају приступ микрофону — документовано, не заобиђено).
- **FFI** (`avatype-ffi`): C ABI + JNI везивања над језгром.
- **CI/CD:** CI (fmt/clippy/тестови на Linux/Windows/macOS, градња фронтенда, валидација манифеста), десктоп пакети (AppImage/DEB/RPM, MSI/NSIS, DMG), мобилни (APK/AAB преко cargo-ndk, iOS симулатор), означена издања са SHA256SUMS, токови рада за квалитет кода и безбедност, dependabot, шаблони за issue/PR.
- **Документација:** двојезични README, истраживање, архитектура, валидација, платформе, приватност, решавање проблема; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Стварно тестирано

| Тест | Доказ |
|---|---|
| TinyASR fa/en транскрипција, LID, стримовање, временске ознаке | интеграционо, Linux x86_64, синтетички Piper говор, савршено по речима |
| Контролни збирови манифеста модела наспрам правих преузимања | интеграционо |
| Наставак преузимања (Range), поновни покушај после кратког читања, одбијање због контролног збира, атомска инсталација | јединично (локални HTTP сервер) |
| Моно/поновно узорковање/кружни бафер/тишина звука, речник/размаци/RTL текста, повратни пут складишта | јединично (8 тестова језгра) |
| Узводни скуп тестова TinyASR-а | јединично (32 теста) |
| CLI од почетка до краја: инсталација → doctor → транскрипција fa/en auto | интеграционо, Linux |
| Градња десктоп фронтенда (tsc + vite) | компајлирано |
| Rust омотач десктопа `cargo check` + бинарна датотека издања (21 MB) | компајлирано, Linux |
| FFI crate са JNI функцијом | компајлирано, Linux |
| Валидност YAML токова рада | парсирано |

## Измерене перформансе (ова машина: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: пролаз кроз датотеку 318 ms (RTF 0.039); CLI од почетка до краја 0.78–1.17 s укупно, укључујући покретање процеса + учитавање модела; максимални RSS 96 MB.
- en 6.80 s: пролаз кроз датотеку 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- RTF стримовања у налетима 0.30–0.39 са 20–23 делимична резултата по снимку.
- LID ~105–114 ms, p ≈ 0.95 за оба језика.
- Преузимање пакета модела 36.6 MB; инсталирано 41 MB; учитавање 0.3–0.9 s.
- Поновити помоћу `benchmarks/run.sh`.

Упозорење: синтетички чист TTS говор. Тачност са правим микрофоном, бучна окружења, дуги снимци и термика телефона нису измерени.

## Још није проверено / непотпуно

- **GitHub push:** репозиторијум `4rsh14/avatype` постоји, али Muse GitHub конектор тренутно има приступ само за читање (403 при писању); још ништа није гурнуто (push), па CI никада није покренут. Први push биће права капија за компајлирање за Windows/macOS/Android/iOS.
- **Android:** није компајлиран локално (нема SDK/NDK у развојном окружењу); Kotlin + Gradle + JNI написани су према документованим API-јима. Тестирање на емулатору и физичком уређају (Galaxy A52s) на чекању.
- **iOS:** није компајлиран локално (нема Xcode); непотписана градња за симулатор је у CI-у. Потписан IPA захтева тајне за потписивање.
- **Права употреба десктопа:** снимање са микрофона, глобална пречица и уметање текста захтевају физичко тестирање на Arch/Wayland, Windows и macOS. Прозор преклапања (overlay) и подешавања по апликацији још нису изграђени; интерфејс подешавања је минималан (језик + историја).
- **Преузимање модела преко правог HTTPS-а** није испробано из развојног sandbox-а (излазни прокси одбија HTTP клијент); иста путања кода покривена је тестовима наставка на локалном серверу и инсталацијама са унапред постављеним датотекама.
- **Фиксирање HF ревизије:** манифест фиксира контролне збирове и ревизију `main`; фиксирати на SHA комита пре првог издања.
- Брендирање је генерисана икона као привремено решење; још нема снимака екрана.
- Без објављивања у продавницама (Play/App Store) — по дизајну, потребни су изричито овлашћење и акредитиви.

## Обавезе лиценцирања

- Цео производ GPL-3.0-or-later (TinyASR код + модели то захтевају).
- Уграђени TinyASR изворни код је неизмењен осим поља за паковање; `crates/tinyasr/VENDORED.md` бележи фиксирани комит. Crates.io `tinyasr` 0.1.0 је API v9, отуда уграђивање API v10.
- NOTICE садржи навођење аутора за Silero VAD (MIT) и YODAS v3 (CC BY 3.0). Лиценце зависности проверавају се у безбедносном току рада; излаз `cargo license` треба прегледати за свако издање.

_Овај превод је почетни/машински превод и побољшања су добродошла._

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
