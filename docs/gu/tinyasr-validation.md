# TinyASR ચકાસણી (2026-12-28, Linux x86_64 VM, 4 vCPU)

એન્જિન: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
ક્રેટ `tinyasr` 0.1.0, API સંસ્કરણ 10, શૂન્ય આધાર, એડિશન 2024.
rustc 1.101.0 થી બિલ્ડ કરેલ: 29.5 s માં `cargo build --release --features c-api`,
`libtinyasr.a` 29 MB. સીધો Rust પાથ આધાર તરીકે પણ વપરાયું.

## સોર્સમાંથી ચકાસાયેલ API

- ઑડિયો: 16 kHz પર મોનો f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` ડિસ્કમાંથી .tzf સ્ટ્રીમ કરે છે;
  `Models::load(Files{asr, vad})` બાઇટમાંથી. હોસ્ટે `.tzf.gz` gunzip કરવું પડે છે.
- પ્રતિ ઓળખ બરાબર એક ભાષા (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); અજાણી હોય ત્યારે tinylid થી
  પસંદ કરો (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` એ `Vec<Word>` ટુકડાઓનું ઇટરેટર છે.
- `Word { text, start, end, join }` — વિરામચિહ્નો સમાવિષ્ટ, ટાઇમસ્ટેમ્પ s માં.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (શબ્દકોશ પક્ષપાત),
  ફકરા માટે `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa માટે સ્ટ્રીમિંગ ચંક 320 ms. `langs()` = ["en", "fa"].

## માપેલ (સિન્થેટિક સ્વચ્છ વાણી: Piper fa_IR-ganji / en_US-lessac)

| | ફારસી 8.19 s | અંગ્રેજી 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| ફાઇલ પાસ, 4 થ્રેડ | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| ફાઇલ પાસ, 1 થ્રેડ | 362 ms, RTF 0.044 | — |
| સ્ટ્રીમિંગ (બર્સ્ટ પુશ) | 3.18 s, RTF 0.39, 23 આંશિક | 2.04 s, RTF 0.30, 20 આંશિક |
| મૉડેલ લોડ | 0.33–0.87 s | |
| લોડ પછી RSS | ~50 MB | |
| ASR+LID દરમિયાન/પછી RSS | 79–95 MB | |

બંને નમૂનાઓ પર ટ્રાન્સક્રિપ્શન શબ્દશઃ સંપૂર્ણ હતું, ફારસી ZWNJ
(می‌خواهم), વિરામચિહ્નો અને મોટા અક્ષરો સહિત. ચેતવણી: સિન્થેટિક TTS વાણી
ખરી માઇક્રોફોન વાણી કરતાં સહેલી છે; ખરા fa/en રેકોર્ડિંગ પર અને ભૌતિક
Android/ડેસ્કટોપ હાર્ડવેર પર ચોકસાઈ હજુ માપવાની બાકી છે.

VAD + LID + રનટાઇમ બફર સમાવ્યા પછી RSS અપસ્ટ્રીમના ~46 MB દાવા કરતાં
વધારે છે; ડેસ્કટોપ પર ~100 MB મહત્તમ બજેટ રાખો, Android પર ફરી માપો.

## મૉડેલ ફાઇલો (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| ફાઇલ | બાઇટ | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

ડિફૉલ્ટ fa+en ઇન્સ્ટોલ ≈ કુલ 36.6 MB ડાઉનલોડ. HF રિવિઝન અને આ ચેકસમ
`models/manifest.json` માં પિન કરો; દરેક મેનિફેસ્ટ અપડેટ પર ફરી ચકાસો.

_આ અનુવાદ પ્રારંભિક/મશીન-અનુવાદિત છે; તેને સુધારવા માટેના યોગદાનનું સ્વાગત છે._
