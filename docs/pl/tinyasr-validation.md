# Walidacja TinyASR (2026-12-28, maszyna wirtualna Linux x86_64, 4 vCPU)

Silnik: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, wersja API 10, zero zależności, edycja 2024.
Zbudowano przy użyciu rustc 1.101.0: `cargo build --release --features c-api`
w 29.5 s, `libtinyasr.a` 29 MB. Używano go też bezpośrednio jako
zależności ścieżkowej Rusta.

## API zweryfikowane ze źródła

- Dźwięk: mono f32 [-1,1] przy 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` strumieniowo wczytuje
  .tzf z dysku; `Models::load(Files{asr, vad})` z bajtów. Host musi
  rozpakować `.tzf.gz` (gunzip).
- Dokładnie jeden język na jedno rozpoznawanie (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); wybieraj przy użyciu tinylid
  (`lid::Model::detect(audio, &models.langs())`), gdy język jest nieznany.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` jest iteratorem fragmentów `Vec<Word>`.
- `Word { text, start, end, join }` — z interpunkcją, znaczniki czasu w s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (obciążenie
  słownikowe), `set_para(tinypar)` dla akapitów, `Options { beam, low_cpu, .. }`.
- Fragment strumieniowania 320 ms dla en-fa. `langs()` = ["en", "fa"].

## Zmierzono (syntetyczna czysta mowa: Piper fa_IR-ganji / en_US-lessac)

| | Perski 8.19 s | Angielski 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Przebieg na pliku, 4 wątki | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Przebieg na pliku, 1 wątek | 362 ms, RTF 0.044 | — |
| Strumieniowanie (wypychanie w serii) | 3.18 s, RTF 0.39, 23 wyniki częściowe | 2.04 s, RTF 0.30, 20 wyników częściowych |
| Wczytywanie modelu | 0.33–0.87 s | |
| RSS po wczytaniu | ~50 MB | |
| RSS podczas/po ASR+LID | 79–95 MB | |

Transkrypcja była bezbłędna co do słowa na obu próbkach, w tym perskie
ZWNJ (می‌خواهم), interpunkcja i wielkie litery. Zastrzeżenie: syntetyczna
mowa TTS jest łatwiejsza niż mowa z prawdziwego mikrofonu; dokładność
na prawdziwych nagraniach fa/en oraz na fizycznym sprzęcie
z Androidem/komputerowym wciąż wymaga pomiaru.

RSS jest wyższe niż deklarowane przez projekt źródłowy ~46 MB po
uwzględnieniu VAD + LID + buforów uruchomieniowych; zaplanuj ~100 MB
w szczycie na komputerze, zmierz ponownie na Androidzie.

## Pliki modeli (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Plik | Bajty | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Domyślna instalacja fa+en ≈ łącznie 36.6 MB do pobrania. Przypnij
rewizję HF i te sumy kontrolne w `models/manifest.json`; weryfikuj
ponownie przy każdej aktualizacji manifestu.

_To tłumaczenie jest wstępne/maszynowe, a jego ulepszenie jest mile widziane._
