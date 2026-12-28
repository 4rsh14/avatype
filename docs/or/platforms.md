# ପ୍ଲାଟଫର୍ମ ଟିପ୍ପଣୀ ଏବଂ ସୀମା

ପରୀକ୍ଷା ପ୍ରମାଣ labelled: compiled / unit / integration / emulator / physical। ଏକ platform କେବଳ ଦାବି ହୋଇଥିବା ସ୍ତରରେ ପ୍ରମାଣ ସହିତ "supported"।

## Linux (x86_64 tested; ARM64 via CI)

- Desktop app: Tauri 2 + WebKitGTK। Build deps (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`। Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`।
- X11: global shortcut (Alt+Space) ଏବଂ synthetic typing କାମ କରେ।
- Wayland (Hyprland/KDE/GNOME): compositors global shortcuts ଏବଂ synthetic input ନିୟନ୍ତ୍ରଣ କରନ୍ତି। ଏକ compositor shortcut କୁ `avatype-desktop --toggle` ସହ ବାନ୍ଧନ୍ତୁ (single-instance ଏହାକୁ running app କୁ forward କରେ)। Text insertion clipboard + paste କୁ fallback ହୋଇପାରେ; କିଛି compositors ଏହାକୁ ବି ସୀମିତ କରନ୍ତି — transcript manual copy ପାଇଁ app ଏବଂ history ରେ ଦୃଶ୍ୟମାନ ରହେ। ଏହା ଏକ platform limit, bypass ବଦଳରେ documented।
- Models: `~/.local/share/avatype/models/`।

## Windows (x86_64 via CI; ARM64 planned)

- Global shortcut, tray, clipboard fallback ସହିତ synthetic typing।
- Models: `%LOCALAPPDATA%\AvaType\models\`।
- CI ରୁ MSI + NSIS bundles; signing configure ନହେବା ପର୍ଯ୍ୟନ୍ତ unsigned।

## macOS (Apple Silicon + Intel via CI)

- Global shortcut, menu-bar tray। Synthetic typing ପାଇଁ Accessibility permission ଦରକାର; ଏହା ବିନା, clipboard fallback ବ୍ୟବହାର ହୁଏ।
- Microphone permission ପ୍ରଥମ dictation ରେ request ହୁଏ।
- Models: `~/Library/Application Support/AvaType/models/`।
- CI ରୁ DMG; notarization କେବଳ signing secrets configure ହେଲେ।

## Android (ARM64 primary; armv7 + x86_64 included)

- Native Kotlin app + ପ୍ରକୃତ IME (`InputMethodService`) Settings → Languages & input → On-screen keyboard ରେ selectable।
- Microphone permission ଆବଶ୍ୟକ; model app-private storage ରେ stored।
- CI ରୁ Debug APK, release APK ଏବଂ AAB। Release signing କେବଳ keystore secrets ସହିତ; explicit authorization ବିନା Play Store publication ନାହିଁ।

## iOS / iPadOS (ARM64)

- Keyboard extensions ର **microphone access ନାହିଁ** (Apple rule)। AvaType ଏହାକୁ bypass କରେ ନାହିଁ: containing app ରେ record କରନ୍ତୁ, on-device transcribe କରନ୍ତୁ, ଏବଂ keyboard extension shared App Group ରୁ text insert କରେ। Copy/share fallback included।
- Keyboard କୁ App Group handoff ପାଇଁ "Allow Full Access" ଦରକାର।
- CI ରେ Unsigned simulator builds; signed IPA କେବଳ signing secrets ସହିତ। Explicit authorization ବିନା App Store publication ନାହିଁ।

_ଏହି ଅନୁବାଦ ପ୍ରାରମ୍ଭିକ/ଯନ୍ତ୍ର-ଅନୁବାଦ; ଏହାକୁ ଉନ୍ନତ କରିବା ପାଇଁ ଅବଦାନ ସ୍ୱାଗତ।_
