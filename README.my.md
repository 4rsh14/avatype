# AvaType — မြန်မာ

AvaType သည် Linux, Windows, macOS, Android နှင့် iOS အတွက် အခမဲ့၊ ပွင့်လင်းအရင်းအမြစ်၊ **အော့ဖ်လိုင်းဦးစားပေး အသံဖြင့်စာရိုက်ခြင်း** ဖြစ်သည်။ ၎င်းသည် Telegram ၏ TinyASR INT4 မော်ဒယ်များကို အသုံးပြုသည်- တစ်ကြိမ်တည်း 36 MB ခန့် ဒေါင်းလုဒ်လုပ်ရုံဖြင့် နောက်ပိုင်းတွင် အင်တာနက်မလိုဘဲ အားလုံး အလုပ်လုပ်သည်။ အကောင့်မလို၊ cloud မလို၊ ခြေရာခံခြင်းမရှိ — သင့်အသံသည် သင့်စက်ပစ္စည်းမှ မည်သည့်အခါမျှ မထွက်ခွာပါ။

## အခြေအနေ

အစောပိုင်းဖွံ့ဖြိုးမှု (0.1.0၊ မထုတ်ဝေရသေးပါ)။ အပြည့်အစုံအတွက် အင်္ဂလိပ် README ကို ကြည့်ပါ။

## အရင်းအမြစ်မှ တည်ဆောက်ရန်

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## လိုင်စင်

AvaType ကို GNU General Public License v3.0 သို့မဟုတ် နောက်ပိုင်း (GPL-3.0-or-later) အောက်တွင် ဖြန့်ဝေထားပြီး TinyASR နှင့် ၎င်း၏မော်ဒယ်များနှင့် တူညီသည်။

## လင့်ခ်များ

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_ဤဘာသာပြန်ချက်သည် စက်ဘာသာပြန်ဖြစ်ပြီး ကနဦးအဆင့်ဖြစ်သည်။ တိုးတက်စေရန် ပံ့ပိုးမှုများကို ကြိုဆိုပါသည်။_
