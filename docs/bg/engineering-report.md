# Инженерен доклад — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Честно състояние на AvaType 0.2.0 (все още не е издадена). Етикети на доказателствата: компилирано / unit / интеграционно / емулатор / физическо устройство.

## Реализирано

- **Изследване** на Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text и TinyASR с лицензи (`docs/en/research.md`). Името е променено от VoxType (сблъскваше се с ≥3 проекта) на AvaType.
- **Rust ядро** (`avatype-core`): фиксиран манифест на моделите, атомарни изтегляния на модели с продължаване и проверка с SHA-256 (+ ръчна офлайн инсталация, обработка на proxy/NO_PROXY), помощни средства за аудио конвейера, нормализация на текст fa/en, потребителски речник с отклоняване на разпознаването, локални настройки/история, trait `AsrEngine` + реализация на TinyASR с поточни сесии и откриване на езика.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. Изпълним файл 4,1 MB.
- **Десктоп** (Tauri 2 + React/TS, fa RTL + en): заснемане от микрофон (cpal), поточно диктуване с частични резултати на живо, автоматична идентификация на езика, вмъкване с резервен вариант през клипборда, трей, глобална клавишна комбинация Alt+Space, дистанционно управление с единичен екземпляр `--toggle`/`--cancel` за Wayland, история.
- **Android** (Kotlin): приложение с изтегляне на модел и диктуване, истинска IME гласова клавиатура, записваща текст във всяко поле, чрез JNI FFI.
- **iOS** (SwiftUI + UIKit разширение): съдържащото приложение записва и транскрибира; разширението за клавиатура вмъква чрез App Group (разширенията нямат достъп до микрофона — документирано, не заобиколено).
- **FFI** (`avatype-ffi`): C ABI + JNI обвързвания над ядрото.
- **CI/CD:** CI (fmt/clippy/тестове на Linux/Windows/macOS, компилация на frontend, валидация на манифеста), десктоп пакети (AppImage/DEB/RPM, MSI/NSIS, DMG), мобилни (APK/AAB чрез cargo-ndk, iOS симулатор), издания с тагове и SHA256SUMS, работни потоци за качество на кода и сигурност, dependabot, шаблони за issue/PR.
- **Документация:** двуезично README, изследване, архитектура, валидация, платформи, поверителност, отстраняване на проблеми; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Действително тествано

| Тест | Доказателство |
|---|---|
| Транскрипция fa/en с TinyASR, LID, поточно, времеви отметки | интеграционно, Linux x86_64, синтетична реч от Piper, без грешка в думите |
| Контролни суми на манифеста на моделите спрямо реални изтегляния | интеграционно |
| Продължаване на изтеглянето (Range), повторен опит при кратко четене, отхвърляне при контролна сума, атомарна инсталация | unit (локален HTTP сървър) |
| Аудио моно/преоразмеряване/кръгов буфер/тишина, текстов речник/разстояния/RTL, кръгов път на хранилището | unit (8 теста на ядрото) |
| Upstream тестовият набор на TinyASR | unit (32 теста) |
| CLI от край до край: инсталация → doctor → transcribe fa/en auto | интеграционно, Linux |
| Компилация на десктоп frontend (tsc + vite) | компилирано |
| Rust обвивка на десктоп `cargo check` + release изпълним файл (21 MB) | компилирано, Linux |
| FFI crate с JNI функция | компилирано, Linux |
| Валидност на YAML на работните потоци | анализирано (parsed) |

## Измерена производителност (тази машина: Linux x86_64 VM, 4 vCPU)

- fa 8,19 s: проход на файл 318 ms (RTF 0,039); CLI от край до край 0,78–1,17 s wall, включително стартиране на процеса + зареждане на модела; максимален RSS 96 MB.
- en 6,80 s: проход на файл 383 ms (RTF 0,056); CLI 0,63–0,67 s; RSS ~91 MB.
- Поточен burst RTF 0,30–0,39 с 20–23 частични резултата на клип.
- LID ~105–114 ms, p ≈ 0,95 и за двата езика.
- Изтегляне на пакета с модели 36,6 MB; инсталиран 41 MB; зареждане 0,3–0,9 s.
- Повторете с `benchmarks/run.sh`.

Предупреждение: синтетична чиста TTS реч. Точността с реален микрофон, шумните среди, дългите записи и термиката на телефона не са измерени.

## Все още не е проверено / непълно

- **GitHub push:** хранилището `4rsh14/avatype` съществува, но Muse GitHub конекторът в момента има достъп само за четене (403 при запис); все още нищо не е изпратено, така че CI никога не е работил. Първият push ще бъде истинската проверка на компилацията за Windows/macOS/Android/iOS.
- **Android:** не е компилирано локално (без SDK/NDK в средата за разработка); Kotlin + Gradle + JNI са написани спрямо документирани API. Тестването на емулатор и физическо устройство (Galaxy A52s) предстои.
- **iOS:** не е компилирано локално (без Xcode); неподписаната симулаторна компилация е в CI. Подписаният IPA изисква тайни за подписване.
- **Реална употреба на десктоп:** заснемането от микрофон, глобалната клавишна комбинация и вмъкването на текст се нуждаят от физическо тестване на Arch/Wayland, Windows и macOS. Прозорецът за наслагване (overlay) и настройките за всяко приложение все още не са изградени; интерфейсът за настройки е минимален (език + история).
- **Изтеглянето на модел през реален HTTPS** не беше упражнено от sandbox-а за разработка (изходящият прокси отхвърля HTTP клиента); същият кодов път е покрит от тестове за продължаване с локален сървър и инсталации с предварително поставени файлове.
- **Фиксиране на ревизията от HF:** манифестът фиксира контролните суми и ревизията `main`; фиксирайте към commit SHA преди първото издание.
- Брандингът е генерирана икона-заместител; все още няма екранни снимки.
- Без публикуване в магазини (Play/App Store) — по дизайн, изисква изрично разрешение и идентификационни данни.

## Задължения по лицензирането

- Целият продукт GPL-3.0-or-later (кодът + моделите на TinyASR го изискват).
- Вграденият изходен код на TinyASR е непроменен, с изключение на полетата за пакетиране; `crates/tinyasr/VENDORED.md` записва фиксирания commit. Crates.io `tinyasr` 0.1.0 е API v9, затова се вгражда API v10.
- NOTICE носи приписването за Silero VAD (MIT) и YODAS v3 (CC BY 3.0). Лицензите на зависимостите се проверяват в работния поток за сигурност; изходът на `cargo license` трябва да се преглежда за всяко издание.

_Това е първоначален/машинен превод; подобрения са добре дошли._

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
