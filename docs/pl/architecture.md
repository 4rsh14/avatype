# Architektura (zapis decyzji, 2026-12-28)

## Decyzja

- **Współdzielony rdzeń w Ruście** (`crates/`): abstrakcja ASR nad
  TinyASR, menedżer modeli, potok audio (resampling/mono/bufor pierścieniowy),
  VAD/koniec wypowiedzi, przetwarzanie końcowe tekstu (słownik, odstępy
  przy interpunkcji fa/en), przechowywanie (ustawienia/historia, tylko
  lokalnie), cechy platformowe (traits).
- **Powłoka desktopowa + mobilna: Tauri 2** z jednym interfejsem
  React + TypeScript (fa/en, RTL). Tauri daje małe instalatory (systemowy
  WebView), zasobnik, globalny skrót, autostart i wtyczki schowka na
  komputerze oraz cele Android/iOS z tej samej bazy kodu.
- **Natywne mosty tam, gdzie Tauri nie sięga**:
  - Android: klawiatura Kotlin `InputMethodService` + usługa pierwszoplanowa,
    wywołujące rdzeń Rusta przez wiązania w stylu JNI/UniFFI.
  - iOS: zawierająca aplikacja Swift nagrywa (mikrofon), rozszerzenie
    klawiatury tylko wstawia tekst współdzielony przez App Group. Brak
    prób obchodzenia udokumentowanego braku dostępu do mikrofonu
    w rozszerzeniach klawiatury.
  - Linux Wayland: aplikacje nie mogą rejestrować globalnych skrótów;
    aplikacja udostępnia zdalne sterowanie przez CLI (`--toggle`,
    `--cancel`, w stylu Handy), aby użytkownicy przypisali do niego skrót
    kompozytora (Hyprland/KDE/GNOME). X11 używa wtyczki globalnego skrótu.
    Wstawianie tekstu: schowek + syntetyczne wklejanie, gdzie jest to
    dozwolone, wariant awaryjny tylko ze schowkiem, zawsze udokumentowane
    dla danej sesji.
- **Menedżer modeli**: wersjonowany manifest (`models/manifest.json`)
  z przypiętą rewizją Hugging Face, rozmiarem i sumą SHA-256 każdego
  pakietu, pobieraniem z możliwością wznowienia, atomową instalacją
  (pobierz → zweryfikuj → zmień nazwę), anulowaniem, ręczną instalacją
  offline. Pakiet domyślny: `en-fa`. Tylko pakiety uruchomieniowe
  `.tzf.gz`, nigdy checkpointy float32.
- **Licencja**: GPL-3.0-or-later dla całego produktu (kod+modele TinyASR).
  Plik NOTICE zawiera informacje o autorach TinyASR, Silero VAD (MIT)
  i YODAS v3 (CC BY 3.0).

## Dlaczego nie alternatywy

- Electron (OpenWhispr): rozmiar przeczy celowi lekkości.
- Osobne natywne aplikacje dla każdej platformy: pięć baz kodu, brak
  współdzielonego rdzenia.
- Whisper.cpp: rozmiary modeli (≥148 MB) i słabsza historia perskiego
  niż dedykowany pakiet fa 34 MiB; pozostawiono możliwość za abstrakcją ASR.

## Zasady uczciwości wobec platform

- „Obsługiwane” oznacza: prawdziwy punkt wejścia + przetestowana
  integracja, oznaczona jako skompilowano / testy jednostkowe / testy
  integracyjne / emulator / fizyczne urządzenie.
- IPA na iOS tylko z poświadczeniami do podpisywania; w przeciwnym razie
  archiwum symulatora/niepodpisane, oznaczone jako takie.
- Ograniczenia wstawiania i skrótów na Waylandzie są udokumentowane,
  a nie ukrywane.

## Kolejność budowania

1. Zweryfikować TinyASR: zbudować na Linux x86_64, transkrybować próbki
   fa+en, zmierzyć RAM/opóźnienie/RTF.
2. Rdzeń Rusta + menedżer modeli + dowód dyktowania przez CLI.
3. Tauri na komputerze (najpierw Linux: Arch jest systemem opiekuna projektu).
4. Aplikacja na Androida + IME.
5. Aplikacja na iOS + rozszerzenie klawiatury.
6. Macierz CI, pakietowanie, automatyzacja wydań, dokumentacja fa/en
   przez cały czas.

_To tłumaczenie jest wstępne/maszynowe, a jego ulepszenie jest mile widziane._
