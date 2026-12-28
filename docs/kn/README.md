# AvaType — ಕನ್ನಡ

AvaType ಎಂಬುದು Linux, Windows, macOS, Android ಮತ್ತು iOS ಗಾಗಿ ಉಚಿತ, ಮುಕ್ತ-ಮೂಲ, **ಆಫ್‌ಲೈನ್-ಮೊದಲು ಧ್ವನಿ ಟೈಪಿಂಗ್** ಆಗಿದೆ. ಇದು Telegram ನ TinyASR INT4 ಮಾದರಿಗಳನ್ನು ಬಳಸುತ್ತದೆ: ಸುಮಾರು 36 MB ಒಂದೇ ಬಾರಿ ಡೌನ್‌ಲೋಡ್, ನಂತರ ಎಲ್ಲವೂ ಇಂಟರ್ನೆಟ್ ಇಲ್ಲದೆ ಕಾರ್ಯನಿರ್ವಹಿಸುತ್ತದೆ. ಖಾತೆ ಇಲ್ಲ, ಕ್ಲೌಡ್ ಇಲ್ಲ, ಟ್ರ್ಯಾಕಿಂಗ್ ಇಲ್ಲ — ನಿಮ್ಮ ಧ್ವನಿ ಎಂದಿಗೂ ನಿಮ್ಮ ಸಾಧನವನ್ನು ಬಿಡುವುದಿಲ್ಲ.

## ಸ್ಥಿತಿ

ಆರಂಭಿಕ ಅಭಿವೃದ್ಧಿ (0.1.0, ಇನ್ನೂ ಬಿಡುಗಡೆಯಾಗಿಲ್ಲ). ಸಂಪೂರ್ಣ ಸ್ಥಿತಿಗಾಗಿ ಇಂಗ್ಲಿಷ್ README ನೋಡಿ.

## ಮೂಲದಿಂದ ನಿರ್ಮಿಸಿ

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## ಪರವಾನಗಿ

AvaType ಅನ್ನು GNU General Public License v3.0 ಅಥವಾ ನಂತರದ (GPL-3.0-or-later) ಅಡಿಯಲ್ಲಿ ವಿತರಿಸಲಾಗುತ್ತದೆ, TinyASR ಮತ್ತು ಅದರ ಮಾದರಿಗಳಂತೆಯೇ.

## ಲಿಂಕ್‌ಗಳು

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_ಈ ಅನುವಾದವು ಯಂತ್ರ-ಅನುವಾದಿತ ಮತ್ತು ಪ್ರಾಥಮಿಕವಾಗಿದೆ; ಅದನ್ನು ಸುಧಾರಿಸಲು ಕೊಡುಗೆಗಳನ್ನು ಸ್ವಾಗತಿಸಲಾಗುತ್ತದೆ._
