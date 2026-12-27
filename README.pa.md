# AvaType — ਪੰਜਾਬੀ

AvaType Linux, Windows, macOS, Android ਅਤੇ iOS ਲਈ ਮੁਫ਼ਤ, ਓਪਨ-ਸੋਰਸ, **ਆਫ਼ਲਾਈਨ-ਪਹਿਲੀ ਵੌਇਸ ਟਾਈਪਿੰਗ** ਹੈ। ਇਹ Telegram ਦੇ TinyASR INT4 ਮਾਡਲ ਵਰਤਦਾ ਹੈ: ਲਗਭਗ 36 MB ਦਾ ਇੱਕ ਵਾਰ ਦਾ ਡਾਊਨਲੋਡ, ਉਸ ਤੋਂ ਬਾਅਦ ਸਭ ਕੁਝ ਇੰਟਰਨੈੱਟ ਤੋਂ ਬਿਨਾਂ ਕੰਮ ਕਰਦਾ ਹੈ। ਕੋਈ ਖਾਤਾ ਨਹੀਂ, ਕੋਈ ਕਲਾਊਡ ਨਹੀਂ, ਕੋਈ ਟ੍ਰੈਕਿੰਗ ਨਹੀਂ — ਤੁਹਾਡੀ ਆਵਾਜ਼ ਕਦੇ ਵੀ ਤੁਹਾਡੇ ਡਿਵਾਈਸ ਤੋਂ ਬਾਹਰ ਨਹੀਂ ਜਾਂਦੀ।

## ਸਥਿਤੀ

ਮੁੱਢਲਾ ਵਿਕਾਸ (0.1.0, ਅਜੇ ਜਾਰੀ ਨਹੀਂ)। ਪੂਰੀ ਸਥਿਤੀ ਲਈ ਅੰਗਰੇਜ਼ੀ README ਦੇਖੋ।

## ਸੋਰਸ ਤੋਂ ਬਿਲਡ ਕਰੋ

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## ਲਾਇਸੈਂਸ

AvaType GNU General Public License v3.0 ਜਾਂ ਬਾਅਦ ਵਾਲੇ (GPL-3.0-or-later) ਅਧੀਨ ਵੰਡਿਆ ਜਾਂਦਾ ਹੈ, TinyASR ਅਤੇ ਇਸ ਦੇ ਮਾਡਲਾਂ ਵਾਂਗ ਹੀ।

## ਲਿੰਕ

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_ਇਹ ਅਨੁਵਾਦ ਮਸ਼ੀਨ-ਅਨੁਵਾਦਿਤ ਅਤੇ ਮੁੱਢਲਾ ਹੈ; ਇਸ ਨੂੰ ਬਿਹਤਰ ਬਣਾਉਣ ਲਈ ਯੋਗਦਾਨ ਦਾ ਸਵਾਗਤ ਹੈ।_
