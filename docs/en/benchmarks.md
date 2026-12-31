# AvaType benchmarks

Official, reproducible numbers — including the tradeoffs.
Judge any transcription speed claim by three things together:
**wall time, total CPU-seconds, and output quality**. A run
that is 2x faster on the clock but burns 1.5x the CPU-seconds
is a trade, not a free win, and this page says so.

## Real-machine subtitle benchmark (0.5.2 → 0.5.3)

Measured 2026-12-31 on the maintainer's own machine.

**Methodology**

- Machine: Intel i7-11700 (8 cores / 16 threads), 46 GB RAM,
  NVMe, NVIDIA GTX 1050 Ti (**GPU not used** — AvaType
  transcription is CPU-only today, see [gpu.md](gpu.md)).
- Input: the same 2h6m (7,560 s) video for both versions,
  subtitle generation end to end.
- Model pack `en-fa`, **already installed** before timing;
  model download is excluded from both numbers.
- 0.5.3 pipeline: 6 workers × 2 engine threads, Silero VAD
  silence skipping on (`vad_skip_silence: true`), 570
  segments, no VAD fallback.
- Single run per version on a desktop also used for other
  work; treat the second decimal as noise.

**Results — the whole table, not just the speedup**

| Metric | 0.5.2 | 0.5.3 | Change |
|---|---|---|---|
| Subtitle generation wall time | 44.78 s | 23.49 s | **1.91x faster** |
| Realtime factor | ~169x | ~322x | — |
| Average CPU | 2.67 cores | 7.84 cores | +5.17 cores |
| Peak CPU | 3.15 cores | 9.35 cores | — |
| **Total CPU time** | 119.4 CPU-s | 184.2 CPU-s | **+54% more CPU work** |
| Peak RAM (RSS) | 680.7 MB | 437.6 MB | −35.7% |
| Logical writes | 457.1 MB | 2.4 MB | −99.5% |
| CPU temp, peak | 80 °C | 85 °C | +5 °C peak |
| CPU temp, average | 70.1 °C | 62.2 °C | −7.9 °C average |
| Subtitle cues | 1,802 | 1,833 | output differs |
| Words | 6,575 | 6,826 | output differs |

**Honest caveats**

- The speedup is bought with parallelism: wall time nearly
  halved while total CPU-seconds rose 54%. On a laptop on
  battery, or a thermally limited machine, that trade may not
  be worth it — which is why 0.5.4 adds efficiency tuning
  (below) instead of only chasing wall time.
- Peak CPU temperature rose 5 °C (more cores busy at once),
  even though average temperature fell because the job
  finishes sooner.
- **Output differs and accuracy is ungraded.** The opening
  cue moved: 0.5.2 starts at 00:00:42 ("And he was always
  talking about…"), 0.5.3 at 00:00:55 ("He…"), and cue/word
  counts differ. There are no reference subtitles for this
  video, so **no accuracy improvement (or regression) is
  claimed**. VAD segmentation changes what the recognizer
  hears at boundaries; 0.5.4 makes it more conservative
  (threshold at 70% of the pack `vad_off`, padding 0.35 s →
  0.6 s, quiet-onset fixture test) so quiet dialogue is kept,
  at a small decode-cost increase.
- The GTX 1050 Ti sat idle in both runs. No GPU speedup is
  claimed anywhere in AvaType today.

**What `speech_ratio` / `decoded_ratio` mean**

The 0.5.3 run reported `speech_ratio: 0.335`,
`decoded_ratio: 0.538`, `segments: 570`,
`vad_fallback: false`.

- `speech_ratio` = fraction of the audio Silero VAD
  classified as speech (probability above threshold). Here
  about a third of the 2h6m was speech; the rest was silence,
  music or noise the recognizer never needed to hear.
- `decoded_ratio` = fraction actually handed to the
  recognizer: speech spans plus padding, merged gaps and
  split context. It is always ≥ `speech_ratio`. Here 53.8%
  was decoded, so VAD skipping avoided ~46% of decode work
  before parallelism even started.
- `vad_fallback: false` means VAD segmentation was trusted;
  on failure, loud-but-no-speech audio, or `--no-vad`, the
  pipeline falls back to fixed segments and decodes 100%.

## Efficiency tuning (0.5.4)

`scripts/benchmark-sweep.py` sweeps workers × engine-threads
and ranks by **speed per CPU-second**, not wall time alone:

```sh
python3 scripts/benchmark-sweep.py --binary avatype-agent \
    --file ~/video.mkv --lang fa --combos 1x4,2x2,3x2,4x2,6x2,6x1
```

Defaults sit near the efficiency knee; the wall-time winner
stays available as an explicit fast choice (`--workers` /
`--engine-threads`, dictation `max` mode). The same thinking
applies to dictation: auto/balanced budgets leave headroom
instead of pinning every core (see
[dictation-performance.md](dictation-performance.md)).

VM sweep (4-core Linux VM, 10 min synthetic harmonic-burst
audio — decode cost only, not speech, en-fa pack, median of
2). **VM numbers are not i7-11700 numbers**; run the sweep on
your own machine with real speech before tuning:

| workers × threads | wall s | realtime | CPU-s | efficiency (xRT/CPU-s) | peak RSS |
|---|---|---|---|---|---|
| 1×1 | 6.79 | 88x | 7.9 | 11.15 | 84 MB |
| 1×2 | 6.64 | 90x | 9.1 | 9.90 | 86 MB |
| 1×4 | 7.73 | 78x | 10.7 | 7.28 | 93 MB |
| **2×1 (default shape)** | **6.12** | **98x** | **8.4** | **11.73** | 94 MB |
| 2×2 (pre-0.5.4 default shape) | 6.69 | 90x | 9.2 | 9.78 | 97 MB |
| 3×1 | 6.28 | 96x | 8.6 | 11.09 | 105 MB |
| 3×2 | 6.71 | 89x | 9.3 | 9.64 | 107 MB |
| 4×1 | 6.66 | 90x | 9.1 | 9.91 | 115 MB |
| 4×2 | 6.80 | 88x | 9.4 | 9.42 | 117 MB |

Reading: `engine_threads=1` wins efficiency at every worker
count; the knee is workers ≈ half the cores. So the 0.5.4
default budget is efficiency-first (16 threads → 6×1, 8 → 3×1,
4 → 2×1) and the old 6×2 shape remains an explicit fast
option via `--workers 6 --engine-threads 2`. Dictation
auto/balanced follows the same rule: headroom over pinning
cores, `max` is the explicit fast mode.

## Reproduce it

```sh
# Media pipeline, before/after or option sets:
python3 scripts/benchmark-media.py --file ~/video.mkv \
    --binary avatype-agent --lang fa \
    --extra-args "--subtitles"
# Workers/threads efficiency sweep:
python3 scripts/benchmark-sweep.py --binary avatype-agent \
    --file ~/video.mkv --lang fa
# Dictation final-pass latency per thread budget:
python3 scripts/benchmark-dictation.py --binary avatype \
    --file your.wav --lang fa --threads 1,2,4,auto,low,balanced,max
```

A model pack must already be installed; benchmarks never
download anything.
