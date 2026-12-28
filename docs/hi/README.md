# AvaType — हिन्दी

AvaType Linux, Windows, macOS, Android और iOS के लिए मुफ़्त, ओपन-सोर्स, **ऑफ़लाइन-प्रथम वॉइस टाइपिंग** है। यह Telegram के TinyASR INT4 मॉडल का उपयोग करता है: लगभग 36 MB का एक बार का डाउनलोड, उसके बाद सब कुछ बिना इंटरनेट के काम करता है। कोई खाता नहीं, कोई क्लाउड नहीं, कोई ट्रैकिंग नहीं — आपकी आवाज़ कभी आपके डिवाइस से बाहर नहीं जाती।

## स्थिति

प्रारंभिक विकास (0.1.0, अभी जारी नहीं)। पूर्ण स्थिति के लिए अंग्रेज़ी README देखें।

## सोर्स से बिल्ड करें

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## लाइसेंस

AvaType GNU General Public License v3.0 या बाद के संस्करण (GPL-3.0-or-later) के तहत वितरित किया जाता है, TinyASR और उसके मॉडल जैसा ही लाइसेंस।

## लिंक

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_यह अनुवाद मशीन-अनूदित और प्रारंभिक है; इसे बेहतर बनाने के योगदान का स्वागत है।_
