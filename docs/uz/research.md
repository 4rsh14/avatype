# Tadqiqot: mavjud loyihalar va TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Holat: ochiq READMElar, litsenziyalar, repozitoriy tuzilishi va ish oqimlari roʻyxatlarini manba darajasida tekshirish. Uchinchi tomon kodi ishga tushirilmadi ham, nusxalanmadi ham.

## Yoʻnaltiruvchi loyihalar

| Loyiha | Stek | Platformalar | ASR | Litsenziya | Nimani isbotlaydi / cheklovlar |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobil + ish stoli + korxona + CLI | macOS/Windows/Linux, mobil | Mahalliy Whisper (ixtiyoriy GPU) yoki bulut provayderlari, AI tozalash, lugʻat sinxronizatsiyasi | AGPL-3.0 | Toʻliq mahsulot yuzasi mavjud, lekin qamrov (korxona, sinxronizatsiya, bulut) yengil oflayn vositadan ancha ogʻirroq. |
| Handy | Tauri (Rust + React), Nix qadoqlash | Windows/macOS/Linux ish stoli | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Ish stoli UX uchun eng yaqin yoʻnalish: bosib turish/almashtirish tezkor tugmasi, istalgan maydonga joylashtirish, CLI masofadan boshqarish bayroqlari (`--toggle-transcription`, `--cancel`) — Wayland aylanma yechimi namunasi. Mobil yoʻq, modellar yuzlab MB. |
| OpenWhispr | Electron + React, Expo mobil | macOS/Windows/Linux, mobil | Mahalliy Whisper/Parakeet/CoreML + bulut BYOK, uchrashuvlar, diarizatsiya, agentlar | MIT | Eng keng funksiyalar toʻplami va reliz matritsasi (dmg/exe/AppImage/deb/rpm), lekin Electron izi hamda bulut/agent qamrovi yengillik maqsadiga zid. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux ish stoli | Mahalliy Whisper (148 MB–1.6 GB) yoki bulut BYOK, LLM qayta yozish, har bir ilova uchun profillar | MIT | Yaxshi namunalar: tezkor tugmada modelni yuklash/boʻsh turgandan keyin tushirish, Accessibility rad etilganda almashish buferi zaxira varianti, halol "ovozim qayerga ketadi" jadvali. Mobil yoʻq. |
| TinyASR (dkaraush) | Bogʻliqliklarsiz Rust kutubxonasi, C API, WASM | Mobil/ish stoli/brauzer (daʼvo qilingan) | INT4 Zipformer/Zapformer, 38 paket / 75 til, oqim + ikkinchi oʻtish, tinish belgilari, vaqt belgilari, Silero VAD, tinylid LID, tinypar abzaslar | GPL-3.0-or-later (kod **va** modellar) | Farqlovchi jihat: har bir paket ~30–38 MiB, ~40–46 MB RAM. Fors paketi mavjud; `en-fa` birlashgan paketi ham mavjud. |

## Rasmiy manbalardan tekshirilgan TinyASR faktlari

- Rust kreyt `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`, `std` (standart) va `c-api` xususiyatlari, **bogʻliqliklar yoʻq**. Mahalliy yigʻish: `cargo build --release --features c-api` → `libtinyasr.a`, sarlavhalar `include/tinyasr.h`, `include/tinylid.h`.
- SIMD yadrolari: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. Faqat CPU.
- Hugging Face `TelegramMessenger/TinyASR` dagi modellar: `models/*.tzf.gz` (38 paket), `tinylid.bin.gz` (~4 MiB, 78 til), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. `checkpoints/float32/` ostidagi Float32 nazorat nuqtalari oxirgi foydalanuvchilar tomonidan hech qachon yuklab olinmasligi kerak.
- Fors tili: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (yuqori oqim benchmarki, paket 34.2 MiB). Ingliz tili: 7.8/3.4 FLEURS, 13.5/6.6 CV17. Bular yuqori oqim raqamlari, bizning oʻlchovlarimiz emas.
- `en-fa` paketi mavjud, shuning uchun standart fors+ingliz oʻrnatish ikkita paket oʻrniga bitta ~35 MiB yuklab olish boʻlishi mumkin.
- Litsenziya: kutubxona va modellar uchun GPL-3.0-or-later; yuqori oqim tarqatuvchilardan ilova manbasini chiqarishni aniq soʻraydi. Silero VAD — MIT; oʻqitish maʼlumotlari YODAS v3 — CC BY 3.0 (mualliflik koʻrsatish talab qilinadi).

## Ushbu loyiha nimani boshqacha qiladi

1. Whisper oʻrniga TinyASR birinchi: bitta ~35 MiB paket fa+en ni qamraydi, yoʻnaltiruvchi loyihalardagi 148 MB–1.6 GB Whisper yuklab olishlarga qarshi.
2. Bulut yoʻq, hisob yoʻq, API kaliti yoʻq, telemetriya yoʻq — umuman, rejim sifatida ham emas.
3. Fors/ingliz birinchi darajali: RTL interfeys, aralash fa/en diktovka, fa lugʻati.
4. Haqiqiy Android IME (InputMethodService) va qoidalarga mos iOS dizayni (klaviatura kengaytmalarida mikrofonga kirish yoʻq; yozib olish oʻz ichiga olgan ilovada sodir boʻladi, matn kengaytma tomonidan App Group orqali kiritiladi).
5. Butun mahsulot uchun GPL-3.0-or-later, ruxsat beruvchi litsenziya bordek koʻrsatish oʻrniga TinyASR majburiyatlariga mos keladi.

## Yigʻish orqali tekshiriladigan ochiq savollar (taxmin qilinmagan)

- `tinyasr` 0.1.0 ning aniq Rust API yuzasi (oqim sessiyasi turi, audio formati: kutilayotgan namuna tezligi/kanallar, oqim modeli, bekor qilish).
- Kreyt crates.io da chiqarilganmi yoki qotirilgan git bogʻliqligi boʻlishi kerakmi; har ikki holatda ham commit boʻyicha qotirish.
- Model faylini yuklash: `.tzf.gz` oqimli yuklash va dekompressiya qilingan `.tzf`.
- Linux ARM64, Windows ARM64, macOS Intel da xatti-harakat (SIMD zaxira variantlari).
- iOS klaviatura kengaytmasi xotira chegaralari va ~46 MB model RAM: model, ehtimol, kengaytmada yashay olmaydi; u oʻz ichiga olgan ilovada yashashi kerak.

## Nomi

Asl ishchi nom "VoxType" kamida uchta ochiq ovoz bilan yozish loyihasi bilan toʻqnashadi (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). Loyiha 2026-12-28 da **AvaType** (آواتایپ) deb qayta nomlandi.

_Bu dastlabki/mashina tarjimasi; uni yaxshilash boʻyicha takliflar mamnuniyat bilan qabul qilinadi._
