# Mühendislik raporu — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0'ın (yayınlanmadı) dürüst durumu. Kanıt etiketleri:
derlenmiş / birim / entegrasyon / emülatör / fiziksel.

## Uygulananlar

- Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text ve TinyASR'ın
  lisanslarıyla **araştırılması** (`research.md`). Ad, VoxType'tan
  (≥3 projeyle çakışıyordu) AvaType'a değiştirildi.
- **Rust çekirdeği** (`avatype-core`): sabitlenmiş model bildirimi,
  sürdürülebilir SHA-256 doğrulamalı atomik model indirmeleri (+ elle
  çevrimdışı kurulum, vekil sunucu/NO_PROXY işleme), ses hattı yardımcıları,
  fa/en metin normalleştirme, tanıma yanlılığıyla özel sözlük, yerel
  ayarlar/geçmiş, akış oturumları ve dil algılamayla `AsrEngine` trait'i +
  TinyASR uygulaması.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB ikili dosya.
- **Masaüstü** (Tauri 2 + React/TS, fa RTL + en): mikrofon yakalama (cpal),
  canlı kısmilerle akış diktesi, otomatik dil tanımlama, pano yedeğiyle
  ekleme, sistem tepsisi, Alt+Space genel kısayolu, Wayland için
  `--toggle`/`--cancel` tek örnek uzaktan denetimi, geçmiş.
- **Android** (Kotlin): model indirme ve dikte içeren uygulama, JNI FFI
  üzerinden her alana metin işleyen gerçek IME ses klavyesi.
- **iOS** (SwiftUI + UIKit uzantısı): kapsayan uygulama kaydeder ve yazıya
  döker; klavye uzantısı App Group üzerinden ekler (uzantıların mikrofon
  erişimi yoktur — belgelenir, aşılmaz).
- **FFI** (`avatype-ffi`): çekirdek üzerinde C ABI + JNI bağlamaları.
- **CI/CD:** CI (Linux/Windows/macOS'ta fmt/clippy/testler, ön uç derlemesi,
  bildirim doğrulaması), masaüstü paketleri (AppImage/DEB/RPM, MSI/NSIS,
  DMG), mobil (cargo-ndk üzerinden APK/AAB, iOS simülatörü), SHA256SUMS ile
  etiketli sürümler, kod kalitesi ve güvenlik iş akışları, dependabot,
  issue/PR şablonları.
- **Belgeler:** iki dilli README, araştırma, mimari, doğrulama, platformlar,
  gizlilik, sorun giderme; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT,
  CHANGELOG, LICENSE, NOTICE.

## Gerçekten test edilenler

| Test | Kanıt |
|---|---|
| TinyASR fa/en yazıya dökme, LID, akış, zaman damgaları | entegrasyon, Linux x86_64, sentetik Piper konuşması, kelimesi kelimesine doğru |
| Model bildirimi sağlama toplamları ile gerçek indirmeler karşılaştırması | entegrasyon |
| İndirme sürdürme (Range), kısa okuma yeniden denemesi, sağlama toplamı reddi, atomik kurulum | birim (yerel HTTP sunucusu) |
| Ses mono/yeniden örnekleme/halka arabelleği/sessizlik, metin sözlüğü/boşluk/RTL, depolama gidiş-dönüşü | birim (8 çekirdek testi) |
| TinyASR üst akış test paketi | birim (32 test) |
| CLI uçtan uca: kur → doctor → fa/en auto yazıya dök | entegrasyon, Linux |
| Masaüstü ön uç derlemesi (tsc + vite) | derlenmiş |
| Masaüstü Rust kabuğu `cargo check` + sürüm ikili dosyası (21 MB) | derlenmiş, Linux |
| JNI özelliğiyle FFI crate'i | derlenmiş, Linux |
| İş akışı YAML geçerliliği | ayrıştırıldı |

## Ölçülen performans (bu makine: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: dosya geçişi 318 ms (RTF 0.039); CLI uçtan uca, süreç başlatma
  + model yükleme dahil 0.78–1.17 s duvar süresi; en yüksek RSS 96 MB.
- en 6.80 s: dosya geçişi 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Klip başına 20–23 kısmiyle akış toplu RTF 0.30–0.39.
- LID ~105–114 ms, her iki dilde p ≈ 0.95.
- Model paketi indirme 36.6 MB; kurulu 41 MB; yükleme 0.3–0.9 s.
- `benchmarks/run.sh` ile yineleyin.

Uyarı: sentetik temiz TTS konuşması. Gerçek mikrofon doğruluğu, gürültülü
ortamlar, uzun kayıtlar ve telefon ısınması ölçülmemiştir.

## Henüz doğrulanmadı / eksik

- **GitHub'a gönderme:** `4rsh14/avatype` deposu var ancak Muse GitHub
  bağlayıcısı şu anda yalnızca okuma erişimine sahip (yazmada 403); henüz
  hiçbir şey gönderilmedi, bu yüzden CI hiç çalışmadı. İlk gönderme,
  Windows/macOS/Android/iOS için gerçek derleme kapısı olacak.
- **Android:** yerel olarak derlenmedi (geliştirme ortamında SDK/NDK yok);
  Kotlin + Gradle + JNI, belgelenmiş API'lere karşı yazıldı. Emülatör ve
  fiziksel (Galaxy A52s) testi bekliyor.
- **iOS:** yerel olarak derlenmedi (Xcode yok); imzasız simülatör derlemesi
  CI'da. İmzalı IPA, imzalama gizli bilgileri gerektirir.
- **Masaüstü gerçek kullanımı:** mikrofon yakalama, genel kısayol ve metin
  ekleme; Arch/Wayland, Windows ve macOS'ta fiziksel test gerektirir.
  Kaplama penceresi ve uygulamaya özel ayarlar henüz inşa edilmedi; ayarlar
  arayüzü en düşük düzeyde (dil + geçmiş).
- **Gerçek HTTPS üzerinden model indirme**, geliştirme korumalı alanından
  çalıştırılmadı (çıkış vekil sunucusu HTTP istemcisini reddediyor); aynı kod
  yolu, yerel sunucu sürdürme testleri ve tohumlanmış dosya kurulumlarıyla kapsanır.
- **HF revizyon sabitleme:** bildirim, sağlama toplamlarını ve `main`
  revizyonunu sabitler; ilk sürümden önce bir commit SHA'sına sabitleyin.
- Markalama, oluşturulmuş bir yer tutucu simgedir; henüz ekran görüntüsü yok.
- Mağaza yayını yok (Play/App Store) — tasarım gereği, açık yetki ve kimlik
  bilgileri gerektirir.

## Lisanslama yükümlülükleri

- Tüm ürün GPL-3.0-or-later (TinyASR kodu + modelleri bunu gerektirir).
- Vendored TinyASR kaynağı, paketleme alanları dışında değiştirilmemiştir;
  `crates/tinyasr/VENDORED.md`, sabitlenmiş commit'i kaydeder. Crates.io
  `tinyasr` 0.1.0 API v9'dur, bu yüzden API v10 vendored edilmiştir.
- NOTICE; Silero VAD (MIT) ve YODAS v3 (CC BY 3.0) atıflarını taşır.
  Bağımlılık lisansları güvenlik iş akışında denetlenir; `cargo license`
  çıktısı sürüm başına gözden geçirilmelidir.

---

_Bu çeviri ilk/makine çevirisidir; iyileştirme katkılarınız memnuniyetle karşılanır._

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
