# Ҳисоботи муҳандисӣ — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Ҳолати содиқонаи AvaType 0.2.0 (нашр нашудааст). Тамғаҳои далел:
компилятсияшуда / воҳидӣ / ҳамгироӣ / эмулятор / воқеӣ.

## Амалишуда

- **Таҳқиқот**и Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  ва TinyASR бо иҷозатномаҳо ([research.md](research.md)). Ном аз
  VoxType (бо ≥3 лоиҳа бархӯрд кард) ба AvaType тағйир дода шуд.
- **Ҳастаи Rust** (`avatype-core`): манифести собити модел, зеркашиҳои атомии
  идомапазири бо SHA-256 тасдиқшудаи модел (+ насби дастии офлайн,
  коркарди прокси/NO_PROXY), ёрдамчиҳои қубури садо, нормализатсияи матни fa/en,
  луғати фармоишӣ бо тарафдории шинохтан, танзимот/таърихи маҳаллӣ,
  хусусияти `AsrEngine` + амалисозии TinyASR бо сессияҳои ҷорӣ ва муайянкунии забон.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Бинарии 4.1 MB.
- **Мизикорӣ** (Tauri 2 + React/TS, fa RTL + en): гирифтани микрофон (cpal),
  диктаи ҷорӣ бо қисмиҳои зинда, муайянкунии худкори забон, гузоштан
  бо захираи буфери мубодила, трей, миёнбури умумии Alt+Space,
  дурдасти як-нусхаи `--toggle`/`--cancel` барои Wayland, таърих.
- **Android** (Kotlin): барнома бо зеркашии модел ва дикта, клавиатураи воқеии
  овозӣ IME, ки матнро ба ҳар майдон ворид мекунад, тавассути JNI FFI.
- **iOS** (SwiftUI + васеъкунии UIKit): барномаи дарбаргиранда сабт ва
  транскрипт мекунад; васеъкунии клавиатура тавассути App Group мегузорад (васеъкуниҳо
  ба микрофон дастрасӣ надоранд — ҳуҷҷат шудааст, канор гузошта нашудааст).
- **FFI** (`avatype-ffi`): пайвастҳои C ABI + JNI болои ҳаста.
- **CI/CD:** CI (fmt/clippy/санҷишҳо дар Linux/Windows/macOS, сохти фронтенд,
  тасдиқи манифест), бастаҳои мизикорӣ (AppImage/DEB/RPM,
  MSI/NSIS, DMG), мобилӣ (APK/AAB тавассути cargo-ndk, симулятори iOS),
  нашрҳои тамғагузорӣ бо SHA256SUMS, ҷараёнҳои сифати код ва амният,
  dependabot, қолабҳои issue/PR.
- **Ҳуҷҷатҳо:** README-и дузабона, таҳқиқот, меъморӣ, тасдиқ,
  платформаҳо, махфият, ҳалли мушкилот; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Ҳақиқатан санҷида шуд

| Санҷиш | Далел |
|---|---|
| Транскрипти fa/en-и TinyASR, LID, ҷорӣ, тамғаҳои вақт | ҳамгироӣ, Linux x86_64, нутқи синтетикии Piper, бехато |
| Чексуммаҳои манифести модел дар муқобили зеркашиҳои воқеӣ | ҳамгироӣ |
| Идомаи зеркашӣ (Range), такрори хониши кӯтоҳ, радди чексумма, насби атомӣ | воҳидӣ (сервери HTTP-и маҳаллӣ) |
| Садои моно/аз нав намунагирӣ/буфери ҳалқавӣ/хомӯшӣ, луғати матн/фосила/RTL, гардиши захира | воҳидӣ (8 санҷиши ҳаста) |
| Маҷмӯи санҷиши болоии TinyASR | воҳидӣ (32 санҷиш) |
| CLI сар то сар: насб → doctor → транскрипти fa/en auto | ҳамгироӣ, Linux |
| Сохти фронтенди мизикорӣ (tsc + vite) | компилятсияшуда |
| Пӯсти Rust-и мизикорӣ `cargo check` + бинарии нашрӣ (21 MB) | компилятсияшуда, Linux |
| Крейти FFI бо хусусияти JNI | компилятсияшуда, Linux |
| Эътибори YAML-и ҷараён | таҳлилшуда |

## Самаранокии ченшуда (ин мошин: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: гузариши файл 318 ms (RTF 0.039); CLI сар то сар 0.78–1.17 s
  вақти деворӣ, аз ҷумла оғози раванд + боркунии модел; RSS-и ҳадди аксар 96 MB.
- en 6.80 s: гузариши файл 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- RTF-и таркиши ҷорӣ 0.30–0.39 бо 20–23 қисмӣ барои ҳар клип.
- LID ~105–114 ms, p ≈ 0.95 ҳар ду забон.
- Зеркашии бастаҳои модел 36.6 MB; насбшуда 41 MB; боркунӣ 0.3–0.9 s.
- Бо `benchmarks/run.sh` такрор кунед.

Эҳтиёт: нутқи тозаи синтетикии TTS. Дақиқии микрофони воқеӣ, муҳитҳои
пурсадо, сабтҳои дароз ва гармии телефон чен нашудаанд.

## Ҳанӯз тасдиқ нашудааст / нопурра

- **Фиристодан ба GitHub:** репозиторийи `4rsh14/avatype` мавҷуд аст, аммо
  пайвасткунандаи GitHub-и Muse ҳоло дастрасии танҳо хондан дорад (403 ҳангоми навиштан);
  ҳанӯз ҳеҷ чиз фиристода нашудааст, бинобар ин CI ҳеҷ гоҳ иҷро нашудааст. Фиристодани аввал
  дарвозаи воқеии компилятсия барои Windows/macOS/Android/iOS хоҳад буд.
- **Android:** маҳаллӣ компилятсия нашудааст (дар муҳити рушд SDK/NDK нест);
  Kotlin + Gradle + JNI муқобили API-ҳои ҳуҷҷатшуда навишта шудаанд. Санҷиши эмулятор
  ва воқеӣ (Galaxy A52s) дар интизорӣ.
- **iOS:** маҳаллӣ компилятсия нашудааст (Xcode нест); сохти симулятори имзонашуда
  дар CI аст. IPA-и имзошуда сирҳои имзоро талаб мекунад.
- **Истифодаи воқеии мизикорӣ:** гирифтани микрофон, миёнбури умумӣ ва гузоштани матн
  ба санҷиши воқеӣ дар Arch/Wayland, Windows ва macOS ниёз доранд.
  Тирезаи қабатӣ ва танзимоти барои ҳар барнома ҳанӯз сохта нашудаанд; UI-и танзимот
  ҳадди ақал аст (забон + таърих).
- **Зеркашии модел тавассути HTTPS-и воқеӣ** аз қутии рушд иҷро нашуд
  (проксии баромад муштарӣ HTTP-ро рад мекунад); ҳамон роҳи код бо санҷишҳои идомаи
  сервери маҳаллӣ ва насбҳои файли омодашуда фаро гирифта шудааст.
- **Собиткунии ревизияи HF:** манифест чексуммаҳо ва ревизияи `main`-ро собит мекунад;
  пеш аз нашри аввал ба SHA-и коммит собит кунед.
- Брендинг нишонаи ҷойнишини тавлидшуда аст; ҳанӯз скриншотҳо нест.
- Нашр дар мағоза нест (Play/App Store) — аз рӯи тарҳ, ба иҷозати возеҳ
  ва маълумот ниёз дорад.

## Уҳдадориҳои иҷозатнома

- Тамоми маҳсулот GPL-3.0-or-later (коди TinyASR + моделҳо онро талаб мекунанд).
- Коди сарчашмаи ҷойгиршудаи TinyASR ба ҷуз майдонҳои бастабандӣ тағйир наёфтааст;
  `crates/tinyasr/VENDORED.md` коммити собитро сабт мекунад. Crates.io
  `tinyasr` 0.1.0 API v9 аст, аз ин рӯ ҷойгиркунии API v10.
- NOTICE ишораи Silero VAD (MIT) ва YODAS v3 (CC BY 3.0)-ро дорад. Иҷозатномаҳои
  вобастагӣ дар ҷараёни амният санҷида мешаванд; натиҷаи `cargo license` бояд барои
  ҳар нашр баррасӣ шавад.

---

_Ин тарҷумаи аввалӣ/мошинӣ аст; беҳтар кардани он хуш омадед._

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
