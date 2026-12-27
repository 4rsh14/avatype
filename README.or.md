# AvaType — ଓଡ଼ିଆ

AvaType ହେଉଛି Linux, Windows, macOS, Android ଏବଂ iOS ପାଇଁ ମାଗଣା, ମୁକ୍ତ-ଉତ୍ସ, **ଅଫଲାଇନ୍-ପ୍ରଥମ ଭଏସ୍ ଟାଇପିଂ**। ଏହା Telegram ର TinyASR INT4 ମଡେଲ ବ୍ୟବହାର କରେ: ପ୍ରାୟ 36 MB ର ଥରେ ଡାଉନଲୋଡ୍, ତା'ପରେ ସବୁକିଛି ଇଣ୍ଟରନେଟ୍ ବିନା କାମ କରେ। କୌଣସି ଆକାଉଣ୍ଟ ନାହିଁ, କ୍ଲାଉଡ୍ ନାହିଁ, ଟ୍ରାକିଂ ନାହିଁ — ଆପଣଙ୍କ କଣ୍ଠସ୍ୱର କେବେ ବି ଆପଣଙ୍କ ଡିଭାଇସ୍ ଛାଡ଼େ ନାହିଁ।

## ଅବସ୍ଥା

ପ୍ରାରମ୍ଭିକ ବିକାଶ (0.1.0, ଏପର୍ଯ୍ୟନ୍ତ ମୁକ୍ତ ହୋଇନାହିଁ)। ସମ୍ପୂର୍ଣ୍ଣ ଅବସ୍ଥା ପାଇଁ ଇଂରାଜୀ README ଦେଖନ୍ତୁ।

## ଉତ୍ସରୁ ନିର୍ମାଣ

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## ଲାଇସେନ୍ସ

AvaType GNU General Public License v3.0 କିମ୍ବା ପରବର୍ତ୍ତୀ (GPL-3.0-or-later) ଅଧୀନରେ ବଣ୍ଟନ କରାଯାଏ, TinyASR ଏବଂ ଏହାର ମଡେଲ ପରି ସମାନ।

## ଲିଙ୍କ୍

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_ଏହି ଅନୁବାଦ ଯନ୍ତ୍ର-ଅନୁବାଦିତ ଏବଂ ପ୍ରାରମ୍ଭିକ; ଏହାକୁ ଉନ୍ନତ କରିବାକୁ ଅବଦାନ ସ୍ୱାଗତ।_
