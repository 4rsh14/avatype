# ସ୍ଥାପତ୍ୟ (ନିଷ୍ପତ୍ତି ରେକର୍ଡ, 2026-12-28)

## ନିଷ୍ପତ୍ତି

- **ସାଝା Rust କୋର୍** (`crates/`): TinyASR ଉପରେ ASR abstraction, model manager, audio pipeline (resample/mono/ring buffer), VAD/end-of-utterance, text post-processing (dictionary, fa/en punctuation spacing), storage (settings/history, କେବଳ local), platform traits।
- **Desktop + mobile shell: Tauri 2** ଗୋଟିଏ React + TypeScript UI ସହିତ (fa/en, RTL)। Tauri ଛୋଟ installers (system WebView), tray, global-shortcut, autostart ଏବଂ clipboard plugins desktop ରେ ଦିଏ, ଏବଂ ସେହି codebase ରୁ Android/iOS targets।
- **Native bridges ଯେଉଁଠାରେ Tauri ଯାଇପାରେ ନାହିଁ**:
  - Android: Kotlin `InputMethodService` keyboard + foreground service, JNI/UniFFI-style bindings ମାଧ୍ୟମରେ Rust core କୁ ଡାକେ।
  - iOS: Swift containing app record କରେ (microphone), keyboard extension କେବଳ App Group ମାଧ୍ୟମରେ ସାଝା text ସନ୍ନିବେଶ କରେ। Keyboard extensions ରେ microphone access ନଥିବାର ଦସ୍ତାବିଜିତ ଅଭାବକୁ bypass କରିବାର କୌଣସି ଚେଷ୍ଟା ନାହିଁ।
  - Linux Wayland: apps global shortcuts register କରିପାରେ ନାହିଁ; app CLI remote control (`--toggle`, `--cancel`, Handy-style) ପ୍ରକାଶ କରେ ଯାହାଫଳରେ ବ୍ୟବହାରକାରୀ ଏକ compositor shortcut (Hyprland/KDE/GNOME) ଏହା ସହ ବାନ୍ଧନ୍ତି। X11 global-shortcut plugin ବ୍ୟବହାର କରେ। Text insertion: ଅନୁମତି ଥିଲେ clipboard + synthetic paste, clipboard-only fallback, ପ୍ରତି session ଅନୁଯାୟୀ ସବୁବେଳେ ଦସ୍ତାବିଜିତ।
- **Model manager**: versioned manifest (`models/manifest.json`) pinned Hugging Face revision, per-pack size ଏବଂ SHA-256, resumable download, atomic install (download → verify → rename), cancellation, manual/offline install ସହିତ। Default pack: `en-fa`। କେବଳ `.tzf.gz` runtime packs, କେବେ ବି float32 checkpoints ନୁହେଁ।
- **Licence**: ସମ୍ପୂର୍ଣ୍ଣ ଉତ୍ପାଦ ପାଇଁ GPL-3.0-or-later (TinyASR code+models)। NOTICE TinyASR, Silero VAD (MIT) ଏବଂ YODAS v3 (CC BY 3.0) attribution ବହନ କରେ।

## ବିକଳ୍ପଗୁଡ଼ିକ କାହିଁକି ନୁହେଁ

- Electron (OpenWhispr): footprint ହାଲୁକା ଲକ୍ଷ୍ୟକୁ ବିରୋଧ କରେ।
- ପ୍ରତି platform ପାଇଁ ଅଲଗା native apps: ପାଞ୍ଚଟି codebases, ସାଝା core ନାହିଁ।
- Whisper.cpp: model sizes (≥148 MB) ଏବଂ ଏକ dedicated 34 MiB fa pack ତୁଳନାରେ ଦୁର୍ବଳ Persian story; ASR abstraction ପଛରେ ସମ୍ଭବ ରଖାଯାଇଛି।

## ପ୍ଲାଟଫର୍ମ ସଚ୍ଚୋଟତା ନିୟମ

- "Supported" ଅର୍ଥ: ପ୍ରକୃତ entry point + tested integration, compiled / unit-tested / integration-tested / emulator / physical device ଭାବେ labelled।
- iOS IPA କେବଳ signing credentials ସହିତ; ଅନ୍ୟଥା simulator/unsigned archive, ସେପରି labelled।
- Wayland insertion ଏବଂ hotkey limits ଦସ୍ତାବିଜିତ, ଲୁଚାଯାଇନାହିଁ।

## ନିର୍ମାଣ କ୍ରମ

1. TinyASR validate କରନ୍ତୁ: Linux x86_64 ରେ build, fa+en samples transcribe, RAM/latency/RTF measure।
2. Rust core + model manager + CLI dictation proof।
3. Tauri desktop (Linux first: Arch maintainer ଙ୍କ system)।
4. Android app + IME।
5. iOS app + keyboard extension।
6. CI matrix, packaging, release automation, docs fa/en throughout।

_ଏହି ଅନୁବାଦ ପ୍ରାରମ୍ଭିକ/ଯନ୍ତ୍ର-ଅନୁବାଦ; ଏହାକୁ ଉନ୍ନତ କରିବା ପାଇଁ ଅବଦାନ ସ୍ୱାଗତ।_
