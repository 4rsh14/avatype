# Arxitektura (qərar qeydi, 2026-12-28)

## Qərar

- **Paylaşılan Rust nüvəsi** (`crates/`): TinyASR üzərində ASR
  abstraksiyası, model meneceri, səs boru xətti
  (yenidən nümunələmə/mono/halqa buferi), VAD/ifadənin sonu,
  mətnin sonradan emalı (lüğət, fa/en durğu işarələri boşluqları),
  yaddaş (parametrlər/tarixçə, yalnız yerli), platforma xüsusiyyətləri (trait-lər).
- **Masaüstü + mobil qabıq: Tauri 2**, bir React + TypeScript interfeysi
  ilə (fa/en, RTL). Tauri kiçik quraşdırıcılar (sistem WebView-i), tray,
  qlobal qısayol, avtomatik başlama və mübadilə buferi plaginlərini
  masaüstündə, eyni kod bazasından Android/iOS hədəflərini verir.
- **Tauri-nin gedə bilmədiyi yerlərdə yerli körpülər**:
  - Android: Kotlin `InputMethodService` klaviaturası + ön plan xidməti,
    Rust nüvəsini JNI/UniFFI tipli bağlamalar vasitəsilə çağırır.
  - iOS: Swift ehtiva edən tətbiqi yazır (mikrofon), klaviatura
    genişlənməsi yalnız App Group vasitəsilə paylaşılan mətni daxil edir.
    Klaviatura genişlənmələrində mikrofon girişinin sənədləşdirilmiş
    yoxluğunu yan keçmək cəhdi yoxdur.
  - Linux Wayland: qlobal qısayollar tətbiqlər tərəfindən qeydiyyata alına
    bilmir; tətbiq CLI uzaqdan idarəetməni (`--toggle`, `--cancel`,
    Handy tipli) təqdim edir ki, istifadəçilər kompozitor qısayolunu
    (Hyprland/KDE/GNOME) ona bağlasınlar. X11 qlobal qısayol plaginindən
    istifadə edir. Mətnin daxil edilməsi: icazə verilən yerdə mübadilə
    buferi + sintetik yapışdırma, yalnız mübadilə buferi ehtiyatı, həmişə
    sessiyaya görə sənədləşdirilir.
- **Model meneceri**: sabitləşdirilmiş Hugging Face reviziyası, paket
  başına ölçü və SHA-256, davam etdirilə bilən yükləmə, atomik quraşdırma
  (yüklə → yoxla → yenidən adlandır), ləğv etmə, əl ilə/oflayn quraşdırma
  ilə versiyalanmış manifest (`models/manifest.json`). Standart paket:
  `en-fa`. Yalnız `.tzf.gz` iş vaxtı paketləri, heç vaxt float32 yoxlama nöqtələri.
- **Lisenziya**: bütün məhsul üçün GPL-3.0-or-later (TinyASR kodu+modelləri).
  NOTICE TinyASR, Silero VAD (MIT) və YODAS v3 (CC BY 3.0) istinadlarını daşıyır.

## Niyə alternativlər deyil

- Electron (OpenWhispr): ölçüsü yüngüllük məqsədinə ziddir.
- Hər platforma üçün ayrıca yerli tətbiqlər: beş kod bazası, paylaşılan nüvə yoxdur.
- Whisper.cpp: model ölçüləri (≥148 MB) və xüsusi 34 MiB fa paketindən
  daha zəif fars dili hekayəsi; ASR abstraksiyasının arxasında mümkün saxlanılır.

## Platforma dürüstlüyü qaydaları

- "Dəstəklənir" deməkdir: real giriş nöqtəsi + test edilmiş inteqrasiya,
  kompilyasiya olunmuş / vahid test edilmiş / inteqrasiya test edilmiş /
  emulator / fiziki cihaz kimi etiketlənmiş.
- iOS IPA yalnız imzalama etimadnamələri ilə; əks halda simulyator/imzasız
  arxiv, belə etiketlənmiş.
- Wayland daxiletmə və qısayol məhdudiyyətləri sənədləşdirilir, gizlədilmir.

## Yığım ardıcıllığı

1. TinyASR-ı yoxlayın: Linux x86_64-də yığın, fa+en nümunələrini
   transkripsiya edin, RAM/gecikmə/RTF ölçün.
2. Rust nüvəsi + model meneceri + CLI diktə sübutu.
3. Tauri masaüstü (əvvəlcə Linux: Arch təminatçının sistemidir).
4. Android tətbiqi + IME.
5. iOS tətbiqi + klaviatura genişlənməsi.
6. CI matrisi, qablaşdırma, buraxılış avtomatlaşdırması, hər yerdə fa/en sənədləri.

_Bu ilkin/maşın tərcüməsidir; təkmilləşdirmələr xoş qarşılanır._
