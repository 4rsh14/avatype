# වේදිකා සටහන් සහ සීමාවන්

පරීක්ෂණ සාක්ෂි labelled: compiled / unit / integration / emulator / physical. වේදිකාවක් "supported" වන්නේ හිමිකම් කියන මට්ටමේ සාක්ෂි සහිතව පමණි.

## Linux (x86_64 tested; ARM64 via CI)

- Desktop app: Tauri 2 + WebKitGTK. Build deps (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: global shortcut (Alt+Space) සහ synthetic typing ක්‍රියා කරයි.
- Wayland (Hyprland/KDE/GNOME): compositors global shortcuts සහ synthetic input පාලනය කරයි. compositor shortcut එකක් `avatype-desktop --toggle` ට බඳින්න (single-instance එය running app එකට forward කරයි). Text insertion clipboard + paste වෙත fallback විය හැක; සමහර compositors එය පවා සීමා කරයි — transcript manual copy සඳහා app එකේ සහ history හි දිස් වේ. මෙය platform limit එකකි, bypass කරනවා වෙනුවට documented.
- Models: `~/.local/share/avatype/models/`.

## Windows (x86_64 via CI; ARM64 planned)

- Global shortcut, tray, clipboard fallback සහිත synthetic typing.
- Models: `%LOCALAPPDATA%\AvaType\models\`.
- CI වෙතින් MSI + NSIS bundles; signing configure කරන තුරු unsigned.

## macOS (Apple Silicon + Intel via CI)

- Global shortcut, menu-bar tray. Synthetic typing සඳහා Accessibility permission අවශ්‍ය වේ; එය නොමැතිව, clipboard fallback භාවිතා වේ.
- Microphone permission පළමු dictation හිදී request කෙරේ.
- Models: `~/Library/Application Support/AvaType/models/`.
- CI වෙතින් DMG; notarization signing secrets configure කළ විට පමණි.

## Android (ARM64 primary; armv7 + x86_64 included)

- Native Kotlin app + සැබෑ IME (`InputMethodService`) Settings → Languages & input → On-screen keyboard හි selectable.
- Microphone permission අවශ්‍යයි; model app-private storage හි stored.
- CI වෙතින් Debug APK, release APK සහ AAB. Release signing keystore secrets සහිතව පමණි; explicit authorization නොමැතිව Play Store publication නැත.

## iOS / iPadOS (ARM64)

- Keyboard extensions වලට **microphone access නැත** (Apple rule). AvaType එය bypass නොකරයි: containing app හි record කරන්න, on-device transcribe කරන්න, සහ keyboard extension shared App Group එකෙන් text insert කරයි. Copy/share fallback included.
- Keyboard එකට App Group handoff සඳහා "Allow Full Access" අවශ්‍ය වේ.
- CI හි Unsigned simulator builds; signed IPA signing secrets සහිතව පමණි. Explicit authorization නොමැතිව App Store publication නැත.

_මෙම පරිවර්තනය මූලික/යන්ත්‍ර පරිවර්තනයකි; එය වැඩිදියුණු කිරීමට දායකත්වයන් සාදරයෙන් පිළිගනු ලැබේ._
