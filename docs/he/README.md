# AvaType — עברית

AvaType היא **הקלדה קולית חינמית, בקוד פתוח וללא חיבור לאינטרנט** עבור Linux, Windows, macOS, Android ו-iOS. היא משתמשת במודלי TinyASR INT4 של Telegram: הורדה חד־פעמית של כ־36 MB, ולאחר מכן הכול עובד בלי אינטרנט. בלי חשבון, בלי ענן, בלי מעקב — הקול שלך אף פעם לא עוזב את המכשיר.

## מצב

פיתוח מוקדם (0.1.0, טרם שוחרר). למצב המלא ראו את ה-README באנגלית.

## בנייה מקוד מקור

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## רישיון

AvaType מופצת תחת GNU General Public License v3.0 או מאוחר יותר (GPL-3.0-or-later), אותו רישיון כמו TinyASR והמודלים שלו.

## קישורים

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_תרגום זה הוא תרגום מכונה וראשוני; תרומות לשיפורו יתקבלו בברכה._
