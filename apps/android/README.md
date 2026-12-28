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

## targetSdk: deliberately 34 (compileSdk 36)

`targetSdk` stays at **34** for now. This is a decision, not an
oversight:

- No Google Play publication is authorized, so Play's target-API
  deadline is not a reason to ship an unverified behaviour change.
  Sideloaded/self-signed APKs install and run fine at 34 on
  Android 15/16.
- The main Android 15 (targetSdk 35) behaviour change that affects
  this app is **enforced edge-to-edge**: the activity content is
  drawn behind the transparent status/navigation bars. Neither
  `MainActivity` (programmatic `ScrollView` + root padding) nor the
  IME input view currently applies window-insets padding, so at 35
  the title/status area and the bottom controls would sit under
  the system bars. The other 35 changes do not apply here: there
  is no foreground service (so no FGS type/timeout restrictions),
  no media/photo-picker use, no boot receiver.
- There is no Android SDK/emulator or physical device in the dev
  environment, so the edge-to-edge result cannot be verified yet.
  Raising blind risks exactly the class of "shipped broken on the
  phone" failure this project has already had.

To raise to 35 later, in one change, with verification:

1. `MainActivity`: call
   `WindowCompat.setDecorFitsSystemWindows(window, false)` (or
   `enableEdgeToEdge()`) and add a
   `ViewCompat.setOnApplyWindowInsetsListener` on the root that
   adds the system-bar insets to the existing base padding
   (do not just add insets on top of the current layout while
   still targeting 34 — that double-pads).
2. IME input view: same insets listener, at minimum the bottom
   (navigation-bar) inset, so the mic button row is not obscured;
   verify with both gesture and 3-button navigation.
3. Check status/navigation bar icon contrast against the dark
   theme (`windowLightStatusBar=false` already set; navigation
   bar appearance needs the same check).
4. Bump `targetSdk = 35`, then verify on an Android 15+ emulator
   **and** a physical device: app top/bottom spacing, IME bottom
   row, rotation, dictation start/stop, and the recording bar.
   Label the evidence emulator/physical in the commit/PR.
5. Only then consider 36 (Android 16 removes the
   `windowOptOutEdgeToEdgeEnforcement` opt-out and adds
   large-screen orientation/resizability rules; the programmatic
   layouts should be checked on a tablet/foldable form factor).

## Download cancellation: no UI button (by design, for now)

There is deliberately no Cancel button for model downloads: the
JNI `ensureModel` call has no cancellation or progress callback,
so a button could not stop a download already inside the native
call. `EngineHolder.requestCancelDownload()` exists but currently
has **no UI caller**; it only guards against starting stale work
if wired up later. If the core FFI gains real cancellation, wire
the button to it and update this section. Until then the honest
UI is indeterminate progress plus ignoring stale results when the
selection changes mid-download (already implemented).

Physical-device verification steps live in `DEVICE_TESTING.md`
at the repo root; nothing there is physical-verified until run
and recorded as such.
