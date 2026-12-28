# Mimari (karar kaydı, 2026-12-28)

## Karar

- **Paylaşılan Rust çekirdeği** (`crates/`): TinyASR üzerinde ASR soyutlaması,
  model yöneticisi, ses hattı (yeniden örnekleme/mono/halka arabelleği),
  VAD/söz sonu, metin son işleme (sözlük, fa/en noktalama boşlukları),
  depolama (ayarlar/geçmiş, yalnızca yerel), platform trait'leri.
- **Masaüstü + mobil kabuk: Tauri 2**, tek bir React + TypeScript arayüzüyle
  (fa/en, RTL). Tauri; küçük yükleyiciler (sistem WebView'i), sistem tepsisi,
  masaüstünde genel kısayol, otomatik başlatma ve pano eklentileri ve aynı
  kod tabanından Android/iOS hedefleri sağlar.
- **Tauri'nin gidemediği yerlerde yerel köprüler**:
  - Android: Kotlin `InputMethodService` klavyesi + ön plan hizmeti, Rust
    çekirdeğini JNI/UniFFI tarzı bağlamalar üzerinden çağırır.
  - iOS: Swift kapsayan uygulaması kaydeder (mikrofon), klavye uzantısı
    yalnızca App Group üzerinden paylaşılan metni ekler. Klavye uzantılarında
    mikrofon erişiminin belgelenmiş yokluğunu aşmaya yönelik hiçbir girişim yok.
  - Linux Wayland: genel kısayollar uygulamalar tarafından kaydedilemez;
    uygulama CLI uzaktan denetimi sunar (`--toggle`, `--cancel`, Handy tarzı),
    böylece kullanıcılar buna bir birleştirici (compositor) kısayolu
    (Hyprland/KDE/GNOME) bağlar. X11, genel kısayol eklentisini kullanır.
    Metin ekleme: izin verilen yerde pano + sentetik yapıştırma, yalnızca pano
    yedeği, her zaman oturuma göre belgelenir.
- **Model yöneticisi**: sabitlenmiş Hugging Face revizyonu, paket başına boyut
  ve SHA-256 içeren sürümlü bildirim (`models/manifest.json`), sürdürülebilir
  indirme, atomik kurulum (indir → doğrula → yeniden adlandır), iptal,
  elle/çevrimdışı kurulum. Varsayılan paket: `en-fa`. Yalnızca `.tzf.gz`
  çalışma zamanı paketleri, asla float32 kontrol noktaları değil.
- **Lisans**: tüm ürün için GPL-3.0-or-later (TinyASR kodu+modelleri).
  NOTICE; TinyASR, Silero VAD (MIT) ve YODAS v3 (CC BY 3.0) atıflarını taşır.

## Alternatifler neden değil

- Electron (OpenWhispr): ayak izi hafiflik hedefiyle çelişiyor.
- Platform başına ayrı yerel uygulamalar: beş kod tabanı, paylaşılan çekirdek yok.
- Whisper.cpp: model boyutları (≥148 MB) ve adanmış 34 MiB fa paketinden daha
  zayıf Farsça hikâyesi; ASR soyutlamasının arkasında olanaklı tutuldu.

## Platform dürüstlüğü kuralları

- "Destekleniyor" demek: gerçek giriş noktası + test edilmiş entegrasyon,
  derlenmiş / birim testli / entegrasyon testli / emülatör / fiziksel cihaz
  olarak etiketlenmiş.
- iOS IPA yalnızca imzalama kimlik bilgileriyle; aksi hâlde simülatör/imzasız
  arşiv, öyle etiketlenmiş.
- Wayland ekleme ve kısayol tuşu sınırları belgelenir, gizlenmez.

## İnşa sırası

1. TinyASR'ı doğrulayın: Linux x86_64 üzerinde derleyin, fa+en örneklerini
   yazıya dökün, RAM/gecikme/RTF ölçün.
2. Rust çekirdeği + model yöneticisi + CLI dikte kanıtı.
3. Tauri masaüstü (önce Linux: Arch, bakımcının sistemi).
4. Android uygulaması + IME.
5. iOS uygulaması + klavye uzantısı.
6. CI matrisi, paketleme, sürüm otomasyonu, baştan sona fa/en belgeleri.

---

_Bu çeviri ilk/makine çevirisidir; iyileştirme katkılarınız memnuniyetle karşılanır._
