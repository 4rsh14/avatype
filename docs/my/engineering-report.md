# အင်ဂျင်နီယာ အစီရင်ခံစာ — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 ၏ ရိုးသားသော အခြေအနေ (မထုတ်ဝေရသေးပါ)။ သက်သေ အညွှန်းများ။ compiled / unit / integration / emulator / physical ဖြစ်သည်။

## အကောင်အထည်ဖော်ပြီး

- **သုတေသန** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text နှင့် TinyASR တို့ကို လိုင်စင်များနှင့်အတူ လုပ်ဆောင်ခဲ့သည် ([research.md](research.md))။ အမည်ကို VoxType (ပရောဂျက် ≥3 ခုနှင့် တိုက်ဆိုင်နေသည်) မှ AvaType သို့ ပြောင်းခဲ့သည်။
- **Rust core** (`avatype-core`)။ Pin လုပ်ထားသော မော်ဒယ် manifest၊ ပြန်လည်ဆက်လက်နိုင်ပြီး SHA-256 စစ်ဆေးထားသော atomic မော်ဒယ် ဒေါင်းလုဒ်များ (+ လက်ဖြင့် အော့ဖ်လိုင်း install၊ proxy/NO_PROXY ကိုင်တွယ်မှု)၊ အသံ pipeline အကူအညီများ၊ fa/en စာသား ပုံမှန်ဖြစ်အောင် ပြင်ဆင်ခြင်း၊ အသံမှတ်သားမှု biasing ပါသော စိတ်ကြိုက် အဘိဓာန်၊ ဒေသခံ settings/history၊ streaming session များနှင့် ဘာသာစကား ရှာဖွေမှု ပါသော `AsrEngine` trait + TinyASR အကောင်အထည်ဖော်မှု ပါဝင်သည်။
- **CLI** (`avatype`)။ `download-model`, `transcribe` (fa/en/auto), `doctor` ဖြစ်သည်။ Binary 4.1 MB ဖြစ်သည်။
- **Desktop** (Tauri 2 + React/TS၊ fa RTL + en)။ Mic ဖမ်းယူခြင်း (cpal)၊ တိုက်ရိုက် partial များပါသော streaming အသံဖြင့် ပြောဆိုရေးသားခြင်း၊ auto ဘာသာစကား ID၊ clipboard fallback ပါသော ထည့်သွင်းခြင်း၊ tray၊ Alt+Space global shortcut၊ Wayland အတွက် `--toggle`/`--cancel` single-instance remote၊ history ပါဝင်သည်။
- **Android** (Kotlin)။ မော်ဒယ် ဒေါင်းလုဒ်နှင့် အသံဖြင့် ပြောဆိုရေးသားမှု ပါသော အက်ပ်၊ မည်သည့် field တွင်မဆို စာသား commit လုပ်သော အမှန်တကယ် IME အသံကီးဘုတ်၊ JNI FFI မှတစ်ဆင့် လုပ်ဆောင်သည်။
- **iOS** (SwiftUI + UIKit extension)။ Containing app က အသံဖမ်းပြီး စာသားပြောင်းသည်၊ keyboard extension က App Group မှတစ်ဆင့် ထည့်သွင်းသည် (extension များတွင် မိုက်ခရိုဖုန်း အသုံးပြုခွင့် မရှိပါ — မှတ်တမ်းတင်ထားပြီး ကျော်လွှားခြင်း မပြုပါ)။
- **FFI** (`avatype-ffi`)။ Core အပေါ်ရှိ C ABI + JNI binding များ ဖြစ်သည်။
- **CI/CD။** CI (Linux/Windows/macOS ပေါ်တွင် fmt/clippy/စမ်းသပ်မှုများ၊ frontend build၊ manifest အတည်ပြုချက်)၊ desktop bundle များ (AppImage/DEB/RPM၊ MSI/NSIS၊ DMG)၊ mobile (cargo-ndk မှတစ်ဆင့် APK/AAB၊ iOS simulator)၊ SHA256SUMS ပါသော tag ထိုးထားသော ထုတ်ဝေမှုများ၊ ကုဒ်အရည်အသွေးနှင့် လုံခြုံရေး workflow များ၊ dependabot၊ issue/PR template များ ပါဝင်သည်။
- **စာရွက်စာတမ်းများ။** ဘာသာစကား နှစ်မျိုးဖြင့် README၊ သုတေသန၊ ဗိသုကာ၊ အတည်ပြုချက်၊ ပလက်ဖောင်းများ၊ ကိုယ်ရေးကိုယ်တာ လုံခြုံမှု၊ ပြဿနာဖြေရှင်းခြင်း၊ CONTRIBUTING၊ SECURITY၊ CODE_OF_CONDUCT၊ CHANGELOG၊ LICENSE၊ NOTICE ပါဝင်သည်။

## အမှန်တကယ် စမ်းသပ်ပြီး

| စမ်းသပ်မှု | သက်သေ |
|---|---|
| TinyASR fa/en စာသားပြောင်းလဲမှု၊ LID၊ streaming၊ အချိန်တံဆိပ်များ | integration၊ Linux x86_64၊ အတု Piper အသံပြောဆိုမှု၊ စကားလုံးတိုင်း မှန်ကန်သည် |
| အမှန်တကယ် ဒေါင်းလုဒ်များနှင့် နှိုင်းယှဉ်ထားသော မော်ဒယ် manifest checksum များ | integration |
| ဒေါင်းလုဒ် ပြန်လည်ဆက်လက်ခြင်း (Range)၊ short-read ထပ်ကြိုးစားခြင်း၊ checksum ငြင်းပယ်ခြင်း၊ atomic install | unit (ဒေသခံ HTTP server) |
| အသံ mono/resample/ring buffer/တိတ်ဆိတ်မှု၊ စာသား အဘိဓာန်/ခြားနားမှု/RTL၊ သိုလှောင်မှု roundtrip | unit (core စမ်းသပ်မှု 8 ခု) |
| TinyASR upstream စမ်းသပ်မှု အစုံ | unit (စမ်းသပ်မှု 32 ခု) |
| CLI အစအဆုံး။ install → doctor → fa/en auto စာသားပြောင်းခြင်း | integration၊ Linux |
| Desktop frontend build (tsc + vite) | compiled |
| Desktop Rust shell `cargo check` + release binary (21 MB) | compiled၊ Linux |
| JNI feature ပါသော FFI crate | compiled၊ Linux |
| Workflow YAML တရားဝင်မှု | parsed |

## တိုင်းတာထားသော စွမ်းဆောင်ရည် (ဤစက်။ Linux x86_64 VM၊ 4 vCPU)

- fa 8.19 s။ file pass 318 ms (RTF 0.039)၊ CLI အစအဆုံး 0.78–1.17 s wall ဖြစ်ပြီး process စတင်ခြင်း + မော်ဒယ် load လုပ်ခြင်း ပါဝင်သည်၊ အမြင့်ဆုံး RSS 96 MB ဖြစ်သည်။
- en 6.80 s။ file pass 383 ms (RTF 0.056)၊ CLI 0.63–0.67 s၊ RSS ~91 MB ဖြစ်သည်။
- Streaming burst RTF 0.30–0.39 ဖြစ်ပြီး clip တစ်ခုလျှင် partial 20–23 ခု ရှိသည်။
- LID ~105–114 ms၊ ဘာသာစကား နှစ်မျိုးစလုံးတွင် p ≈ 0.95 ဖြစ်သည်။
- မော်ဒယ်အထုပ် ဒေါင်းလုဒ် 36.6 MB၊ install လုပ်ပြီး 41 MB၊ load လုပ်ခြင်း 0.3–0.9 s ဖြစ်သည်။
- `benchmarks/run.sh` ဖြင့် ထပ်မံ လုပ်ဆောင်ပါ။

သတိပြုချက်။ သန့်ရှင်းသော အတု TTS အသံပြောဆိုမှု ဖြစ်သည်။ အမှန်တကယ် မိုက်ခရိုဖုန်း တိကျမှု၊ ဆူညံသော ပတ်ဝန်းကျင်များ၊ ရှည်လျားသော အသံဖမ်းမှုများနှင့် ဖုန်း အပူချိန်များကို မတိုင်းတာရသေးပါ။

## အတည်မပြုရသေး / မပြည့်စုံသေး

- **GitHub push။** Repository `4rsh14/avatype` ရှိသော်လည်း Muse GitHub connector တွင် လက်ရှိတွင် ဖတ်ရန်သာ အသုံးပြုခွင့် ရှိသည် (ရေးသားရာတွင် 403)၊ မည်သည့်အရာကိုမျှ push မလုပ်ရသေးသောကြောင့် CI သည် ဘယ်တော့မှ မ run ရသေးပါ။ ပထမဆုံး push သည် Windows/macOS/Android/iOS အတွက် အမှန်တကယ် compile gate ဖြစ်လိမ့်မည်။
- **Android။** ဒေသခံအဖြစ် compile မလုပ်ရသေးပါ (ဖွံ့ဖြိုးရေး ပတ်ဝန်းကျင်တွင် SDK/NDK မရှိပါ)၊ Kotlin + Gradle + JNI ကို မှတ်တမ်းတင်ထားသော API များနှင့် ကိုက်ညီအောင် ရေးသားထားသည်။ Emulator နှင့် အမှန်တကယ် (Galaxy A52s) စမ်းသပ်ရန် ကျန်သေးသည်။
- **iOS။** ဒေသခံအဖြစ် compile မလုပ်ရသေးပါ (Xcode မရှိပါ)၊ လက်မှတ်မထိုးထားသော simulator build သည် CI တွင် ရှိသည်။ လက်မှတ်ထိုးထားသော IPA အတွက် လက်မှတ်ထိုးရန် လျှို့ဝှက်ချက်များ လိုအပ်သည်။
- **Desktop အမှန်တကယ် အသုံးပြုမှု။** မိုက်ခရိုဖုန်း ဖမ်းယူခြင်း၊ global shortcut နှင့် စာသားထည့်သွင်းခြင်းတို့အတွက် Arch/Wayland၊ Windows နှင့် macOS ပေါ်တွင် အမှန်တကယ် စမ်းသပ်ရန် လိုအပ်သည်။ Overlay window နှင့် app အလိုက် settings များကို မတည်ဆောက်ရသေးပါ၊ settings UI သည် အနည်းဆုံးအဆင့် ဖြစ်သည် (ဘာသာစကား + history)။
- **အမှန်တကယ် HTTPS မှတစ်ဆင့် မော်ဒယ် ဒေါင်းလုဒ်** ကို ဖွံ့ဖြိုးရေး sandbox မှ မလုပ်ဆောင်ခဲ့ပါ (egress proxy က HTTP client ကို ငြင်းပယ်သည်)၊ တူညီသော ကုဒ်လမ်းကြောင်းကို ဒေသခံ server ပြန်လည်ဆက်လက်ခြင်း စမ်းသပ်မှုများနှင့် seeded-file install များက လွှမ်းခြုံထားသည်။
- **HF revision pin လုပ်ခြင်း။** Manifest က checksum များနှင့် `main` revision ကို pin လုပ်ထားသည်၊ ပထမဆုံး ထုတ်ဝေမှုမတိုင်မီ commit SHA တစ်ခုသို့ pin လုပ်ပါ။
- Branding သည် ထုတ်လုပ်ထားသော placeholder icon ဖြစ်သည်၊ screenshot များ မရှိသေးပါ။
- Store ထုတ်ဝေမှု မရှိပါ (Play/App Store) — ဒီဇိုင်းအရဖြစ်ပြီး အတိအလင်း ခွင့်ပြုချက်နှင့် အထောက်အထားများ လိုအပ်သည်။

## လိုင်စင် တာဝန်များ

- ထုတ်ကုန်တစ်ခုလုံး GPL-3.0-or-later ဖြစ်သည် (TinyASR ကုဒ် + မော်ဒယ်များက ၎င်းကို လိုအပ်သည်)။
- Vendored လုပ်ထားသော TinyASR source သည် packaging field များမှလွဲ၍ မပြင်ဆင်ထားပါ၊ `crates/tinyasr/VENDORED.md` က pin လုပ်ထားသော commit ကို မှတ်တမ်းတင်ထားသည်။ Crates.io `tinyasr` 0.1.0 သည် API v9 ဖြစ်သောကြောင့် API v10 ကို vendoring လုပ်ထားသည်။
- NOTICE တွင် Silero VAD (MIT) နှင့် YODAS v3 (CC BY 3.0) ဂုဏ်ပြုဖော်ပြချက် ပါဝင်သည်။ မှီခိုမှု လိုင်စင်များကို လုံခြုံရေး workflow တွင် စစ်ဆေးသည်၊ ထုတ်ဝေမှုအလိုက် `cargo license` output ကို ပြန်လည်သုံးသပ်သင့်သည်။

---

> ဤဘာသာပြန်ချက်သည် ကနဦး/စက်ဘာသာပြန်ဖြစ်ပြီး တိုးတက်အောင် ပြင်ဆင်ပေးမှုများကို ကြိုဆိုပါသည်။

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
