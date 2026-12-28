# AvaType for Android

Voice-dictation keyboard (IME) plus containing app. This is **not a
full QWERTY keyboard**: it offers dictation, backspace and space;
switch to another keyboard for typing.

## Dictation model: live streaming, batch fallback

Dictation is **live**: audio chunks feed a streaming session in
the Rust core (one language per session, from the selected pack)
while the user speaks. The IME shows the partial transcript as
composing text in the focused field and commits the final text
on stop; the app shows the live partial and the final text. An
animated recording bar (pulsing dot, microphone level bars,
elapsed timer) shows recording / transcribing / inserted states
in both. If a streaming session cannot be opened or fails
mid-recording, dictation falls back to **batch mode** — the
complete recording, kept in memory in parallel, is transcribed
on-device after stop — and the UI says so.

- One recording is capped at 120 seconds; at the cap, recording
  stops and transcription of the captured audio begins.
- Only one recorder (activity or IME) can capture at a time.
- Audio is held in memory only and never persisted.

## Lifecycle: no foreground service

No foreground service is implemented, no overlay
(`SYSTEM_ALERT_WINDOW`) permission is used — the recording bar is
an ordinary in-window view — and no
`FOREGROUND_SERVICE` / `FOREGROUND_SERVICE_MICROPHONE` permission is
declared. Recording only happens while the activity or the IME is
visible. Pausing the activity, finishing input in the IME, or
hiding the IME window discards the partial recording (clearing
any composing text) instead of continuing to record unseen.
The app and IME use the project-site theme: dark blue-black
background (`#0e1217`), panels (`#151a21`), borders (`#303947`),
near-white text (`#ecf1f7`) and a turquoise accent (`#42ddf4`).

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
