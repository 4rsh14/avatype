# TinyASR doğrulaması (2026-12-28, Linux x86_64 VM, 4 vCPU)

Motor: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API sürümü 10, sıfır bağımlılık, edition 2024.
rustc 1.101.0 ile derlendi: 29.5 s içinde `cargo build --release --features c-api`,
`libtinyasr.a` 29 MB. Doğrudan Rust path bağımlılığı olarak da kullanıldı.

## Kaynaktan doğrulandığı hâliyle API

- Ses: 16 kHz'de mono f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)`, .tzf'yi diskten akışla okur;
  `Models::load(Files{asr, vad})` baytlardan okur. Barındırıcı, `.tzf.gz`
  dosyasını gunzip ile açmalıdır.
- Her tanıma için tam olarak bir dil (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); bilinmiyorsa tinylid ile seçin
  (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription`, `Vec<Word>` parçalarının yineleyicisidir.
- `Word { text, start, end, join }` — noktalama dahil, zaman damgaları s cinsinden.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (sözlük yanlılığı),
  paragraflar için `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa için akış parçası 320 ms. `langs()` = ["en", "fa"].

## Ölçülen (sentetik temiz konuşma: Piper fa_IR-ganji / en_US-lessac)

| | Farsça 8.19 s | İngilizce 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Dosya geçişi, 4 iş parçacığı | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Dosya geçişi, 1 iş parçacığı | 362 ms, RTF 0.044 | — |
| Akış (toplu itme) | 3.18 s, RTF 0.39, 23 kısmi | 2.04 s, RTF 0.30, 20 kısmi |
| Model yükleme | 0.33–0.87 s | |
| Yükleme sonrası RSS | ~50 MB | |
| ASR+LID sırasında/sonrasında RSS | 79–95 MB | |

Yazıya dökme her iki örnekte de kelimesi kelimesine doğruydu; Farsça ZWNJ
(می‌خواهم), noktalama ve büyük harf kullanımı dahil. Uyarı: sentetik TTS
konuşması, gerçek mikrofon konuşmasından daha kolaydır; gerçek fa/en
kayıtlarında ve fiziksel Android/masaüstü donanımında doğruluk henüz
ölçülecektir.

VAD + LID + çalışma zamanı arabellekleri dahil edildiğinde RSS, üst akışın
~46 MB iddiasından daha yüksektir; masaüstünde ~100 MB en yüksek değer bütçesi
ayırın, Android'de yeniden ölçün.

## Model dosyaları (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Dosya | Bayt | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Varsayılan fa+en kurulumu ≈ toplam 36.6 MB indirme. HF revizyonunu ve bu
sağlama toplamlarını `models/manifest.json` içinde sabitleyin; her bildirim
güncellemesinde yeniden doğrulayın.

---

_Bu çeviri ilk/makine çevirisidir; iyileştirme katkılarınız memnuniyetle karşılanır._
