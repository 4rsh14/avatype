<div align="center">

# 🎙️ AvaType

### Pisanie głosowe offline w 73 językach — darmowe, otwarte, prywatne z założenia

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Bez konta · Bez chmury · Bez klucza API · Bez subskrypcji · Bez telemetrii**

Twój głos nigdy nie opuszcza Twojego urządzenia.

</div>

<details>
<summary>🌍 Przeczytaj tę stronę w swoim języku (73 języki)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType to darmowa, otwarta aplikacja do **pisania głosowego działająca
przede wszystkim offline** na systemy Linux, Windows, macOS, Android
i iOS, oparta na modelach INT4 [TinyASR](https://github.com/dkaraush/tinyasr)
Telegrama. Wybierz swój język, pobierz raz jego pakiet modelu
(**36.6–46.3 MB**, zweryfikowany sumą SHA-256) i dyktuj wszędzie — bez
internetu, bez konta i bez śledzenia. Perski i angielski są dostarczane
w jednym połączonym pakiecie i są traktowane priorytetowo, z pełną
obsługą RTL.

## ✨ Najważniejsze cechy

- **73 języki, 38 pakietów modeli** — od perskiego i arabskiego po
  japoński, hindi, ukraiński i kantoński. Pobierany jest tylko pakiet,
  który wybierzesz.
- **Naprawdę offline** — rozpoznawanie, wykrywanie aktywności głosowej,
  identyfikacja języka i podział na akapity działają na urządzeniu,
  na procesorze.
- **Szybkie i małe** — zmierzono ~25× szybciej niż w czasie rzeczywistym
  na procesorze laptopa, 80–95 MB RAM, 4 MB CLI, 21 MB plik binarny
  aplikacji desktopowej.
- **Dyktowanie w całym systemie** — globalny skrót klawiszowy
  i wstawianie tekstu na komputerze, prawdziwa klawiatura głosowa (IME)
  na Androidzie oraz zgodny z zasadami przepływ aplikacji
  i rozszerzenia klawiatury na iOS.
- **Tekst na żywo** — strumieniowe wyniki częściowe z interpunkcją,
  wielkimi literami, znacznikami czasu słów i wykrywaniem końca wypowiedzi.
- **Prywatne dzięki architekturze** — bez telemetrii, bez analityki,
  bez wysyłania dźwięku, domyślnie bez trwałych nagrań.

## 📊 Zmierzona wydajność

Linux x86_64, syntetyczna czysta mowa (dokładność z prawdziwym
mikrofonem wciąż wymaga pomiaru — syntetyczna mowa jest łatwiejsza):

| Test | Wynik |
|---|---|
| Perski, klip 8.2 s | bezbłędnie co do słowa w 318 ms (RTF 0.039), identyfikacja języka p = 0.955 |
| Angielski, klip 6.8 s | bezbłędnie co do słowa w 383 ms (RTF 0.056) |
| Wczytywanie modelu | 0.3–0.9 s |
| Szczytowe zużycie RAM (w tym VAD + LID) | 80–95 MB |
| Pobranie pakietu perski + angielski | łącznie 36.6 MB |

Benchmarki TinyASR z projektu źródłowego (nie nasze): perski FLEURS
WER 5.5, angielski FLEURS WER 7.8. Szczegóły:
[walidacja TinyASR](tinyasr-validation.md).

## 🖥️ Platformy i status

Wczesny etap rozwoju (0.2.0, jeszcze niewydane). Dowody z testów są
oznaczane uczciwie — „skompilowano” to nie to samo co przetestowanie
na fizycznym urządzeniu.

| Element | Stan |
|---|---|
| Walidacja silnika TinyASR (fa/en) | ✅ zmierzono na Linux x86_64 |
| Rdzeń w Ruście (menedżer modeli, dźwięk, tekst, przechowywanie) | ✅ testy jednostkowe + integracyjne |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ od początku do końca na Linuksie |
| Aplikacja desktopowa (Tauri 2, ciemny interfejs fa/en z RTL, wybór wszystkich języków) | ✅ buduje się w CI; testy z prawdziwym mikrofonem/wstawianiem w toku |
| Aplikacja na Androida + klawiatura głosowa IME | 🟡 kod ukończony, bramka kompilacji w CI |
| Aplikacja na iOS + rozszerzenie klawiatury | 🟡 kod ukończony, niepodpisany build symulatora w CI |
| CI/CD (testy, pakiety, APK/AAB, wydania z tagami) | ✅ workflowy działają |

Nic nie jest opublikowane w Google Play ani w App Store.

## 🏗️ Jak to działa

```mermaid
flowchart LR
    Mic["🎤 Mikrofon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>identyfikacja języka"]
    LID --> ASR["TinyASR INT4<br/>strumieniowanie + przebieg końcowy"]
    ASR --> Text["Interpunkcja · znaczniki czasu<br/>słownik · normalizacja"]
    Text --> Out["⌨️ Wstaw do dowolnej aplikacji"]
    Models["📦 Pakiet modelu 36.6–46.3 MB<br/>przypięty + SHA-256"] -.-> ASR
```

- **Silnik:** TinyASR (dołączony do repozytorium, Apache-2.0).
  Dokładnie jeden język na jedno rozpoznawanie; tryb „auto” najpierw
  uruchamia identyfikację języka.
- **Modele:** pobierane raz z Hugging Face
  (`TelegramMessenger/TinyASR`), przypięte do commita w pliku
  [`models/manifest.json`](../../models/manifest.json), z możliwością
  wznowienia pobierania, weryfikowane sumą kontrolną, instalowane
  atomowo. Obsługiwana jest ręczna instalacja offline z plików lokalnych.
- **Komputer:** globalny skrót klawiszowy (Alt+Space) tam, gdzie
  platforma na to pozwala, zasobnik systemowy, wstawianie z awaryjnym
  użyciem schowka. Na **Waylandzie** globalne skróty są kontrolowane
  przez kompozytor — zamiast tego przypisz skrót kompozytora do
  `avatype --toggle`.
- **Android:** natywna aplikacja oraz prawdziwa klawiatura głosowa,
  którą wybierasz w ustawieniach systemu; dyktowany tekst jest
  zatwierdzany w dowolnym polu.
- **iOS:** rozszerzenia klawiatury nie mogą korzystać z mikrofonu
  (ograniczenie Apple, nigdy nieobchodzone). Nagrywaj w aplikacji
  AvaType; rozszerzenie klawiatury wstawia tekst za pośrednictwem
  współdzielonej App Group.

## 🚀 Budowanie ze źródeł

```sh
# Rdzeń + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # pakiet fa+en
cargo run --release -p avatype-cli -- download-model de     # dowolny z 38 pakietów
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Aplikacja desktopowa (na Linuksie potrzebny WebKitGTK, zob. uwagi o platformach)
cd apps/desktop && npm ci && npm run tauri dev
```

Android wymaga NDK i `cargo-ndk`; iOS wymaga Xcode i XcodeGen.
Zobacz [architekturę](architecture.md) oraz
[uwagi o platformach](platforms.md).

## 📚 Dokumentacja

Pełna dokumentacja we **wszystkich 73 językach** — otwórz swój język
powyżej albo zacznij od angielskiego:

- [Badania: porównywalne projekty](research.md)
- [Architektura](architecture.md)
- [Walidacja TinyASR](tinyasr-validation.md)
- [Uwagi o platformach i ograniczeniach](platforms.md)
- [Prywatność](privacy.md)
- [Rozwiązywanie problemów](troubleshooting.md)
- [Raport inżynieryjny](engineering-report.md)

## 🔒 Prywatność

Bez konta, bez chmury, bez kluczy API, bez telemetrii i analityki,
bez wysyłania dźwięku, bez sieci w tle. Jedyną aktywnością sieciową
jest jednorazowe pobranie modelu, które sam rozpoczynasz. Zobacz
[prywatność](privacy.md).

## 📄 Licencja

Apache-2.0 (zobacz [LICENSE](../../LICENSE)). Kod i modele
TinyASR są na licencji Apache-2.0; Silero VAD jest na licencji
MIT; dane treningowe TinyASR (YODAS v3) są na licencji CC BY 3.0.
Pełne informacje o autorach w pliku [NOTICE](../../NOTICE).

## 🤝 Współpraca

Zobacz [CONTRIBUTING.md](../../CONTRIBUTING.md). Ulepszenia tłumaczeń
dla każdego z 73 języków są bardzo mile widziane; twierdzenia
o platformach wymagają oznaczonych dowodów z testów (skompilowano /
jednostkowe / integracyjne / emulator / fizyczne urządzenie).

_To tłumaczenie jest wstępne/maszynowe, a jego ulepszenie jest mile widziane._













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
