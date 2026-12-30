# သုတေသန။ ရှိပြီးသား ပရောဂျက်များနှင့် TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

အခြေအနေ။ အများပြည်သူဆိုင်ရာ README များ၊ လိုင်စင်များ၊ repository ဖွဲ့စည်းပုံနှင့် workflow စာရင်းများကို source အဆင့်တွင် စစ်ဆေးထားသည်။ ပြင်ပကုဒ် မည်သည့်အရာကိုမျှ run ခြင်း သို့မဟုတ် ကူးယူခြင်း မပြုခဲ့ပါ။

## ကိုးကားပရောဂျက်များ

| ပရောဂျက် | Stack | ပလက်ဖောင်းများ | ASR | လိုင်စင် | ၎င်းက သက်သေပြသည့်အရာ / ကန့်သတ်ချက်များ |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo၊ mobile + desktop + enterprise + CLI | macOS/Windows/Linux၊ mobile | ဒေသခံ Whisper (GPU ရွေးချယ်နိုင်သည်) သို့မဟုတ် cloud provider များ၊ AI cleanup၊ glossary sync | AGPL-3.0 | ထုတ်ကုန်မျက်နှာပြင် အပြည့်အစုံ ရှိသော်လည်း နယ်ပယ် (enterprise၊ sync၊ cloud) သည် ပေါ့ပါးသော အော့ဖ်လိုင်း ကိရိယာထက် များစွာ ပိုလေးသည်။ |
| Handy | Tauri (Rust + React)၊ Nix packaging | Windows/macOS/Linux desktop | Whisper Small/Medium/Turbo/Large + Parakeet V3၊ Silero VAD | MIT | အနီးစပ်ဆုံး desktop UX ကိုးကားချက်။ hold/toggle hotkey၊ မည်သည့် field တွင်မဆို paste လုပ်ခြင်း၊ CLI remote-control flag များ (`--toggle-transcription`, `--cancel`) — Wayland အတွက် ရှောင်ကွင်းနည်း ပုံစံ ဖြစ်သည်။ Mobile မရှိပါ၊ မော်ဒယ်များသည် ရာနှင့်ချီသော MB ရှိသည်။ |
| OpenWhispr | Electron + React၊ Expo mobile | macOS/Windows/Linux၊ mobile | ဒေသခံ Whisper/Parakeet/CoreML + cloud BYOK၊ အစည်းအဝေးများ၊ diarization၊ agent များ | MIT | အကျယ်ပြန့်ဆုံး feature အစုံနှင့် ထုတ်ဝေမှု matrix (dmg/exe/AppImage/deb/rpm) ရှိသော်လည်း Electron ၏ အရွယ်အစားနှင့် cloud/agent နယ်ပယ်သည် ပေါ့ပါးရေး ရည်မှန်းချက်နှင့် ဆန့်ကျင်သည်။ |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux desktop | ဒေသခံ Whisper (148 MB–1.6 GB) သို့မဟုတ် cloud BYOK၊ LLM rewrite၊ app အလိုက် profile များ | MIT | ကောင်းသော ပုံစံများ။ hotkey နှိပ်ချိန်တွင် မော်ဒယ် load လုပ်ခြင်း/မသုံးတော့သည့်အခါ unload လုပ်ခြင်း၊ Accessibility ငြင်းပယ်ခံရသည့်အခါ clipboard fallback၊ ရိုးသားသော "ကျွန်ုပ်၏အသံ မည်သည့်နေရာသို့ သွားသနည်း" ဇယား ဖြစ်သည်။ Mobile မရှိပါ။ |
| TinyASR (dkaraush) | မှီခိုမှုမရှိသော Rust library၊ C API၊ WASM | Mobile/desktop/browser (ဟု ဆိုထားသည်) | INT4 Zipformer/Zapformer၊ အထုပ် 38 ခု / ဘာသာစကား 75 မျိုး၊ streaming + ဒုတိယအဆင့်၊ သတ်ပုံအမှတ်အသားများ၊ အချိန်တံဆိပ်များ၊ Silero VAD၊ tinylid LID၊ tinypar စာပိုဒ်များ | GPL-3.0-or-later (ကုဒ် **နှင့်** မော်ဒယ်များ) | ကွဲပြားစေသောအချက်။ အထုပ်တစ်ခုလျှင် ~30–38 MiB၊ RAM ~40–46 MB ဖြစ်သည်။ ပါရှန်း အထုပ် ရှိသည်၊ `en-fa` ပေါင်းစပ်အထုပ်လည်း ရှိသည်။ |

## တရားဝင် source များမှ အတည်ပြုထားသော TinyASR အချက်အလက်များ

- Rust crate `tinyasr` 0.1.0၊ edition 2024၊ `crate-type = ["rlib", "staticlib"]`၊ feature များ `std` (ပုံမှန်) နှင့် `c-api`၊ **မှီခိုမှု လုံးဝမရှိ** ဖြစ်သည်။ Native build။ `cargo build --release --features c-api` → `libtinyasr.a`၊ header များ `include/tinyasr.h`, `include/tinylid.h` ဖြစ်သည်။
- SIMD kernel များ။ ARM i8mm/dotprod/NEON၊ x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX၊ WASM SIMD128 ဖြစ်သည်။ CPU သာဖြစ်သည်။
- Hugging Face `TelegramMessenger/TinyASR` ပေါ်ရှိ မော်ဒယ်များ။ `models/*.tzf.gz` (အထုပ် 38 ခု)၊ `tinylid.bin.gz` (~4 MiB၊ ဘာသာစကား 78 မျိုး)၊ `tinypar.tpar.gz` (~700 KB)၊ `silero_vad.onnx.gz` ဖြစ်သည်။ `checkpoints/float32/` အောက်ရှိ Float32 checkpoint များကို နောက်ဆုံးအသုံးပြုသူများ ဘယ်တော့မှ ဒေါင်းလုဒ်မလုပ်ရပါ။
- ပါရှန်း။ FLEURS WER/CER 5.5/1.9၊ Common Voice 17 11.7/3.1 (upstream benchmark၊ အထုပ် 34.2 MiB) ဖြစ်သည်။ အင်္ဂလိပ်။ FLEURS 7.8/3.4၊ CV17 13.5/6.6 ဖြစ်သည်။ ဤတို့သည် upstream ကိန်းဂဏန်းများဖြစ်ပြီး ကျွန်ုပ်တို့၏ တိုင်းတာမှုများ မဟုတ်ပါ။
- `en-fa` အထုပ် ရှိသောကြောင့် ပုံမှန် ပါရှန်း+အင်္ဂလိပ် install သည် အထုပ် နှစ်ခုအစား ~35 MiB ဒေါင်းလုဒ် တစ်ခုတည်း ဖြစ်နိုင်သည်။
- လိုင်စင်။ library နှင့် မော်ဒယ်များအတွက် GPL-3.0-or-later ဖြစ်သည်၊ upstream က ဖြန့်ဝေသူများအား အက်ပ် source ကို ထုတ်ဝေရန် အတိအလင်း တောင်းဆိုထားသည်။ Silero VAD သည် MIT ဖြစ်သည်၊ လေ့ကျင့်ရေးဒေတာ YODAS v3 သည် CC BY 3.0 ဖြစ်သည် (ဂုဏ်ပြုဖော်ပြချက် လိုအပ်သည်)။

## ဤပရောဂျက်က ကွဲပြားစွာ လုပ်ဆောင်သည့်အရာ

1. Whisper အစား TinyASR ကို ဦးစားပေးသည်။ ~35 MiB အထုပ် တစ်ခုသည် fa+en ကို လွှမ်းခြုံပြီး ကိုးကားချက်များရှိ Whisper ဒေါင်းလုဒ် 148 MB–1.6 GB နှင့် နှိုင်းယှဉ်နိုင်သည်။
2. Cloud မရှိ၊ အကောင့်မရှိ၊ API key မရှိ၊ telemetry မရှိ — လုံးဝမရှိဘဲ mode တစ်ခုအဖြစ် မဟုတ်ပါ။
3. ပါရှန်း/အင်္ဂလိပ်ကို အဓိကအဆင့်အဖြစ် သတ်မှတ်သည်။ RTL UI၊ fa/en ရောနှော အသံဖြင့် ပြောဆိုရေးသားခြင်း၊ fa အဘိဓာန် ပါဝင်သည်။
4. အမှန်တကယ် Android IME (InputMethodService) နှင့် စည်းမျဉ်းနှင့်ကိုက်ညီသော iOS ဒီဇိုင်း (keyboard extension များတွင် မိုက်ခရိုဖုန်း အသုံးပြုခွင့် မရှိပါ၊ အသံဖမ်းခြင်းသည် containing app တွင် ဖြစ်ပြီး စာသားကို extension က App Group မှတစ်ဆင့် ထည့်သွင်းသည်) ပါဝင်သည်။
5. ထုတ်ကုန်တစ်ခုလုံးအတွက် GPL-3.0-or-later ဖြစ်ပြီး ခွင့်ပြုလိုင်စင်တစ်ခုဟု ဟန်ဆောင်မည့်အစား TinyASR ၏ တာဝန်များနှင့် ကိုက်ညီသည်။

## Build လုပ်ခြင်းဖြင့် အတည်ပြုရမည့် ပွင့်လင်းမေးခွန်းများ (ယူဆမထားပါ)

- `tinyasr` 0.1.0 ၏ အတိအကျ Rust API မျက်နှာပြင် (streaming session အမျိုးအစား၊ အသံပုံစံ။ မျှော်လင့်ထားသော sample rate/channel များ၊ threading model၊ cancellation) ဖြစ်သည်။
- Crate ကို crates.io တွင် ထုတ်ဝေထားသလား သို့မဟုတ် pin လုပ်ထားသော git မှီခိုမှု ဖြစ်ရမည်လား ဆိုသည့်အချက်၊ မည်သို့ပင်ဖြစ်စေ commit ဖြင့် pin လုပ်ပါ။
- မော်ဒယ်ဖိုင် load လုပ်ခြင်း။ `.tzf.gz` streaming load နှင့် decompress လုပ်ထားသော `.tzf` နှိုင်းယှဉ်ချက် ဖြစ်သည်။
- Linux ARM64၊ Windows ARM64၊ macOS Intel ပေါ်ရှိ အပြုအမူ (SIMD fallback များ) ဖြစ်သည်။
- iOS keyboard extension memory ကန့်သတ်ချက်များနှင့် ~46 MB မော်ဒယ် RAM နှိုင်းယှဉ်ချက်။ မော်ဒယ်သည် extension တွင် ရှိနိုင်မည် မဟုတ်လောက်ပါ၊ ၎င်းသည် containing app တွင် ရှိရမည်။

## အမည်

မူလ အလုပ်အမည် "VoxType" သည် အနည်းဆုံး အများပြည်သူဆိုင်ရာ အသံဖြင့် စာရိုက်သည့် ပရောဂျက် သုံးခု (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype) နှင့် တိုက်ဆိုင်နေသည်။ ပရောဂျက်ကို 2026-12-28 တွင် **AvaType** (آواتایپ) ဟု အမည်ပြောင်းခဲ့သည်။

---

> ဤဘာသာပြန်ချက်သည် ကနဦး/စက်ဘာသာပြန်ဖြစ်ပြီး တိုးတက်အောင် ပြင်ဆင်ပေးမှုများကို ကြိုဆိုပါသည်။
