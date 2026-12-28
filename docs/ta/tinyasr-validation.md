# TinyASR சரிபார்ப்பு (2026-12-28, Linux x86_64 VM, 4 vCPU)

இயந்திரம்: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, API பதிப்பு 10, சார்புகள் இல்லை, பதிப்பு 2024. rustc 1.101.0 உடன் உருவாக்கப்பட்டது: `cargo build --release --features c-api` 29.5 s இல், `libtinyasr.a` 29 MB. Rust பாதை சார்பாகவும் நேரடியாகப் பயன்படுத்தப்பட்டது.

## மூலத்திலிருந்து சரிபார்க்கப்பட்ட API

- ஒலி: 16 kHz இல் மோனோ f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf ஐ வட்டிலிருந்து ஸ்ட்ரீம் செய்கிறது; `Models::load(Files{asr, vad})` பைட்டுகளிலிருந்து. ஹோஸ்ட் `.tzf.gz` ஐ gunzip செய்ய வேண்டும்.
- ஒரு அங்கீகாரத்திற்கு சரியாக ஒரு மொழி (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); தெரியாதபோது tinylid (`lid::Model::detect(audio, &models.langs())`) மூலம் தேர்ந்தெடுக்கவும்.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` என்பது `Vec<Word>` துண்டுகளின் இட்டரேட்டர்.
- `Word { text, start, end, join }` — நிறுத்தக்குறி உட்பட, நேர முத்திரைகள் s இல்.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (அகராதி சார்பு), பத்திகளுக்கு `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa க்கு ஸ்ட்ரீமிங் துண்டு 320 ms. `langs()` = ["en", "fa"].

## அளவிடப்பட்டது (செயற்கை தூய்மையான பேச்சு: Piper fa_IR-ganji / en_US-lessac)

| | பாரசீகம் 8.19 s | ஆங்கிலம் 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| கோப்பு பாஸ், 4 திரெட்கள் | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| கோப்பு பாஸ், 1 திரெட் | 362 ms, RTF 0.044 | — |
| ஸ்ட்ரீமிங் (burst push) | 3.18 s, RTF 0.39, 23 பகுதிகள் | 2.04 s, RTF 0.30, 20 பகுதிகள் |
| மாதிரி ஏற்றம் | 0.33–0.87 s | |
| ஏற்றத்திற்குப் பிறகு RSS | ~50 MB | |
| ASR+LID போது/பிறகு RSS | 79–95 MB | |

இரண்டு மாதிரிகளிலும் எழுத்தாக்கம் சொல்-சரியாக இருந்தது, பாரசீக ZWNJ (می‌خواهم), நிறுத்தக்குறி மற்றும் பெரிய எழுத்தாக்கம் உட்பட. எச்சரிக்கை: செயற்கை TTS பேச்சு உண்மையான மைக்ரோஃபோன் பேச்சை விட எளிதானது; உண்மையான fa/en பதிவுகளிலும் உடல் Android/டெஸ்க்டாப் வன்பொருளிலும் துல்லியம் இன்னும் அளவிடப்பட வேண்டும்.

VAD + LID + இயக்கநேர இடையகங்கள் சேர்க்கப்பட்டவுடன் RSS மேல்நிலையின் ~46 MB கூற்றை விட அதிகமாக உள்ளது; டெஸ்க்டாப்பில் ~100 MB உச்சத்தை வரவு செய்யவும், Android இல் மீண்டும் அளவிடவும்.

## மாதிரி கோப்புகள் (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| கோப்பு | பைட்டுகள் | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

இயல்பு fa+en நிறுவல் ≈ 36.6 MB பதிவிறக்க மொத்தம். HF திருத்தத்தையும் இந்த செக்சம்களையும் `models/manifest.json` இல் பின் செய்யவும்; ஒவ்வொரு மேனிஃபெஸ்ட் உயர்விலும் மீண்டும் சரிபார்க்கவும்.

_இது ஆரம்ப/இயந்திர மொழிபெயர்ப்பு; மேம்பாடுகள் வரவேற்கப்படுகின்றன._
