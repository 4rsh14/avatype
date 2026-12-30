# Инженердик отчет — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 чынчыл абалы (чыгарыла элек). Далил белгилери: компиляцияланган / бирдик / интеграция / эмулятор / физикалык.

## Ишке ашырылды

- Лицензиялары менен Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text жана TinyASR **изилдөөсү** (`research.md`). Аталышы VoxType-тан (≥3 долбоор менен кагылышты) AvaType-ка өзгөртүлдү.
- **Rust өзөгү** (`avatype-core`): бекитилген модель манифести, улантылуучу SHA-256 текшерилген атомдук модель жүктөөлөрү (+ кол менен офлайн орнотуу, proxy/NO_PROXY иштетүү), аудио түтүгү жардамчылары, fa/en текст нормалоо, таануу калыстыгы бар ыңгайлаштырылган сөздүк, жергиликтүү жөндөөлөр/тарых, `AsrEngine` трейты + агым сессиялары жана тил аныктоосу бар TinyASR ишке ашыруусу.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4.1 MB экилик файл.
- **Иш такта** (Tauri 2 + React/TS, fa RTL + en): микрофон тартуу (cpal), жандуу аралыктары бар агымдык диктовка, авто тил аныктоо, алмашуу буферинин альтернативасы менен киргизүү, табак, Alt+Space глобалдык жарлыгы, Wayland үчүн `--toggle`/`--cancel` бир нуска аралыктан башкаруу, тарых.
- **Android** (Kotlin): модель жүктөө жана диктовкасы бар тиркеме, каалаган талаага текст киргизген чыныгы IME үн клавиатурасы, JNI FFI аркылуу.
- **iOS** (SwiftUI + UIKit кеңейтүүсү): курамындагы тиркеме жазат жана транскрипциялайт; клавиатура кеңейтүүсү App Group аркылуу киргизет (кеңейтүүлөрдүн микрофонго кирүүсү жок — документтелген, айланып өтпөгөн).
- **FFI** (`avatype-ffi`): өзөк үстүндөгү C ABI + JNI байлоолору.
- **CI/CD:** CI (Linux/Windows/macOS-та fmt/clippy/тесттер, алдыңкы бөлүктү куруу, манифест валидациясы), иш такта пакеттери (AppImage/DEB/RPM, MSI/NSIS, DMG), мобилдик (cargo-ndk аркылуу APK/AAB, iOS симулятору), SHA256SUMS бар белгиленген чыгарылыштар, код сапаты жана коопсуздук жумуш агымдары, dependabot, көйгөй/PR калыптары.
- **Документтер:** эки тилдүү README, изилдөө, архитектура, валидация, платформалар, купуялуулук, көйгөйлөрдү чечүү; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Чындап тесттелди

| Тест | Далил |
|---|---|
| TinyASR fa/en транскрипциясы, LID, агым, убакыт белгилери | интеграция, Linux x86_64, синтетикалык Piper сүйлөөсү, сөзме-сөз мыкты |
| Модель манифестинин текшерүү суммалары жана чыныгы жүктөөлөр | интеграция |
| Жүктөөнү улантуу (Range), кыска окууну кайталоо, текшерүү суммасын кабыл албоо, атомдук орнотуу | бирдик (жергиликтүү HTTP сервери) |
| Аудио mono/кайра үлгүлөө/шакек буфери/тынчтык, текст сөздүгү/аралык/RTL, сактоо айлануусу | бирдик (8 өзөк тести) |
| TinyASR жогорку агым тест топтому | бирдик (32 тест) |
| CLI учунан учуна: орнотуу → doctor → fa/en auto транскрипциялоо | интеграция, Linux |
| Иш такта алдыңкы бөлүгүн куруу (tsc + vite) | компиляцияланган |
| Иш такта Rust кабыгы `cargo check` + чыгарылыш экилик файлы (21 MB) | компиляцияланган, Linux |
| JNI мүмкүнчүлүгү бар FFI crate | компиляцияланган, Linux |
| Жумуш агымы YAML жарамдуулугу | талданды |

## Өлчөнгөн өндүрүмдүүлүк (бул машина: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: файл өтүү 318 ms (RTF 0.039); CLI учунан учуна процесс ишке киргизүү + модель жүктөөнү кошо 0.78–1.17 s дубал; максималдуу RSS 96 MB.
- en 6.80 s: файл өтүү 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Клипке 20–23 аралык менен агым жарылуусу RTF 0.30–0.39.
- LID ~105–114 ms, эки тилде тең p ≈ 0.95.
- Модель пакетин жүктөө 36.6 MB; орнотулган 41 MB; жүктөө 0.3–0.9 s.
- `benchmarks/run.sh` аркылуу кайталаңыз.

Эскертүү: синтетикалык таза TTS сүйлөөсү. Чыныгы микрофон тактыгы, ызы-чуулуу чөйрөлөр, узун жазуулар жана телефон жылуулугу өлчөнгөн жок.

## Дагы текшериле элек / толук эмес

- **GitHub түртүү:** `4rsh14/avatype` репозиторийи бар, бирок Muse GitHub туташтыргычы азыр окууга гана кирет (жазууда 403); дагы эч нерсе түртүлгөн жок, ошондуктан CI эч качан иштеген жок. Биринчи түртүү Windows/macOS/Android/iOS үчүн чыныгы компиляция дарбазасы болот.
- **Android:** жергиликтүү компиляцияланган жок (иштеп чыгуу чөйрөсүндө SDK/NDK жок); Kotlin + Gradle + JNI документтелген API-ларга каршы жазылды. Эмулятор жана физикалык (Galaxy A52s) тесттөө күтүлүүдө.
- **iOS:** жергиликтүү компиляцияланган жок (Xcode жок); кол коюлбаган симулятор курулушу CI-да. Кол коюлган IPA кол коюу сырларын талап кылат.
- **Иш тактаны чыныгы колдонуу:** микрофон тартуу, глобалдык жарлык жана текст киргизүү Arch/Wayland, Windows жана macOS-та физикалык тесттөөнү талап кылат. Кабаттоо терезеси жана тиркемеге арналган жөндөөлөр дагы курулган жок; жөндөөлөр UI минималдуу (тил + тарых).
- **Чыныгы HTTPS аркылуу модель жүктөө** иштеп чыгуу sandbox-ынан аткарылган жок (чыгуу проксиси HTTP кардардын кабыл албайт); ошол код жолу жергиликтүү серверди улантуу тесттери жана себилген файл орнотуулары менен камтылган.
- **HF ревизиясын бекитүү:** манифест текшерүү суммаларын жана `main` ревизиясын бекитет; биринчи чыгарылышка чейин commit SHA-га бекитиңиз.
- Брендинг — жасалган орун толтуруучу сөлөкөт; дагы скриншоттор жок.
- Дүкөн жарыялоосу жок (Play/App Store) — долбоорлоо боюнча, ачык уруксат жана ишеним каттары керек.

## Лицензиялоо милдеттенмелери

- Бүт өнүм GPL-3.0-or-later (TinyASR коду + моделдери талап кылат).
- Киргизилген TinyASR баштапкы коду таңгактоо талааларынан башка өзгөртүлгөн жок; `crates/tinyasr/VENDORED.md` бекитилген commit-ти жазат. Crates.io `tinyasr` 0.1.0 — API v9, ошондуктан API v10 киргизилди.
- NOTICE Silero VAD (MIT) жана YODAS v3 (CC BY 3.0) атрибуциясын камтыйт. Көз карандылык лицензиялары коопсуздук жумуш агымында текшерилет; `cargo license` чыгышы чыгарылыш сайын каралышы керек.

_Бул баштапкы/машиналык котормо жана аны жакшыртуу кош келиңиз._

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
