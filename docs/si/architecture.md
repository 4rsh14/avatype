# වාස්තු විද්‍යාව (තීරණ වාර්තාව, 2026-12-28)

## තීරණය

- **හවුල් Rust මූලය** (`crates/`): TinyASR මත ASR abstraction, model manager, audio pipeline (resample/mono/ring buffer), VAD/end-of-utterance, text post-processing (dictionary, fa/en punctuation spacing), storage (settings/history, local පමණි), platform traits.
- **Desktop + mobile shell: Tauri 2** එක් React + TypeScript UI එකක් සහිතව (fa/en, RTL). Tauri කුඩා installers (system WebView), tray, global-shortcut, autostart සහ clipboard plugins desktop හි ලබා දෙයි, සහ එකම codebase එකෙන් Android/iOS targets.
- **Tauri යා නොහැකි තැන Native bridges**:
  - Android: Kotlin `InputMethodService` keyboard + foreground service, JNI/UniFFI-style bindings හරහා Rust core අමතයි.
  - iOS: Swift containing app පටිගත කරයි (microphone), keyboard extension App Group හරහා හවුල් text පමණක් ඇතුළත් කරයි. Keyboard extensions හි microphone access නොමැති බව ලේඛනගත කර ඇති දේ මඟ හැරීමට කිසිදු උත්සාහයක් නැත.
  - Linux Wayland: apps වලට global shortcuts register කළ නොහැක; app එක CLI remote control (`--toggle`, `--cancel`, Handy-style) නිරාවරණය කරන බැවින් පරිශීලකයන් compositor shortcut එකක් (Hyprland/KDE/GNOME) එයට බඳියි. X11 global-shortcut plugin භාවිතා කරයි. Text insertion: ඉඩ ඇති තැන clipboard + synthetic paste, clipboard-only fallback, සැමවිටම session එක අනුව ලේඛනගතයි.
- **Model manager**: versioned manifest (`models/manifest.json`) pinned Hugging Face revision, per-pack size සහ SHA-256, resumable download, atomic install (download → verify → rename), cancellation, manual/offline install සහිතව. Default pack: `en-fa`. `.tzf.gz` runtime packs පමණි, කිසිවිටෙක float32 checkpoints නොවේ.
- **Licence**: සම්පූර්ණ නිෂ්පාදනය සඳහා GPL-3.0-or-later (TinyASR code+models). NOTICE TinyASR, Silero VAD (MIT) සහ YODAS v3 (CC BY 3.0) attribution දරයි.

## විකල්ප නොවන්නේ ඇයි

- Electron (OpenWhispr): footprint සැහැල්ලු ඉලක්කයට පටහැනිය.
- වේදිකාවකට වෙනම native apps: codebases පහක්, හවුල් core එකක් නැත.
- Whisper.cpp: model sizes (≥148 MB) සහ dedicated 34 MiB fa pack එකකට වඩා දුර්වල Persian story; ASR abstraction පිටුපස හැකිව තබා ඇත.

## වේදිකා අවංකභාවයේ නීති

- "Supported" යන්නෙන් අදහස් වන්නේ: සැබෑ entry point + tested integration, compiled / unit-tested / integration-tested / emulator / physical device ලෙස labelled.
- iOS IPA signing credentials සහිතව පමණි; නැතහොත් simulator/unsigned archive, එසේ labelled.
- Wayland insertion සහ hotkey limits ලේඛනගතයි, සඟවා නැත.

## ගොඩනැගීමේ අනුපිළිවෙල

1. TinyASR validate කරන්න: Linux x86_64 හි build, fa+en samples transcribe, RAM/latency/RTF measure.
2. Rust core + model manager + CLI dictation proof.
3. Tauri desktop (Linux first: Arch maintainer ගේ system).
4. Android app + IME.
5. iOS app + keyboard extension.
6. CI matrix, packaging, release automation, docs fa/en throughout.

_මෙම පරිවර්තනය මූලික/යන්ත්‍ර පරිවර්තනයකි; එය වැඩිදියුණු කිරීමට දායකත්වයන් සාදරයෙන් පිළිගනු ලැබේ._
