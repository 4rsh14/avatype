# පර්යේෂණය: පවතින ව්‍යාපෘති සහ TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

තත්ත්වය: පොදු README, බලපත්‍ර, ගබඩා ව්‍යුහය සහ වැඩ ප්‍රවාහ ලැයිස්තු මූලාශ්‍ර-මට්ටමින් පරීක්ෂා කිරීම. තෙවන පාර්ශ්ව කේතයක් ක්‍රියාත්මක කර හෝ පිටපත් කර නැත.

## යොමු ව්‍යාපෘති

| ව්‍යාපෘතිය | ස්ටැක් | වේදිකා | ASR | බලපත්‍රය | එය ඔප්පු කරන දේ / සීමාවන් |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobile + desktop + enterprise + CLI | macOS/Windows/Linux, mobile | Local Whisper (optional GPU) or cloud providers, AI cleanup, glossary sync | AGPL-3.0 | සම්පූර්ණ නිෂ්පාදන මතුපිටක් පවතී, නමුත් විෂය පථය (enterprise, sync, cloud) සැහැල්ලු ඔෆ්ලයින් මෙවලමකට වඩා බෙහෙවින් බරය. |
| Handy | Tauri (Rust + React), Nix packaging | Windows/macOS/Linux desktop | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | ආසන්නතම ඩෙස්ක්ටොප් UX යොමුව: hold/toggle hotkey, ඕනෑම ක්ෂේත්‍රයකට paste, CLI remote-control flags (`--toggle-transcription`, `--cancel`) — Wayland විකල්ප රටාව. Mobile නැත, මාදිලි සිය ගණන් MB. |
| OpenWhispr | Electron + React, Expo mobile | macOS/Windows/Linux, mobile | Local Whisper/Parakeet/CoreML + cloud BYOK, meetings, diarization, agents | MIT | පුළුල්ම විශේෂාංග කට්ටලය සහ නිකුතු න්‍යාසය (dmg/exe/AppImage/deb/rpm), නමුත් Electron ප්‍රමාණය සහ cloud/agent විෂය පථය සැහැල්ලු ඉලක්කයට පටහැනිය. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux desktop | Local Whisper (148 MB–1.6 GB) or cloud BYOK, LLM rewrite, per-app profiles | MIT | හොඳ රටා: hotkey හි model load/idle පසු unload, Accessibility ප්‍රතික්ෂේප වූ විට clipboard fallback, අවංක "මගේ හඬ යන්නේ කොහෙද" වගුව. Mobile නැත. |
| TinyASR (dkaraush) | Zero-dependency Rust library, C API, WASM | Mobile/desktop/browser (claimed) | INT4 Zipformer/Zapformer, 38 packs / 75 languages, streaming + second pass, punctuation, timestamps, Silero VAD, tinylid LID, tinypar paragraphs | GPL-3.0-or-later (code **and** models) | වෙනස: pack එකකට ~30–38 MiB, ~40–46 MB RAM. පර්සියානු pack එකක් පවතී; `en-fa` ඒකාබද්ධ pack එකක්ද පවතී. |

## නිල මූලාශ්‍රවලින් තහවුරු කළ TinyASR කරුණු

- Rust crate `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`, features `std` (default) සහ `c-api`, **zero dependencies**. Native build: `cargo build --release --features c-api` → `libtinyasr.a`, headers `include/tinyasr.h`, `include/tinylid.h`.
- SIMD kernels: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. CPU පමණි.
- Hugging Face `TelegramMessenger/TinyASR` හි මාදිලි: `models/*.tzf.gz` (38 packs), `tinylid.bin.gz` (~4 MiB, 78 languages), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. `checkpoints/float32/` යටතේ Float32 checkpoints අවසාන පරිශීලකයන් කිසිවිටෙක බාගත නොකළ යුතුය.
- පර්සියානු: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (upstream benchmark, pack 34.2 MiB). ඉංග්‍රීසි: 7.8/3.4 FLEURS, 13.5/6.6 CV17. මේවා upstream සංඛ්‍යා මිස අපගේ මිනුම් නොවේ.
- `en-fa` pack එකක් පවතින බැවින් පෙරනිමි පර්සියානු+ඉංග්‍රීසි ස්ථාපනය pack දෙකක් වෙනුවට එක් ~35 MiB බාගත කිරීමක් විය හැක.
- බලපත්‍රය: library සහ මාදිලි සඳහා GPL-3.0-or-later; upstream පැහැදිලිවම බෙදාහරින්නන්ගෙන් app source නිකුත් කරන ලෙස ඉල්ලා සිටී. Silero VAD MIT; පුහුණු දත්ත YODAS v3 CC BY 3.0 (ගෞරවය අවශ්‍ය).

## මෙම ව්‍යාපෘතිය වෙනස් ලෙස කරන දේ

1. Whisper වෙනුවට TinyASR-පළමු: එක් ~35 MiB pack එකක් fa+en ආවරණය කරයි, යොමුවල 148 MB–1.6 GB Whisper බාගත කිරීම්වලට සාපේක්ෂව.
2. Cloud නැත, account නැත, API key නැත, telemetry නැත — සම්පූර්ණයෙන්ම, mode එකක් ලෙස නොවේ.
3. පර්සියානු/ඉංග්‍රීසි පළමු පෙළ: RTL UI, මිශ්‍ර fa/en dictation, fa dictionary.
4. සැබෑ Android IME (InputMethodService) සහ නීති-අනුකූල iOS සැලසුම (keyboard extensions වලට microphone access නැත; recording containing app හි සිදුවේ, text App Group හරහා extension මගින් ඇතුළත් කෙරේ).
5. සම්පූර්ණ නිෂ්පාදනය සඳහා GPL-3.0-or-later, permissive licence එකක් ලෙස රඟපානවා වෙනුවට TinyASR බැඳීම්වලට ගැලපේ.

## ගොඩනැගීමෙන් තහවුරු කළ යුතු විවෘත ප්‍රශ්න (උපකල්පනය නොකෙරේ)

- `tinyasr` 0.1.0 හි නිශ්චිත Rust API surface (streaming session type, audio format: expected sample rate/channels, threading model, cancellation).
- crate එක crates.io හි ප්‍රකාශිතද නැතහොත් pinned git dependency එකක් විය යුතුද; කෙසේ වුවත් commit මගින් pin කරන්න.
- Model file loading: `.tzf.gz` streaming load vs decompressed `.tzf`.
- Linux ARM64, Windows ARM64, macOS Intel හි හැසිරීම (SIMD fallbacks).
- iOS keyboard extension memory limits vs ~46 MB model RAM: මාදිලිය බොහෝවිට extension හි ජීවත් විය නොහැක; එය containing app හි ජීවත් විය යුතුය.

## නම

මුල් වැඩ නම "VoxType" අවම වශයෙන් පොදු voice-typing ව්‍යාපෘති තුනක් සමඟ ගැටේ (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). ව්‍යාපෘතිය 2026-12-28 දින **AvaType** (آواتایپ) ලෙස නැවත නම් කරන ලදී.

_මෙම පරිවර්තනය මූලික/යන්ත්‍ර පරිවර්තනයකි; එය වැඩිදියුණු කිරීමට දායකත්වයන් සාදරයෙන් පිළිගනු ලැබේ._
