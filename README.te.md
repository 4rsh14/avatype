# AvaType — తెలుగు

AvaType అనేది Linux, Windows, macOS, Android మరియు iOS కోసం ఉచిత, ఓపెన్-సోర్స్, **ఆఫ్‌లైన్-మొదటి వాయిస్ టైపింగ్**. ఇది Telegram యొక్క TinyASR INT4 మోడళ్లను ఉపయోగిస్తుంది: సుమారు 36 MB ఒకసారి డౌన్‌లోడ్, ఆ తర్వాత అన్నీ ఇంటర్నెట్ లేకుండా పనిచేస్తాయి. ఖాతా లేదు, క్లౌడ్ లేదు, ట్రాకింగ్ లేదు — మీ వాయిస్ ఎప్పుడూ మీ పరికరాన్ని వదలదు.

## స్థితి

ప్రారంభ అభివృద్ధి (0.1.0, ఇంకా విడుదల కాలేదు). పూర్తి స్థితి కోసం ఆంగ్ల README చూడండి.

## సోర్స్ నుండి నిర్మించండి

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## లైసెన్స్

AvaType GNU General Public License v3.0 లేదా తర్వాతి (GPL-3.0-or-later) కింద పంపిణీ చేయబడుతుంది, TinyASR మరియు దాని మోడళ్ల వలెనే.

## లింకులు

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_ఈ అనువాదం యంత్ర-అనువాదం మరియు ప్రాథమికమైనది; దీనిని మెరుగుపరచడానికి సహకారాలు స్వాగతం._
