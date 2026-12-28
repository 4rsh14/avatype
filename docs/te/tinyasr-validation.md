# TinyASR ధృవీకరణ (2026-12-28, Linux x86_64 VM, 4 vCPU)

ఇంజిన్: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
క్రేట్ `tinyasr` 0.1.0, API వెర్షన్ 10, సున్నా ఆధారాలు, ఎడిషన్ 2024.
rustc 1.101.0 తో బిల్డ్ చేయబడింది: 29.5 s లో `cargo build --release --features c-api`,
`libtinyasr.a` 29 MB. Rust పాత్ ఆధారంగా నేరుగా కూడా ఉపయోగించబడింది.

## సోర్స్ నుండి ధృవీకరించబడిన API

- ఆడియో: 16 kHz వద్ద mono f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf ను డిస్క్ నుండి
  స్ట్రీమ్ చేస్తుంది; `Models::load(Files{asr, vad})` బైట్‌ల నుండి. హోస్ట్
  `.tzf.gz` ను gunzip చేయాలి.
- ప్రతి గుర్తింపుకు సరిగ్గా ఒక భాష (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); తెలియనప్పుడు tinylid తో
  ఎంచుకోండి (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` అనేది `Vec<Word>` ముక్కల ఇటరేటర్.
- `Word { text, start, end, join }` — విరామ చిహ్నాలు చేర్చబడ్డాయి,
  టైమ్‌స్టాంప్‌లు s లో.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (నిఘంటువు బయాస్),
  పేరాగ్రాఫ్‌ల కోసం `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa కోసం స్ట్రీమింగ్ చంక్ 320 ms. `langs()` = ["en", "fa"].

## కొలవబడింది (సింథటిక్ శుభ్రమైన ప్రసంగం: Piper fa_IR-ganji / en_US-lessac)

| | పర్షియన్ 8.19 s | ఇంగ్లీష్ 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| ఫైల్ పాస్, 4 థ్రెడ్‌లు | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| ఫైల్ పాస్, 1 థ్రెడ్ | 362 ms, RTF 0.044 | — |
| స్ట్రీమింగ్ (బర్స్ట్ పుష్) | 3.18 s, RTF 0.39, 23 పార్షియళ్లు | 2.04 s, RTF 0.30, 20 పార్షియళ్లు |
| మోడల్ లోడ్ | 0.33–0.87 s | |
| లోడ్ తర్వాత RSS | ~50 MB | |
| ASR+LID సమయంలో/తర్వాత RSS | 79–95 MB | |

రెండు నమూనాలపై ట్రాన్స్‌క్రిప్షన్ పద-పరిపూర్ణంగా ఉంది, పర్షియన్ ZWNJ
(می‌خواهم), విరామ చిహ్నాలు మరియు క్యాపిటలైజేషన్‌తో సహా. హెచ్చరిక: సింథటిక్
TTS ప్రసంగం నిజమైన మైక్రోఫోన్ ప్రసంగం కంటే సులభం; నిజమైన fa/en రికార్డింగ్‌లపై
మరియు భౌతిక Android/డెస్క్‌టాప్ హార్డ్‌వేర్‌పై ఖచ్చితత్వం ఇంకా కొలవాల్సి ఉంది.

VAD + LID + రన్‌టైమ్ బఫర్‌లు చేర్చబడిన తర్వాత RSS అప్‌స్ట్రీమ్ యొక్క ~46 MB
వాదన కంటే ఎక్కువగా ఉంది; డెస్క్‌టాప్‌పై ~100 MB గరిష్ఠ బడ్జెట్ పెట్టండి,
Android పై మళ్లీ కొలవండి.

## మోడల్ ఫైళ్లు (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| ఫైల్ | బైట్‌లు | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

డిఫాల్ట్ fa+en ఇన్‌స్టాల్ ≈ మొత్తం 36.6 MB డౌన్‌లోడ్. HF రివిజన్ మరియు ఈ
చెక్‌సమ్‌లను `models/manifest.json` లో పిన్ చేయండి; ప్రతి మానిఫెస్ట్
బంప్‌పై మళ్లీ ధృవీకరించండి.

_ఈ అనువాదం ప్రాథమిక/యంత్ర అనువాదం; దీన్ని మెరుగుపరచడం స్వాగతం._
