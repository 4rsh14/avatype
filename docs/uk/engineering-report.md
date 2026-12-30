# Інженерний звіт — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Чесний стан AvaType 0.2.0 (ще не випущено). Позначки доказів:
compiled / unit / integration / emulator / physical.

## Реалізовано

- **Дослідження** Voquill, Handy, OpenWhispr,
  JDrechsler/speech-to-text і TinyASR з ліцензіями
  (`docs/en/research.md`). Назву змінено з VoxType (збігалася з ≥3
  проєктами) на AvaType.
- **Ядро на Rust** (`avatype-core`): зафіксований маніфест моделей,
  атомарні завантаження моделей із можливістю відновлення та
  перевіркою SHA-256 (+ ручне офлайн-встановлення, обробка
  proxy/NO_PROXY), допоміжні засоби аудіоконвеєра, нормалізація
  тексту fa/en, користувацький словник зі зсувом розпізнавання,
  локальні налаштування/історія, трейт `AsrEngine` + реалізація
  TinyASR із потоковими сесіями та визначенням мови.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Бінарний файл 4.1 МБ.
- **Настільна версія** (Tauri 2 + React/TS, fa RTL + en): захоплення
  з мікрофона (cpal), потокове диктування з проміжними результатами
  в реальному часі, автоматичне визначення мови, вставлення із
  запасним варіантом через буфер обміну, трей, глобальне скорочення
  Alt+Space, дистанційне керування єдиним екземпляром
  `--toggle`/`--cancel` для Wayland, історія.
- **Android** (Kotlin): застосунок із завантаженням моделі та
  диктуванням, справжня голосова клавіатура IME, що вставляє текст у
  будь-яке поле, через JNI FFI.
- **iOS** (SwiftUI + розширення UIKit): застосунок-контейнер записує
  й транскрибує; розширення клавіатури вставляє через App Group
  (розширення не мають доступу до мікрофона — задокументовано, не
  обходиться).
- **FFI** (`avatype-ffi`): C ABI + прив'язки JNI поверх ядра.
- **CI/CD:** CI (fmt/clippy/тести на Linux/Windows/macOS, збірка
  фронтенду, валідація маніфесту), настільні пакети
  (AppImage/DEB/RPM, MSI/NSIS, DMG), мобільні (APK/AAB через
  cargo-ndk, симулятор iOS), релізи з тегами та SHA256SUMS, робочі
  процеси якості коду й безпеки, dependabot, шаблони issue/PR.
- **Документація:** двомовний README, дослідження, архітектура,
  валідація, платформи, приватність, усунення несправностей;
  CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE,
  NOTICE.

## Справді перевірено

| Тест | Докази |
|---|---|
| Транскрипція TinyASR fa/en, LID, потокова обробка, часові мітки | integration, Linux x86_64, синтетичне мовлення Piper, бездоганно щодо слів |
| Контрольні суми маніфесту моделей проти реальних завантажень | integration |
| Відновлення завантаження (Range), повторна спроба після короткого читання, відхилення за контрольною сумою, атомарне встановлення | unit (локальний сервер HTTP) |
| Аудіо моно/ресемплінг/кільцевий буфер/тиша, текстовий словник/пробіли/RTL, круговий обхід сховища | unit (8 тестів ядра) |
| Набір тестів TinyASR від розробників вище за течією | unit (32 тести) |
| CLI наскрізно: встановлення → doctor → транскрипція fa/en auto | integration, Linux |
| Збірка фронтенду настільної версії (tsc + vite) | compiled |
| Оболонка настільної версії на Rust `cargo check` + релізний бінарний файл (21 МБ) | compiled, Linux |
| Крейт FFI з функцією JNI | compiled, Linux |
| Дійсність YAML робочих процесів | parsed |

## Виміряна продуктивність (ця машина: віртуальна машина Linux x86_64, 4 vCPU)

- fa 8.19 с: прохід файлу 318 мс (RTF 0.039); CLI наскрізно
  0.78–1.17 с настінного часу, включно із запуском процесу +
  завантаженням моделі; максимальний RSS 96 МБ.
- en 6.80 с: прохід файлу 383 мс (RTF 0.056); CLI 0.63–0.67 с; RSS
  ~91 МБ.
- RTF пакетної потокової обробки 0.30–0.39 із 20–23 проміжними
  результатами на кліп.
- LID ~105–114 мс, p ≈ 0.95 обома мовами.
- Завантаження пакета моделей 36.6 МБ; встановлено 41 МБ;
  завантаження 0.3–0.9 с.
- Повторіть за допомогою `benchmarks/run.sh`.

Застереження: синтетичне чисте мовлення TTS. Точність із реальним
мікрофоном, шумні середовища, довгі записи та тепловий режим
телефонів не виміряно.

## Ще не перевірено / не завершено

- **Пуш на GitHub:** репозиторій `4rsh14/avatype` існує, але
  конектор GitHub Muse наразі має доступ лише для читання (403 під
  час запису); ще нічого не запушено, тож CI ніколи не запускався.
  Перший пуш буде справжнім контрольним етапом компіляції для
  Windows/macOS/Android/iOS.
- **Android:** не скомпільовано локально (немає SDK/NDK у середовищі
  розробки); Kotlin + Gradle + JNI написано за задокументованими
  API. Тестування на емуляторі та фізичному пристрої (Galaxy A52s)
  ще попереду.
- **iOS:** не скомпільовано локально (немає Xcode); непідписана
  збірка для симулятора є в CI. Підписаний IPA потребує секретів
  підпису.
- **Реальне використання настільної версії:** захоплення з
  мікрофона, глобальне скорочення та вставлення тексту потребують
  фізичного тестування на Arch/Wayland, Windows і macOS. Накладне
  вікно та налаштування для окремих застосунків ще не побудовано;
  інтерфейс налаштувань мінімальний (мова + історія).
- **Завантаження моделі через справжній HTTPS** не перевірялося з
  пісочниці розробки (вихідний проксі відхиляє клієнт HTTP); той
  самий шлях коду охоплено тестами відновлення на локальному
  сервері та встановленнями із заздалегідь розміщених файлів.
- **Фіксація ревізії HF:** маніфест фіксує контрольні суми та
  ревізію `main`; перед першим релізом зафіксувати на SHA коміту.
- Брендинг — згенерована піктограма-заповнювач; знімків екрана ще
  немає.
- Жодної публікації в магазинах (Play/App Store) — за задумом,
  потрібні явний дозвіл та облікові дані.

## Ліцензійні зобов'язання

- Весь продукт GPL-3.0-or-later (код + моделі TinyASR цього
  вимагають).
- Вендорений вихідний код TinyASR незмінений, окрім полів пакування;
  `crates/tinyasr/VENDORED.md` записує зафіксований коміт. Крейт
  `tinyasr` 0.1.0 на crates.io — це API v9, звідси вендоринг API
  v10.
- NOTICE містить відомості про авторство Silero VAD (MIT) і YODAS
  v3 (CC BY 3.0). Ліцензії залежностей перевіряються в робочому
  процесі безпеки; вивід `cargo license` слід переглядати для
  кожного релізу.

_Це початковий/машинний переклад; покращення вітаються._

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
