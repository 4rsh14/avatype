# Araştırma: mevcut projeler ve TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Durum: herkese açık README'lerin, lisansların, depo yapısının ve iş akışı
listelerinin kaynak düzeyinde incelenmesi. Üçüncü taraf kodu çalıştırılmadı
veya kopyalanmadı.

## Referans projeler

| Proje | Yığın | Platformlar | ASR | Lisans | Neyi kanıtlıyor / sınırları |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobil + masaüstü + kurumsal + CLI | macOS/Windows/Linux, mobil | Yerel Whisper (isteğe bağlı GPU) veya bulut sağlayıcılar, yapay zekâ ile temizleme, sözlük senkronizasyonu | AGPL-3.0 | Eksiksiz ürün yüzeyi var, ancak kapsam (kurumsal, senkronizasyon, bulut) hafif bir çevrimdışı araçtan çok daha ağır. |
| Handy | Tauri (Rust + React), Nix paketleme | Windows/macOS/Linux masaüstü | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | En yakın masaüstü kullanıcı deneyimi referansı: basılı tutma/açma-kapama kısayol tuşu, her alana yapıştırma, CLI uzaktan denetim bayrakları (`--toggle-transcription`, `--cancel`) — Wayland geçici çözüm deseni. Mobil yok, modeller yüzlerce MB. |
| OpenWhispr | Electron + React, Expo mobil | macOS/Windows/Linux, mobil | Yerel Whisper/Parakeet/CoreML + bulut BYOK, toplantılar, konuşmacı ayrıştırma, aracılar | MIT | En geniş özellik kümesi ve sürüm matrisi (dmg/exe/AppImage/deb/rpm), ancak Electron ayak izi ve bulut/aracı kapsamı hafiflik hedefiyle çelişiyor. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux masaüstü | Yerel Whisper (148 MB–1.6 GB) veya bulut BYOK, LLM ile yeniden yazma, uygulamaya özel profiller | MIT | İyi desenler: modeli kısayol tuşunda yükleme/boşta kalınca kaldırma, Erişilebilirlik reddedildiğinde pano yedeği, dürüst "sesim nereye gidiyor" tablosu. Mobil yok. |
| TinyASR (dkaraush) | Bağımlılıksız Rust kitaplığı, C API, WASM | Mobil/masaüstü/tarayıcı (iddia ediliyor) | INT4 Zipformer/Zapformer, 38 paket / 75 dil, akış + ikinci geçiş, noktalama, zaman damgaları, Silero VAD, tinylid LID, tinypar paragrafları | GPL-3.0-or-later (kod **ve** modeller) | Fark yaratan öğe: paket başına ~30–38 MiB, ~40–46 MB RAM. Farsça paketi var; bir `en-fa` birleşik paketi de var. |

## Resmî kaynaklardan doğrulanan TinyASR bilgileri

- Rust crate'i `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`,
  `std` (varsayılan) ve `c-api` özellikleri, **sıfır bağımlılık**.
  Yerel derleme: `cargo build --release --features c-api` →
  `libtinyasr.a`, başlıklar `include/tinyasr.h`, `include/tinylid.h`.
- SIMD çekirdekleri: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Yalnızca CPU.
- Hugging Face `TelegramMessenger/TinyASR` üzerindeki modeller: `models/*.tzf.gz`
  (38 paket), `tinylid.bin.gz` (~4 MiB, 78 dil), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. `checkpoints/float32/` altındaki Float32
  kontrol noktaları son kullanıcılar tarafından asla indirilmemelidir.
- Farsça: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (üst akış
  karşılaştırması, paket 34.2 MiB). İngilizce: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Bunlar üst akış sayılarıdır, bizim ölçümlerimiz değildir.
- Bir `en-fa` paketi var; bu yüzden varsayılan Farsça+İngilizce kurulumu iki
  paket yerine tek bir ~35 MiB indirme olabilir.
- Lisans: kitaplık ve modeller için GPL-3.0-or-later; üst akış, dağıtıcıların
  uygulama kaynağını yayınlamasını açıkça istiyor. Silero VAD MIT; eğitim
  verisi YODAS v3 CC BY 3.0 (atıf gerekli).

## Bu projenin farklı yaptığı şeyler

1. Whisper yerine TinyASR öncelikli: tek bir ~35 MiB paket fa+en'i kapsıyor;
   referanslardaki 148 MB–1.6 GB Whisper indirmelerine karşılık.
2. Bulut yok, hesap yok, API anahtarı yok, telemetri yok — hiç yok, bir kip
   olarak değil.
3. Farsça/İngilizce birinci sınıf: RTL arayüz, karışık fa/en dikte, fa sözlüğü.
4. Gerçek Android IME (InputMethodService) ve kurallara uygun iOS tasarımı
   (klavye uzantılarının mikrofon erişimi yok; kayıt kapsayan uygulamada
   gerçekleşiyor, metin uzantı tarafından App Group üzerinden ekleniyor).
5. Tüm ürün için GPL-3.0-or-later; izin verici bir lisansmış gibi yapmadan
   TinyASR yükümlülükleriyle eşleşiyor.

## İnşa ederek doğrulanacak açık sorular (varsayılmıyor)

- `tinyasr` 0.1.0'ın tam Rust API yüzeyi (akış oturumu türü, ses biçimi:
  beklenen örnekleme hızı/kanallar, iş parçacığı modeli, iptal).
- Crate'in crates.io'da yayınlanıp yayınlanmadığı ya da sabitlenmiş bir git
  bağımlılığı mı olması gerektiği; her iki durumda da commit'e sabitleyin.
- Model dosyası yükleme: `.tzf.gz` akış yüklemesi ile açılmış `.tzf` karşılaştırması.
- Linux ARM64, Windows ARM64, macOS Intel üzerindeki davranış (SIMD yedekleri).
- iOS klavye uzantısı bellek sınırları ile ~46 MB model RAM'i karşılaştırması:
  model muhtemelen uzantıda yaşayamaz; kapsayan uygulamada yaşamalıdır.

## Ad

Özgün çalışma adı "VoxType", en az üç herkese açık sesle yazma projesiyle
çakışıyor (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype).
Projenin adı 2026-12-28 tarihinde **AvaType** (آواتایپ) olarak değiştirildi.

---

_Bu çeviri ilk/makine çevirisidir; iyileştirme katkılarınız memnuniyetle karşılanır._
