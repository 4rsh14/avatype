# Platform notes and limitations

Test evidence is labelled: compiled / unit / integration / emulator /
physical. A platform is only "supported" with evidence at the level
claimed.

## Linux (x86_64 tested; ARM64 via CI)

- Desktop app: Tauri 2 + WebKitGTK. Build deps (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: global shortcut (Alt+Space) and synthetic typing work.
- Wayland (Hyprland/KDE/GNOME): compositors control global shortcuts
  and synthetic input. Bind a compositor shortcut to
  `avatype-desktop --toggle` (single-instance forwards it to the
  running app). Text insertion may fall back to clipboard + paste;
  some compositors restrict even that — the transcript stays visible
  in the app and history for manual copy. This is a platform limit,
  documented rather than bypassed.
- Models: `~/.local/share/avatype/models/`.

## Windows (x86_64 via CI; ARM64 planned)

- Global shortcut, tray, synthetic typing with clipboard fallback.
- Models: `%LOCALAPPDATA%\AvaType\models\`.
- MSI + NSIS bundles from CI; unsigned until signing is configured.
  Desktop dictation is streaming (live partials).

## macOS (Apple Silicon + Intel via CI)

- Global shortcut, menu-bar tray. Synthetic typing requires
  Accessibility permission; without it, clipboard fallback is used.
- Microphone permission is requested on first dictation.
- Models: `~/Library/Application Support/AvaType/models/`.
- DMG from CI; notarization only with signing secrets configured.

## Android (ARM64 primary; armv7 + x86_64 included)

- Native Kotlin app + voice-dictation IME (`InputMethodService`)
  selectable in Settings → Languages & input → On-screen keyboard.
  It is a voice keyboard, not a full QWERTY keyboard.
- Dictation is batch mode (record, then transcribe), unlike desktop
  streaming.
- Microphone permission required; model stored in app-private storage.
- Debug APK, release APK and AAB from CI. Release signing only with
  keystore secrets; without them artifacts are named
  `-release-unsigned` / `-debug` and are not production builds. No
  Play Store publication without explicit authorization.

## iOS / iPadOS (ARM64)

- Keyboard extensions have **no microphone access** (Apple rule).
  AvaType does not bypass this: record in the containing app,
  transcribe on-device, and the keyboard extension inserts the text
  from the shared App Group. Copy/share fallback included.
- The keyboard needs "Allow Full Access" for the App Group handoff.
- Unsigned simulator builds in CI and in releases, always labelled
  simulator; signed IPA only with full signing secrets (certificate,
  app + keyboard provisioning profiles, team ID). No App Store
  publication without explicit authorization.
