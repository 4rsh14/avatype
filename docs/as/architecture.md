# স্থাপত্য (সিদ্ধান্ত ৰেকৰ্ড, 2026-12-28)

## সিদ্ধান্ত

- **ভাগ কৰা Rust কোৰ** (`crates/`): TinyASR ৰ ওপৰত ASR abstraction, model manager, audio pipeline (resample/mono/ring buffer), VAD/end-of-utterance, text post-processing (dictionary, fa/en punctuation spacing), storage (settings/history, কেৱল local), platform traits।
- **Desktop + mobile shell: Tauri 2** এটা React + TypeScript UI ৰ সৈতে (fa/en, RTL)। Tauri এ সৰু installers (system WebView), tray, global-shortcut, autostart আৰু clipboard plugins desktop ত দিয়ে, আৰু একে codebase ৰ পৰা Android/iOS targets।
- **Native bridges য'ত Tauri যাব নোৱাৰে**:
  - Android: Kotlin `InputMethodService` keyboard + foreground service, JNI/UniFFI-style bindings ৰ জৰিয়তে Rust core ক মাতে।
  - iOS: Swift containing app এ record কৰে (microphone), keyboard extension এ কেৱল App Group ৰ জৰিয়তে ভাগ কৰা text সন্নিৱেশ কৰে। Keyboard extensions ত microphone access নথকাৰ নথিভুক্ত অভাৱ bypass কৰাৰ কোনো চেষ্টা নাই।
  - Linux Wayland: apps এ global shortcuts register কৰিব নোৱাৰে; app এ CLI remote control (`--toggle`, `--cancel`, Handy-style) প্ৰকাশ কৰে যাতে ব্যৱহাৰকাৰীয়ে এটা compositor shortcut (Hyprland/KDE/GNOME) ইয়াৰ সৈতে বান্ধে। X11 এ global-shortcut plugin ব্যৱহাৰ কৰে। Text insertion: অনুমতি থাকিলে clipboard + synthetic paste, clipboard-only fallback, প্ৰতি session অনুযায়ী সদায় নথিভুক্ত।
- **Model manager**: versioned manifest (`models/manifest.json`) pinned Hugging Face revision, per-pack size আৰু SHA-256, resumable download, atomic install (download → verify → rename), cancellation, manual/offline install ৰ সৈতে। Default pack: `en-fa`। কেৱল `.tzf.gz` runtime packs, কেতিয়াও float32 checkpoints নহয়।
- **Licence**: সম্পূৰ্ণ উৎপাদৰ বাবে GPL-3.0-or-later (TinyASR code+models)। NOTICE এ TinyASR, Silero VAD (MIT) আৰু YODAS v3 (CC BY 3.0) attribution বহন কৰে।

## বিকল্পবোৰ কিয় নহয়

- Electron (OpenWhispr): footprint এ লঘু লক্ষ্যক বিৰোধ কৰে।
- প্ৰতি platform ৰ বাবে পৃথক native apps: পাঁচটা codebases, ভাগ কৰা core নাই।
- Whisper.cpp: model sizes (≥148 MB) আৰু dedicated 34 MiB fa pack ৰ তুলনাত দুৰ্বল Persian story; ASR abstraction ৰ পিছত সম্ভৱ ৰখা হৈছে।

## প্লেটফৰ্ম সততাৰ নিয়ম

- "Supported" মানে: প্ৰকৃত entry point + tested integration, compiled / unit-tested / integration-tested / emulator / physical device হিচাপে labelled।
- iOS IPA কেৱল signing credentials ৰ সৈতে; অন্যথা simulator/unsigned archive, তেনেকৈ labelled।
- Wayland insertion আৰু hotkey limits নথিভুক্ত, লুকুৱাই ৰখা নাই।

## নিৰ্মাণ ক্ৰম

1. TinyASR validate কৰক: Linux x86_64 ত build, fa+en samples transcribe, RAM/latency/RTF measure।
2. Rust core + model manager + CLI dictation proof।
3. Tauri desktop (Linux first: Arch maintainer ৰ system)।
4. Android app + IME।
5. iOS app + keyboard extension।
6. CI matrix, packaging, release automation, docs fa/en throughout।

_এই অনুবাদটো প্ৰাৰম্ভিক/যন্ত্ৰ-অনুবাদ; ইয়াক উন্নত কৰিবলৈ অৱদান আদৰণীয়।_
