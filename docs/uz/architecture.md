# Arxitektura (qaror yozuvi, 2026-12-28)

## Qaror

- **Umumiy Rust yadrosi** (`crates/`): TinyASR ustidagi ASR abstraksiyasi, model menejeri, audio quvuri (qayta namunalash/mono/halqa buferi), VAD/gap tugashi, matnni keyingi qayta ishlash (lugʻat, fa/en tinish belgilari boʻshliqlari), saqlash (sozlamalar/tarix, faqat mahalliy), platforma treytlari.
- **Ish stoli + mobil qobiq: Tauri 2**, bitta React + TypeScript interfeys bilan (fa/en, RTL). Tauri kichik oʻrnatuvchilar (tizim WebView), tray, global tezkor tugma, avtomatik ishga tushirish va almashish buferi plaginlarini ish stolida, shuningdek xuddi shu kod bazasidan Android/iOS nishonlarini beradi.
- **Tauri bora olmaydigan joylarda mahalliy koʻpriklar**:
  - Android: Kotlin `InputMethodService` klaviaturasi + oldingi xizmat, Rust yadrosini JNI/UniFFI uslubidagi bogʻlanishlar orqali chaqiradi.
  - iOS: Swift oʻz ichiga olgan ilova yozib oladi (mikrofon), klaviatura kengaytmasi faqat App Group orqali ulashilgan matnni kiritadi. Klaviatura kengaytmalarida mikrofonga kirish yoʻqligi hujjatlashtirilganini chetlab oʻtishga urinish yoʻq.
  - Linux Wayland: global tezkor tugmalar ilovalar tomonidan roʻyxatdan oʻtkazila olmaydi; ilova CLI masofadan boshqarishni (`--toggle`, `--cancel`, Handy uslubida) taqdim etadi, shunda foydalanuvchilar kompozitor tezkor tugmasini (Hyprland/KDE/GNOME) unga bogʻlaydi. X11 global tezkor tugma plaginidan foydalanadi. Matn kiritish: ruxsat berilgan joyda almashish buferi + sintetik joylashtirish, faqat almashish buferi zaxira varianti, har bir sessiya uchun har doim hujjatlashtirilgan.
- **Model menejeri**: versiyalangan manifest (`models/manifest.json`), qotirilgan Hugging Face reviziyasi, har bir paket oʻlchami va SHA-256, davom ettiriladigan yuklab olish, atomik oʻrnatish (yuklab olish → tekshirish → qayta nomlash), bekor qilish, qoʻlda/oflayn oʻrnatish. Standart paket: `en-fa`. Faqat `.tzf.gz` ish vaqti paketlari, hech qachon float32 nazorat nuqtalari emas.
- **Litsenziya**: butun mahsulot uchun GPL-3.0-or-later (TinyASR kodi+modellari). NOTICE TinyASR, Silero VAD (MIT) va YODAS v3 (CC BY 3.0) mualliflik koʻrsatmalarini oʻz ichiga oladi.

## Nima uchun alternativalar emas

- Electron (OpenWhispr): iz yengillik maqsadiga zid.
- Har bir platforma uchun alohida mahalliy ilovalar: beshta kod bazasi, umumiy yadro yoʻq.
- Whisper.cpp: model oʻlchamlari (≥148 MB) va maxsus 34 MiB fa paketidan zaifroq fors hikoyasi; ASR abstraksiyasi orqasida mumkin boʻlib qoldirilgan.

## Platforma halolligi qoidalari

- "Qoʻllab-quvvatlanadi" degani: haqiqiy kirish nuqtasi + tekshirilgan integratsiya, kompilyatsiya qilingan / birlikda tekshirilgan / integratsiyada tekshirilgan / emulyator / jismoniy qurilma deb belgilangan.
- iOS IPA faqat imzolash maʼlumotlari bilan; aks holda simulyator/imzolanmagan arxiv, shunday belgilangan.
- Wayland kiritish va tezkor tugma chegaralari hujjatlashtirilgan, yashirilmagan.

## Yigʻish tartibi

1. TinyASR ni tekshirish: Linux x86_64 da yigʻish, fa+en namunalarini transkripsiya qilish, RAM/kechikish/RTF ni oʻlchash.
2. Rust yadrosi + model menejeri + CLI diktovka isboti.
3. Tauri ish stoli (avval Linux: Arch — qoʻllab-quvvatlovchining tizimi).
4. Android ilovasi + IME.
5. iOS ilovasi + klaviatura kengaytmasi.
6. CI matritsasi, qadoqlash, reliz avtomatlashtirish, davomida fa/en hujjatlar.

_Bu dastlabki/mashina tarjimasi; uni yaxshilash boʻyicha takliflar mamnuniyat bilan qabul qilinadi._
