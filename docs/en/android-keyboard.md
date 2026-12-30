# Android keyboard and long recording (0.5.1)

AvaType's Android keyboard is **voice-first with a full typing
keyboard underneath**. The big Speak button stays on top; below
it is a complete Persian/English keyboard so editing no longer
means switching keyboards. While recording, the typing keyboard
collapses and Pause/Cancel take its place.

Evidence label: **compiled + unit-tested** (pure logic). No
emulator or physical-device verification yet — Arshia's Galaxy
A52s test is still pending, so nothing here is claimed to work
on real hardware until that happens.

## Implemented

### Typing keyboard

- **English QWERTY** and **standard Persian** (ض ص ث ق … order)
  layouts, RTL-correct for Persian. Dedicated **ZWNJ**
  (نیم‌فاصله) key; shifted Persian forms آ ژ ؤ ئ ة ي ك ى ء إ أ
  and vowel marks.
- Fast fa/en switching: globe key or long-press on the spacebar.
  The last layout is remembered; first run follows the
  interface language.
- Shift (one-shot) and caps lock (double-tap), backspace with
  long-press repeat (deletes selection, then code points so
  emoji delete whole), enter that honors the field's editor
  action / multiline flag.
- Numbers/symbols layer: digits (long-press = Persian digits ۱–۰;
  long-press any letter for its shifted form),
  Latin punctuation and Persian punctuation (؟ ، ؛ « » ٪)
  side by side. Number/phone/date fields open on symbols.
- Cursor keys in the smart strip and **spacebar-drag** cursor
  movement (visual left/right, the standard behaviour).
- **Suggestions**: strip with bundled Persian + English
  wordlists (assets, ~9.4 KB total), prefix completion plus
  simple edit-distance spelling correction, Arabic ي/ك folded
  to ی/ک, ZWNJ-insensitive matching. Personal dictionary:
  tap "+ word" to add; stored locally, capped at 500, clearable
  in Settings. Can be turned off in Settings.
- **Clipboard history**: local-only panel, capped at 30 entries
  / 4,000 chars each, tap to paste, long-press to delete,
  clear-all in the panel and Settings. Turning it off erases
  it. See privacy rules below.
- **Emoji picker**: 8 bundled categories (~240 emoji, no
  network), recent emoji stored locally (cap 32).
- **Height** (compact/normal/tall) and theme (dark default,
  light/system) settings live in the app's Settings tab.
- **0.5.1 redesign**: one smart top strip — suggestions while
  typing, toolbar actions (clipboard, emoji, cursor,
  settings) otherwise, and always the toolbar in password
  fields — instead of two stacked rows. Real key surfaces
  with distinct letter/function fills, elevation, ripple and
  pressed states, a key-preview popup on letter keys, vector
  icons instead of text glyphs, long-press shifted-form
  hints on Persian/symbol keys, and modern bottom-row /
  spacebar proportions. Colours follow Material You dynamic
  colour on Android 12+ (framework `system_*` resources, no
  bundled Material library), with the AvaType near-black dark
  palette as the default fallback and a light palette.
  Emoji/clipboard panels match the same tokens. Visual QA
  was done on labelled replica renders (fa/en, dark/light);
  on-device verification is still pending, as above.

### Long recording

- The fixed **120-second cap is gone**. Max dictation length is
  a setting: 2 / 5 / 10 / 30 minutes or **unlimited**
  (default), always with a **storage guard** (512 MB of segment
  audio, ≈4.5 h) so an unlimited recording cannot fill the
  phone. Hitting either limit stops cleanly and transcribes.
- Audio is captured in **30-second segments with 2 seconds of
  overlap**; memory stays bounded (one segment at a time) no
  matter how long you speak. Live streaming partials remain
  the primary path; segments are kept as temp files in the app
  cache purely as batch-fallback insurance and are deleted
  untranscribed when streaming succeeds, on cancel, and swept
  if a crash leaves them behind (>1 h old).
- If streaming fails at any point — start or an hour in —
  segments transcribe chunk-wise in the background while you
  keep speaking, and the final text merges segment transcripts
  with overlap-word removal, so boundary words are neither
  duplicated nor lost. This merge is implemented in Kotlin
  (`TranscriptMerge`, unit-tested); no FFI merger is exposed to
  Android yet.
- **Pause/resume**: paused audio is discarded and the elapsed
  clock stops; the mic stays open (system indicator on) for
  instant resume. Elapsed time shows in the status line.
- **Interruption recovery**: audio-focus loss (a call, another
  recorder) or a mid-recording mic error stops cleanly and
  keeps the transcript so far instead of discarding it.
- No foreground service and no new permissions: recording
  still only happens while the app or keyboard is visible;
  leaving discards the partial recording.

### Privacy by field

- **Password fields** (text/number/web password): voice
  dictation, suggestions and clipboard capture are **off**;
  typing still works. A spoken password must never land in
  composing text, history or a transcript.
- **No-suggestions, email, URI, number, phone and date
  fields**: no suggestion strip; field text is not read.
- Clipboard capture refuses clips the source app marked
  sensitive (`EXTRA_IS_SENSITIVE`, Android 13+) and anything
  copied while a password field is focused. On older Android
  versions without sensitive marking, a copied password from
  another app can still enter history — the toggle and
  clear-all are the controls; this limitation is stated, not
  hidden.
- Everything is local: no account, no sync, no telemetry.
  Typed text is used in memory for suggestions only and is
  never stored (except words you explicitly add to the
  personal dictionary).

## Experimental

- Spacebar-drag cursor and long-press-space language switch
  (implemented, not yet device-verified).
- Segment batch fallback quality at boundaries depends on the
  model; the merge logic is unit-tested, real long-form
  accuracy is not yet measured on device.

## Planned (not implemented, no fake UI)

- Swipe/gesture typing.
- Personalization/learning from typed text (deliberately not
  collected), custom layouts, Arabic typing layout (interface
  language ar exists; keyboard layouts are fa/en).
- Progressive insertion of segment transcripts during
  recording (currently accumulate-then-commit once, which is
  safer for cancel/editor changes).
- Clipboard images/files (text only).

## Activation

1. Open AvaType, pick a dictation language and download its
   model pack, allow the microphone.
2. Settings → enable the AvaType keyboard in Android keyboard
   settings, then switch to it in any text field.
3. Speak, or type. The globe key switches fa/en; the strip
   icons open clipboard history, emoji and AvaType settings
   (height, suggestions, clipboard, max dictation length).
