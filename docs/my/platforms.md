# ပလက်ဖောင်း မှတ်ချက်များနှင့် ကန့်သတ်ချက်များ

စမ်းသပ်သက်သေကို အညွှန်းတပ်ထားသည်။ compiled / unit / integration / emulator / physical ဖြစ်သည်။ ပလက်ဖောင်းတစ်ခုကို ပြောဆိုထားသော အဆင့်တွင် သက်သေရှိမှသာ "ပံ့ပိုးထားသည်" ဟု ဆိုသည်။

## Linux (x86_64 စမ်းသပ်ပြီး၊ ARM64 ကို CI မှတစ်ဆင့်)

- Desktop အက်ပ်။ Tauri 2 + WebKitGTK ဖြစ်သည်။ Build မှီခိုမှုများ (Debian/Ubuntu)။ `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev` ဖြစ်သည်။ Arch။ `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool` ဖြစ်သည်။
- X11။ Global shortcut (Alt+Space) နှင့် synthetic စာရိုက်ခြင်း အလုပ်လုပ်သည်။
- Wayland (Hyprland/KDE/GNOME)။ Compositor များက global shortcut များနှင့် synthetic input ကို ထိန်းချုပ်သည်။ Compositor shortcut တစ်ခုကို `avatype-desktop --toggle` နှင့် ချိတ်ဆက်ပါ (single-instance က ၎င်းကို run နေသော အက်ပ်သို့ ပို့ပေးသည်)။ စာသားထည့်သွင်းမှုသည် clipboard + paste သို့ fallback ဖြစ်နိုင်သည်၊ compositor အချို့က ထိုအရာကိုပင် ကန့်သတ်ထားသည် — စာသားပြောင်းလဲမှုသည် လက်ဖြင့် ကူးယူနိုင်ရန် အက်ပ်နှင့် history တွင် မြင်နိုင်နေဆဲ ဖြစ်သည်။ ဤသည်မှာ ပလက်ဖောင်း ကန့်သတ်ချက်ဖြစ်ပြီး ကျော်လွှားမည့်အစား မှတ်တမ်းတင်ထားသည်။
- မော်ဒယ်များ။ `~/.local/share/avatype/models/` ဖြစ်သည်။

## Windows (x86_64 ကို CI မှတစ်ဆင့်၊ ARM64 စီစဉ်ထားသည်)

- Global shortcut၊ tray၊ clipboard fallback ပါသော synthetic စာရိုက်ခြင်း ပါဝင်သည်။
- မော်ဒယ်များ။ `%LOCALAPPDATA%\AvaType\models\` ဖြစ်သည်။
- CI မှ MSI + NSIS bundle များ ရရှိသည်၊ လက်မှတ်ထိုးခြင်း ပြင်ဆင်မထားမချင်း လက်မှတ်မထိုးထားပါ။

## macOS (Apple Silicon + Intel ကို CI မှတစ်ဆင့်)

- Global shortcut၊ menu-bar tray ပါဝင်သည်။ Synthetic စာရိုက်ခြင်းအတွက် Accessibility ခွင့်ပြုချက် လိုအပ်သည်၊ မရှိပါက clipboard fallback ကို အသုံးပြုသည်။
- ပထမဆုံး အသံဖြင့် ပြောဆိုရေးသားမှုတွင် မိုက်ခရိုဖုန်း ခွင့်ပြုချက် တောင်းဆိုသည်။
- မော်ဒယ်များ။ `~/Library/Application Support/AvaType/models/` ဖြစ်သည်။
- CI မှ DMG ရရှိသည်၊ လက်မှတ်ထိုးရန် လျှို့ဝှက်ချက်များ ပြင်ဆင်ထားမှသာ notarization လုပ်သည်။

## Android (ARM64 အဓိက၊ armv7 + x86_64 ပါဝင်သည်)

- Native Kotlin အက်ပ် + အမှန်တကယ် IME (`InputMethodService`) ကို Settings → Languages & input → On-screen keyboard တွင် ရွေးချယ်နိုင်သည်။
- မိုက်ခရိုဖုန်း ခွင့်ပြုချက် လိုအပ်သည်၊ မော်ဒယ်ကို အက်ပ်သီးသန့် သိုလှောင်မှုတွင် သိမ်းဆည်းထားသည်။
- CI မှ Debug APK၊ release APK နှင့် AAB ရရှိသည်။ Keystore လျှို့ဝှက်ချက်များ ရှိမှသာ Release လက်မှတ်ထိုးသည်၊ အတိအလင်း ခွင့်ပြုချက်မရှိဘဲ Play Store တွင် မထုတ်ဝေပါ။

## iOS / iPadOS (ARM64)

- Keyboard extension များတွင် **မိုက်ခရိုဖုန်း အသုံးပြုခွင့် မရှိပါ** (Apple စည်းမျဉ်း)။ AvaType က ဤအရာကို မကျော်လွှားပါ။ Containing app တွင် အသံဖမ်းပါ၊ စက်ပေါ်တွင် စာသားပြောင်းပါ၊ keyboard extension က မျှဝေထားသော App Group မှ စာသားကို ထည့်သွင်းသည်။ Copy/share fallback ပါဝင်သည်။
- App Group လွှဲပြောင်းမှုအတွက် ကီးဘုတ်တွင် "Allow Full Access" လိုအပ်သည်။
- CI တွင် လက်မှတ်မထိုးထားသော simulator build များ ရှိသည်၊ လက်မှတ်ထိုးရန် လျှို့ဝှက်ချက်များ ရှိမှသာ လက်မှတ်ထိုးထားသော IPA ရရှိသည်။ အတိအလင်း ခွင့်ပြုချက်မရှိဘဲ App Store တွင် မထုတ်ဝေပါ။

---

> ဤဘာသာပြန်ချက်သည် ကနဦး/စက်ဘာသာပြန်ဖြစ်ပြီး တိုးတက်အောင် ပြင်ဆင်ပေးမှုများကို ကြိုဆိုပါသည်။
