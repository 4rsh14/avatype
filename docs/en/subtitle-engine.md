# Subtitle engine (0.3.0)

The subtitle engine in `crates/avatype-media` turns word-timestamped
transcripts into timed cues, and imports/exports subtitle files.
It is pure data transformation — no FFmpeg, no network, no platform
APIs — which is why it is the one 0.3.0 component kept
WASM-compatible (see [wasm-investigation.md](wasm-investigation.md)).

## Cue model

- A cue is: index, start and end as **integer milliseconds**, text,
  and optional speaker/style fields reserved for later use.
- Integer milliseconds everywhere: no floating-point drift, exact
  round-tripping through SRT/WebVTT/JSON.
- Invariants enforced on construction and edit: end > start, cues
  sorted by start, no negative times. Overlapping cues from imported
  files are preserved on parse and reported, not silently rewritten.
- Cue text cleanup reuses core text rules (fa/en spacing, RTL
  detection); RTL cue text is stored in logical order.

## Profiles

Cue building from words is governed by a profile — maximum cue
duration, maximum characters per line, maximum lines, minimum gap,
and how aggressively to break on punctuation/pauses:

| Profile | Intended use |
|---|---|
| `movie` | Film/TV dialogue: longer cues, two lines, readability first |
| `education` | Lectures/lessons: sentence-aligned cues, generous duration |
| `general` | Default balance for arbitrary media |
| `short-form` | Vertical/short video: short cues, few words per cue |

Profiles change cue segmentation only; they never change the
underlying word timestamps, so re-profiling a transcript is lossless
with respect to the recognition result.

## Import and export

Implemented in 0.3.0:

- **SRT** — export and parse.
- **WebVTT** — export and parse (cue timings and text; styling
  blocks are not generated).
- **TXT** — export (plain transcript text, optionally with
  timestamps); parse as untimed text is not meaningful and is not
  offered as subtitle import.
- **JSON** — export and parse of the full cue model (the lossless
  interchange format between AvaType tools, including MCP).

**ASS-ready design, ASS editor later**: the cue model carries the
fields ASS needs (style, speaker) so an ASS exporter/editor can be
added without a model migration, but 0.3.0 does not ship an ASS
editor and does not claim full ASS round-tripping. Treat ASS as
unsupported in 0.3.0 unless a specific build's release notes say
otherwise.

## Editing

- Edit a single cue's text and/or timing (`edit_subtitle_cue` in
  MCP; cue list editing in Media Studio). Edits are validated
  against the invariants above.
- Translation replaces cue text only; timing, order and count are
  immutable through translation (see
  [media-processing.md](media-processing.md)).
- Bilingual subtitles are produced by combining an original and a
  translated cue set with identical timing.

## Honest limits

- Cue segmentation is heuristic (pauses, punctuation, length caps);
  it is not a professional subtitling QC pass. Reading-speed rules
  beyond the profile caps are not enforced.
- No diarization: speaker fields exist in the model but 0.3.0 does
  not detect speakers, so cues are unlabelled unless imported that
  way.
- Imported styling (SRT font tags, WebVTT classes) is not preserved
  through an export round-trip in 0.3.0.
