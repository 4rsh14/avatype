# Voice-typing core (0.5.5)

The shared Rust core pieces shells use for streaming dictation.
Everything here is offline, deterministic and unit-tested; no cloud,
account or telemetry is involved.

## Text synchronization (`text_sync`)

Streaming hypotheses revise themselves. Instead of rewriting the
whole region on every partial, shells feed each hypothesis (full
region text: committed prefix + provisional tail) to a
`TextSynchronizer` together with what the editor actually contains,
and apply the returned decision:

- `update` — one minimal range replacement (common prefix/suffix
  diff, cut points snapped to grapheme boundaries so combining
  marks, ZWNJ-joined Persian words, emoji modifiers and CRLF are
  never split). Offsets come in chars, UTF-8 bytes and UTF-16 code
  units (Android `Editable`).
- `no_change` — duplicate hypothesis; do nothing (no flicker).
- `fallback` — minimal update is unsafe (user edited inside the
  region, editor cleared/focus lost, or a partial revised committed
  text). The decision always carries the text still to deliver;
  recognized text is never silently dropped.
- `frozen_preview` / `append_new` — after a user edit the region is
  frozen: partials are preview-only, and the final remainder is
  appended as a new insertion so the user's edit is untouched.

User text typed before/after the region is adopted as protected and
preserved around every update. Revisions are monotonic; stale
hypotheses are ignored.

FFI/JNI: `avatype_text_sync_create/apply/reset/free`, Kotlin
`Native.textSyncCreate()`, `textSyncApply(sync, kind, text,
editorText)` returning the decision as JSON (`kind`: 0 partial,
1 commit, 2 final, 3 replace), `textSyncReset`, `textSyncFree`.

## Session configuration (`session_config`)

One serializable `SessionConfig` (stored in `Settings.voice`;
older settings files load with defaults):

- `VadConfig` — speech on/off hysteresis thresholds (defaults
  0.5/0.35, the pack defaults; prefer the loaded pack's own
  thresholds), minimum speech confirmation, short-pause vs
  end-of-speech silence (the auto-stop timeout; 0 disables),
  no-speech timeout, long-speech segment length, pre-roll.
  `VadTracker` is the pure state machine shells feed Silero
  probabilities (32 ms chunks) to get `SpeechStart`, `ShortPause`,
  `EndOfSpeech`, `SegmentBoundary`, `NoSpeechTimeout` events with
  identical semantics on every platform.
- `DecodeConfig` — two-stage decoding: streaming partials are
  greedy; `final_beam` (1..=16) drives full-context re-decodes and
  the final pass. Presets: `low_end` (greedy + low-CPU refreshes),
  `balanced` (beam 4, the upstream default), `accurate` (beam 8).
  Beam width is a per-device benchmark knob (latency/CPU vs
  quality), not a constant. `FinalPassOptions` adds final-pass
  enable/beam override, paragraph mode and Persian normalization.
  Engine entry points: `session_configured`, `transcribe_configured`;
  FFI/JNI: `avatype_stream_create_configured`,
  `Native.streamCreateConfigured(engine, lang, finalBeam, lowCpu)`.

## Paragraphs (`paragraph`)

TinyPar inserts paragraph breaks inside the decoder when a pack
ships a `.tpar` file. The deterministic layer is the
always-available counterpart (final pass, batch transcripts, packs
without `.tpar`): it only decides where `\n\n` goes between
sentences — existing breaks respected, minimum sentence/character
size, maximum-size cap, Persian/English discourse markers
(«اما»، «در نتیجه»، "However", …) and pause timings. Sentence text
is never rewritten, so punctuation, ZWNJ, RTL order and mixed
fa/en content survive verbatim. `apply_paragraphs` is idempotent.

## Persian regression suite

`crates/avatype-core/tests/persian_regression.rs` pins punctuation,
ZWNJ, fa/ar normalization distinctions, mixed fa/en technical
terms, numbers/dates in all three digit sets, sentence boundaries,
RTL streaming insertion and Unicode edge cases against the public
core API.
