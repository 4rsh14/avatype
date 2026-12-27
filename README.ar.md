# AvaType — العربية

AvaType هو تطبيق **كتابة صوتية مجاني ومفتوح المصدر يعمل دون اتصال** على Linux وWindows وmacOS وAndroid وiOS. يستخدم نماذج TinyASR INT4 من Telegram: تنزيل لمرة واحدة بحوالي 36 ميغابايت، وبعد ذلك يعمل كل شيء دون إنترنت. لا حساب، لا سحابة، لا تتبّع — صوتك لا يغادر جهازك أبدًا.

## الحالة

تطوير مبكر (0.1.0، لم يُصدر بعد). راجع ملف README بالإنجليزية لمعرفة الحالة الكاملة لكل منصة.

## البناء من المصدر

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## الترخيص

يُوزَّع AvaType بموجب رخصة GNU العامة الإصدار 3.0 أو أحدث (GPL-3.0-or-later)، وهي نفس رخصة TinyASR ونماذجه.

## روابط

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_هذه الترجمة آلية وأولية؛ مساهماتكم لتحسينها مرحّب بها جدًا._
