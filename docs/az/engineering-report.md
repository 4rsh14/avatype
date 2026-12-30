# Mühəndislik hesabatı — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0-ın (hələ buraxılmayıb) dürüst vəziyyəti. Sübut etiketləri:
kompilyasiya olunmuş / vahid / inteqrasiya / emulator / fiziki.

## Həyata keçirilib

- Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text və TinyASR-ın
  lisenziyalarla **tədqiqatı** (`research.md`). Ad VoxType-dan (≥3 layihə
  ilə toqquşurdu) AvaType-a dəyişdirildi.
- **Rust nüvəsi** (`avatype-core`): sabitləşdirilmiş model manifesti,
  davam etdirilə bilən SHA-256 ilə yoxlanılmış atomik model yükləmələri
  (+ əl ilə oflayn quraşdırma, proksi/NO_PROXY idarəetməsi), səs boru
  xətti köməkçiləri, fa/en mətn normallaşdırması, tanıma meyli ilə xüsusi
  lüğət, yerli parametrlər/tarixçə, `AsrEngine` trait-i + axın sessiyaları
  və dil aşkarlanması ilə TinyASR həyata keçirilməsi.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB binar fayl.
- **Masaüstü** (Tauri 2 + React/TS, fa RTL + en): mikrofon tutma (cpal),
  canlı qismən nəticələrlə axın diktəsi, avtomatik dil ID, mübadilə
  buferi ehtiyatı ilə daxiletmə, tray, Alt+Space qlobal qısayolu, Wayland
  üçün `--toggle`/`--cancel` tək nümunə uzaqdan idarəetmə, tarixçə.
- **Android** (Kotlin): model yükləməsi və diktə ilə tətbiq, istənilən
  sahəyə mətn yazan real IME səs klaviaturası, JNI FFI üzərindən.
- **iOS** (SwiftUI + UIKit genişlənməsi): ehtiva edən tətbiq yazır və
  transkripsiya edir; klaviatura genişlənməsi App Group vasitəsilə daxil
  edir (genişlənmələrin mikrofona girişi yoxdur — sənədləşdirilib, yan keçilməyib).
- **FFI** (`avatype-ffi`): nüvə üzərində C ABI + JNI bağlamaları.
- **CI/CD:** CI (Linux/Windows/macOS-da fmt/clippy/testlər, frontend
  yığımı, manifest yoxlanılması), masaüstü paketlər (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobil (cargo-ndk vasitəsilə APK/AAB, iOS simulyatoru),
  SHA256SUMS ilə etiketli buraxılışlar, kod keyfiyyəti və təhlükəsizlik
  iş axınları, dependabot, issue/PR şablonları.
- **Sənədlər:** ikidilli README, tədqiqat, arxitektura, yoxlanma,
  platformalar, məxfilik, problemlərin həlli; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Həqiqətən test edilib

| Test | Sübut |
|---|---|
| TinyASR fa/en transkripsiyası, LID, axın, vaxt nişanları | inteqrasiya, Linux x86_64, sintetik Piper nitqi, sözbəsöz dəqiq |
| Model manifesti yoxlama cəmləri və real yükləmələr müqayisəsi | inteqrasiya |
| Yükləmənin davamı (Range), qısa oxuma yenidən cəhdi, yoxlama cəmi rəddi, atomik quraşdırma | vahid (yerli HTTP serveri) |
| Səs mono/yenidən nümunələmə/halqa buferi/səssizlik, mətn lüğəti/boşluq/RTL, yaddaş gediş-gəlişi | vahid (8 nüvə testi) |
| TinyASR yuxarı axın test dəsti | vahid (32 test) |
| CLI başdan-başa: quraşdır → doctor → fa/en auto transkripsiya | inteqrasiya, Linux |
| Masaüstü frontend yığımı (tsc + vite) | kompilyasiya olunmuş |
| Masaüstü Rust qabığı `cargo check` + buraxılış binarı (21 MB) | kompilyasiya olunmuş, Linux |
| JNI xüsusiyyəti ilə FFI crate-i | kompilyasiya olunmuş, Linux |
| İş axını YAML etibarlılığı | təhlil olunmuş |

## Ölçülmüş performans (bu maşın: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: fayl keçidi 318 ms (RTF 0.039); CLI başdan-başa prosesin
  başlaması + modelin yüklənməsi daxil olmaqla 0.78–1.17 s divar vaxtı;
  maks RSS 96 MB.
- en 6.80 s: fayl keçidi 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Axın partlayışı RTF 0.30–0.39, hər klipdə 20–23 qismən nəticə ilə.
- LID ~105–114 ms, hər iki dildə p ≈ 0.95.
- Model paketi yükləməsi 36.6 MB; quraşdırılmış 41 MB; yükləmə 0.3–0.9 s.
- `benchmarks/run.sh` ilə təkrarlayın.

Qeyd: sintetik təmiz TTS nitqi. Real mikrofon dəqiqliyi, səs-küylü
mühitlər, uzun yazılar və telefonun istilik davranışı ölçülməyib.

## Hələ yoxlanılmayıb / tamamlanmayıb

- **GitHub-a göndərmə:** `4rsh14/avatype` repozitoriyası mövcuddur, lakin
  Muse GitHub konnektoru hazırda yalnız oxuma girişinə malikdir (yazmada
  403); hələ heç nə göndərilməyib, buna görə CI heç vaxt işləməyib. İlk
  göndərmə Windows/macOS/Android/iOS üçün real kompilyasiya qapısı olacaq.
- **Android:** yerli olaraq kompilyasiya olunmayıb (inkişaf mühitində
  SDK/NDK yoxdur); Kotlin + Gradle + JNI sənədləşdirilmiş API-lərə qarşı
  yazılıb. Emulator və fiziki (Galaxy A52s) testi gözləyir.
- **iOS:** yerli olaraq kompilyasiya olunmayıb (Xcode yoxdur); imzasız
  simulyator yığımı CI-dadır. İmzalı IPA imzalama sirləri tələb edir.
- **Masaüstü real istifadə:** mikrofon tutma, qlobal qısayol və mətnin
  daxil edilməsi Arch/Wayland, Windows və macOS-da fiziki test tələb edir.
  Üst qat pəncərəsi və tətbiqə görə parametrlər hələ yığılmayıb; parametrlər
  interfeysi minimaldır (dil + tarixçə).
- **Real HTTPS üzərindən model yükləməsi** inkişaf sandbox-undan icra
  olunmayıb (çıxış proksisi HTTP müştərisini rədd edir); eyni kod yolu
  yerli server davam testləri və əvvəlcədən yerləşdirilmiş fayl
  quraşdırmaları ilə əhatə olunur.
- **HF reviziyasının sabitləşdirilməsi:** manifest yoxlama cəmlərini və
  `main` reviziyasını sabitləşdirir; ilk buraxılışdan əvvəl commit SHA-sına sabitləşdirin.
- Brendinq yaradılmış yer tutucu nişandır; hələ ekran görüntüləri yoxdur.
- Mağaza yayımlaması yoxdur (Play/App Store) — dizayna görə, açıq icazə
  və etimadnamələr tələb edir.

## Lisenziyalaşdırma öhdəlikləri

- Bütün məhsul GPL-3.0-or-later-dir (TinyASR kodu + modelləri bunu tələb edir).
- Vendored TinyASR mənbəsi qablaşdırma sahələri istisna olmaqla
  dəyişdirilməyib; `crates/tinyasr/VENDORED.md` sabitləşdirilmiş commit-i
  qeyd edir. Crates.io `tinyasr` 0.1.0 API v9-dur, buna görə API v10 vendored olunur.
- NOTICE Silero VAD (MIT) və YODAS v3 (CC BY 3.0) istinadlarını daşıyır.
  Asılılıq lisenziyaları təhlükəsizlik iş axınında yoxlanılır;
  `cargo license` çıxışı hər buraxılışda nəzərdən keçirilməlidir.

_Bu ilkin/maşın tərcüməsidir; təkmilləşdirmələr xoş qarşılanır._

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
