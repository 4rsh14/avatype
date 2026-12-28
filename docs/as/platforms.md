# প্লেটফৰ্ম টোকা আৰু সীমা

পৰীক্ষাৰ প্ৰমাণ labelled: compiled / unit / integration / emulator / physical। এটা platform কেৱল দাবী কৰা স্তৰত প্ৰমাণৰ সৈতে "supported"।

## Linux (x86_64 tested; ARM64 via CI)

- Desktop app: Tauri 2 + WebKitGTK। Build deps (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`। Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`।
- X11: global shortcut (Alt+Space) আৰু synthetic typing কাম কৰে।
- Wayland (Hyprland/KDE/GNOME): compositors এ global shortcuts আৰু synthetic input নিয়ন্ত্ৰণ কৰে। এটা compositor shortcut `avatype-desktop --toggle` ৰ সৈতে বান্ধক (single-instance এ ইয়াক running app লৈ forward কৰে)। Text insertion clipboard + paste লৈ fallback হ'ব পাৰে; কিছুমান compositors এ সেইটোও সীমিত কৰে — transcript manual copy ৰ বাবে app আৰু history ত দৃশ্যমান থাকে। এইটো এটা platform limit, bypass ৰ সলনি documented।
- Models: `~/.local/share/avatype/models/`।

## Windows (x86_64 via CI; ARM64 planned)

- Global shortcut, tray, clipboard fallback ৰ সৈতে synthetic typing।
- Models: `%LOCALAPPDATA%\AvaType\models\`।
- CI ৰ পৰা MSI + NSIS bundles; signing configure নোহোৱালৈকে unsigned।

## macOS (Apple Silicon + Intel via CI)

- Global shortcut, menu-bar tray। Synthetic typing ৰ বাবে Accessibility permission লাগে; ইয়াৰ অবিহনে, clipboard fallback ব্যৱহাৰ হয়।
- Microphone permission প্ৰথম dictation ত request হয়।
- Models: `~/Library/Application Support/AvaType/models/`।
- CI ৰ পৰা DMG; notarization কেৱল signing secrets configure হ'লে।

## Android (ARM64 primary; armv7 + x86_64 included)

- Native Kotlin app + প্ৰকৃত IME (`InputMethodService`) Settings → Languages & input → On-screen keyboard ত selectable।
- Microphone permission আৱশ্যক; model app-private storage ত stored।
- CI ৰ পৰা Debug APK, release APK আৰু AAB। Release signing কেৱল keystore secrets ৰ সৈতে; explicit authorization অবিহনে Play Store publication নাই।

## iOS / iPadOS (ARM64)

- Keyboard extensions ৰ **microphone access নাই** (Apple rule)। AvaType এ ইয়াক bypass নকৰে: containing app ত record কৰক, on-device transcribe কৰক, আৰু keyboard extension এ shared App Group ৰ পৰা text insert কৰে। Copy/share fallback included।
- Keyboard ক App Group handoff ৰ বাবে "Allow Full Access" লাগে।
- CI ত Unsigned simulator builds; signed IPA কেৱল signing secrets ৰ সৈতে। Explicit authorization অবিহনে App Store publication নাই।

_এই অনুবাদটো প্ৰাৰম্ভিক/যন্ত্ৰ-অনুবাদ; ইয়াক উন্নত কৰিবলৈ অৱদান আদৰণীয়।_
