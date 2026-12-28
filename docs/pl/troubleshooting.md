# Rozwiązywanie problemów

**Pobieranie modelu się nie udaje**
Sprawdź połączenie i spróbuj ponownie — pobrania wznawiają się od miejsca,
w którym się zatrzymały, i są weryfikowane sumą kontrolną. Za proxy ustaw
`HTTPS_PROXY`. Alternatywa offline: skopiuj pliki `.gz` z
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` na inną
maszynę i zainstaluj je lokalnie; sumy kontrolne w
`models/manifest.json` muszą się zgadzać.

**`avatype doctor` mówi MISSING**
Uruchom `avatype download-model`. Katalog modeli, który wypisuje, to
miejsce, w którym muszą znajdować się pliki (`en-fa.tzf`,
`silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Skrót klawiszowy nic nie robi na Linuksie**
Prawdopodobnie jesteś na Waylandzie. Przypisz skrót kompozytora do
`avatype-desktop --toggle`. Na X11 sprawdź, czy nic innego nie zajmuje
Alt+Space.

**Tekst nie jest wstawiany**
Niektóre aplikacje/kompozytory blokują syntetyczne wprowadzanie. AvaType
przechodzi na schowek + wklejanie; jeśli to też jest zablokowane, kopiuj
z okna aplikacji lub historii. Na macOS przyznaj uprawnienie Accessibility.

**Zły język w trybie automatycznym**
Bardzo krótkie klipy trudno zidentyfikować. Wypowiedz pełne zdanie albo
wybierz wyraźnie فارسی / English.

**Klawiatura na Androidzie się nie pojawia**
Włącz AvaType w Ustawienia → Języki i wprowadzanie → Klawiatura ekranowa,
a potem przełączaj klawiatury klawiszem globusa. Najpierw otwórz raz
aplikację AvaType, aby model się pobrał.

**Klawiatura iOS nie może nagrywać**
Zgadza się — Apple nie pozwala rozszerzeniom klawiatury korzystać
z mikrofonu. Nagrywaj w aplikacji AvaType, a potem wstawiaj z klawiatury.
Włącz „Allow Full Access” (Zezwól na pełny dostęp), aby przekazywanie działało.

_To tłumaczenie jest wstępne/maszynowe, a jego ulepszenie jest mile widziane._
