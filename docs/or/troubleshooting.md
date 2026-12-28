# ସମସ୍ୟା ସମାଧାନ

**Model download fail ହୁଏ**
Connection check କରନ୍ତୁ ଏବଂ retry କରନ୍ତୁ — downloads ଯେଉଁଠାରେ ଅଟକିଥିଲା ସେଠାରୁ resume ହୁଏ ଏବଂ checksum-verified। Proxy ପଛରେ, `HTTPS_PROXY` set କରନ୍ତୁ। Offline alternative: `.gz` files `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` ରୁ ଅନ୍ୟ machine କୁ copy କରନ୍ତୁ ଏବଂ locally install କରନ୍ତୁ; `models/manifest.json` ରେ checksums match ହେବା ଦରକାର।

**`avatype doctor` MISSING କହେ**
`avatype download-model` run କରନ୍ତୁ। ଏହା print କରୁଥିବା model directory ହେଉଛି ଯେଉଁଠାରେ files ରହିବା ଦରକାର (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`)।

**Linux ରେ Hotkey କିଛି କରେ ନାହିଁ**
ଆପଣ ସମ୍ଭବତଃ Wayland ରେ ଅଛନ୍ତି। ଏକ compositor shortcut କୁ `avatype-desktop --toggle` ସହ ବାନ୍ଧନ୍ତୁ। X11 ରେ, check କରନ୍ତୁ ଅନ୍ୟ କିଛି Alt+Space own କରେ ନାହିଁ।

**Text insert ହୁଏ ନାହିଁ**
କିଛି apps/compositors synthetic input block କରନ୍ତି। AvaType clipboard + paste କୁ fallback କରେ; ଯଦି ତାହା ବି blocked, app window କିମ୍ବା history ରୁ copy କରନ୍ତୁ। macOS ରେ, Accessibility permission grant କରନ୍ତୁ।

**Auto mode ରେ ଭୁଲ୍ ଭାଷା**
ବହୁତ short clips identify କରିବା କଷ୍ଟ। ଏକ full sentence କୁହନ୍ତୁ, କିମ୍ବା فارسی / English explicitly pick କରନ୍ତୁ।

**Android keyboard appear ହୁଏ ନାହିଁ**
Settings → Languages & input → On-screen keyboard ରେ AvaType enable କରନ୍ତୁ, ତା'ପରେ globe key ସହ keyboards switch କରନ୍ତୁ। Model download ହେବା ପାଇଁ ପ୍ରଥମେ AvaType app ଥରେ open କରନ୍ତୁ।

**iOS keyboard record କରିପାରେ ନାହିଁ**
ଠିକ୍ — Apple keyboard extensions କୁ microphone use କରିବାକୁ allow କରେ ନାହିଁ। AvaType app ରେ record କରନ୍ତୁ, ତା'ପରେ keyboard ରୁ insert କରନ୍ତୁ। Handoff work କରିବା ପାଇଁ "Allow Full Access" enable କରନ୍ତୁ।

_ଏହି ଅନୁବାଦ ପ୍ରାରମ୍ଭିକ/ଯନ୍ତ୍ର-ଅନୁବାଦ; ଏହାକୁ ଉନ୍ନତ କରିବା ପାଇଁ ଅବଦାନ ସ୍ୱାଗତ।_
