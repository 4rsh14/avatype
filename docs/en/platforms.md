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
  running app). Text insertion uses `wl-copy` (wl-clipboard),
  `wtype` or `ydotool` when installed — on Arch:
  `sudo pacman -S wl-clipboard wtype ydotool`. Without any of them,
  AvaType falls back to clipboard-only and shows an explicit notice
  that the transcript was copied, not inserted; it also stays
  visible in the app and history for manual copy. This is a
  platform limit, documented rather than bypassed.
- Models: `~/.local/share/avatype/models/`.

## Windows (x86_64 via CI; ARM64 planned)

- Global shortcut, tray, synthetic typing with clipboard fallback.
- Models: `%LOCALAPPDATA%\AvaType\models\`.
- MSI + NSIS bundles from CI; unsigned on purpose (no fake
  self-signing). Expect a SmartScreen warning on first run
  (More info → Run anyway) and verify the download against the
  release's `SHA256SUMS.txt`. Desktop dictation is streaming
  (live partials).

## macOS (Apple Silicon + Intel via CI)

- Global shortcut, menu-bar tray. Synthetic typing requires
  Accessibility permission; without it, clipboard fallback is used.
- Microphone permission is requested on first dictation.
- Models: `~/Library/Application Support/AvaType/models/`.
- DMG from CI. Without Apple certificate secrets the app is
  ad-hoc signed (identity `-`) so it runs on Apple Silicon —
  unsigned arm64 apps are killed by macOS — but it is not
  notarized: first launch needs right-click → Open to pass
  Gatekeeper. Notarization requires a paid Apple Developer
  account and signing secrets.

## Android (ARM64 primary; armv7 + x86_64 included)

- Native Kotlin app + voice-dictation IME (`InputMethodService`)
  selectable in Settings → Languages & input → On-screen keyboard.
  It is a voice keyboard, not a full QWERTY keyboard.
- Dictation streams live: partial text updates as you speak
  (composing text in the IME), final text is committed on stop;
  batch transcription is the automatic fallback. Animated
  recording bar in app and IME; no foreground service and no
  overlay permission — recording only while the activity or IME
  is visible, and leaving either discards the partial recording.
- Microphone permission required; model stored in app-private storage.
- Which APK to install: the signed, self-signed release APK
  linked from the project page <https://4rsh14.github.io/avatype/>
  (signing certificate SHA-256 fingerprint:
  `77:5D:47:26:73:7B:BE:1A:DB:89:E4:70:73:9A:3F:EF:CE:AE:6D:05:15:4F:76:AB:64:6F:8A:3B:2D:1E:DB:50`),
  or the release's `-android-debug-installable-for-testing.apk`
  (debug-signed, testing only; since 0.5.1 a separate
  **AvaType Debug** app, `app.avatype.debug`, that installs
  alongside the signed release and is not an update to it — only
  a pre-0.5.1 debug install must be uninstalled once first). Releases never contain
  unsigned release APK/AAB — Android cannot install them
  ("invalid package"). Once the four `ANDROID_*` keystore secrets
  are configured in GitHub, CI signs the release APK/AAB itself
  and they ship in the release directly. No Play Store
  publication without explicit authorization.

## iOS / iPadOS (ARM64)

- Keyboard extensions have **no microphone access** (Apple rule).
  AvaType does not bypass this: record in the containing app,
  transcribe on-device, and the keyboard extension inserts the text
  from the shared App Group. Copy/share fallback included.
- Transcription is batch-only (record in the app, stop, then
  transcribe; no live partials). The keyboard needs "Allow Full
  Access" for the App Group handoff; if the App Group is
  unavailable the app/keyboard now surface an explicit error
  instead of silently losing the selection or pending text.
- Unsigned simulator builds in CI and in releases, always labelled
  simulator; they cannot be installed on a device. There is no
  signed IPA without an Apple Developer account (certificate,
  app + keyboard provisioning profiles, team ID as CI secrets).
  To run AvaType on a real iPhone/iPad, sideload a build with
  AltStore or SideStore using a free Apple ID. No App Store
  publication without explicit authorization.
