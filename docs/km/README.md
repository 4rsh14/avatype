# AvaType — ខ្មែរ

AvaType គឺជា**ការវាយអក្សរដោយសំឡេងឥតគិតថ្លៃ ប្រភពបើកចំហ និងក្រៅបណ្តាញ**សម្រាប់ Linux, Windows, macOS, Android និង iOS។ វាប្រើម៉ូដែល TinyASR INT4 របស់ Telegram៖ ទាញយកតែម្តងប្រហែល 36 MB បន្ទាប់មកអ្វីៗដំណើរការដោយគ្មានអ៊ីនធឺណិត។ គ្មានគណនី គ្មានពពក គ្មានការតាមដាន — សំឡេងរបស់អ្នកមិនដែលចាកចេញពីឧបករណ៍របស់អ្នកឡើយ។

## ស្ថានភាព

ការអភិវឌ្ឍដំបូង (0.1.0 មិនទាន់ចេញផ្សាយ)។ សូមមើល README ជាភាសាអង់គ្លេសសម្រាប់ស្ថានភាពពេញលេញ។

## សាងសង់ពីកូដប្រភព

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## អាជ្ញាប័ណ្ណ

AvaType ត្រូវបានចែកចាយក្រោម GNU General Public License v3.0 ឬថ្មីជាងនេះ (GPL-3.0-or-later) ដូច TinyASR និងម៉ូដែលរបស់វាដែរ។

## តំណភ្ជាប់

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_ការបកប្រែនេះជាការបកប្រែដោយម៉ាស៊ីន និងជាបឋម; ការរួមចំណែកដើម្បីកែលម្អវាត្រូវបានស្វាគមន៍។_
