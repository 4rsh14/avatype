<div align="center">

# 🎙️ AvaType

### 73 dil için çevrimdışı sesle yazma — ücretsiz, açık kaynaklı, tasarım gereği gizli

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Hesap yok · Bulut yok · API anahtarı yok · Abonelik yok · Telemetri yok**

Sesiniz cihazınızdan asla çıkmaz.

</div>

<details>
<summary>🌍 Bu sayfayı kendi dilinizde okuyun (73 dil)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType; Linux, Windows, macOS, Android ve iOS için ücretsiz, açık kaynaklı,
**öncelikli olarak çevrimdışı çalışan bir sesle yazma** uygulamasıdır ve
Telegram'ın [TinyASR](https://github.com/dkaraush/tinyasr) INT4 modelleriyle
çalışır. Dilinizi seçin, model paketini bir kez indirin (**36.6–46.3 MB**, SHA-256 ile
doğrulanır) ve her yerde dikte edin — internet, hesap ve takip olmadan.
Farsça ve İngilizce tek bir birleşik pakette gelir ve tam RTL desteğiyle
birinci sınıf dillerdir.

## ✨ Öne çıkanlar

- **73 dil, 38 model paketi** — Farsça ve Arapçadan Japonca, Hintçe,
  Ukraynaca ve Kantonca'ya kadar. Yalnızca seçtiğiniz paket indirilir.
- **Gerçekten çevrimdışı** — tanıma, ses etkinliği algılama, dil tanımlama
  ve paragraflama işlemlerinin tümü cihaz üzerinde, CPU'da çalışır.
- **Hızlı ve küçük** — bir dizüstü bilgisayar CPU'sunda ölçülen ~25× gerçek
  zaman hızı, 80–95 MB RAM, 4 MB CLI, 21 MB masaüstü ikili dosyası.
- **Sistem genelinde dikte** — masaüstünde genel kısayol tuşu ve metin
  ekleme, Android'de gerçek bir ses klavyesi (IME), iOS'ta ise kurallara
  uygun bir uygulama + klavye uzantısı akışı.
- **Canlı metin** — noktalama, büyük harf kullanımı, kelime zaman damgaları
  ve konuşma sırası sonu algılamasıyla akış hâlinde kısmi sonuçlar.
- **Mimari gereği gizli** — telemetri yok, analitik yok, ses yükleme yok,
  varsayılan olarak kalıcı kayıt yok.

## 📊 Ölçülen performans

Linux x86_64, sentetik temiz konuşma (gerçek mikrofon doğruluğu henüz
ölçülecek — sentetik konuşma daha kolaydır):

| Test | Sonuç |
|---|---|
| Farsça, 8.2 s klip | 318 ms içinde kelimesi kelimesine doğru (RTF 0.039), dil tanımlama p = 0.955 |
| İngilizce, 6.8 s klip | 383 ms içinde kelimesi kelimesine doğru (RTF 0.056) |
| Model yükleme | 0.3–0.9 s |
| En yüksek RAM (VAD + LID dahil) | 80–95 MB |
| Farsça + İngilizce paket indirme | toplam 36.6 MB |

Üst akış TinyASR karşılaştırmaları (bizimkiler değil): Farsça FLEURS WER 5.5,
İngilizce FLEURS WER 7.8. Ayrıntılar:
[TinyASR doğrulaması](tinyasr-validation.md).

## 🖥️ Platformlar ve durum

Erken geliştirme (0.2.0, yayınlanmadı). Test kanıtları dürüstçe etiketlenir —
derlenmiş olmak, fiziksel olarak test edilmiş olmakla aynı şey değildir.

| Parça | Durum |
|---|---|
| TinyASR motor doğrulaması (fa/en) | ✅ Linux x86_64 üzerinde ölçüldü |
| Rust çekirdeği (model yöneticisi, ses, metin, depolama) | ✅ birim + entegrasyon testleri |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ Linux'ta uçtan uca |
| Masaüstü uygulaması (Tauri 2, koyu fa/en RTL arayüz, tüm diller için seçici) | ✅ CI'da derleniyor; gerçek mikrofon/ekleme testi bekliyor |
| Android uygulaması + sesli IME klavyesi | 🟡 kod tamam, CI derleme kapısı |
| iOS uygulaması + klavye uzantısı | 🟡 kod tamam, CI'da imzasız simülatör derlemesi |
| CI/CD (testler, paketler, APK/AAB, etiketli sürümler) | ✅ iş akışları yayında |

Google Play'de veya App Store'da hiçbir şey yayınlanmış değildir.

## 🏗️ Nasıl çalışır

```mermaid
flowchart LR
    Mic["🎤 Mikrofon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>dil tanımlama"]
    LID --> ASR["TinyASR INT4<br/>akış + son geçiş"]
    ASR --> Text["Noktalama · zaman damgaları<br/>sözlük · normalleştirme"]
    Text --> Out["⌨️ Herhangi bir uygulamaya ekle"]
    Models["📦 Model paketi 36.6–46.3 MB<br/>sabitlenmiş + SHA-256"] -.-> ASR
```

- **Motor:** TinyASR (vendored, Apache-2.0). Her tanıma için tam olarak
  bir dil; "auto" önce dil tanımlamayı çalıştırır.
- **Modeller:** Hugging Face'ten (`TelegramMessenger/TinyASR`) bir kez indirilir,
  [`models/manifest.json`](../../models/manifest.json) içinde bir commit'e
  sabitlenir, kaldığı yerden sürdürülebilir, sağlama toplamıyla doğrulanır,
  atomik olarak kurulur. Yerel dosyalardan elle/çevrimdışı kurulum desteklenir.
- **Masaüstü:** platformun izin verdiği yerde genel kısayol tuşu (Alt+Space),
  sistem tepsisi, pano yedeğiyle metin ekleme. **Wayland**'de genel kısayollar
  birleştirici (compositor) tarafından denetlenir — bunun yerine bir
  birleştirici kısayolunu `avatype --toggle` komutuna bağlayın.
- **Android:** yerel uygulama ve sistem ayarlarında seçtiğiniz gerçek bir ses
  klavyesi; dikte edilen metin her alana işlenir.
- **iOS:** klavye uzantıları mikrofona erişemez (Apple kısıtlaması, asla
  aşılmaz). AvaType uygulamasında kaydedin; klavye uzantısı metni paylaşılan
  App Group üzerinden ekler.

## 🚀 Kaynak koddan derleme

```sh
# Çekirdek + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en paketi
cargo run --release -p avatype-cli -- download-model de     # 38 paketten herhangi biri
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Masaüstü (Linux'ta WebKitGTK gerekir, platform notlarına bakın)
cd apps/desktop && npm ci && npm run tauri dev
```

Android için NDK ve `cargo-ndk` gerekir; iOS için Xcode ve XcodeGen gerekir.
Bkz. [mimari](architecture.md) ve [platform notları](platforms.md).

## 📚 Belgeler

**73 dilin tamamında** eksiksiz belgeler — yukarıdan dilinizi açın ya da
İngilizceyle başlayın:

- [Araştırma: karşılaştırılabilir projeler](research.md)
- [Mimari](architecture.md)
- [TinyASR doğrulaması](tinyasr-validation.md)
- [Platform notları ve sınırlamalar](platforms.md)
- [Gizlilik](privacy.md)
- [Sorun giderme](troubleshooting.md)
- [Mühendislik raporu](engineering-report.md)

## 🔒 Gizlilik

Hesap yok, bulut yok, API anahtarı yok, telemetri veya analitik yok, ses
yükleme yok, arka planda ağ etkinliği yok. Tek ağ etkinliği, sizin
başlattığınız tek seferlik model indirmesidir. Bkz. [gizlilik](privacy.md).

## 📄 Lisans

Apache-2.0 (bkz. [LICENSE](../../LICENSE)). TinyASR kodu ve modelleri
Apache-2.0; Silero VAD MIT; TinyASR eğitim verisi (YODAS v3) CC BY 3.0.
Eksiksiz atıf [NOTICE](../../NOTICE) içinde.

## 🤝 Katkıda bulunma

Bkz. [CONTRIBUTING.md](../../CONTRIBUTING.md). 73 dilden herhangi biri için
çeviri iyileştirmeleri çok memnuniyetle karşılanır; platform iddiaları
etiketli test kanıtı gerektirir (derlenmiş / birim / entegrasyon / emülatör /
fiziksel).

---

_Bu çeviri ilk/makine çevirisidir; iyileştirme katkılarınız memnuniyetle karşılanır._













---

> **AvaType 0.6.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.9 is the current published release**
> (Apache-2.0) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.6.0 is in
> development** (not yet published): TinyTranslate any-to-any
> offline speech translation — speak one language, type another,
> direct among all 73 speech languages (82 languages with modular
> shared packs; first direction ~47 MB, each extra language
> ~10 MB, pinned SHA-256, finalized segments only, original text
> as fallback), with Mozilla Bergamot fa<->en kept as the
> light/fast fallback (~15 MB per direction)
> (docs/en/translation.md). 0.5.9: offline speech translation
> fa<->en with Bergamot. 0.5.8: shift types uppercase again in the
> Cyrillic/Greek/Armenian/Georgian keyboards (effectively
> lowercase-only in 0.5.7), and media/subtitle transcription
> misses less speech (inner/outer VAD match, gain
> normalization, suspicious-gap recovery). AvaType is
> not Persian-specific; Persian is a strength, not the
> boundary. 0.5.7: Android keyboard redesign — mic in the
> toolbar instead of oversized voice bars, rebuilt Persian
> layout, and a typeable layout for every one of the 73
> voice-supported languages (globe tap cycles, long-press
> picks; Chinese/Cantonese are Latin layouts without a
> candidate engine yet). 0.5.6: in-app updater — Android checks version.json on
> launch (6h throttle, opt-out), downloads the signed APK
> in-app, verifies SHA-256 and the signing certificate, and
> hands off to Android's native update prompt; desktop
> AppImage/Windows/macOS update via the minisign-verified
> Tauri updater (deb/rpm get verified-download guidance);
> iOS shows an honest notice. 0.5.5: a voice-typing experience
> release — core prefix-diff text synchronization (minimal range
> updates, user-edit freeze/protection, recognized text never
> silently discarded) wired into the Android IME with a
> pure-Kotlin fallback, labelled dictation states with live
> preview and best-partial recovery, session/VAD/decode
> configuration with a configurable final beam, deterministic
> paragraph segmentation, model download/resume/storage
> management, and a Persian regression suite. 0.5.4: dictation
> performance — a smart thread budget on desktop/Android/iOS
> (auto/low/balanced/max, big-core aware on Android), a parallel
> long-dictation final pass on Android, efficiency tuning and an
> official benchmark page. 0.5.3 features: a
> faster media pipeline — parallel speech-segment transcription
> with a smart thread budget, Silero VAD silence skipping,
> streaming bounded-memory decode — plus honest GPU work: a
> feasibility study, runtime GPU detection and backend selection
> in `avatype-agent` (`gpu` CLI, MCP `gpu_status`, 32 tools) with
> explicit CPU fallback until a GPU kernel is measured on real
> hardware, and Android backup/migration export-import. 0.5.2:
> pure-black premium theme system and themes as data (validated
> JSON theme format, `avatype-agent theme` CLI, MCP theme tools).
> 0.5.1: Apache-2.0 licensing after upstream TinyASR relicensed,
> Android debug builds as a separate testing app
> (`app.avatype.debug`) so signed updates install in place,
> Gboard-grade keyboard. Earlier: multilingual model packs
> registered once for all their languages (73 language codes
> across 38 packs), mixed Persian/English code-switching
> preserved, intent-aware local formatting (no cloud LLM), a full
> Android keyboard with voice dictation primary, long/streaming
> recording, and `avatype-agent`, a standalone no-GUI binary
> exposing AvaType over MCP (stdio) and a CLI for AI agents.
> Honest limits: recognition quality is not claimed equal for
> all 73 languages; GPU execution does not exist yet (detection/
> reporting only); iOS ships as a labelled simulator build only
> and its keyboard extension cannot access the microphone (Apple
> restriction) or import custom themes; Android's signed APK is
> self-signed and hosted on the project page; macOS is ad-hoc
> signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
