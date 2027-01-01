<div align="center">

# 🎙️ AvaType

### Penaipan suara luar talian untuk 73 bahasa — percuma, sumber terbuka, privasi sejak reka bentuk

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Tiada akaun · Tiada cloud · Tiada kunci API · Tiada langganan · Tiada telemetri**

Suara anda tidak pernah meninggalkan peranti anda.

</div>

<details>
<summary>🌍 Baca halaman ini dalam bahasa anda (73 bahasa)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType ialah aplikasi **penaipan suara offline-first** percuma dan sumber terbuka untuk Linux, Windows, macOS, Android dan iOS, dikuasakan model INT4 [TinyASR](https://github.com/dkaraush/tinyasr) Telegram. Pilih bahasa anda, muat turun pakej modelnya sekali (**36.6–46.3 MB**, disahkan SHA-256), dan dikte di mana-mana — tanpa internet, tanpa akaun dan tanpa penjejakan. Bahasa Parsi dan Inggeris hadir dalam satu pakej gabungan dan menjadi kelas utama, dengan sokongan RTL penuh.

## ✨ Sorotan

- **73 bahasa, 38 pakej model** — daripada Parsi dan Arab hingga Jepun, Hindi, Ukraine dan Kantonis. Hanya pakej yang anda pilih dimuat turun.
- **Benar-benar luar talian** — pengecaman, pengesanan aktiviti suara, pengenalpastian bahasa dan pembahagian perenggan semuanya berjalan pada peranti di CPU.
- **Pantas dan kecil** — diukur ~25× masa nyata pada CPU komputer riba, RAM 80–95 MB, CLI 4 MB, binari desktop 21 MB.
- **Dikte seluruh sistem** — hotkey global dan penyisipan teks di desktop, papan kekunci suara sebenar (IME) di Android, dan aliran aplikasi + sambungan papan kekunci yang patuh di iOS.
- **Teks langsung** — hasil separa penstriman dengan tanda baca, huruf besar, cap masa perkataan dan pengesanan akhir giliran.
- **Privasi sejak seni bina** — tiada telemetri, tiada analitik, tiada muat naik audio, tiada rakaman berterusan secara lalai.

## 📊 Prestasi diukur

Linux x86_64, pertuturan bersih sintetik (ketepatan mikrofon sebenar masih perlu diukur — pertuturan sintetik lebih mudah):

| Ujian | Keputusan |
|---|---|
| Parsi, klip 8.2 saat | sempurna sepatah kata dalam 318 ms (RTF 0.039), ID bahasa p = 0.955 |
| Inggeris, klip 6.8 saat | sempurna sepatah kata, 383 ms (RTF 0.056) |
| Pemuatan model | 0.3–0.9 saat |
| RAM puncak (termasuk VAD + LID) | 80–95 MB |
| Muat turun pakej Parsi + Inggeris | jumlah 36.6 MB |

Penanda aras TinyASR hulu (bukan kami): Parsi FLEURS WER 5.5, Inggeris FLEURS WER 7.8. Butiran: [pengesahan TinyASR](tinyasr-validation.md).

## 🖥️ Platform & status

Pembangunan awal (0.2.0, belum dikeluarkan). Bukti ujian dilabel dengan jujur — terkompil tidak sama dengan teruji secara fizikal.

| Bahagian | Keadaan |
|---|---|
| Pengesahan enjin TinyASR (fa/en) | ✅ diukur di Linux x86_64 |
| Teras Rust (pengurus model, audio, teks, storan) | ✅ ujian unit + integrasi |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ hujung-ke-hujung di Linux |
| Aplikasi desktop (Tauri 2, UI RTL fa/en gelap, pemilih semua bahasa) | ✅ dibina di CI; ujian mikrofon/penyisipan sebenar menunggu |
| Aplikasi Android + papan kekunci IME suara | 🟡 kod lengkap, pintu kompilasi CI |
| Aplikasi iOS + sambungan papan kekunci | 🟡 kod lengkap, binaan simulator tanpa tandatangan di CI |
| CI/CD (ujian, berkas, APK/AAB, keluaran bertag) | ✅ aliran kerja aktif |

Tiada apa-apa diterbitkan ke Google Play atau App Store.

## 🏗️ Cara ia berfungsi

```mermaid
flowchart LR
    Mic["🎤 Mikrofon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>ID bahasa"]
    LID --> ASR["TinyASR INT4<br/>penstriman + laluan akhir"]
    ASR --> Text["Tanda baca · cap masa<br/>kamus · penormalan"]
    Text --> Out["⌨️ Sisipkan ke mana-mana aplikasi"]
    Models["📦 Pakej model 36.6–46.3 MB<br/>dipin + SHA-256"] -.-> ASR
```

- **Enjin:** TinyASR (tervendor, Apache-2.0). Tepat satu bahasa setiap pengecaman; "auto" menjalankan pengenalpastian bahasa dahulu.
- **Model:** dimuat turun sekali dari Hugging Face (`TelegramMessenger/TinyASR`), dipin pada commit dalam [`models/manifest.json`](../../models/manifest.json), boleh disambung, disahkan checksum, dipasang secara atomik. Pemasangan manual/luar talian daripada fail tempatan disokong.
- **Desktop:** hotkey global (Alt+Space) di tempat platform membenarkannya, dulang, penyisipan dengan sandaran papan keratan. Di **Wayland** pintasan global dikawal compositor — ikat pintasan compositor kepada `avatype --toggle` sebaliknya.
- **Android:** aplikasi natif serta papan kekunci suara sebenar yang anda pilih dalam tetapan sistem; teks dikte masuk ke mana-mana medan.
- **iOS:** sambungan papan kekunci tidak boleh mengakses mikrofon (batasan Apple, tidak pernah dilewati). Rakam dalam aplikasi AvaType; sambungan papan kekunci menyisipkan teks melalui App Group bersama.

## 🚀 Bina daripada sumber

```sh
# Teras + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # pakej fa+en
cargo run --release -p avatype-cli -- download-model de     # mana-mana 38 pakej
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (WebKitGTK diperlukan di Linux, lihat nota platform)
cd apps/desktop && npm ci && npm run tauri dev
```

Android memerlukan NDK dan `cargo-ndk`; iOS memerlukan Xcode dan XcodeGen. Lihat [seni bina](architecture.md) dan [nota platform](platforms.md).

## 📚 Dokumentasi

Dokumentasi penuh dalam **kesemua 73 bahasa** — buka bahasa anda di atas, atau mulakan dengan Bahasa Melayu:

- [Penyelidikan: projek setanding](research.md)
- [Seni bina](architecture.md)
- [Pengesahan TinyASR](tinyasr-validation.md)
- [Nota platform dan batasan](platforms.md)
- [Privasi](privacy.md)
- [Penyelesaian masalah](troubleshooting.md)
- [Laporan kejuruteraan](engineering-report.md)

## 🔒 Privasi

Tiada akaun, tiada cloud, tiada kunci API, tiada telemetri atau analitik, tiada muat naik audio, tiada rangkaian latar belakang. Satu-satunya aktiviti rangkaian ialah muat turun model sekali yang anda mulakan. Lihat [privasi](privacy.md).

## 📄 Lesen

Apache-2.0 (lihat [LICENSE](../../LICENSE)). Kod dan model TinyASR ialah Apache-2.0; Silero VAD ialah MIT; data latihan TinyASR (YODAS v3) ialah CC BY 3.0. Atribusi penuh dalam [NOTICE](../../NOTICE).

## 🤝 Menyumbang

Lihat [CONTRIBUTING.md](../../CONTRIBUTING.md). Penambahbaikan terjemahan untuk mana-mana 73 bahasa amat dialu-alukan; dakwaan platform memerlukan bukti ujian berlabel (terkompil / unit / integrasi / emulator / fizikal).

_Terjemahan ini ialah terjemahan awal/mesin; sumbangan untuk memperbaikinya amat dialu-alukan._

_Terjemahan ini ialah terjemahan awal/mesin; sumbangan untuk memperbaikinya amat dialu-alukan._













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
