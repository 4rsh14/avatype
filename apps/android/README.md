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
hiding the IME window stops capture instead of continuing to
record unseen, but recognized text is kept: the provisional
text stays in the field and the best partial is saved to
history (0.5.5; explicit user cancel still discards).
The app, IME keyboard and recording bar use the 0.5.2 theme
system (`ThemeSpec.kt`): pure black by default (background
`#000000`, surfaces `#0A0A0A`/`#141414`, white text, violet
`#A78BFA` only as a small accent, recording mint `#2DD4BF` only
for the recording state and the voiceprint waveform peak; no
purple gradients). Settings → Appearance offers pure-black /
soft-dark / light / system / dynamic (Material You, Android
12+) / custom modes, a curated accent picker plus custom hex
(contrast-checked; the recording colour always stays distinct
from the accent), a live preview, and theme JSON import/export
(format v1, data-only, 64KiB cap, validated before anything is
stored — an invalid import keeps the current theme). Existing
explicit light/system choices are kept on upgrade; explicit
dark and no choice move to pure black. Touch targets are at
least 44dp; radii are 16–20dp unless a custom theme sets them.

## Language and model pack

There is no default language. The user picks a dictation language
in the containing app; the language and its model pack are persisted
together and validated (the pack must cover the language) before
download, engine creation or transcription. The IME only cycles
languages within the already-selected pack. Missing or invalid
selections surface as typed errors (FFI codes 5/10/11), never as a
silent fallback.

A language can be covered by several of the 38 packs (20 are
multi-language; English alone is in en-fa, en-km, en-es-it-pt and
en-ru-uk, Persian in en-fa and fa, Bengali in bn and
gu-bn-pa-si-or-as). `DictationLanguage.packs` lists every covering
pack, smallest download first, and `ModelPacks.resolvePack` picks
the current pack when it covers the language and is installed,
else the smallest installed covering pack, else the smallest
covering download. So selecting English with only en-es-it-pt on
disk reuses that pack with no download, rows show a language as
installed when any covering pack is, and deleting en-fa while
en-km remains keeps English available (Persian then needs the fa
pack). There is no in-app pack-deletion UI; availability is
recomputed from a fresh scan of all 38 packs on launch/resume.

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

`assembleDebug` builds the separate testing app
**AvaType Debug** (`app.avatype.debug`, debug-signed) that
installs alongside the signed release (`app.avatype`) and never
blocks its in-place updates; its IME is a distinct entry in
system keyboard settings. Only a pre-0.5.1 debug install, which
used `app.avatype`, must be uninstalled once (app data lost)
before the signed APK installs. CI runs
`scripts/check-android-install-path.py` on the built debug and
release APKs to keep it that way.

(Gradle 9.9.4, distribution SHA-256 pinned in
`gradle/wrapper/gradle-wrapper.properties`.)

## targetSdk 37 (compileSdk 37, Android 17)

`compileSdk` and `targetSdk` are **37** (Android 17, released
2026-06-16); `minSdk` stays 26 (Android 8). CI installs the
`platforms;android-37.0` platform, build-tools 37.0.0 and NDK r30
(30.0.16248370). An earlier note here claimed the android-37
platform was unreleased; that was wrong — the CI environment
simply did not have it installed.

Behaviour changes audited for targetSdk 35/36/37:

- **Edge-to-edge (35, opt-out removed at 36)** — handled.
  `MainActivity` and `ShareActivity` call
  `WindowCompat.setDecorFitsSystemWindows(window, false)` and pad
  content by the system-bar/display-cutout insets
  (`Insets.kt`); the IME input view pads its bottom row by the
  navigation-bar inset. Both gesture and 3-button navigation are
  covered by the same listener.
- **Predictive back (36)** — handled. No `onBackPressed()` /
  `KEYCODE_BACK` overrides exist; the manifest opts in explicitly
  with `android:enableOnBackInvokedCallback="true"` so Android
  13–15 get the same callback dispatch.
- **16 KB page sizes (35+)** — handled in build, verified in CI.
  Native libs are built with NDK r30 (16 KB ELF alignment by
  default) and AGP 9.5.3 zip-aligns uncompressed `.so` entries;
  the mobile-build workflow runs `zipalign -c -P 16` and checks
  every 64-bit `LOAD` segment alignment is at least 16384.
- **Large-screen orientation/resizability (36, opt-out removed
  at 37)** — no action: no activity locks orientation or
  resizability; layouts are programmatic and scrollable. Tablet/
  foldable rendering is still unverified (no emulator/device
  evidence yet).
- **Foreground-service timeouts/types, BOOT_COMPLETED limits
  (35)** — not applicable: no foreground service, no boot
  receiver.
- **Photo/media permissions, exact alarms, notifications** — not
  applicable: the only permissions are `RECORD_AUDIO` and
  `INTERNET`; no media access, alarms or notifications.
- **Local-network permission, SMS OTP delay, content-capture,
  background-activity-launch hardening (37)** — not applicable:
  no LAN sockets (model downloads are public HTTPS), no SMS
  reading, no `setContentCaptureEnabled` use, and the only
  activity launch from the IME is the containing app on explicit
  user tap.

Verification status: compiled + unit tests + lint in CI.
Emulator (API 37) and physical-device evidence do not exist yet;
edge-to-edge spacing, IME bottom row and dictation on Android 17
still need that check before any "works on Android 17" claim
beyond compiled/unit level.


## Download confirmation and cancellation

Model downloads never start silently: selecting a language with
no covering pack installed first asks, showing the smallest
covering pack, its size and covered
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

## 0.5.5: editor-safe provisional sync, voice states, model UX

Live partials no longer rewrite the whole composing text on
every poll. `TextSync.kt` (pure, JVM-tested) plans a
prefix/suffix diff between the provisional span and each new
partial — and between the last partial and the final — so only
the changed range is replaced. `TextEditorAdapter.kt` applies
the plan over `InputConnection` (batch edit: select the changed
range, commit the replacement, re-mark the span composing).
Editors that refuse a composing region degrade to a managed
committed baseline (same range edits, no underline); editors
that report no candidates range fall back to whole-composing
updates. Provisional text is visually composing where the
editor supports it; committed text is final.

User-edit safety: `onUpdateSelection` reports that cannot be
our own edit (cursor moved into/away from the span, span length
changed by typing) detach sync — the field text becomes the
user's and is never overwritten again; dictation continues into
the live preview and the result is saved to history with an
explanatory status. Content verification (field still ends
with our provisional text) is enabled only after an editor
proves it returns composing text, so editors that hide it do
not false-detach. Editor identity is re-checked on every
partial and on commit: text never lands in a different field.

Fallback/recovery: a failed or empty final decode keeps the
best partial the user already saw (labelled as kept preview);
capture interruption and lifecycle stops preserve committed /
provisional text and save the best partial to history; a
rejected final commit gets at most one whole-commit retry
(only where duplication is impossible) and otherwise saves to
history. No recognized text is silently discarded and there
are no retry loops. The recording bar distinguishes
listening / paused / processing / completed / error in text
(not colour alone), shows a two-line live preview and a
speech/silence indicator, respects reduced motion, and keeps
errors visible with their recovery message. Evidence is
unit-level (pure logic) until emulator/physical runs exist;
Gradle could not run in the authoring sandbox, so CI unit
tests are the first compiled evidence.

Model first-run/management: downloads still never start
without explicit consent (confirm dialog with pack, size,
coverage; onboarding button; Home/Models actions). Progress is
indeterminate (the JNI call reports no percentage and none is
invented) with a working cancel. An interrupted download is
its own visible state — partial files are kept by the core and
Home/Models/onboarding offer Resume; each tap is one bounded
attempt, never an auto-retry loop. Models shows actual on-disk
model storage (shared VAD/LID/TinyPar files counted once),
installed-pack count and free space; rows show
installed-verified / partial / not-downloaded with size and
coverage, and an integrity note (pinned-manifest SHA-256
verification in the core; corrupt/incompatible packs are
rejected, never silently used).

### Persian model bundling: evaluated, not bundled

Bundling the default Persian+English pack in the APK was
evaluated and rejected for now. Numbers from the pinned
manifest (`models/manifest.json`, mirrored in `ModelPacks`):
the `en-fa` pack totals 36,641,314 bytes (36.6 MB:
`en-fa.tzf.gz` 30,111,631 + `silero_vad.onnx.gz` 1,936,861 +
`tinylid.bin.gz` 3,877,996 + `tinypar.tpar.gz` 714,826); the
Persian-only `fa` pack is larger at 42,345,373 bytes (42.3 MB).
The signed 0.5.3 APK is 12.8 MB, so bundling `en-fa` as assets
would grow every install and every update to roughly 49 MB
(about 3.9x) — including for users of the other 71 languages —
and the extracted model would then duplicate that storage on
disk. The consented one-time download (36.6 MB, resumable,
SHA-256 verified, then fully offline) is the better trade for a
lightweight app. Revisit only with on-demand delivery (e.g.
Play asset packs / split installs) that keeps the base APK
small; do not bundle into the universal APK.
