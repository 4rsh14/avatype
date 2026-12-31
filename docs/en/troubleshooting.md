# Troubleshooting

**Model download fails**
Check the connection and retry — downloads resume from where they
stopped and are checksum-verified. Behind a proxy, set `HTTPS_PROXY`.
Offline alternative: copy the `.gz` files from
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` to another
machine and install them locally; checksums in `models/manifest.json`
must match.

**`avatype doctor` says MISSING**
Run `avatype download-model`. The model directory it prints is where
files must live (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Hotkey does nothing on Linux**
You are probably on Wayland. Bind a compositor shortcut to
`avatype-desktop --toggle`. On X11, check nothing else owns Alt+Space.

**Text is not inserted**
Some apps/compositors block synthetic input. AvaType falls back to
clipboard + paste; if that is blocked too, copy from the app window
or history. On macOS, grant Accessibility permission. On Wayland,
install the insertion tools (Arch:
`sudo pacman -S wl-clipboard wtype ydotool`); without them AvaType
is clipboard-only and shows a notice that the text was copied, not
inserted — paste it manually with Ctrl+V.

**Wrong language in auto mode**
Very short clips are hard to identify. Speak a full sentence, or pick
فارسی / English explicitly.

**Android keyboard does not appear**
Enable AvaType in Settings → Languages & input → On-screen keyboard,
then switch keyboards with the globe key. Open the AvaType app once
first so the model downloads.

**iOS keyboard cannot record**
Correct — Apple does not allow keyboard extensions to use the
microphone. Record in the AvaType app, then insert from the keyboard.
Enable "Allow Full Access" for the handoff to work.

**Android says "invalid package" / app not installed**
You tried to install an unsigned APK (the 0.2.0 release had one by
mistake). Android cannot install unsigned packages. Install the
signed release APK linked from https://4rsh14.github.io/avatype/
(certificate SHA-256 fingerprint
`77:5D:47:26:73:7B:BE:1A:DB:89:E4:70:73:9A:3F:EF:CE:AE:6D:05:15:4F:76:AB:64:6F:8A:3B:2D:1E:DB:50`),
or the release's `-android-debug-installable-for-testing.apk`.
Since 0.5.1 that debug build is a separate testing app
(**AvaType Debug**, `app.avatype.debug`) that installs alongside
the signed release and never blocks it — it is not an update to
the signed app, and its keyboard is a separate entry in system
settings (enable the one matching the build you use). One
exception: a **pre-0.5.1** debug build was installed as
`app.avatype` with a debug signature, so if one is on the phone
the signed APK cannot install over it. Uninstall that old debug
build once — this deletes its app data (models, history,
dictionary) — then install the signed APK; after that, signed
updates install in place and keep your data.

**Android says "App not installed as package conflicts with an existing package"**
The AvaType already on the phone was signed with a different
certificate than the signed release APK — almost always a
pre-0.5.1 debug build, which shared the `app.avatype` id.
Android never allows an update to change signature, and no
release can override that. Fix it once:

1. If the installed app has Settings → Backup & migration
   (0.5.3 and later), export/share the backup file (settings,
   personal dictionary, theme, installed-model list; history
   and clipboard are not included). Older builds have no
   export: note down settings and dictionary words you care
   about, because uninstalling deletes them.
2. Uninstall the old AvaType (this deletes its app data and
   downloaded models).
3. Install the signed release APK from
   https://4rsh14.github.io/avatype/
4. If you exported a backup, open Settings → Backup &
   migration → Import backup file, then re-download the model
   packs the import lists (otherwise re-download your packs
   from the model list).

After that one-time switch, every signed update installs in
place over the previous version and keeps your data. Since
0.5.1 the debug build is a separate app (`app.avatype.debug`)
and cannot cause this again.

**macOS says the app is damaged / from an unidentified developer**
The DMG is ad-hoc signed, not notarized (notarization needs a paid
Apple Developer account). Right-click the app → Open, then confirm.
Do not use `xattr` quarantine-stripping one-liners from random
sites; verify the DMG against `SHA256SUMS.txt` instead.

**Windows SmartScreen blocks the installer**
Expected: the installers are unsigned (we do not fake-sign).
Click More info → Run anyway, after verifying the file against
`SHA256SUMS.txt` from the same release.

**How do I install on iPhone?**
Releases contain only a labelled simulator build, which cannot be
installed on a device, and there is no signed IPA without an Apple
Developer account. Sideload a build with AltStore or SideStore
using a free Apple ID.

## 0.5.0 topics

- **Agent/MCP client sees no tools:** absolute path + executable
  bit; smoke test in [agent-integration/](agent-integration/README.md).
- **Keyboard not offered on Android:** enable AvaType under
  Settings → System → Languages & input → On-screen keyboard →
  Manage keyboards; see [install.md](install.md) and
  [android-keyboard.md](android-keyboard.md).
- **Long recording interrupted (call/audio focus):** transcribed
  chunks are kept; resume from the app/IME — see
  [android-keyboard.md](android-keyboard.md).
