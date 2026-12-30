# Badania: istniejące projekty i TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: inspekcja na poziomie źródeł publicznych plików README, licencji,
struktury repozytoriów i list workflowów. Żaden kod stron trzecich nie
został uruchomiony ani skopiowany.

## Projekty referencyjne

| Projekt | Stos technologiczny | Platformy | ASR | Licencja | Co to dowodzi / ograniczenia |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, aplikacje mobilne + desktopowe + enterprise + CLI | macOS/Windows/Linux, urządzenia mobilne | Lokalny Whisper (opcjonalnie GPU) lub dostawcy chmurowi, czyszczenie przez AI, synchronizacja glosariusza | AGPL-3.0 | Pełna powierzchnia produktu istnieje, ale zakres (enterprise, synchronizacja, chmura) jest znacznie cięższy niż lekkie narzędzie offline. |
| Handy | Tauri (Rust + React), pakietowanie Nix | Komputery z Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Najbliższa referencja UX na komputerze: skrót przytrzymaj/przełącz, wklejanie do dowolnego pola, flagi zdalnego sterowania CLI (`--toggle-transcription`, `--cancel`) — wzorzec obejścia Waylanda. Brak wersji mobilnej, modele mają setki MB. |
| OpenWhispr | Electron + React, Expo na urządzenia mobilne | macOS/Windows/Linux, urządzenia mobilne | Lokalny Whisper/Parakeet/CoreML + chmura BYOK, spotkania, diaryzacja, agenci | MIT | Najszerszy zestaw funkcji i macierz wydań (dmg/exe/AppImage/deb/rpm), ale rozmiar Electrona oraz zakres chmurowy/agentowy przeczą celowi lekkości. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Komputery z macOS/Windows/Linux | Lokalny Whisper (148 MB–1.6 GB) lub chmura BYOK, przepisywanie przez LLM, profile dla poszczególnych aplikacji | MIT | Dobre wzorce: wczytywanie modelu po skrócie klawiszowym/zwalnianie po bezczynności, awaryjny schowek, gdy odmówiono dostępu Accessibility, uczciwa tabela „dokąd trafia mój głos”. Brak wersji mobilnej. |
| TinyASR (dkaraush) | Biblioteka w Ruście bez zależności, API w C, WASM | Urządzenia mobilne/komputery/przeglądarka (deklarowane) | INT4 Zipformer/Zapformer, 38 pakietów / 75 języków, strumieniowanie + drugi przebieg, interpunkcja, znaczniki czasu, Silero VAD, identyfikacja języka tinylid, akapity tinypar | GPL-3.0-or-later (kod **i** modele) | Wyróżnik: ~30–38 MiB na pakiet, ~40–46 MB RAM. Istnieje pakiet perski; istnieje też połączony pakiet `en-fa`. |

## Fakty o TinyASR zweryfikowane z oficjalnych źródeł

- Crate Rusta `tinyasr` 0.1.0, edycja 2024, `crate-type = ["rlib", "staticlib"]`,
  funkcje `std` (domyślna) i `c-api`, **zero zależności**.
  Build natywny: `cargo build --release --features c-api` →
  `libtinyasr.a`, nagłówki `include/tinyasr.h`, `include/tinylid.h`.
- Kernele SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Tylko procesor.
- Modele na Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 pakietów), `tinylid.bin.gz` (~4 MiB, 78 języków), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Checkpointów Float32 w katalogu
  `checkpoints/float32/` nigdy nie powinni pobierać użytkownicy końcowi.
- Perski: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (benchmark
  projektu źródłowego, pakiet 34.2 MiB). Angielski: 7.8/3.4 FLEURS,
  13.5/6.6 CV17. To liczby z projektu źródłowego, nie nasze pomiary.
- Istnieje pakiet `en-fa`, więc domyślna instalacja perski+angielski może
  być jednym pobraniem ~35 MiB zamiast dwóch pakietów.
- Licencja: GPL-3.0-or-later dla biblioteki i modeli; projekt źródłowy
  wyraźnie prosi dystrybutorów o udostępnianie kodu źródłowego aplikacji.
  Silero VAD jest na licencji MIT; dane treningowe YODAS v3 są na
  licencji CC BY 3.0 (wymagane podanie autorów).

## Co ten projekt robi inaczej

1. Najpierw TinyASR zamiast Whispera: jeden pakiet ~35 MiB obejmuje
   fa+en, wobec pobrań Whispera 148 MB–1.6 GB w projektach referencyjnych.
2. Bez chmury, bez konta, bez klucza API, bez telemetrii — w ogóle,
   a nie jako tryb.
3. Perski/angielski priorytetowo: interfejs RTL, mieszane dyktowanie
   fa/en, słownik fa.
4. Prawdziwe IME na Androidzie (InputMethodService) i zgodny z zasadami
   projekt na iOS (rozszerzenia klawiatury nie mają dostępu do mikrofonu;
   nagrywanie odbywa się w aplikacji zawierającej, tekst jest wstawiany
   przez rozszerzenie za pośrednictwem App Group).
5. GPL-3.0-or-later dla całego produktu, zgodnie z obowiązkami TinyASR,
   zamiast udawania licencji permisywnej.

## Otwarte pytania do zweryfikowania przez budowanie (nie zakładane z góry)

- Dokładna powierzchnia API Rusta `tinyasr` 0.1.0 (typ sesji
  strumieniowej, format dźwięku: oczekiwana częstotliwość próbkowania/kanały,
  model wątków, anulowanie).
- Czy crate jest opublikowany na crates.io, czy musi być przypiętą
  zależnością z Gita; w obu przypadkach przypiąć do commita.
- Wczytywanie pliku modelu: strumieniowe wczytywanie `.tzf.gz` wobec
  zdekompresowanego `.tzf`.
- Zachowanie na Linux ARM64, Windows ARM64, macOS Intel (warianty
  awaryjne SIMD).
- Limity pamięci rozszerzenia klawiatury iOS wobec ~46 MB RAM modelu:
  model prawdopodobnie nie może mieszkać w rozszerzeniu; musi mieszkać
  w aplikacji zawierającej.

## Nazwa

Pierwotna nazwa robocza „VoxType” koliduje z co najmniej trzema
publicznymi projektami pisania głosowego (zkwi/VoxType,
melody0709/VoxType, prskid1000/voxtype). Projekt został przemianowany
na **AvaType** (آواتایپ) 2026-12-28.

_To tłumaczenie jest wstępne/maszynowe, a jego ulepszenie jest mile widziane._
