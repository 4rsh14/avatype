# TinyASR အတည်ပြုချက် (2026-12-28၊ Linux x86_64 VM၊ 4 vCPU)

Engine။ dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`၊ crate `tinyasr` 0.1.0၊ API version 10၊ မှီခိုမှု လုံးဝမရှိ၊ edition 2024 ဖြစ်သည်။ rustc 1.101.0 ဖြင့် build လုပ်ခဲ့သည်။ `cargo build --release --features c-api` ကို 29.5 s အတွင်း လုပ်ဆောင်ခဲ့ပြီး `libtinyasr.a` 29 MB ဖြစ်သည်။ Rust path မှီခိုမှုအဖြစ်လည်း တိုက်ရိုက် အသုံးပြုခဲ့သည်။

## Source မှ အတည်ပြုထားသည့်အတိုင်း API

- အသံ။ 16 kHz တွင် mono f32 [-1,1] (`SAMPLE_RATE`) ဖြစ်သည်။
- `Models::load_file(asr.tzf, silero_vad.onnx)` သည် .tzf ကို disk မှ stream လုပ်သည်၊ `Models::load(Files{asr, vad})` သည် byte များမှ လုပ်ဆောင်သည်။ Host က `.tzf.gz` ကို gunzip လုပ်ရမည်။
- အသံမှတ်သားမှုတစ်ခုလျှင် ဘာသာစကား အတိအကျ တစ်မျိုးသာ ရှိသည် (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`)၊ မသိသည့်အခါ tinylid (`lid::Model::detect(audio, &models.langs())`) ဖြင့် ရွေးချယ်ပါ။
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou)၊ `finish()` ဖြစ်သည်။ `Transcription` သည် `Vec<Word>` အပိုင်းများ၏ iterator ဖြစ်သည်။
- `Word { text, start, end, join }` — သတ်ပုံအမှတ်အသားများ ပါဝင်ပြီး အချိန်တံဆိပ်များကို s ဖြင့် ဖော်ပြသည်။
- `set_threads(n)`၊ `set_context_phrases(&[&str], score)` (အဘိဓာန် bias)၊ စာပိုဒ်များအတွက် `set_para(tinypar)`၊ `Options { beam, low_cpu, .. }` ဖြစ်သည်။
- en-fa အတွက် Streaming chunk 320 ms ဖြစ်သည်။ `langs()` = ["en", "fa"] ဖြစ်သည်။

## တိုင်းတာထားသည် (သန့်ရှင်းသော အတုအသံပြောဆိုမှု။ Piper fa_IR-ganji / en_US-lessac)

| | ပါရှန်း 8.19 s | အင်္ဂလိပ် 6.80 s |
|---|---|---|
| LID | fa၊ p=0.955၊ 114 ms | en၊ p=0.952၊ 105 ms |
| File pass၊ thread 4 ခု | 318 ms၊ RTF 0.039 | 383 ms၊ RTF 0.056 |
| File pass၊ thread 1 ခု | 362 ms၊ RTF 0.044 | — |
| Streaming (burst push) | 3.18 s၊ RTF 0.39၊ partial 23 ခု | 2.04 s၊ RTF 0.30၊ partial 20 ခု |
| မော်ဒယ် load လုပ်ခြင်း | 0.33–0.87 s | |
| Load လုပ်ပြီးနောက် RSS | ~50 MB | |
| ASR+LID လုပ်ဆောင်စဉ်/ပြီးနောက် RSS | 79–95 MB | |

နမူနာ နှစ်ခုစလုံးတွင် စာသားပြောင်းလဲမှုသည် စကားလုံးတိုင်း မှန်ကန်ခဲ့ပြီး ပါရှန်း ZWNJ (می‌خواهم)၊ သတ်ပုံအမှတ်အသားများနှင့် စာလုံးအကြီးရေးခြင်း ပါဝင်သည်။ သတိပြုချက်။ အတု TTS အသံပြောဆိုမှုသည် အမှန်တကယ် မိုက်ခရိုဖုန်း အသံပြောဆိုမှုထက် ပိုလွယ်ကူသည်၊ အမှန်တကယ် fa/en အသံဖမ်းမှုများနှင့် အမှန်တကယ် Android/desktop hardware ပေါ်ရှိ တိကျမှုကို တိုင်းတာရန် ကျန်သေးသည်။

VAD + LID + runtime buffer များ ပါဝင်လာသည့်အခါ RSS သည် upstream ၏ ~46 MB ပြောဆိုချက်ထက် ပိုမြင့်သည်၊ desktop တွင် အမြင့်ဆုံး ~100 MB ခန့် ဘတ်ဂျက်ထားပြီး Android တွင် ထပ်မံ တိုင်းတာပါ။

## မော်ဒယ်ဖိုင်များ (Hugging Face TelegramMessenger/TinyASR၊ main၊ 2026-12-28)

| ဖိုင် | Byte များ | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

ပုံမှန် fa+en install ≈ စုစုပေါင်း ဒေါင်းလုဒ် 36.6 MB ဖြစ်သည်။ HF revision နှင့် ဤ checksum များကို `models/manifest.json` တွင် pin လုပ်ပါ၊ manifest အဆင့်မြှင့်တိုင်း ထပ်မံ အတည်ပြုပါ။

---

> ဤဘာသာပြန်ချက်သည် ကနဦး/စက်ဘာသာပြန်ဖြစ်ပြီး တိုးတက်အောင် ပြင်ဆင်ပေးမှုများကို ကြိုဆိုပါသည်။
