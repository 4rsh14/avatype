# AvaType for Android

Voice-dictation keyboard (IME) plus containing app. This is **not a
full QWERTY keyboard**: it offers dictation, backspace and space;
switch to another keyboard for typing.

## Dictation model: batch, not live

Transcription is **batch mode** — record, stop, then the complete
recording is transcribed on-device. There is no live or streaming
transcription and no partial results while speaking.

- One recording is capped at 120 seconds; at the cap, recording
  stops and transcription of the captured audio begins.
- Only one recorder (activity or IME) can capture at a time.
- Audio is held in memory only and never persisted.

## Lifecycle: no foreground service

No foreground service is implemented and no
`FOREGROUND_SERVICE` / `FOREGROUND_SERVICE_MICROPHONE` permission is
declared. Recording only happens while the activity or the IME is
visible. Pausing the activity or finishing input in the IME
discards the partial recording instead of continuing to record
unseen.

## Language and model pack

There is no default language. The user picks a dictation language
in the containing app; the language and its model pack are persisted
together and validated (language must belong to the pack) before
download, engine creation or transcription. The IME only cycles
languages within the already-selected pack. Missing or invalid
selections surface as typed errors (FFI codes 5/10/11), never as a
silent fallback.

Model-pack downloads are deduplicated across concurrent callers.
The Android JNI `ensureModel` call has no progress or cancellation
callback, so the UI shows indeterminate progress only (no invented
percentage), a download already inside the native call cannot be
cancelled, and failures surface the core's last-error code/message
(`Native.lastErrorCode()` / `Native.lastErrorMessage()`).

## Building

The Gradle wrapper is committed; a clean checkout builds with:

```sh
cd apps/android
./gradlew assembleDebug
```

(Gradle 9.9.4, distribution SHA-256 pinned in
`gradle/wrapper/gradle-wrapper.properties`.)
