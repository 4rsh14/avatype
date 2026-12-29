# AvaType for Android

Voice-primary keyboard (IME) plus containing app: dictation on
top, a full Persian/English typing keyboard underneath (0.5.0) —
suggestions, clipboard history, emoji. See
`docs/en/android-keyboard.md`.

## Dictation model: live streaming, batch fallback

Dictation is **live**: audio chunks feed a streaming session in
the Rust core (one language per session, from the selected pack)
while the user speaks. The IME shows the partial transcript as
composing text in the focused field and commits the final text
on stop; the app shows the live partial and the final text. An
animated recording bar (pulsing dot, microphone level bars,
elapsed timer) shows recording / transcribing / inserted states
in both. If a streaming session cannot be opened or fails
mid-recording, dictation falls back to **segmented batch mode**
and the UI says so.

- No fixed recording cap (the old 120 s limit is gone): user
  max duration (2/5/10/30 min or unlimited, default unlimited)
  plus a 512 MB storage guard. Audio is captured in 30 s
  segments with 2 s overlap, bounded memory; segment temp
  files in the app cache are batch-fallback insurance only and
  are deleted untranscribed when streaming succeeds, on cancel,
  and swept after crashes. Segment transcripts merge with
  overlap-word removal (`TranscriptMerge`, Kotlin-side; no FFI
  merger is exposed to Android yet).
- Pause/resume (paused audio discarded), elapsed status, and
  interruption recovery: audio-focus loss or a mid-recording
  mic error stops cleanly and keeps the transcript so far.
- Only one recorder (activity or IME) can capture at a time.

## Lifecycle: no foreground service

No foreground service is implemented, no overlay
(`SYSTEM_ALERT_WINDOW`) permission is used — the recording bar is
an ordinary in-window view — and no
`FOREGROUND_SERVICE` / `FOREGROUND_SERVICE_MICROPHONE` permission is
declared. Recording only happens while the activity or the IME is
visible. Pausing the activity, finishing input in the IME, or
hiding the IME window discards the partial recording (clearing
any composing text) instead of continuing to record unseen.
The app and IME use the 0.4.0 tokens: dark by default
(background `#101117`, surface `#191A24`, accent `#A78BFA`,
recording mint `#5EEAD4` only for the recording state and the
voiceprint waveform motif), with light (`#F8F7FB` / `#7657C8`)
and system options in Settings. Touch targets are at least
44dp; radii are 16–20dp.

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

## Download confirmation and cancellation

Model downloads never start silently: selecting a language whose
pack is not installed first asks, showing pack, size and covered
languages (Home download action, Models dialog, onboarding
button). Progress is indeterminate — the JNI call reports no
percentage and none is invented. Cancellation is real:
`EngineHolder.requestCancelDownload()` uses the native cancel
token (cooperative, partial files stay for resume, error code 9)
and is wired to Cancel buttons on Home/Models. A selection
change mid-download does not auto-download the new pack; it
needs its own confirm.

Physical-device verification steps live in `DEVICE_TESTING.md`
at the repo root; nothing there is physical-verified until run
and recorded as such.

## 0.4.0: tabs, onboarding, interface language, share target

Home (voice-first state card: dictation language, model,
microphone, keyboard; recent transcript), History (local-only
transcripts, keep-history toggle defaulting on like desktop,
cap 100, audio never stored), Models (searchable 73 languages),
Settings (appearance / interface language / dictation /
history & privacy / about, mirroring desktop sections).
First-run onboarding is skippable at every step and adaptive;
returning users (anyone with a dictation language already
selected) are never forced through it.

Interface language is Persian/English/Arabic, resolved by the
pure `LocaleResolver`: explicit in-app choice > per-app language
(Android 13+ `locales_config.xml`, AppCompat below that) >
system locale list > dictation language > English. Country,
SIM, IP and timezone are never consulted. Strings live in
`values/` + `values-fa/` + `values-ar/` with plurals;
`python3 apps/android/scripts/check-strings.py` verifies parity.
RTL for fa/ar, LTR for en, first-strong direction for mixed
transcript text. JVM unit tests cover the resolver and the
history codec (`app/src/test/`).

Share target: `ACTION_SEND` `text/plain` opens a preview;
explicit confirmation saves to History, or copy/discard.
Android stays media-free in 0.4.0 — no subtitle/translation
conversion, PDF or OCR handling on Android.

IME lifecycle: finishing input, hiding the window or switching
editor discards the partial recording and clears composing
text; editor identity is checked before every partial/commit.
Rotation recreates the input view (and, via `configChanges`,
keeps the activity) without discarding dictation. Leaving
during transcription discards the result — the documented
trade-off of no foreground service. No new permissions were
added in 0.4.0 or 0.5.0.

## 0.5.0: full keyboard + long recording

Modular Keyboard Core (pure layouts/shift/editor-policy/
suggestions/clipboard/emoji/segment-merge logic, JVM unit
tests in `app/src/test/`) with Android view/service glue.
Bundled fa/en wordlist assets total ~9.4 KB; emoji are a static
in-code set. Password fields disable voice, suggestions and
clipboard capture; sensitive clips are refused. Keyboard
height, suggestion/clipboard toggles, personal dictionary and
max dictation length live in Settings. Evidence is
compiled/unit only until physical-device testing runs.
