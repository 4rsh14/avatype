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
or history. On macOS, grant Accessibility permission.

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
