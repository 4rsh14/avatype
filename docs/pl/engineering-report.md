# Raport inżynieryjny — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Uczciwy stan AvaType 0.2.0 (jeszcze niewydane). Oznaczenia dowodów:
skompilowano / jednostkowe / integracyjne / emulator / fizyczne urządzenie.

## Zaimplementowano

- **Badania** projektów Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  i TinyASR wraz z licencjami (`docs/en/research.md`). Nazwę zmieniono
  z VoxType (kolidowała z ≥3 projektami) na AvaType.
- **Rdzeń Rusta** (`avatype-core`): przypięty manifest modeli, pobieranie
  modeli z możliwością wznowienia, weryfikowane SHA-256, atomowe
  (+ ręczna instalacja offline, obsługa proxy/NO_PROXY), pomocniki potoku
  audio, normalizacja tekstu fa/en, słownik niestandardowy z obciążeniem
  rozpoznawania, lokalne ustawienia/historia, cecha `AsrEngine`
  + implementacja TinyASR z sesjami strumieniowymi i wykrywaniem języka.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Plik binarny 4.1 MB.
- **Aplikacja desktopowa** (Tauri 2 + React/TS, fa RTL + en): przechwytywanie
  mikrofonu (cpal), dyktowanie strumieniowe z wynikami częściowymi na żywo,
  automatyczna identyfikacja języka, wstawianie z awaryjnym schowkiem,
  zasobnik, globalny skrót Alt+Space, zdalne sterowanie pojedynczej
  instancji `--toggle`/`--cancel` dla Waylanda, historia.
- **Android** (Kotlin): aplikacja z pobieraniem modelu i dyktowaniem,
  prawdziwa klawiatura głosowa IME zatwierdzająca tekst w dowolnym polu,
  przez FFI JNI.
- **iOS** (SwiftUI + rozszerzenie UIKit): aplikacja zawierająca nagrywa
  i transkrybuje; rozszerzenie klawiatury wstawia przez App Group
  (rozszerzenia nie mają dostępu do mikrofonu — udokumentowano, nie obchodzono).
- **FFI** (`avatype-ffi`): ABI w C + wiązania JNI nad rdzeniem.
- **CI/CD:** CI (fmt/clippy/testy na Linux/Windows/macOS, build frontendu,
  walidacja manifestu), pakiety desktopowe (AppImage/DEB/RPM, MSI/NSIS, DMG),
  mobilne (APK/AAB przez cargo-ndk, symulator iOS), wydania z tagami
  z SHA256SUMS, workflowy jakości kodu i bezpieczeństwa, dependabot,
  szablony issue/PR.
- **Dokumentacja:** dwujęzyczne README, badania, architektura, walidacja,
  platformy, prywatność, rozwiązywanie problemów; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Naprawdę przetestowano

| Test | Dowód |
|---|---|
| Transkrypcja fa/en TinyASR, LID, strumieniowanie, znaczniki czasu | integracyjne, Linux x86_64, syntetyczna mowa Piper, bezbłędnie co do słowa |
| Sumy kontrolne manifestu modeli wobec prawdziwych pobrań | integracyjne |
| Wznawianie pobierania (Range), ponawianie po krótkim odczycie, odrzucanie przy złej sumie kontrolnej, atomowa instalacja | jednostkowe (lokalny serwer HTTP) |
| Mono/resampling/bufor pierścieniowy/cisza audio, słownik/odstępy/RTL tekstu, zapis i odczyt przechowywania | jednostkowe (8 testów rdzenia) |
| Zestaw testów projektu źródłowego TinyASR | jednostkowe (32 testy) |
| CLI od początku do końca: instalacja → doctor → transkrypcja fa/en auto | integracyjne, Linux |
| Build frontendu aplikacji desktopowej (tsc + vite) | skompilowano |
| `cargo check` powłoki desktopowej w Ruście + plik binarny release (21 MB) | skompilowano, Linux |
| Crate FFI z funkcją JNI | skompilowano, Linux |
| Poprawność YAML workflowów | sparsowano |

## Zmierzona wydajność (ta maszyna: maszyna wirtualna Linux x86_64, 4 vCPU)

- fa 8.19 s: przebieg na pliku 318 ms (RTF 0.039); CLI od początku do
  końca 0.78–1.17 s czasu ściennego, w tym start procesu + wczytanie
  modelu; maks. RSS 96 MB.
- en 6.80 s: przebieg na pliku 383 ms (RTF 0.056); CLI 0.63–0.67 s;
  RSS ~91 MB.
- RTF strumieniowania w serii 0.30–0.39 przy 20–23 wynikach częściowych
  na klip.
- LID ~105–114 ms, p ≈ 0.95 dla obu języków.
- Pobranie pakietu modelu 36.6 MB; zainstalowane 41 MB; wczytywanie 0.3–0.9 s.
- Powtórz przy użyciu `benchmarks/run.sh`.

Zastrzeżenie: syntetyczna czysta mowa TTS. Dokładność z prawdziwym
mikrofonem, hałaśliwe środowiska, długie nagrania i termika telefonu są
niezmierzone.

## Jeszcze niezweryfikowane / nieukończone

- **Push na GitHub:** repozytorium `4rsh14/avatype` istnieje, ale łącznik
  GitHub Muse ma obecnie dostęp tylko do odczytu (403 przy zapisie); nic
  nie jest jeszcze wypchnięte, więc CI nigdy nie działało. Pierwszy push
  będzie prawdziwą bramką kompilacji dla Windows/macOS/Android/iOS.
- **Android:** nieskompilowano lokalnie (brak SDK/NDK w środowisku
  deweloperskim); Kotlin + Gradle + JNI napisano według udokumentowanych
  API. Testy na emulatorze i fizycznym urządzeniu (Galaxy A52s) w toku.
- **iOS:** nieskompilowano lokalnie (brak Xcode); niepodpisany build
  symulatora jest w CI. Podpisane IPA wymaga sekretów podpisywania.
- **Prawdziwe użycie aplikacji desktopowej:** przechwytywanie mikrofonu,
  globalny skrót i wstawianie tekstu wymagają fizycznych testów na
  Arch/Wayland, Windows i macOS. Okno nakładki i ustawienia dla
  poszczególnych aplikacji nie są jeszcze zbudowane; interfejs ustawień
  jest minimalny (język + historia).
- **Pobieranie modelu przez prawdziwe HTTPS** nie zostało przećwiczone
  z piaskownicy deweloperskiej (proxy wyjściowe odrzuca klienta HTTP); ta
  sama ścieżka kodu jest objęta testami wznawiania na lokalnym serwerze
  i instalacjami z przygotowanych plików.
- **Przypinanie rewizji HF:** manifest przypina sumy kontrolne i rewizję
  `main`; przypnij do SHA commita przed pierwszym wydaniem.
- Branding to wygenerowana zastępcza ikona; brak jeszcze zrzutów ekranu.
- Brak publikacji w sklepach (Play/App Store) — z założenia, wymaga
  wyraźnego upoważnienia i poświadczeń.

## Obowiązki licencyjne

- Cały produkt na licencji GPL-3.0-or-later (kod + modele TinyASR tego wymagają).
- Dołączony kod źródłowy TinyASR jest niezmieniony poza polami
  pakietowania; `crates/tinyasr/VENDORED.md` zapisuje przypięty commit.
  `tinyasr` 0.1.0 na crates.io to API v9, stąd dołączanie API v10.
- Plik NOTICE zawiera informacje o autorach Silero VAD (MIT) i YODAS v3
  (CC BY 3.0). Licencje zależności są sprawdzane w workflowie
  bezpieczeństwa; wynik `cargo license` należy przeglądać przy każdym wydaniu.

_To tłumaczenie jest wstępne/maszynowe, a jego ulepszenie jest mile widziane._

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
