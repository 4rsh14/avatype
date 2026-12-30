# গৱেষণা: বিদ্যমান প্ৰকল্প আৰু TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

অৱস্থা: ৰাজহুৱা README, অনুজ্ঞাপত্ৰ, ৰিপোজিটৰী গঠন আৰু ৱৰ্কফ্ল' তালিকাৰ উৎস-স্তৰৰ পৰীক্ষা। কোনো তৃতীয়-পক্ষ ক'ড চলোৱা বা নকল কৰা হোৱা নাই।

## সন্দৰ্ভ প্ৰকল্প

| প্ৰকল্প | ষ্টেক | প্লেটফৰ্ম | ASR | অনুজ্ঞাপত্ৰ | ই কি প্ৰমাণ কৰে / সীমা |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobile + desktop + enterprise + CLI | macOS/Windows/Linux, mobile | Local Whisper (optional GPU) or cloud providers, AI cleanup, glossary sync | AGPL-3.0 | সম্পূৰ্ণ উৎপাদ পৃষ্ঠ আছে, কিন্তু পৰিসৰ (enterprise, sync, cloud) এটা লঘু অফলাইন সঁজুলিতকৈ বহুত গধুৰ। |
| Handy | Tauri (Rust + React), Nix packaging | Windows/macOS/Linux desktop | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | আটাইতকৈ ওচৰৰ ডেস্কটপ UX সন্দৰ্ভ: hold/toggle hotkey, যিকোনো ক্ষেত্ৰত paste, CLI remote-control flags (`--toggle-transcription`, `--cancel`) — Wayland বিকল্প পদ্ধতি। Mobile নাই, মডেল শ শ MB। |
| OpenWhispr | Electron + React, Expo mobile | macOS/Windows/Linux, mobile | Local Whisper/Parakeet/CoreML + cloud BYOK, meetings, diarization, agents | MIT | আটাইতকৈ বহল বৈশিষ্ট্য ছেট আৰু ৰিলিজ মেট্ৰিক্স (dmg/exe/AppImage/deb/rpm), কিন্তু Electron আকাৰ আৰু cloud/agent পৰিসৰে লঘু লক্ষ্যক বিৰোধ কৰে। |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux desktop | Local Whisper (148 MB–1.6 GB) or cloud BYOK, LLM rewrite, per-app profiles | MIT | ভাল পদ্ধতি: hotkey ত model load/idle ৰ পিছত unload, Accessibility অস্বীকাৰ হ'লে clipboard fallback, সত "মোৰ কণ্ঠ ক'লৈ যায়" টেবুল। Mobile নাই। |
| TinyASR (dkaraush) | Zero-dependency Rust library, C API, WASM | Mobile/desktop/browser (claimed) | INT4 Zipformer/Zapformer, 38 packs / 75 languages, streaming + second pass, punctuation, timestamps, Silero VAD, tinylid LID, tinypar paragraphs | GPL-3.0-or-later (code **and** models) | পাৰ্থক্য: প্ৰতি pack ~30–38 MiB, ~40–46 MB RAM। ফাৰ্চী pack আছে; এটা `en-fa` সংযুক্ত pack ও আছে। |

## চৰকাৰী উৎসৰ পৰা পৰীক্ষিত TinyASR তথ্য

- Rust crate `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`, features `std` (default) আৰু `c-api`, **zero dependencies**। Native build: `cargo build --release --features c-api` → `libtinyasr.a`, headers `include/tinyasr.h`, `include/tinylid.h`।
- SIMD kernels: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128। কেৱল CPU।
- Hugging Face `TelegramMessenger/TinyASR` ত মডেল: `models/*.tzf.gz` (38 packs), `tinylid.bin.gz` (~4 MiB, 78 languages), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`। `checkpoints/float32/` ৰ তলত Float32 checkpoints শেষ ব্যৱহাৰকাৰীয়ে কেতিয়াও ডাউনলোড কৰিব নালাগে।
- ফাৰ্চী: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (upstream benchmark, pack 34.2 MiB)। ইংৰাজী: 7.8/3.4 FLEURS, 13.5/6.6 CV17। এইবোৰ upstream সংখ্যা, আমাৰ জোখ নহয়।
- এটা `en-fa` pack আছে, গতিকে ডিফল্ট ফাৰ্চী+ইংৰাজী ইনষ্টল দুটা pack ৰ সলনি এটা ~35 MiB ডাউনলোড হ'ব পাৰে।
- অনুজ্ঞাপত্ৰ: library আৰু মডেলৰ বাবে GPL-3.0-or-later; upstream এ স্পষ্টভাৱে বিতৰকসকলক app source মুকলি কৰিবলৈ কয়। Silero VAD MIT; প্ৰশিক্ষণ তথ্য YODAS v3 CC BY 3.0 (কৃতিত্ব আৱশ্যক)।

## এই প্ৰকল্পই কি বেলেগ কৰে

1. Whisper ৰ সলনি TinyASR-প্ৰথম: এটা ~35 MiB pack এ fa+en আবৃত কৰে, সন্দৰ্ভত 148 MB–1.6 GB Whisper ডাউনলোডৰ তুলনাত।
2. Cloud নাই, account নাই, API key নাই, telemetry নাই — সম্পূৰ্ণ, এটা mode হিচাপে নহয়।
3. ফাৰ্চী/ইংৰাজী প্ৰথম শ্ৰেণী: RTL UI, মিশ্ৰিত fa/en dictation, fa dictionary।
4. প্ৰকৃত Android IME (InputMethodService) আৰু নিয়ম-অনুকূল iOS ডিজাইন (keyboard extensions ৰ microphone access নাই; recording containing app ত হয়, text App Group ৰ জৰিয়তে extension এ সন্নিৱেশ কৰে)।
5. সম্পূৰ্ণ উৎপাদৰ বাবে GPL-3.0-or-later, permissive licence ভান কৰাৰ সলনি TinyASR দায়িত্বৰ সৈতে মিলে।

## নিৰ্মাণ কৰি পৰীক্ষা কৰিবলৈ মুকলি প্ৰশ্ন (অনুমান নহয়)

- `tinyasr` 0.1.0 ৰ সঠিক Rust API surface (streaming session type, audio format: expected sample rate/channels, threading model, cancellation)।
- crate crates.io ত প্ৰকাশিত নে pinned git dependency হ'ব লাগে; যিকোনো ক্ষেত্ৰত commit ৰ দ্বাৰা pin কৰক।
- Model file loading: `.tzf.gz` streaming load vs decompressed `.tzf`।
- Linux ARM64, Windows ARM64, macOS Intel ত আচৰণ (SIMD fallbacks)।
- iOS keyboard extension memory limits vs ~46 MB model RAM: মডেল সম্ভৱতঃ extension ত থাকিব নোৱাৰে; ই containing app ত থাকিব লাগে।

## নাম

মূল কাৰ্যকৰী নাম "VoxType" কমেও তিনিটা ৰাজহুৱা voice-typing প্ৰকল্পৰ সৈতে সংঘৰ্ষ কৰে (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype)। প্ৰকল্পটো 2026-12-28 ত **AvaType** (آواتایپ) নাম দিয়া হ'ল।

_এই অনুবাদটো প্ৰাৰম্ভিক/যন্ত্ৰ-অনুবাদ; ইয়াক উন্নত কৰিবলৈ অৱদান আদৰণীয়।_
