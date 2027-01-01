<div align="center">

# 🎙️ AvaType

### Pengetikan suara offline untuk 73 bahasa — gratis, sumber terbuka, privasi sejak desain

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Tanpa akun · Tanpa cloud · Tanpa kunci API · Tanpa langganan · Tanpa telemetri**

Suara Anda tidak pernah meninggalkan perangkat Anda.

</div>

<details>
<summary>🌍 Baca halaman ini dalam bahasa Anda (73 bahasa)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType adalah aplikasi **pengetikan suara offline-first** gratis dan sumber terbuka untuk Linux, Windows, macOS, Android, dan iOS, didukung model INT4 [TinyASR](https://github.com/dkaraush/tinyasr) dari Telegram. Pilih bahasa Anda, unduh paket modelnya sekali (**36.6–46.3 MB**, terverifikasi SHA-256), lalu dikte di mana saja — tanpa internet, tanpa akun, tanpa pelacakan. Bahasa Persia dan Inggris hadir dalam satu paket gabungan dan menjadi kelas utama, dengan dukungan RTL penuh.

## ✨ Sorotan

- **73 bahasa, 38 paket model** — dari Persia dan Arab hingga Jepang, Hindi, Ukraina, dan Kanton. Hanya paket yang Anda pilih yang diunduh.
- **Benar-benar offline** — pengenalan, deteksi aktivitas suara, identifikasi bahasa, dan pembagian paragraf semuanya berjalan di perangkat pada CPU.
- **Cepat dan kecil** — terukur ~25× waktu nyata pada CPU laptop, RAM 80–95 MB, CLI 4 MB, biner desktop 21 MB.
- **Dikte di seluruh sistem** — hotkey global dan penyisipan teks di desktop, keyboard suara asli (IME) di Android, dan alur aplikasi + ekstensi keyboard yang patuh di iOS.
- **Teks langsung** — hasil parsial streaming dengan tanda baca, kapitalisasi, cap waktu kata, dan deteksi akhir giliran.
- **Privat sejak arsitektur** — tanpa telemetri, tanpa analitik, tanpa unggahan audio, tanpa rekaman persisten secara bawaan.

## 📊 Kinerja terukur

Linux x86_64, ucapan bersih sintetis (akurasi mikrofon asli masih harus diukur — ucapan sintetis lebih mudah):

| Tes | Hasil |
|---|---|
| Persia, klip 8,2 dtk | sempurna per kata dalam 318 ms (RTF 0,039), ID bahasa p = 0,955 |
| Inggris, klip 6,8 dtk | sempurna per kata, 383 ms (RTF 0,056) |
| Pemuatan model | 0,3–0,9 dtk |
| RAM puncak (termasuk VAD + LID) | 80–95 MB |
| Unduhan paket Persia + Inggris | total 36,6 MB |

Benchmark TinyASR hulu (bukan milik kami): Persia FLEURS WER 5,5, Inggris FLEURS WER 7,8. Detail: [validasi TinyASR](tinyasr-validation.md).

## 🖥️ Platform & status

Pengembangan awal (0.2.0, belum dirilis). Bukti tes diberi label dengan jujur — terkompilasi tidak sama dengan teruji secara fisik.

| Bagian | Keadaan |
|---|---|
| Validasi mesin TinyASR (fa/en) | ✅ terukur di Linux x86_64 |
| Inti Rust (manajer model, audio, teks, penyimpanan) | ✅ tes unit + integrasi |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ ujung-ke-ujung di Linux |
| Aplikasi desktop (Tauri 2, UI RTL fa/en gelap, pemilih semua bahasa) | ✅ dibangun di CI; tes mikrofon/penyisipan asli menunggu |
| Aplikasi Android + keyboard IME suara | 🟡 kode lengkap, gerbang kompilasi CI |
| Aplikasi iOS + ekstensi keyboard | 🟡 kode lengkap, build simulator tanpa tanda tangan di CI |
| CI/CD (tes, bundel, APK/AAB, rilis bertanda) | ✅ workflow aktif |

Tidak ada yang diterbitkan ke Google Play atau App Store.

## 🏗️ Cara kerjanya

```mermaid
flowchart LR
    Mic["🎤 Mikrofon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>ID bahasa"]
    LID --> ASR["TinyASR INT4<br/>streaming + putaran akhir"]
    ASR --> Text["Tanda baca · cap waktu<br/>kamus · normalisasi"]
    Text --> Out["⌨️ Sisipkan ke aplikasi apa pun"]
    Models["📦 Paket model 36.6–46.3 MB<br/>terpin + SHA-256"] -.-> ASR
```

- **Mesin:** TinyASR (tervendor, Apache-2.0). Tepat satu bahasa per pengenalan; "auto" menjalankan identifikasi bahasa terlebih dahulu.
- **Model:** diunduh sekali dari Hugging Face (`TelegramMessenger/TinyASR`), dipin ke commit di [`models/manifest.json`](../../models/manifest.json), dapat dilanjutkan, terverifikasi checksum, terpasang secara atomik. Instalasi manual/offline dari berkas lokal didukung.
- **Desktop:** hotkey global (Alt+Space) di tempat platform mengizinkannya, tray, penyisipan dengan fallback clipboard. Di **Wayland** pintasan global dikendalikan compositor — ikat pintasan compositor ke `avatype --toggle` sebagai gantinya.
- **Android:** aplikasi native plus keyboard suara asli yang Anda pilih di pengaturan sistem; teks dikte masuk ke bidang apa pun.
- **iOS:** ekstensi keyboard tidak dapat mengakses mikrofon (batasan Apple, tidak pernah dilewati). Rekam di aplikasi AvaType; ekstensi keyboard menyisipkan teks melalui App Group bersama.

## 🚀 Bangun dari sumber

```sh
# Inti + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # paket fa+en
cargo run --release -p avatype-cli -- download-model de     # salah satu dari 38 paket
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (WebKitGTK diperlukan di Linux, lihat catatan platform)
cd apps/desktop && npm ci && npm run tauri dev
```

Android membutuhkan NDK dan `cargo-ndk`; iOS membutuhkan Xcode dan XcodeGen. Lihat [arsitektur](architecture.md) dan [catatan platform](platforms.md).

## 📚 Dokumentasi

Dokumentasi lengkap dalam **seluruh 73 bahasa** — buka bahasa Anda di atas, atau mulai dengan Bahasa Indonesia:

- [Riset: proyek sebanding](research.md)
- [Arsitektur](architecture.md)
- [Validasi TinyASR](tinyasr-validation.md)
- [Catatan platform dan batasan](platforms.md)
- [Privasi](privacy.md)
- [Pemecahan masalah](troubleshooting.md)
- [Laporan rekayasa](engineering-report.md)

## 🔒 Privasi

Tanpa akun, tanpa cloud, tanpa kunci API, tanpa telemetri atau analitik, tanpa unggahan audio, tanpa jaringan latar belakang. Satu-satunya aktivitas jaringan adalah unduhan model sekali yang Anda mulai. Lihat [privasi](privacy.md).

## 📄 Lisensi

Apache-2.0 (lihat [LICENSE](../../LICENSE)). Kode dan model TinyASR adalah Apache-2.0; Silero VAD adalah MIT; data pelatihan TinyASR (YODAS v3) adalah CC BY 3.0. Atribusi lengkap di [NOTICE](../../NOTICE).

## 🤝 Berkontribusi

Lihat [CONTRIBUTING.md](../../CONTRIBUTING.md). Perbaikan terjemahan untuk 73 bahasa mana pun sangat diterima; klaim platform memerlukan bukti tes berlabel (terkompilasi / unit / integrasi / emulator / fisik).

_Terjemahan ini adalah terjemahan awal/mesin; kontribusi untuk memperbaikinya sangat diterima._

_Terjemahan ini adalah terjemahan awal/mesin; kontribusi untuk memperbaikinya sangat diterima._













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
