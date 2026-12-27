# AvaType — മലയാളം

AvaType എന്നത് Linux, Windows, macOS, Android, iOS എന്നിവയ്ക്കുള്ള സൗജന്യ, ഓപ്പൺ സോഴ്‌സ്, **ഓഫ്‌ലൈൻ-ആദ്യം വോയ്‌സ് ടൈപ്പിംഗ്** ആണ്. ഇത് Telegram-ന്റെ TinyASR INT4 മോഡലുകൾ ഉപയോഗിക്കുന്നു: ഏകദേശം 36 MB ഒറ്റത്തവണ ഡൗൺലോഡ്, അതിനുശേഷം എല്ലാം ഇന്റർനെറ്റ് ഇല്ലാതെ പ്രവർത്തിക്കുന്നു. അക്കൗണ്ട് ഇല്ല, ക്ലൗഡ് ഇല്ല, ട്രാക്കിംഗ് ഇല്ല — നിങ്ങളുടെ ശബ്ദം ഒരിക്കലും നിങ്ങളുടെ ഉപകരണം വിട്ടുപോകുന്നില്ല.

## നില

ആദ്യകാല വികസനം (0.1.0, ഇതുവരെ പുറത്തിറങ്ങിയിട്ടില്ല). പൂർണ്ണ നിലയ്ക്ക് ഇംഗ്ലീഷ് README കാണുക.

## സോഴ്‌സിൽ നിന്ന് നിർമ്മിക്കുക

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## ലൈസൻസ്

AvaType GNU General Public License v3.0 അല്ലെങ്കിൽ പിന്നീടുള്ള (GPL-3.0-or-later) പ്രകാരം വിതരണം ചെയ്യുന്നു, TinyASR-ഉം അതിന്റെ മോഡലുകളും പോലെ തന്നെ.

## ലിങ്കുകൾ

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_ഈ വിവർത്തനം യന്ത്രവിവർത്തനവും പ്രാഥമികവുമാണ്; ഇത് മെച്ചപ്പെടുത്താനുള്ള സംഭാവനകൾ സ്വാഗതം ചെയ്യുന്നു._
