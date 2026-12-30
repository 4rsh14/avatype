# Инженерлік есеп — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 адал күйі (шығарылмаған). Дәлел белгілері: компиляцияланған / бірлік / интеграция / эмулятор / физикалық.

## Іске асырылды

- Лицензияларымен Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text және TinyASR **зерттеуі** (`research.md`). Атауы VoxType-тан (≥3 жобамен соқтығысты) AvaType-қа өзгертілді.
- **Rust өзегі** (`avatype-core`): бекітілген модель манифесті, жалғастырылатын SHA-256 тексерілген атомдық модель жүктеулері (+ қолмен офлайн орнату, proxy/NO_PROXY өңдеу), аудио құбыры көмекшілері, fa/en мәтін нормалау, тану бейімділігі бар реттелетін сөздік, жергілікті параметрлер/тарих, `AsrEngine` трейті + ағын сессиялары мен тіл анықтауы бар TinyASR іске асыруы.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4.1 MB екілік файл.
- **Жұмыс үстелі** (Tauri 2 + React/TS, fa RTL + en): микрофон түсіру (cpal), тірі аралықтары бар ағындық диктовка, авто тіл анықтау, алмасу буфері баламасымен енгізу, науа, Alt+Space жаһандық таңбашасы, Wayland үшін `--toggle`/`--cancel` бір дана қашықтан басқару, тарих.
- **Android** (Kotlin): модель жүктеу және диктовкасы бар қолданба, кез келген өріске мәтін енгізетін нақты IME дауыстық пернетақтасы, JNI FFI арқылы.
- **iOS** (SwiftUI + UIKit кеңейтімі): құрамындағы қолданба жазады және транскрипциялайды; пернетақта кеңейтімі App Group арқылы енгізеді (кеңейтімдердің микрофонға қол жеткізуі жоқ — құжатталған, айналып өтпеген).
- **FFI** (`avatype-ffi`): өзек үстіндегі C ABI + JNI байлаулары.
- **CI/CD:** CI (Linux/Windows/macOS-та fmt/clippy/тесттер, алдыңғы бөлік құру, манифест валидациясы), жұмыс үстелі пакеттері (AppImage/DEB/RPM, MSI/NSIS, DMG), мобильді (cargo-ndk арқылы APK/AAB, iOS симуляторы), SHA256SUMS бар белгіленген шығарылымдар, код сапасы және қауіпсіздік жұмыс ағындары, dependabot, мәселе/PR үлгілері.
- **Құжаттар:** екі тілді README, зерттеу, архитектура, валидация, платформалар, жеке өмір, ақаулықтарды жою; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Шынымен тестіленді

| Тест | Дәлел |
|---|---|
| TinyASR fa/en транскрипциясы, LID, ағын, уақыт белгілері | интеграция, Linux x86_64, синтетикалық Piper сөйлеуі, сөзбе-сөз мінсіз |
| Модель манифесті бақылау сомалары және нақты жүктеулер | интеграция |
| Жүктеуді жалғастыру (Range), қысқа оқуды қайталау, бақылау сомасын қабылдамау, атомдық орнату | бірлік (жергілікті HTTP сервері) |
| Аудио mono/қайта үлгілеу/сақина буфері/тыныштық, мәтін сөздігі/аралық/RTL, сақтау айналымы | бірлік (8 өзек тесті) |
| TinyASR жоғары ағындық тест жиынтығы | бірлік (32 тест) |
| CLI ұшынан ұшына: орнату → doctor → fa/en auto транскрипциялау | интеграция, Linux |
| Жұмыс үстелі алдыңғы бөлігін құру (tsc + vite) | компиляцияланған |
| Жұмыс үстелі Rust қабығы `cargo check` + шығарылым екілік файлы (21 MB) | компиляцияланған, Linux |
| JNI мүмкіндігі бар FFI crate | компиляцияланған, Linux |
| Жұмыс ағыны YAML жарамдылығы | талданды |

## Өлшенген өнімділік (бұл машина: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: файл өтуі 318 ms (RTF 0.039); CLI ұшынан ұшына процесс іске қосу + модель жүктеуді қоса 0.78–1.17 s қабырға; максималды RSS 96 MB.
- en 6.80 s: файл өтуі 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Клипке 20–23 аралықпен ағын жарылысы RTF 0.30–0.39.
- LID ~105–114 ms, екі тілде де p ≈ 0.95.
- Модель пакетін жүктеу 36.6 MB; орнатылған 41 MB; жүктеу 0.3–0.9 s.
- `benchmarks/run.sh` арқылы қайталаңыз.

Ескерту: синтетикалық таза TTS сөйлеуі. Нақты микрофон дәлдігі, шулы орталар, ұзақ жазбалар және телефон жылуы өлшенбеген.

## Әлі тексерілмеген / толық емес

- **GitHub итеру:** `4rsh14/avatype` репозиторийі бар, бірақ Muse GitHub қосқышы қазір тек оқуға қол жеткізеді (жазуда 403); әлі ештеңе итерілмеді, сондықтан CI ешқашан жұмыс істемеді. Бірінші итеру Windows/macOS/Android/iOS үшін нақты компиляция қақпасы болады.
- **Android:** жергілікті компиляцияланбады (әзірлеу ортасында SDK/NDK жоқ); Kotlin + Gradle + JNI құжатталған API-ларға қарсы жазылды. Эмулятор және физикалық (Galaxy A52s) тестілеу күтілуде.
- **iOS:** жергілікті компиляцияланбады (Xcode жоқ); қол қойылмаған симулятор құрылысы CI-да. Қол қойылған IPA қол қою құпияларын талап етеді.
- **Жұмыс үстелін нақты пайдалану:** микрофон түсіру, жаһандық таңбаша және мәтін енгізу Arch/Wayland, Windows және macOS-та физикалық тестілеуді қажет етеді. Қабаттасу терезесі мен қолданбаға арналған параметрлер әлі құрылмаған; параметрлер UI минималды (тіл + тарих).
- **Нақты HTTPS арқылы модель жүктеу** әзірлеу sandbox-ынан орындалмады (шығу проксисі HTTP клиентін қабылдамайды); сол код жолы жергілікті серверді жалғастыру тесттерімен және себілген файл орнатуларымен қамтылған.
- **HF ревизиясын бекіту:** манифест бақылау сомалары мен `main` ревизиясын бекітеді; бірінші шығарылымға дейін commit SHA-ға бекітіңіз.
- Брендинг — жасалған орын толтырғыш белгіше; әлі скриншоттар жоқ.
- Дүкен жариялауы жоқ (Play/App Store) — жобалау бойынша, анық рұқсат пен тіркелгі деректері керек.

## Лицензиялау міндеттемелері

- Бүкіл өнім GPL-3.0-or-later (TinyASR коды + модельдері талап етеді).
- Енгізілген TinyASR бастапқы коды бумалау өрістерінен басқа өзгертілмеген; `crates/tinyasr/VENDORED.md` бекітілген commit-ті жазады. Crates.io `tinyasr` 0.1.0 — API v9, сондықтан API v10 енгізілді.
- NOTICE Silero VAD (MIT) және YODAS v3 (CC BY 3.0) атрибуциясын қамтиды. Тәуелділік лицензиялары қауіпсіздік жұмыс ағынында тексеріледі; `cargo license` шығысы шығарылым сайын қаралуы керек.

_Бұл бастапқы/машиналық аударма және оны жақсарту қош келдіңіз._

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
