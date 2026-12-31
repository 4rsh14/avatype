# AvaType benchmarks

Two things live here:

- `run.sh` — the original quick wall-time/RSS check on the synthetic
  fa/en samples in `.work/samples/` (not in the repo; Piper TTS
  output). Timing only, no accuracy.
- `run_benchmark.py` — the reproducible accuracy + speed harness:
  WER, CER, real-time factor (RTF) and wall time per utterance, with
  micro-averaged aggregates overall and per language, emitted as
  JSON + a Markdown table. Stdlib-only Python 3.

**No WER/CER numbers for any real language are published yet.**
Recognition quality is not claimed to be equal for all 73 languages,
and no number should be quoted until it comes from a manifest run
described below, with the dataset, split, pack and hardware named.

## Quick start

```sh
cargo build --release -p avatype-cli
./target/release/avatype download-model <pack>   # once, per pack
python3 benchmarks/run_benchmark.py --self-test  # scoring unit checks
python3 benchmarks/run_benchmark.py my-manifest.json --runs 3 \
    --out-json results.json --out-md results.md
```

The harness never downloads models or datasets. Wall time includes
process start + model load (same conditions as `run.sh`); with
`--runs N` the median wall time is reported and the first run's
transcript is scored. RTF = wall time / audio duration (WAV header).

## Manifest format

A JSON list (or `{"entries": [...]}`); `audio` is relative to the
manifest file. See `manifest.example.json`.

```json
[
  {"id": "fa-001", "audio": "samples/fa-001.wav",
   "reference": "سلام دنیا", "language": "fa"},
  {"audio": "samples/en-001.wav", "reference": "hello world",
   "language": "en", "pack": "en"}
]
```

`id` defaults to the audio basename, `language` to `"auto"`, `pack`
is optional and passed to the CLI. Audio should be WAV (the CLI
resamples to 16 kHz mono itself). A missing file, a CLI failure or an
empty reference becomes an explicit error row and a non-zero exit —
never a silent zero.

## Normalization (scoring choices, applied to both sides)

Documented in `run_benchmark.py` and fixed so runs are comparable:
NFC + lowercase; Arabic/Persian letter unification (ي→ی, ك→ک, ة→ه,
ى→ی); Arabic diacritics and tatweel removed; ZWNJ removed by default
(`--keep-zwnj` to score it — Persian compounds are written with and
without it inconsistently, so the default measures words, not
orthographic convention); punctuation → space; whitespace collapsed.
WER = word Levenshtein edits / reference words. CER = character
edits / reference characters, spaces excluded. Aggregates are
micro-averaged (total edits / total reference units).

## Plugging in a real dataset later

The harness is dataset-agnostic: anything that can produce
`{audio, reference, language}` rows works. Candidates, **not**
downloaded or bundled here:

- **FLEURS** (Google, CC-BY-4.0): read speech in 100+ languages,
  including Persian; test split is the usual ASR benchmark choice.
  Attribution required; keep the dataset out of this repo and
  generate the manifest locally from your own copy.
- **Common Voice** (Mozilla, CC0): crowdsourced, very uneven
  per-language quality/quantity; use a validated split and report
  the exact release version. CC0 makes redistribution easy, but
  still do not commit audio to this repo.

Licensing note: dataset audio/transcripts keep their own licences
regardless of this project's Apache-2.0 licence. Publish only the
manifest-generation recipe, aggregate numbers with full conditions
(dataset + split + pack + version + hardware), and per-utterance
hypotheses if the dataset licence allows it. Synthetic TTS samples
(like `.work/samples`) are a smoke test, not an accuracy claim:
TTS speech is far easier than real microphone speech.

## Synthetic code-switching post-processing benchmark (0.5.0)

`run_codeswitch_benchmark.py` + `codeswitch_cases.json`: hand-written
**synthetic** reference/hypothesis text pairs (fa, en, fa-en, ar-en,
technical vocabulary) run through the real Rust post-processing
pipeline (`avatype-core` example `codeswitch_postprocess`), reporting
CER/WER and language-term preservation, raw vs processed.

**No audio, no acoustic model, no TinyASR accuracy claim.** It
measures only that mixed-language text recognition produced is
preserved/fixed by post-processing. Mixed-utterance acoustic
code-switching (speeds, accents, conditions) remains unmeasured
until recorded mixed speech with references exists; see
docs/en/model-management.md.

```sh
python3 benchmarks/run_codeswitch_benchmark.py --self-test
python3 benchmarks/run_codeswitch_benchmark.py --out-json results.json
```


## Media/subtitle recall eval (synthetic, labelled)

`make_synthetic_eval.py` (Piper TTS, exact references and sentence
spans; quiet/music/noise/fast/edges/long-form/negatives),
`run_media_eval.py` (real `transcribe-media` pipeline) and
`score_subtitles.py` (WER/CER, word recall, insertions, speech
coverage, cue fragmentation) measure the subtitle path that
`run_benchmark.py` bypasses. Synthetic only — see
`docs/en/asr-recall.md` for results and limits.
