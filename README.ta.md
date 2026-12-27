# AvaType — தமிழ்

AvaType என்பது Linux, Windows, macOS, Android மற்றும் iOS க்கான இலவச, திறந்த மூல, **ஆஃப்லைன்-முதல் குரல் தட்டச்சு** ஆகும். இது Telegram இன் TinyASR INT4 மாதிரிகளைப் பயன்படுத்துகிறது: சுமார் 36 MB ஒருமுறை பதிவிறக்கம், அதன் பிறகு எல்லாம் இணையம் இல்லாமல் வேலை செய்கிறது. கணக்கு இல்லை, கிளவுட் இல்லை, கண்காணிப்பு இல்லை — உங்கள் குரல் ஒருபோதும் உங்கள் சாதனத்தை விட்டு வெளியேறாது.

## நிலை

ஆரம்ப வளர்ச்சி (0.1.0, இன்னும் வெளியிடப்படவில்லை). முழு நிலைக்கு ஆங்கில README ஐப் பார்க்கவும்.

## மூலத்திலிருந்து உருவாக்கவும்

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## உரிமம்

AvaType GNU General Public License v3.0 அல்லது அதற்குப் பிந்தைய (GPL-3.0-or-later) கீழ் விநியோகிக்கப்படுகிறது, TinyASR மற்றும் அதன் மாதிரிகளைப் போலவே.

## இணைப்புகள்

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_இந்த மொழிபெயர்ப்பு இயந்திர மொழிபெயர்ப்பு மற்றும் ஆரம்ப நிலையில் உள்ளது; அதை மேம்படுத்த பங்களிப்புகள் வரவேற்கப்படுகின்றன._
