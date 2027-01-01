# Media processing (0.3.0)

0.3.0 adds file-based media work on top of dictation: inspect a
media file, extract its audio, transcribe it, build subtitles,
optionally translate them, and export or mux the result. It lives
in `crates/avatype-media` and is exposed through the desktop Media
Studio, the `avatype` CLI and the `avatype-mcp` server. Android and
iOS do not get a media studio in 0.3.0.

Status labels: **implemented** = code exists and is unit/integration
tested as labelled; **experimental** = works but lightly tested;
**unsupported** = not present, do not rely on it.

## FFmpeg is an external process

AvaType does not bundle or link FFmpeg. `avatype-media` runs the
user's own `ffmpeg` / `ffprobe` binaries as child processes:

- Arguments are always passed as an argument array, never through a
  shell, so file names cannot inject commands.
- Input and output paths are validated before any process starts.
- Every invocation has a timeout and output/size limits; a hung or
  runaway FFmpeg is killed, not waited on forever.
- If FFmpeg/FFprobe is absent, operations fail with a typed
  "FFmpeg not found" error that the UI/CLI/MCP can show verbatim —
  dictation and WAV transcription keep working without it.

Because decoding is delegated, format support is exactly what the
user's FFmpeg build supports. The intended set is:

- Audio: WAV, MP3, FLAC, M4A, AAC, OGG, OPUS
- Video containers: MP4, MKV, MOV, WebM, AVI

A container FFmpeg can open but whose codec the build lacks will
fail at decode time with FFmpeg's error surfaced, not silently.

## Pipeline

1. **Inspect** — FFprobe reads container metadata and stream list
   (audio tracks with codec, channels, sample rate, language tags
   where present).
2. **Extract** — the chosen audio track is decoded and converted to
   16 kHz mono `f32`, the engine's native format. Long files are
   processed as a job (below), not held as one blocking call.
3. **Transcribe** — the existing TinyASR engine produces words with
   timestamps, exactly as dictation does. One language per
   recognition; `auto` runs language identification first.
4. **Subtitle** — words become integer-millisecond cues under a
   profile; see [subtitle-engine.md](subtitle-engine.md).
5. **Translate (optional)** — see below.
6. **Export / mux** — write SRT/WebVTT/TXT/JSON, or mux a subtitle
   track into a copy of the video with FFmpeg. The original file is
   never modified in place.

## Parallel transcription, silence skipping, streaming decode (0.5.3)

Long recordings no longer decode into one big buffer and transcribe
chunk-by-chunk on a single engine:

- **Streaming decode.** FFmpeg pipes 16 kHz mono audio straight into
  the pipeline (WAV without FFmpeg streams through the core reader).
  Memory is bounded by the segment/channel/worker windows — model
  plus a few tens of MB — whatever the duration. A 2-hour file no
  longer needs ~0.5 GB of sample buffer.
- **Silence skipping.** The pack's Silero VAD segments speech before
  decoding; only speech spans (plus 0.6 s padding each side since 0.5.4, gaps
  under 1.2 s merged) are transcribed, with timestamps mapped back
  exactly. The threshold is 70% of the pack's lower VAD threshold
  (0.5.4 quiet-dialogue safety): the failure mode is decoding some silence, never
  dropping quiet speech. If VAD fails, or finds no speech in loud
  audio, the pipeline falls back to transcribing everything.
  Disable with `vad_skip_silence=false` (CLI/agent `--no-vad`).
- **Parallel segments.** Speech segments (at most 55 s) decode
  concurrently on separate recognizer sessions sharing one loaded
  engine's read-only weights — no per-worker model copies. Results
  assemble in segment order; the same file and options always
  produce the same transcript, and changing the worker count does
  not change segmentation or output.

CPU budget: by default about 3/4 of the machine's cores, capped
(16 threads → 6 workers × 1 engine thread; 8 → 3×1; 4 → 2×1; efficiency-first since 0.5.4, see benchmarks.md), so a
laptop keeps headroom and does not pin every core. Override per job
with `workers` and/or `engine_threads` (each 1–32, product ≤ 64;
CLI/agent `--workers N --engine-threads N`, MCP arguments of the
same names). The job result reports the budget used plus
`segments`, `decoded_ratio` (share of audio actually decoded) and
`vad_fallback`, so savings are visible, not claimed.

Benchmark your own machine with `scripts/benchmark-media.py`
(wall time, realtime factor, peak RSS, CPU%; synthetic file or
`--file` for a real recording, repeat `--binary` for before/after).

## Translation provider abstraction

Translation is **not** core functionality and is disabled by
default, per the offline-first rule:

- A provider trait with a built-in **mock provider** (deterministic,
  for tests and UI development; its output is not real translation).
- Local **offline providers** (`local` auto, `tinytranslate`,
  `bergamot`): the same engines/packs as dictation speech
  translation — TinyTranslate direct any-to-any among 82
  languages (incl. all 73 speech languages), Bergamot fa↔en
  light/fast fallback — running on-device; the direction must
  be downloaded first with explicit consent. No text leaves the
  device. See [translation.md](translation.md).
- An **OpenAI-compatible provider** that only runs when the user
  configures their own endpoint and key. AvaType ships no key, no
  default endpoint and no account.
- Translation rewrites cue **text only**. Cue timing (start/end,
  order, count) is never modified by a provider; a provider that
  returns a different cue count is rejected.

- Whether an endpoint counts as external is decided by exact URL
  host comparison (`localhost`, 127.0.0.0/8, `::1` are local;
  anything else, including `localhost.<domain>`, is external).
  External endpoints need explicit per-job confirmation before any
  subtitle text is sent, and credentials in the endpoint URL are
  rejected.
- In the desktop Media Studio you enter the endpoint and model and
  tick the per-job confirmation. The API key itself is never typed
  into or stored by AvaType: you name the environment variable
  holding it, and the app must have been launched with that
  variable set. Only the endpoint, model and variable name are
  remembered.

With no provider configured, every other step works fully offline.

## Jobs

Long operations (extract, transcribe, translate, mux, model
download via MCP) run as jobs:

- Real progress reporting from the underlying work (FFmpeg progress,
  transcription position, download bytes) — not a fake spinner.
- Cancellation that actually stops the child process / work.
- Retry of a failed or cancelled job without re-entering parameters.
- Persistent job metadata on disk, so job history and status survive
  an app restart. A job interrupted by a crash is reported as
  interrupted, not as still running.

Short operations (inspect, list tracks, metadata) return directly.
Long operations return a job ID immediately; callers poll status or
watch the UI. There is no background daemon: jobs run inside the
process that started them (desktop app, CLI invocation, or the MCP
server process the client launched).

## Honest limits

- **Experimental**: subtitle muxing and multi-track selection depend
  heavily on the user's FFmpeg build; labelled integration-tested
  only where CI actually runs FFmpeg.
- **Unsupported in 0.3.0**: diarization (speaker labels), ASS
  editing (design is ASS-ready, editor is later), browser edition
  (see [wasm-investigation.md](wasm-investigation.md)), media studio
  on Android/iOS, in-place editing of source files.
- Recognition quality is not claimed equal for all 73 languages;
  measured evidence covers Persian and English.

## Installing system FFmpeg (minimum 4.4)

AvaType never installs FFmpeg automatically and never runs a package
manager. If it is missing/too old/lacking a codec, you get a typed
error (`ffmpeg_missing` / `ffmpeg_too_old` / `codec_missing`) with
these instructions; install it yourself (or ask your agent to, with
your permission), then retry:

| OS | Command |
|---|---|
| Arch Linux | `sudo pacman -S ffmpeg` |
| Debian/Ubuntu | `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg` |
| macOS (Homebrew) | `brew install ffmpeg` |
| Windows (winget) | `winget install Gyan.FFmpeg` |
| Windows (Chocolatey) | `choco install ffmpeg` |

Preflight (`avatype doctor`, Media Studio, MCP
`avatype://capabilities`) probes the resolved executable paths,
version, supported extensions and encoders of *your* build and only
advertises what was actually probed. Override locations with
`AVATYPE_FFMPEG=/absolute/path` and `AVATYPE_FFPROBE=/absolute/path`.
Relative PATH entries and world-writable PATH directories are skipped
to avoid PATH-hijack surprises.
