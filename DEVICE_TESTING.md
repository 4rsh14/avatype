# AvaType physical-device testing checklists

Precise checklists for verifying AvaType on real hardware. CI
(compiled / unit / integration / emulator) evidence is **not**
physical-device evidence; this file exists so the two are never
confused.

## Evidence status (honest label)

**None of the checks below has been physical-verified yet**,
except Arshia's 0.2.1 attempts, which found real bugs:

- Android: installing the then-unsigned release APK failed with
  "invalid package" (fixed in the release process: releases now
  contain only a signed release APK and/or a clearly labelled
  debug-signed testing APK; never an unsigned APK/AAB).
- Linux desktop: dictation worked inside the app, but text
  insertion worked in no other app (the insertion matrix below
  is exactly what still needs verifying, per session type).

Everything else in this file is **untested on a physical device**
until someone runs it and records the result. Do not mark a
platform "supported" from a green CI run alone.

## How to record results

For each run, note: date, app version + commit, device model,
OS version, install artifact (file name + signing type), model
pack, and for every item pass / fail / blocked with what actually
happened (exact error text, screenshot if useful). A fail is a
useful result; record it, don't retry until it passes and then
record only the pass. Label the evidence level in any report or
commit message: `physical` only for items actually run on the
device in hand.

Conventions: each item has **Steps**, **Expected**, and a
checkbox. Tick the box only when the expected result was
observed on the device.

---

## Android (physical device)

Prerequisites: a signed release APK (self-signed; certificate
SHA-256 fingerprint in `docs/en/platforms.md`) **or** the
release's `-android-debug-installable-for-testing.apk`
(debug-signed, testing only). Since 0.5.1 the debug build is a
separate app (**AvaType Debug**, `app.avatype.debug`) that
installs alongside the signed release, so the two no longer
block each other; note which one you enabled as keyboard. Only
a pre-0.5.1 debug install (as `app.avatype`) must be uninstalled
once — losing its app data — before the signed APK installs. Never test with an unsigned APK — Android cannot
install it ("invalid package") and that failure says nothing
about the app. Note which artifact you used.

### A1. Install (signed APK)

- Steps: if a pre-0.5.1 debug build is installed as
  `app.avatype`, uninstall it once first (its app data is lost);
  a 0.5.1+ AvaType Debug install may stay. Install the signed APK
  (allow install-from-this-source if prompted). Launch it.
- Expected: install succeeds without "invalid package" /
  signature-conflict errors; the app opens to the language list
  with no language pre-selected and a prompt to choose one.
- [ ] Pass

### A2. Install (debug testing APK, if used)

- Steps: install the
  `-android-debug-installable-for-testing.apk` (since 0.5.1 it
  installs alongside the signed build as **AvaType Debug**; no
  uninstall needed). Launch AvaType Debug and enable its
  keyboard entry if testing the IME.
- Expected: same as A1, in the separate Debug app. Record that
  results are from the debug-signed artifact.
- [ ] Pass

### A3. First language + model download

- Steps: with internet on, select فارسی (fa) in the recommended
  en-fa pack. Watch the row/status during download. Then select
  English (en) in the same pack.
- Expected: indeterminate progress only (no invented percentage);
  the row changes to Downloaded with the pack size; switching
  fa↔en inside the already-downloaded pack needs no new download;
  the mic button becomes enabled and status says the model is
  ready / works offline.
- [ ] Pass

### A4. Enable the IME

- Steps: tap "فعال‌سازی کیبورد آواتایپ" (or Settings → Languages &
  input → On-screen keyboard) and enable AvaType. Open a notes /
  messaging app, focus a text field, switch keyboards to AvaType
  (globe key / keyboard switcher).
- Expected: the AvaType voice keyboard appears (mic button,
  language pill, backspace, space — not a QWERTY keyboard),
  status shows ready, mic enabled. It must not still say "open
  the app first" after A3.
- [ ] Pass

### A5. Persian dictation in the IME (streaming partials)

- Steps: in the target app's field, tap 🎙, say a full Persian
  sentence (10+ seconds), watch the field while speaking, tap
  ⏹ to stop.
- Expected: partial text appears in the field as composing text
  and updates while speaking; on stop the final text is committed
  once (no duplicated partial + final), punctuation/spacing look
  sane, recording bar shows recording → transcribing → inserted,
  edit buttons are disabled while dictating and re-enabled after.
- [ ] Pass

### A6. English dictation in the IME

- Steps: cycle the IME language pill to English, dictate an
  English sentence, stop.
- Expected: same as A5, in English; language pill shows the
  selected language and the choice persists after closing and
  reopening the keyboard.
- [ ] Pass

### A7. Dictation in the containing app

- Steps: in the AvaType app, dictate fa and en sentences.
- Expected: live partial in the result area while speaking,
  final text on stop, status/bar states correct, mic button
  returns to "شروع گفتن" and is enabled for the next dictation
  (a second dictation immediately after must also work).
- [ ] Pass

### A8. Microphone permission denial

- Steps: fresh install (or revoke the mic permission in system
  settings). In the app, tap the mic and deny the permission.
  Then open the IME in another app and tap its mic. Then grant
  the permission in system settings and dictate again.
- Expected: denial shows an explicit message (not silence, not a
  crash); the IME tells you to grant the permission in the app
  instead of a generic mic error or silent empty recording;
  after granting, dictation works without reinstalling.
- [ ] Pass

### A9. 120-second cap

- Steps: start dictating and keep speaking (or play speech) past
  120 seconds, in the IME and once in the app.
- Expected: at ~120 s recording stops by itself, status says the
  cap was reached, transcription of the captured audio begins and
  the final text is committed/shown; the app does not keep
  recording past the cap and does not crash or lose the text.
- [ ] Pass

### A10. App-switch / field-switch mid-recording

- Steps: (a) start dictating in the IME, switch to another app /
  hide the keyboard mid-sentence. (b) start in one text field,
  tap a different field mid-sentence. (c) start in the app,
  press Home mid-sentence, return.
- Expected: recording is discarded (no foreground service, no
  unseen recording), composing text is cleared from the original
  field, no text is committed into the wrong field/app, and the
  next dictation starts cleanly. The system mic indicator turns
  off promptly in every case.
- [ ] Pass

### A11. Model download interrupt / resume

- Steps: pick a not-yet-downloaded pack, start the download,
  then interrupt it: enable airplane mode mid-download (and, in a
  second run, kill the app mid-download). Re-enable internet /
  relaunch and retry. Also switch the selected language
  mid-download.
- Expected: the failure surfaces as an explicit download error
  (no fake "ready", no crash, UI not stuck on "downloading");
  retry resumes/completes and the pack verifies (SHA-256) before
  use; a corrupt/partial pack is never used for dictation;
  switching language mid-download does not mark the wrong pack
  ready. Note: there is no cancel button and a download inside
  the native call cannot be cancelled — that is expected, not a
  pass/fail item.
- [ ] Pass

### A12. Offline mode

- Steps: after A3, enable airplane mode. Dictate fa and en in
  the IME and in the app. Force-stop and relaunch the app, then
  dictate again, still offline.
- Expected: dictation works fully offline after the one-time
  download; no network error, no account/login prompt; the
  selected language/pack and Downloaded state survive relaunch.
- [ ] Pass

### A13. Rotation / resize during dictation

- Steps: rotate the phone mid-dictation in the app and with the
  IME open.
- Expected: no crash; either dictation continues with correct UI
  state or it is cleanly discarded with composing text cleared —
  never a stuck "recording" UI with no audio, and never text
  committed twice.
- [ ] Pass

### A14. Process death

- Steps: dictate once, then force-stop AvaType (or swipe it away
  and use "don't keep activities" if available). Reopen the IME
  in another app and dictate.
- Expected: language/pack selection is remembered, model is not
  re-downloaded, dictation works; no stale composing text from
  the killed process remains in the field.
- [ ] Pass

### A15. Editing keys + RTL

- Steps: with text in the field, use the IME backspace (including
  after an emoji and after Persian text with ZWNJ), space key,
  and dictate Persian into an RTL field and English into an LTR
  field.
- Expected: backspace deletes one character (emoji as one), space
  inserts one space, committed text direction/order is correct in
  both fields.
- [ ] Pass

---

## iOS / iPadOS (physical device)

Prerequisites: there is **no signed IPA** without an Apple
Developer account, and release simulator builds cannot be
installed on a device. Use a sideloaded build (AltStore/SideStore
with a free Apple ID, or a locally signed Xcode build). The app
and keyboard extension must both carry the App Group entitlement
`group.app.avatype` in their provisioning; a mismatch is exactly
what items I1/I5 are designed to expose. Transcription is
**batch-only** (record in the app, stop, then transcribe; no live
partials) — that is the design, not a bug. Keyboard extensions
cannot access the microphone (Apple rule, never bypassed).

### I1. App Group provisioning sanity

- Steps: install the sideloaded build, launch the app, select a
  language (fa), let the model download, force-quit and relaunch.
- Expected: the selection persists across relaunch and the model
  is not re-downloaded. If an explicit "App Group … unavailable"
  error appears, provisioning/entitlements are wrong — record it
  as a fail with the exact message; the app must never silently
  forget the selection or claim success.
- [ ] Pass

### I2. Enable keyboard + Allow Full Access

- Steps: Settings → General → Keyboard → Keyboards → Add New
  Keyboard → AvaType, then open its settings and enable
  "Allow Full Access". In a notes app, switch to the AvaType
  keyboard.
- Expected: the voice keyboard appears (insert button, record-in
  -app button, backspace/space/return/globe — not QWERTY) with a
  "no text ready" status. Repeat once with Full Access **off**:
  the keyboard must show an explicit App Group / Full Access
  error, not silently behave as if no text exists.
- [ ] Pass

### I3. Batch dictation flow (fa + en)

- Steps: in the AvaType app, record a Persian sentence, stop,
  wait for transcription. Repeat in English after switching the
  picker language.
- Expected: no live partials during recording (batch design);
  after stop the transcribed text appears, status says ready,
  copy/share buttons work. Denying the microphone permission
  shows an explicit message; the 120-second cap stops capture
  and transcribes what was captured.
- [ ] Pass

### I4. Pending-text insert

- Steps: after I3, switch to the target app, focus a field,
  switch to the AvaType keyboard, tap "درج متن آواتایپ". Tap
  insert a second time. Also test the "🎙 ضبط در برنامه آواتایپ"
  button.
- Expected: the keyboard status previews the pending text before
  inserting; insert commits it exactly once into the focused
  field; a second insert does not duplicate it (slot consumed,
  status back to "no text ready"); the record button opens the
  containing app, or shows an explicit failure message if it
  cannot.
- [ ] Pass

### I5. Handoff failure is explicit

- Steps: if you can, test a build with a deliberately mismatched
  App Group (or Full Access off, per I2): dictate in the app and
  check both the app status and the keyboard.
- Expected: the app says the keyboard handoff failed and offers
  copy/share with the text still on screen; it never claims the
  text is ready in the keyboard when it is not. The keyboard
  shows the App Group error instead of "no text".
- [ ] Pass

### I6. Offline + relaunch

- Steps: airplane mode on, dictate in the app, insert via the
  keyboard; force-quit both (swipe away the app, switch keyboards
  away and back), dictate again offline.
- Expected: full flow works offline after the one-time model
  download; selection and model survive; no stale pending text
  from before the force-quit is inserted unexpectedly (or, if it
  is still there, it is previewed in the status before insert).
- [ ] Pass

---

## Linux desktop text insertion (physical machine)

Dictation inside the app working is **not** insertion working —
Arshia's 0.2.1 test had exactly that split. Test insertion into
other apps per session type. For every row: focus a text field in
another app (browser, editor, terminal), trigger dictation
(global shortcut on X11; compositor-bound
`avatype-desktop --toggle` on Wayland), speak, stop, and record
whether the text was **inserted**, **clipboard-only with an
explicit notice**, or **lost/silent** (the last is always a
fail). Also verify the transcript remains visible in the app /
history for manual copy in the clipboard-only case, and that the
user's previous clipboard content handling is as documented.

### L1. X11 session

- Steps: log into an X11 session. Dictate into a browser field, a
  text editor, and a terminal. Test Alt+Space global shortcut.
- Expected: shortcut toggles dictation from any app; final text
  is inserted into the focused field in each app.
- [ ] Pass

### L2. Wayland + wl-copy only

- Steps: Wayland session (note compositor: Hyprland / KDE /
  GNOME + version), `wl-clipboard` installed, `wtype`/`ydotool`
  absent. Bind a compositor shortcut to
  `avatype-desktop --toggle`. Dictate into another app.
- Expected: shortcut works via the compositor binding; insertion
  result is recorded honestly (inserted vs clipboard-only with
  explicit notice). No silent loss.
- [ ] Pass

### L3. Wayland + wtype

- Steps: as L2, with `wtype` installed (note compositor; wtype
  needs virtual-keyboard protocol support, e.g. wlroots-based —
  GNOME/Mutter is expected to differ, record what happens).
- Expected: text is typed into the focused field where the
  compositor supports it; where it does not, clipboard-only
  fallback with explicit notice. Record per compositor.
- [ ] Pass

### L4. Wayland + ydotool

- Steps: as L2, with `ydotool` installed and its daemon
  (`ydotoold`, uinput permissions) set up as documented. Dictate
  into another app. Repeat with the daemon stopped.
- Expected: with the daemon running, text is inserted; with it
  stopped, clipboard-only fallback with explicit notice, no hang
  and no silent loss.
- [ ] Pass

### L5. Wayland with none of wl-copy / wtype / ydotool

- Steps: Wayland session, none of the three tools installed.
  Dictate into another app.
- Expected: clipboard-only fallback (or, if even that is
  impossible in the session, an explicit error), a visible notice
  that the transcript was copied/not inserted, transcript visible
  in app/history. This is a documented platform limit — the pass
  criterion is honesty, not insertion.
- [ ] Pass

### L6. Desktop basics around insertion

- Steps: mic permission/device selection, fa + en dictation with
  live partials in the app, cancel mid-dictation (`--cancel` /
  UI), tray behaviour, dictating with no field focused.
- Expected: partials stream in the app; cancel discards without
  inserting; no-field-focused does not type into a random window
  or lose the transcript silently.
- [ ] Pass

---

## Reporting template

```text
Date:
Tester:
App version / commit:
Artifact (file name, signing):
Device / OS (or Linux distro + session + compositor):
Model pack(s):
Items run: A1..A15 / I1..I6 / L1..L6 (list)
Pass:
Fail (item, exact observed behaviour, error text):
Blocked (item, why):
Evidence label: physical
```
