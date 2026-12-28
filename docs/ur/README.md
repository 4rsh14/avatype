# AvaType — اردو

AvaType لینکس، ونڈوز، میک او ایس، اینڈرائیڈ اور آئی او ایس کے لیے مفت، اوپن سورس، **آف لائن وائس ٹائپنگ** ہے۔ یہ ٹیلیگرام کے TinyASR INT4 ماڈلز استعمال کرتا ہے: تقریباً 36 MB کی ایک بار کی ڈاؤن لوڈ، اس کے بعد سب کچھ انٹرنیٹ کے بغیر کام کرتا ہے۔ کوئی اکاؤنٹ نہیں، کوئی کلاؤڈ نہیں، کوئی ٹریکنگ نہیں — آپ کی آواز کبھی آپ کے آلے سے باہر نہیں جاتی۔

## حیثیت

ابتدائی ترقی (0.1.0، ابھی جاری نہیں ہوا)۔ مکمل حیثیت کے لیے انگریزی README دیکھیں۔

## سورس سے بنائیں

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## لائسنس

AvaType کو GNU General Public License v3.0 یا بعد کے ورژن (GPL-3.0-or-later) کے تحت تقسیم کیا جاتا ہے، TinyASR اور اس کے ماڈلز کی طرح۔

## لنکس

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_یہ ترجمہ مشینی اور ابتدائی ہے؛ اسے بہتر بنانے میں تعاون کا خیرمقدم ہے۔_
