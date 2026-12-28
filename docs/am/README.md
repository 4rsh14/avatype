# AvaType — አማርኛ

AvaType ለ Linux፣ Windows፣ macOS፣ Android እና iOS ነፃ፣ ክፍት ምንጭ፣ **ከመስመር ውጭ የሚሠራ የድምጽ መጻፍ** መተግበሪያ ነው። የ Telegram TinyASR INT4 ሞዴሎችን ይጠቀማል፤ አንድ ጊዜ ወደ 36 MB ያህል ይወርዳል፣ ከዚያ በኋላ ሁሉም ነገር ያለ ኢንተርኔት ይሠራል። መለያ የለም፣ ደመና የለም፣ ክትትል የለም — ድምጽዎ ከመሣሪያዎ አይወጣም።

## ሁኔታ

የመጀመሪያ ልማት (0.1.0፣ ገና አልወጣም)። ለሙሉ ሁኔታ የእንግሊዝኛ README ይመልከቱ።

## ከምንጭ መገንባት

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## ፈቃድ

AvaType በ GNU General Public License v3.0 ወይም በኋላ (GPL-3.0-or-later) ይሰራጫል፣ እንደ TinyASR እና ሞዴሎቹ።

## አገናኞች

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_ይህ ትርጉም በማሽን የተተረጎመ እና ጊዜያዊ ነው፤ ለማሻሻል የሚደረግ አስተዋጽኦ እንኳን ደህና መጣ።_
