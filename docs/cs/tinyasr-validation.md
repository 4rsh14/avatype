# Ověření TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

Engine: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, verze API 10, nulové závislosti, edice 2024.
Sestaveno pomocí rustc 1.101.0: `cargo build --release --features c-api`
za 29.5 s, `libtinyasr.a` 29 MB. Použito také přímo jako path závislost
v Rustu.

## API ověřené ze zdrojového kódu

- Zvuk: mono f32 [-1,1] při 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` streamuje .tzf z disku;
  `Models::load(Files{asr, vad})` z bajtů. Hostitel musí rozbalit
  `.tzf.gz` (gunzip).
- Přesně jeden jazyk na jedno rozpoznávání (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); při neznámém jazyce zvolte
  pomocí tinylid (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` je iterátor částí `Vec<Word>`.
- `Word { text, start, end, join }` — včetně interpunkce, časové značky
  v s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (zkreslení
  slovníkem), `set_para(tinypar)` pro odstavce, `Options { beam, low_cpu, .. }`.
- Streamovací chunk 320 ms pro en-fa. `langs()` = ["en", "fa"].

## Naměřeno (syntetická čistá řeč: Piper fa_IR-ganji / en_US-lessac)

| | Perština 8.19 s | Angličtina 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Průchod souborem, 4 vlákna | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Průchod souborem, 1 vlákno | 362 ms, RTF 0.044 | — |
| Streamování (burst push) | 3.18 s, RTF 0.39, 23 částečných výsledků | 2.04 s, RTF 0.30, 20 částečných výsledků |
| Načtení modelu | 0.33–0.87 s | |
| RSS po načtení | ~50 MB | |
| RSS během/po ASR+LID | 79–95 MB | |

Přepis byl u obou vzorků bez jediné chyby ve slovech, včetně perského
ZWNJ (می‌خواهم), interpunkce a velkých písmen. Upozornění: syntetická řeč
TTS je snazší než řeč z reálného mikrofonu; přesnost na reálných
nahrávkách fa/en a na fyzickém hardwaru Android/desktop je teprve třeba
změřit.

RSS je vyšší než tvrzení upstreamu o ~46 MB, jakmile se zahrnou VAD + LID
+ runtime buffery; počítejte s ~100 MB ve špičce na desktopu, na Androidu
změřte znovu.

## Soubory modelu (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Soubor | Bajty | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Výchozí instalace fa+en ≈ celkem 36.6 MB ke stažení. Připněte revizi HF a
tyto kontrolní součty v `models/manifest.json`; při každém navýšení
manifestu znovu ověřte.

_Tento překlad je předběžný/strojový a jeho vylepšení je vítáno._
