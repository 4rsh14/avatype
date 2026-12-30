# ଗବେଷଣା: ବିଦ୍ୟମାନ ପ୍ରକଳ୍ପ ଏବଂ TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

ଅବସ୍ଥା: ସାର୍ବଜନୀନ README, ଲାଇସେନ୍ସ, ରିପୋଜିଟୋରୀ ଗଠନ ଏବଂ ୱାର୍କଫ୍ଲୋ ତାଲିକାର ଉତ୍ସ-ସ୍ତରୀୟ ଯାଞ୍ଚ। କୌଣସି ତୃତୀୟ-ପକ୍ଷ କୋଡ୍ ଚଲାଯାଇନାହିଁ କିମ୍ବା ନକଲ ହୋଇନାହିଁ।

## ସନ୍ଦର୍ଭ ପ୍ରକଳ୍ପ

| ପ୍ରକଳ୍ପ | ଷ୍ଟାକ୍ | ପ୍ଲାଟଫର୍ମ | ASR | ଲାଇସେନ୍ସ | ଏହା ଯାହା ପ୍ରମାଣ କରେ / ସୀମା |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobile + desktop + enterprise + CLI | macOS/Windows/Linux, mobile | Local Whisper (optional GPU) or cloud providers, AI cleanup, glossary sync | AGPL-3.0 | ସମ୍ପୂର୍ଣ୍ଣ ଉତ୍ପାଦ ପୃଷ୍ଠ ଅଛି, କିନ୍ତୁ ପରିସର (enterprise, sync, cloud) ଏକ ହାଲୁକା ଅଫଲାଇନ୍ ଉପକରଣଠାରୁ ବହୁତ ଭାରୀ। |
| Handy | Tauri (Rust + React), Nix packaging | Windows/macOS/Linux desktop | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | ସବୁଠାରୁ ନିକଟ ଡେସ୍କଟପ୍ UX ସନ୍ଦର୍ଭ: hold/toggle hotkey, ଯେକୌଣସି ଫିଲ୍ଡରେ paste, CLI remote-control flags (`--toggle-transcription`, `--cancel`) — Wayland ବିକଳ୍ପ ପଦ୍ଧତି। Mobile ନାହିଁ, ମଡେଲ ଶହ ଶହ MB। |
| OpenWhispr | Electron + React, Expo mobile | macOS/Windows/Linux, mobile | Local Whisper/Parakeet/CoreML + cloud BYOK, meetings, diarization, agents | MIT | ସବୁଠାରୁ ବ୍ୟାପକ ବିଶେଷତ୍ୱ ସେଟ୍ ଏବଂ ରିଲିଜ୍ ମ୍ୟାଟ୍ରିକ୍ସ (dmg/exe/AppImage/deb/rpm), କିନ୍ତୁ Electron ଆକାର ଏବଂ cloud/agent ପରିସର ହାଲୁକା ଲକ୍ଷ୍ୟକୁ ବିରୋଧ କରେ। |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux desktop | Local Whisper (148 MB–1.6 GB) or cloud BYOK, LLM rewrite, per-app profiles | MIT | ଭଲ ପଦ୍ଧତି: hotkey ରେ model load/idle ପରେ unload, Accessibility ଅସ୍ୱୀକାର ହେଲେ clipboard fallback, ସଚ୍ଚୋଟ "ମୋ କଣ୍ଠସ୍ୱର କୁଆଡ଼େ ଯାଏ" ଟେବୁଲ୍। Mobile ନାହିଁ। |
| TinyASR (dkaraush) | Zero-dependency Rust library, C API, WASM | Mobile/desktop/browser (claimed) | INT4 Zipformer/Zapformer, 38 packs / 75 languages, streaming + second pass, punctuation, timestamps, Silero VAD, tinylid LID, tinypar paragraphs | GPL-3.0-or-later (code **and** models) | ପାର୍ଥକ୍ୟ: ପ୍ରତି pack ~30–38 MiB, ~40–46 MB RAM। ଫାର୍ସୀ pack ଅଛି; ଏକ `en-fa` ମିଶ୍ରିତ pack ବି ଅଛି। |

## ସରକାରୀ ଉତ୍ସରୁ ଯାଞ୍ଚ ହୋଇଥିବା TinyASR ତଥ୍ୟ

- Rust crate `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`, features `std` (default) ଏବଂ `c-api`, **zero dependencies**। Native build: `cargo build --release --features c-api` → `libtinyasr.a`, headers `include/tinyasr.h`, `include/tinylid.h`।
- SIMD kernels: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128। କେବଳ CPU।
- Hugging Face `TelegramMessenger/TinyASR` ରେ ମଡେଲ: `models/*.tzf.gz` (38 packs), `tinylid.bin.gz` (~4 MiB, 78 languages), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`। `checkpoints/float32/` ତଳେ Float32 checkpoints ଶେଷ ବ୍ୟବହାରକାରୀ କେବେ ବି ଡାଉନଲୋଡ୍ କରିବା ଉଚିତ୍ ନୁହେଁ।
- ଫାର୍ସୀ: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (upstream benchmark, pack 34.2 MiB)। ଇଂରାଜୀ: 7.8/3.4 FLEURS, 13.5/6.6 CV17। ଏଗୁଡ଼ିକ upstream ସଂଖ୍ୟା, ଆମ ମାପ ନୁହେଁ।
- ଏକ `en-fa` pack ଅଛି, ତେଣୁ ଡିଫଲ୍ଟ ଫାର୍ସୀ+ଇଂରାଜୀ ଇନଷ୍ଟଲ୍ ଦୁଇଟି pack ବଦଳରେ ଏକ ~35 MiB ଡାଉନଲୋଡ୍ ହୋଇପାରେ।
- ଲାଇସେନ୍ସ: library ଏବଂ ମଡେଲ ପାଇଁ GPL-3.0-or-later; upstream ସ୍ପଷ୍ଟ ଭାବେ ବିତରକମାନଙ୍କୁ app source ମୁକ୍ତ କରିବାକୁ କହେ। Silero VAD MIT; ତାଲିମ ତଥ୍ୟ YODAS v3 CC BY 3.0 (ଶ୍ରେୟ ଆବଶ୍ୟକ)।

## ଏହି ପ୍ରକଳ୍ପ କ'ଣ ଭିନ୍ନ କରେ

1. Whisper ବଦଳରେ TinyASR-ପ୍ରଥମ: ଗୋଟିଏ ~35 MiB pack fa+en କୁ ଆବୃତ କରେ, ସନ୍ଦର୍ଭରେ 148 MB–1.6 GB Whisper ଡାଉନଲୋଡ୍ ତୁଳନାରେ।
2. Cloud ନାହିଁ, account ନାହିଁ, API key ନାହିଁ, telemetry ନାହିଁ — ସମ୍ପୂର୍ଣ୍ଣ, ଏକ mode ଭାବେ ନୁହେଁ।
3. ଫାର୍ସୀ/ଇଂରାଜୀ ପ୍ରଥମ ଶ୍ରେଣୀ: RTL UI, ମିଶ୍ରିତ fa/en dictation, fa dictionary।
4. ପ୍ରକୃତ Android IME (InputMethodService) ଏବଂ ନିୟମ-ଅନୁକୂଳ iOS ଡିଜାଇନ୍ (keyboard extensions ର microphone access ନାହିଁ; recording containing app ରେ ହୁଏ, text App Group ମାଧ୍ୟମରେ extension ଦ୍ୱାରା ସନ୍ନିବେଶ ହୁଏ)।
5. ସମ୍ପୂର୍ଣ୍ଣ ଉତ୍ପାଦ ପାଇଁ GPL-3.0-or-later, ଏକ permissive licence ଭାଣ କରିବା ବଦଳରେ TinyASR ଦାୟିତ୍ୱ ସହ ମେଳ ଖାଏ।

## ନିର୍ମାଣ କରି ଯାଞ୍ଚ କରିବାକୁ ଖୋଲା ପ୍ରଶ୍ନ (ଅନୁମାନ ନୁହେଁ)

- `tinyasr` 0.1.0 ର ସଠିକ୍ Rust API surface (streaming session type, audio format: expected sample rate/channels, threading model, cancellation)।
- crate crates.io ରେ ପ୍ରକାଶିତ କି pinned git dependency ହେବା ଦରକାର; ଯେକୌଣସି କ୍ଷେତ୍ରରେ commit ଦ୍ୱାରା pin କରନ୍ତୁ।
- Model file loading: `.tzf.gz` streaming load vs decompressed `.tzf`।
- Linux ARM64, Windows ARM64, macOS Intel ରେ ଆଚରଣ (SIMD fallbacks)।
- iOS keyboard extension memory limits vs ~46 MB model RAM: ମଡେଲ ସମ୍ଭବତଃ extension ରେ ରହିପାରିବ ନାହିଁ; ଏହା containing app ରେ ରହିବା ଦରକାର।

## ନାମ

ମୂଳ କାର୍ଯ୍ୟକାରୀ ନାମ "VoxType" ଅତି କମରେ ତିନୋଟି ସାର୍ବଜନୀନ voice-typing ପ୍ରକଳ୍ପ ସହ ସଂଘର୍ଷ କରେ (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype)। ପ୍ରକଳ୍ପକୁ 2026-12-28 ରେ **AvaType** (آواتایپ) ନାମ ଦିଆଗଲା।

_ଏହି ଅନୁବାଦ ପ୍ରାରମ୍ଭିକ/ଯନ୍ତ୍ର-ଅନୁବାଦ; ଏହାକୁ ଉନ୍ନତ କରିବା ପାଇଁ ଅବଦାନ ସ୍ୱାଗତ।_
