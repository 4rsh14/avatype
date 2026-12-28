# AvaType for iOS

Containing app plus voice-dictation keyboard extension. The
keyboard is **not a full QWERTY keyboard**: it inserts dictated
text and offers basic editing keys; switch keyboards for typing.

## Dictation model: batch, not live

Transcription is **batch mode** — record in the containing app,
stop, then the complete recording is transcribed on-device. There
is no live or streaming transcription. iOS keyboard extensions
cannot access the microphone, so the containing app records and
hands the finished text to the keyboard through the App Group
(`group.app.avatype`) pending-text slot; that design is unchanged.

- One recording is capped at 120 seconds; at the cap, capture stops
  accepting audio and transcription of the captured audio begins.
- Only one recorder in the process can capture at a time; repeated
  starts never install a second audio tap, and stopping is
  idempotent and clears the samples.
- Audio is held in memory only and never persisted.

## Language and model pack

There is no default language. The user picks a dictation language
in the containing app; the language and its model pack are
persisted together in the App Group and validated (language must
belong to the pack) before download or transcription. Missing or
invalid selections surface as typed `AvaTypeError`s mirroring the
FFI error codes (5 unsupported language, 10 no language selected /
detection failed, 11 unknown pack, …), never as a silent fallback.

`AvaTypeBridge` serialises all engine state and FFI calls on a
private serial queue. Model downloads are deduplicated across
concurrent callers and report byte progress through the C progress
callback. A download already inside the native call cannot be
cancelled (the C ABI has no cancellation); `requestCancelDownload`
only guards against starting stale work, and the UI ignores stale
results when the selection changes mid-download.

## Building

```sh
cd apps/ios
xcodegen generate
```

`MARKETING_VERSION` / `CURRENT_PROJECT_VERSION` in `project.yml`
are placeholders (`0.1.0` / `1`) until the release bump. The
SDK-conditional `LIBRARY_SEARCH_PATHS` (device vs. arm64 simulator)
must be preserved.

## App Group failures are explicit

The model directory, language/pack selection and pending-text slot
all live in the App Group (`group.app.avatype`, entitled in both
targets). If the container or shared defaults are unavailable
(missing/mismatched entitlement or provisioning, or Full Access off
for the keyboard), `AvaTypeBridge` throws
`AvaTypeError.appGroupUnavailable` and the app/keyboard show it —
there is no silent fallback to Application Support and no silent
no-op write. The transcribed text stays on screen for copy/share
when the handoff fails. This is code-reviewed only: no Xcode is
available in the dev environment, so it is uncompiled locally and
must be verified by CI (simulator) and on a physical device (see
`DEVICE_TESTING.md` at the repo root).
