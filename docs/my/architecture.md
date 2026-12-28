# ဗိသုကာ (ဆုံးဖြတ်ချက် မှတ်တမ်း၊ 2026-12-28)

## ဆုံးဖြတ်ချက်

- **မျှဝေထားသော Rust core** (`crates/`)။ TinyASR အပေါ်ရှိ ASR abstraction၊ မော်ဒယ်မန်နေဂျာ၊ အသံ pipeline (resample/mono/ring buffer)၊ VAD/ပြောဆိုမှု ပြီးဆုံးမှု၊ စာသား နောက်ဆက်တွဲ လုပ်ဆောင်ခြင်း (အဘိဓာန်၊ fa/en သတ်ပုံအမှတ်အသား ခြားနားမှု)၊ သိုလှောင်မှု (settings/history၊ ဒေသခံသာဖြစ်သည်)၊ ပလက်ဖောင်း trait များ ပါဝင်သည်။
- **Desktop + mobile shell။ Tauri 2** နှင့် React + TypeScript UI တစ်ခုတည်း (fa/en၊ RTL) ဖြစ်သည်။ Tauri က သေးငယ်သော installer များ (စနစ် WebView)၊ desktop တွင် tray၊ global-shortcut၊ autostart နှင့် clipboard plugin များ၊ တူညီသော codebase မှ Android/iOS target များ ပေးသည်။
- **Tauri မရောက်နိုင်သည့်နေရာများတွင် Native bridge များ**။
  - Android။ Kotlin `InputMethodService` ကီးဘုတ် + foreground service ဖြစ်ပြီး JNI/UniFFI ပုံစံ binding များမှတစ်ဆင့် Rust core ကို ခေါ်ဆိုသည်။
  - iOS။ Swift containing app က အသံဖမ်းသည် (မိုက်ခရိုဖုန်း)၊ keyboard extension က App Group မှတစ်ဆင့် မျှဝေထားသော စာသားကိုသာ ထည့်သွင်းသည်။ Keyboard extension များတွင် မိုက်ခရိုဖုန်း အသုံးပြုခွင့် မရှိခြင်းကို မှတ်တမ်းတင်ထားသည့်အတိုင်း ကျော်လွှားရန် ကြိုးစားခြင်း မရှိပါ။
  - Linux Wayland။ Global shortcut များကို အက်ပ်များက မှတ်ပုံတင်နိုင်မည် မဟုတ်ပါ၊ အက်ပ်က CLI remote control (`--toggle`, `--cancel`၊ Handy ပုံစံ) ကို ထုတ်ဖော်ပေးသောကြောင့် အသုံးပြုသူများက compositor shortcut (Hyprland/KDE/GNOME) ကို ၎င်းနှင့် ချိတ်ဆက်နိုင်သည်။ X11 က global-shortcut plugin ကို အသုံးပြုသည်။ စာသားထည့်သွင်းခြင်း။ ခွင့်ပြုသည့်နေရာတွင် clipboard + synthetic paste၊ clipboard သာရှိသော fallback ဖြစ်ပြီး session အလိုက် အမြဲတမ်း မှတ်တမ်းတင်ထားသည်။
- **မော်ဒယ်မန်နေဂျာ**။ Version ပါသော manifest (`models/manifest.json`) တွင် pin လုပ်ထားသော Hugging Face revision၊ အထုပ်အလိုက် အရွယ်အစားနှင့် SHA-256၊ ပြန်လည်ဆက်လက် ဒေါင်းလုဒ်လုပ်နိုင်ခြင်း၊ atomic install (download → verify → rename)၊ cancellation၊ လက်ဖြင့်/အော့ဖ်လိုင်း install ပါဝင်သည်။ ပုံမှန်အထုပ်။ `en-fa` ဖြစ်သည်။ `.tzf.gz` runtime အထုပ်များသာ ဖြစ်ပြီး float32 checkpoint များ ဘယ်တော့မှ မဟုတ်ပါ။
- **လိုင်စင်**။ ထုတ်ကုန်တစ်ခုလုံးအတွက် GPL-3.0-or-later (TinyASR ကုဒ်+မော်ဒယ်များ) ဖြစ်သည်။ NOTICE တွင် TinyASR၊ Silero VAD (MIT) နှင့် YODAS v3 (CC BY 3.0) ဂုဏ်ပြုဖော်ပြချက် ပါဝင်သည်။

## အခြားရွေးချယ်စရာများကို အဘယ်ကြောင့် မရွေးသနည်း

- Electron (OpenWhispr)။ အရွယ်အစားသည် ပေါ့ပါးရေး ရည်မှန်းချက်နှင့် ဆန့်ကျင်သည်။
- ပလက်ဖောင်းအလိုက် သီးခြား native အက်ပ်များ။ Codebase ငါးခု ဖြစ်ပြီး မျှဝေထားသော core မရှိပါ။
- Whisper.cpp။ မော်ဒယ်အရွယ်အစားများ (≥148 MB) နှင့် သီးသန့် 34 MiB fa အထုပ်ထက် ပါရှန်းအတွက် ပိုအားနည်းသော အခြေအနေ ဖြစ်သည်၊ ASR abstraction နောက်ကွယ်တွင် ဖြစ်နိုင်ချေအဖြစ် ထားရှိသည်။

## ပလက်ဖောင်း ရိုးသားမှု စည်းမျဉ်းများ

- "ပံ့ပိုးထားသည်" ဆိုသည်မှာ အမှန်တကယ် entry point + စမ်းသပ်ထားသော integration ဖြစ်ပြီး compiled / unit-tested / integration-tested / emulator / physical device ဟု အညွှန်းတပ်ထားခြင်း ဖြစ်သည်။
- iOS IPA ကို လက်မှတ်ထိုးရန် အထောက်အထားများ ရှိမှသာ ထုတ်သည်၊ မရှိပါက simulator/လက်မှတ်မထိုးထားသော archive ဖြစ်ပြီး ထိုသို့ပင် အညွှန်းတပ်ထားသည်။
- Wayland ထည့်သွင်းမှုနှင့် hotkey ကန့်သတ်ချက်များကို မှတ်တမ်းတင်ထားပြီး ဖုံးကွယ်မထားပါ။

## Build အစီအစဉ်

1. TinyASR ကို အတည်ပြုပါ။ Linux x86_64 ပေါ်တွင် build လုပ်ပါ၊ fa+en နမူနာများကို စာသားပြောင်းပါ၊ RAM/latency/RTF ကို တိုင်းတာပါ။
2. Rust core + မော်ဒယ်မန်နေဂျာ + CLI အသံဖြင့် ပြောဆိုရေးသားမှု သက်သေ ဖြစ်သည်။
3. Tauri desktop (Linux ဦးစွာ။ Arch သည် ထိန်းသိမ်းသူ၏ စနစ်ဖြစ်သည်)။
4. Android အက်ပ် + IME ဖြစ်သည်။
5. iOS အက်ပ် + keyboard extension ဖြစ်သည်။
6. CI matrix၊ packaging၊ ထုတ်ဝေမှု အလိုအလျောက်စနစ်၊ fa/en စာရွက်စာတမ်းများ အစအဆုံး ပါဝင်သည်။

---

> ဤဘာသာပြန်ချက်သည် ကနဦး/စက်ဘာသာပြန်ဖြစ်ပြီး တိုးတက်အောင် ပြင်ဆင်ပေးမှုများကို ကြိုဆိုပါသည်။
