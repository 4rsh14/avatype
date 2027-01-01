# ASR speech-recall audit and fixes (post-0.5.7)

Scope: the speech-to-subtitle path as shipped in v0.5.6 (the
`crates/` tree is identical between v0.5.6 and v0.5.7, verified by
diff). This page records where dialogue could be lost, what changed,
and what was actually measured. It does not claim real-media
accuracy: there are still no original-language reference subtitles
for real media in the repo, and judging English recognition against
Persian subtitles translated back to English would measure
translation noise, not ASR.

## Root causes found (code-confirmed)

1. **Double VAD filtering.** The media segmenter
   (`crates/avatype-media/src/pipeline.rs`) kept speech above
   `0.7 * vad_off` (≈0.245 for the default pack), but inside every
   segment TinyASR re-ran Silero with hysteresis
   `vad_on=0.5 / vad_off=0.35` (`crates/tinyasr/src/file.rs`,
   `heard_to`/`speech_from`). Quiet dialogue the outer layer
   deliberately kept could never start a piece internally.
2. **Pause compression deleted audio.** `compress`
   (`crates/tinyasr/src/session.rs`) removed the middle of
   "unvoiced" runs longer than 1.6 s from the decoder input —
   exactly where quiet speech over music hides.
3. **No gain normalization** anywhere before either VAD or the ASR
   (`crates/avatype-media/src/media.rs` ffmpeg args have no
   filters), so quiet dialogue stayed quiet for every threshold.
4. **No partial-miss recovery.** The loud fallback only fired when
   VAD found *zero* speech in the whole file. A speechy file with
   missed quiet passages (beginning, music) had no second pass, and
   an empty segment result was accepted silently.
5. **Boundary dedup by end-time only** dropped legit words ending
   inside the 0.6 s left context and kept duplicates ending after
   it. A latent bug also shifted timestamps when context ≠ pad.
6. **Nothing was tunable**: thresholds, pad, merge gap, segment
   cap and context were hardcoded; the CLI silently ignored
   unknown flags (a `--no-vad` typo kept VAD on).
7. **Cue building** assumed ordered words, used the last word's
   end, never merged flash cues, and could fail validation after
   the transcript was saved. No confidence signal reaches callers
   (`Word` has no logp), so no hallucination gate was possible.

## Changes

- TinyASR: `Transcription::set_vad_thresholds(on, off)` and
  `Options.vad_thresholds` override the model hysteresis;
  `set_keep_pauses(true)` decodes all audio instead of
  pause-compressing. Live dictation defaults are unchanged.
- Media defaults: outer threshold factor 0.4 (was 0.7), pad 1.0 s
  (was 0.6 s), split context 2.5 s (was 0.6 s), inner VAD matched
  to the outer threshold, keep-pauses on, per-segment RMS gain
  normalization on (peak-limited, max +24 dB).
- Recovery pass: the segmenter records per-second max VAD
  probability/RMS and emitted ranges; loud or uncertain
  (p > 0.08) unsegmented ranges are re-decoded with gain + a low
  inner threshold and merged with text+time dedup. Cost-capped at
  min(25% of file, 10 min). Recovery words pass a hallucination
  gate (inside the gap, no repeated-token loops).
- Empty-but-audible segments retry once with gain + low threshold.
- Boundary dedup is text+time aware; assembly sorts words and
  fixes `end < start`. Cue building sorts words, uses max word
  end, merges flash cues, clamps to media duration.
- Everything is configurable via `PipelineRequest`, CLI flags
  (`--vad-threshold-factor`, `--vad-pad-ms`, `--vad-merge-gap-ms`,
  `--max-segment-s`, `--context-ms`, `--inner-vad-threshold`,
  `--inner-vad-model`, `--no-keep-pauses`, `--no-recovery`,
  `--no-normalize-gain`), agent CLI and MCP arguments. Unknown
  CLI flags are now an error.
- Job results report coverage instrumentation: outer/inner
  thresholds, suspicious gaps, recovery seconds/words,
  empty-segment retries, words per speech-second.
- `RecoveryBackend` trait (`pipeline.rs`) is the optional
  second-pass interface: the built-in backend is TinyASR with
  gain + low threshold. A Whisper/Demucs backend can implement it
  later without becoming a required dependency; it was not added
  now because no weights/tooling exist in this environment and
  RAM headroom does not allow large-v3-turbo here.

## Benchmark (synthetic, labelled)

`benchmarks/make_synthetic_eval.py` builds a fixed set with Piper
TTS (exact reference text and sentence spans): clean fa/en, quiet
−18…−44 dB, speech over music at SNR 10/0/−5 dB, noise, fast,
muffled-quiet, speech at file edges, long-form with quiet
sentences at beginning/middle/end, and silence/music/noise
negatives. `benchmarks/run_media_eval.py` runs the real media
pipeline; `benchmarks/score_subtitles.py` scores WER/CER, word
recall (missed-dialogue rate), insertions, speech coverage and
cue fragmentation. TTS is far easier than real dialogue: this
measures recall/regression behaviour, not real-world accuracy.

Measured 2027-01-01, en-fa pack, 35 items / 442 reference words /
239 s audio, workers=2, engine-threads=1, 4-core VM (wall includes
process start + model load per item):

| Configuration | WER | Word recall | Insertions | Coverage | Wall |
|---|---|---|---|---|---|
| Baseline (old behaviour via `--inner-vad-model --no-keep-pauses --no-recovery`, factor 0.7, no gain) | 6.11% | 95.25% | 6 | 0.922 | 55.9 s |
| Inner-match + keep-pauses + recovery | 6.11% | 95.25% | 6 | 0.923 | 54.0 s |
| + gain normalization | 5.66% | 95.70% | 6 | 0.922 | 55.5 s |
| + factor 0.4 | 5.20% | 96.15% | 6 | 0.922 | 54.4 s |
| Final defaults (+ pad 1 s, context 2.5 s) | 5.20% | 96.15% | 6 | 0.923 | 55.2 s |

Silence/music/noise negatives produced zero words in every
configuration. Runtime is unchanged within noise (RTF ≈ 0.23
including per-item model load); peak RSS was not separately
measured per configuration.

Honest limits: the synthetic set is small and TTS-clean; the
factor/gain defaults are justified by mechanism + this set, not by
real-media evidence. The next step is a real evaluation set with
original-language reference subtitles (or FLEURS/Common Voice
fa/en), timestamp-error/F1 scoring against word-level references,
and only then forced-alignment or a Whisper recovery backend
judged on the same fixed data.
