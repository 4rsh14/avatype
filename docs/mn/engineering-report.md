# Инженерийн тайлан — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 (хараахан гараагүй)-ийн үнэнч төлөв. Нотолгооны
шошго: эмхэтгэсэн / нэгж / интеграц / эмулятор / биечилсэн.

## Хэрэгжүүлсэн

- Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text болон
  TinyASR-ийн **судалгаа** лицензүүдтэй (`research.md`). Нэрийг
  VoxType (≥3 төсөлтэй мөргөлдсөн)-ээс AvaType болгон өөрчилсөн.
- **Rust цөм** (`avatype-core`): бэхлэгдсэн загварын манифест,
  үргэлжлүүлэн татах боломжтой SHA-256-аар шалгагдсан атом загвар
  татан авалтууд (+ гараар офлайн суулгалт, прокси/NO_PROXY
  боловсруулалт), аудио дамжуулах хоолойн туслахууд, fa/en текст
  хэвийн болгох, танин мэдэх хазайлттай захиалгат толь бичиг, орон
  нутгийн тохиргоо/түүх, урсгал сессүүд болон хэл илрүүлэлттэй
  `AsrEngine` шинж чанар + TinyASR хэрэгжүүлэлт.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB хоёртын файл.
- **Ширээний** (Tauri 2 + React/TS, fa RTL + en): микрофон барих
  (cpal), амьд хэсэгчилсэн үр дүнтэй урсгал дикт, автомат хэл таних,
  санах ойн самбарын нөөцтэй оруулах, тавиур, Alt+Space глобал
  товчлол, Wayland-д `--toggle`/`--cancel` нэг жишээний алсын
  удирдлага, түүх.
- **Android** (Kotlin): загвар татан авалт болон дикттэй програм,
  JNI FFI-ээр аливаа талбарт текст оруулдаг жинхэнэ IME дуу хоолойн
  гар.
- **iOS** (SwiftUI + UIKit өргөтгөл): агуулсан програм бичиж
  хувиргадаг; гарын өргөтгөл App Group-ээр оруулдаг (өргөтгөлүүдэд
  микрофонд хандах эрх байхгүй — баримтжуулсан, тойроогүй).
- **FFI** (`avatype-ffi`): цөм дээрх C ABI + JNI холболтууд.
- **CI/CD:** CI (Linux/Windows/macOS дээр fmt/clippy/туршилтууд,
  урд талын бүтээл, манифест баталгаажуулалт), ширээний багцууд
  (AppImage/DEB/RPM, MSI/NSIS, DMG), гар утас (cargo-ndk-ээр APK/AAB,
  iOS симулятор), SHA256SUMS-тай шошготой хувилбарууд, кодын чанар
  болон аюулгүй байдлын ажлын урсгалууд, dependabot, issue/PR загварууд.
- **Баримт бичиг:** хоёр хэлтэй README, судалгаа, архитектур,
  баталгаажуулалт, платформууд, хувийн нууцлал, асуудал шийдвэрлэх;
  CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Үнэхээр туршсан

| Туршилт | Нотолгоо |
|---|---|
| TinyASR fa/en хувиргалт, LID, урсгал, хугацааны тэмдэглэгээ | интеграц, Linux x86_64, синтетик Piper яриа, үг бүрээрээ төгс |
| Загварын манифестын шалгах нийлбэрүүд бодит татан авалтуудын эсрэг | интеграц |
| Татан авалт үргэлжлүүлэх (Range), богино уншилтын дахин оролдлого, шалгах нийлбэрийн татгалзал, атом суулгалт | нэгж (орон нутгийн HTTP сервер) |
| Аудио моно/дахин түүвэрлэх/цагираг буфер/чимээгүй, текст толь бичиг/зай/RTL, хадгалалтын тойрог | нэгж (8 цөмийн туршилт) |
| TinyASR дээд урсгалын туршилтын багц | нэгж (32 туршилт) |
| CLI эцсээс эцэс хүртэл: суулгах → doctor → fa/en auto хувиргах | интеграц, Linux |
| Ширээний урд талын бүтээл (tsc + vite) | эмхэтгэсэн |
| Ширээний Rust бүрхүүл `cargo check` + хувилбарын хоёртын файл (21 MB) | эмхэтгэсэн, Linux |
| JNI боломжтой FFI crate | эмхэтгэсэн, Linux |
| Ажлын урсгалын YAML хүчинтэй байдал | задалсан |

## Хэмжсэн гүйцэтгэл (энэ машин: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: файлын дамжуулалт 318 ms (RTF 0.039); CLI эцсээс эцэс
  хүртэл процесс эхлэх + загвар ачаалахыг оролцуулаад 0.78–1.17 s
  ханын хугацаа; хамгийн их RSS 96 MB.
- en 6.80 s: файлын дамжуулалт 383 ms (RTF 0.056); CLI 0.63–0.67 s;
  RSS ~91 MB.
- Урсгал тэсрэлтийн RTF 0.30–0.39, клип бүрд 20–23 хэсэгчилсэн үр дүн.
- LID ~105–114 ms, хоёр хэлд p ≈ 0.95.
- Загварын багцын татан авалт 36.6 MB; суулгасан 41 MB; ачаалах
  0.3–0.9 s.
- `benchmarks/run.sh`-аар давтах.

Анхааруулга: синтетик цэвэр TTS яриа. Бодит микрофоны нарийвчлал,
шуугиантай орчин, урт бичлэгүүд болон утасны дулааны байдал
хэмжигдээгүй.

## Хараахан баталгаажаагүй / бүрэн бус

- **GitHub түлхэх:** `4rsh14/avatype` репозитор оршин байдаг боловч
  Muse GitHub холбогч одоогоор зөвхөн унших эрхтэй (бичихэд 403);
  юу ч хараахан түлхэгдээгүй тул CI хэзээ ч ажиллаагүй. Анхны түлхэлт
  нь Windows/macOS/Android/iOS-ийн жинхэнэ эмхэтгэлийн хаалга болно.
- **Android:** орон нутагт эмхэтгэгдээгүй (хөгжүүлэлтийн орчинд
  SDK/NDK байхгүй); Kotlin + Gradle + JNI нь баримтжуулсан API-уудын
  эсрэг бичигдсэн. Эмулятор болон биечилсэн (Galaxy A52s) туршилт
  хүлээгдэж байна.
- **iOS:** орон нутагт эмхэтгэгдээгүй (Xcode байхгүй); гарын үсэггүй
  симуляторын бүтээл CI-д байна. Гарын үсэгтэй IPA-д гарын үсгийн
  нууцууд хэрэгтэй.
- **Ширээний бодит хэрэглээ:** микрофон барих, глобал товчлол болон
  текст оруулах нь Arch/Wayland, Windows болон macOS дээр биечилсэн
  туршилт хэрэгтэй. Давхарлах цонх болон програм тус бүрийн тохиргоо
  хараахан бүтээгдээгүй; тохиргооны UI нь хамгийн бага (хэл + түүх).
- **Бодит HTTPS-ээр загвар татан авалтыг** хөгжүүлэлтийн элсэн
  хайрцагнаас хэрэгжүүлээгүй (гарах прокси нь HTTP үйлчлүүлэгчийг
  татгалздаг); ижил код замыг орон нутгийн серверийн үргэлжлүүлэх
  туршилтууд болон үрэлсэн файлын суулгалтууд хамардаг.
- **HF засвар бэхлэх:** манифест нь шалгах нийлбэрүүд болон `main`
  засварыг бэхэлдэг; анхны хувилбараас өмнө коммит SHA-д бэхлэх.
- Брэндинг нь үүсгэсэн орлуулагч дүрс; дэлгэцийн зураг хараахан байхгүй.
- Дэлгүүрт нийтлэхгүй (Play/App Store) — загвараараа, тодорхой
  зөвшөөрөл болон итгэмжлэл хэрэгтэй.

## Лицензийн үүргүүд

- Бүхэл бүтээгдэхүүн GPL-3.0-or-later (TinyASR код + загварууд үүнийг
  шаарддаг).
- Суулгагдсан TinyASR эх сурвалж нь багцлалтын талбаруудаас бусад нь
  өөрчлөгдөөгүй; `crates/tinyasr/VENDORED.md` нь бэхлэгдсэн коммитыг
  бүртгэдэг. Crates.io `tinyasr` 0.1.0 нь API v9 тул API v10-ийг
  суулгаж байна.
- NOTICE нь Silero VAD (MIT) болон YODAS v3 (CC BY 3.0) эх сурвалжийн
  дурдалтыг агуулдаг. Хамаарлын лицензийг аюулгүй байдлын ажлын
  урсгалд шалгадаг; `cargo license` гаралтыг хувилбар бүрд шалгах
  ёстой.

_Энэ орчуулга нь анхан шатны/машин орчуулга бөгөөд түүнийг сайжруулахад оруулах хувь нэмрийг талархан хүлээж авна._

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
