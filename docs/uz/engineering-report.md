# Muhandislik hisoboti — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 ning halol holati (chiqarilmagan). Dalil belgilari: kompilyatsiya qilingan / birlik / integratsiya / emulyator / jismoniy.

## Amalga oshirilgan

- Litsenziyalar bilan Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text va TinyASR **tadqiqoti** (`docs/en/research.md`). Nom VoxTypedan (≥3 loyiha bilan toʻqnashgan) AvaTypega oʻzgartirildi.
- **Rust yadrosi** (`avatype-core`): qotirilgan model manifesti, davom ettiriladigan SHA-256 tekshirilgan atomik model yuklab olishlar (+ qoʻlda oflayn oʻrnatish, proksi/NO_PROXY ishlovi), audio quvuri yordamchilari, fa/en matn normallashtirish, tanish moyilligi bilan maxsus lugʻat, mahalliy sozlamalar/tarix, `AsrEngine` treyti + oqim sessiyalari va til aniqlash bilan TinyASR amalga oshirilishi.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4.1 MB binar fayl.
- **Ish stoli** (Tauri 2 + React/TS, fa RTL + en): mikrofon yozib olish (cpal), jonli oraliq natijalar bilan oqimli diktovka, avtomatik tilni aniqlash, almashish buferi zaxira varianti bilan kiritish, tray, Alt+Space global tezkor tugmasi, Wayland uchun `--toggle`/`--cancel` bitta nusxa masofadan boshqarishi, tarix.
- **Android** (Kotlin): model yuklab olish va diktovka bilan ilova, istalgan maydonga matn kiritadigan haqiqiy IME ovoz klaviaturasi, JNI FFI orqali.
- **iOS** (SwiftUI + UIKit kengaytmasi): oʻz ichiga olgan ilova yozib oladi va transkripsiya qiladi; klaviatura kengaytmasi App Group orqali kiritadi (kengaytmalarda mikrofonga kirish yoʻq — hujjatlashtirilgan, chetlab oʻtilmagan).
- **FFI** (`avatype-ffi`): yadro ustida C ABI + JNI bogʻlanishlari.
- **CI/CD:** CI (Linux/Windows/macOSda fmt/clippy/testlar, frontend yigʻish, manifest validatsiyasi), ish stoli paketlari (AppImage/DEB/RPM, MSI/NSIS, DMG), mobil (cargo-ndk orqali APK/AAB, iOS simulyatori), SHA256SUMS bilan teglangan relizlar, kod sifati va xavfsizlik ish oqimlari, dependabot, issue/PR shablonlari.
- **Hujjatlar:** ikki tilli README, tadqiqot, arxitektura, validatsiya, platformalar, maxfiylik, muammolarni bartaraf etish; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Haqiqatan tekshirilgan

| Test | Dalil |
|---|---|
| TinyASR fa/en transkripsiya, LID, oqim, vaqt belgilari | integratsiya, Linux x86_64, sintetik Piper nutqi, soʻzma-soʻz toʻgʻri |
| Model manifesti nazorat summalari va real yuklab olishlar | integratsiya |
| Yuklab olishni davom ettirish (Range), qisqa oʻqishda qayta urinish, nazorat summasini rad etish, atomik oʻrnatish | birlik (mahalliy HTTP server) |
| Audio mono/qayta namunalash/halqa buferi/sukunat, matn lugʻati/boʻshliq/RTL, saqlash aylanishi | birlik (8 yadro testi) |
| TinyASR yuqori oqim test toʻplami | birlik (32 test) |
| CLI uchdan-uchga: oʻrnatish → doctor → fa/en auto transkripsiya | integratsiya, Linux |
| Ish stoli frontend yigʻish (tsc + vite) | kompilyatsiya qilingan |
| Ish stoli Rust qobigʻi `cargo check` + reliz binar fayli (21 MB) | kompilyatsiya qilingan, Linux |
| JNI xususiyati bilan FFI kreyti | kompilyatsiya qilingan, Linux |
| Ish oqimi YAML yaroqliligi | tahlil qilingan (parsed) |

## Oʻlchangan unumdorlik (ushbu mashina: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: fayl oʻtishi 318 ms (RTF 0.039); CLI uchdan-uchga jarayon ishga tushishi + model yuklanishi bilan 0.78–1.17 s devor vaqti; maksimal RSS 96 MB.
- en 6.80 s: fayl oʻtishi 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Har bir klipda 20–23 oraliq natija bilan oqim portlashi RTF 0.30–0.39.
- LID ~105–114 ms, ikkala tilda ham p ≈ 0.95.
- Model paketi yuklab olish 36.6 MB; oʻrnatilgan 41 MB; yuklanish 0.3–0.9 s.
- `benchmarks/run.sh` bilan takrorlang.

Eslatma: sintetik toza TTS nutqi. Real mikrofon aniqligi, shovqinli muhitlar, uzun yozuvlar va telefon issiqlik holati oʻlchanmagan.

## Hali tekshirilmagan / tugallanmagan

- **GitHub push:** `4rsh14/avatype` repozitoriyi mavjud, lekin Muse GitHub ulagichi hozirda faqat oʻqish kirishiga ega (yozishda 403); hali hech narsa yuborilmagan, shuning uchun CI hech qachon ishlamagan. Birinchi push Windows/macOS/Android/iOS uchun haqiqiy kompilyatsiya darvozasi boʻladi.
- **Android:** mahalliy kompilyatsiya qilinmagan (ishlab chiqish muhitida SDK/NDK yoʻq); Kotlin + Gradle + JNI hujjatlashtirilgan APIlarga muvofiq yozilgan. Emulyator va jismoniy (Galaxy A52s) test kutilmoqda.
- **iOS:** mahalliy kompilyatsiya qilinmagan (Xcode yoʻq); imzolanmagan simulyator yigʻimi CI da. Imzolangan IPA imzolash sirlarini talab qiladi.
- **Ish stolida real foydalanish:** mikrofon yozib olish, global tezkor tugma va matn kiritish Arch/Wayland, Windows va macOSda jismoniy testni talab qiladi. Qoplama oynasi va har bir ilova sozlamalari hali yigʻilmagan; sozlamalar interfeysi minimal (til + tarix).
- **Real HTTPS orqali model yuklab olish** ishlab chiqish sandboxidan sinab koʻrilmadi (chiqish proksisi HTTP mijozini rad etadi); xuddi shu kod yoʻli mahalliy server davom ettirish testlari va oldindan joylashtirilgan fayl oʻrnatishlari bilan qamrab olingan.
- **HF reviziyasini qotirish:** manifest nazorat summalarini va `main` reviziyasini qotiradi; birinchi relizdan oldin commit SHAga qotiring.
- Brending — yaratilgan oʻrinbosar belgi; hali skrinshotlar yoʻq.
- Doʻkonlarda chiqarish yoʻq (Play/App Store) — dizayn boʻyicha, aniq ruxsat va maʼlumotlarni talab qiladi.

## Litsenziya majburiyatlari

- Butun mahsulot GPL-3.0-or-later (TinyASR kodi + modellari buni talab qiladi).
- Loyihaga kiritilgan TinyASR manbasi qadoqlash maydonlaridan tashqari oʻzgartirilmagan; `crates/tinyasr/VENDORED.md` qotirilgan commitni yozib oladi. Crates.io `tinyasr` 0.1.0 — API v9, shuning uchun API v10 kiritilgan.
- NOTICE Silero VAD (MIT) va YODAS v3 (CC BY 3.0) mualliflik koʻrsatmalarini oʻz ichiga oladi. Bogʻliqlik litsenziyalari xavfsizlik ish oqimida tekshiriladi; `cargo license` chiqishi har bir relizda koʻrib chiqilishi kerak.

_Bu dastlabki/mashina tarjimasi; uni yaxshilash boʻyicha takliflar mamnuniyat bilan qabul qilinadi._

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
