# WASM / browser edition investigation (0.3.0)

Investigation only. **There is no browser edition of AvaType in
0.3.0, and none is advertised as supported.** This page records what
was examined, what is plausible later, and the one concrete 0.3.0
decision that came out of it.

## What upstream claims

TinyASR advertises a WebAssembly build with SIMD128. That is an
upstream claim about the engine core; it does not by itself give
AvaType a browser product. AvaType's engine wrapper, model manager,
audio pipeline and UI would all need browser-specific work, and the
claim would need verification with AvaType's own packs (fa/en first)
before any public statement.

## Pieces a browser edition would need

- **Engine**: TinyASR compiled to WASM (SIMD128 where available,
  scalar fallback otherwise), exposed through `wasm-bindgen` or a
  hand-written JS glue layer. Streaming dictation would need the
  same partial/final event contract the Rust core has.
- **Threading**: recognition should not block the UI thread, so a
  Web Worker hosting the WASM module, with `SharedArrayBuffer`
  only if cross-origin isolation headers can be guaranteed — often
  they cannot on static hosting, so the design must work without it.
- **Media decoding**: browsers decode some containers natively, but
  coverage is uneven (MKV/AVI/FLAC/OPUS vary by browser). Options
  examined include Mediabunny-style demuxing/decoding libraries and
  WebCodecs where available. None matches desktop FFmpeg coverage;
  a browser edition would support a subset and must say so.
- **Model storage**: packs are 36.6–46.3 MB. IndexedDB (or OPFS)
  can hold them, with the same pinned-manifest + SHA-256 rule
  before first use, plus quota/eviction handling the desktop
  manager never needed.
- **Memory limits**: WASM linear memory and mobile-browser tab
  limits are the hard ceiling. Desktop peak RAM is 80–95 MB
  including VAD+LID; whether that fits comfortably in a phone
  browser tab alongside decoded audio is unmeasured.
- **Microphone**: `getUserMedia` + AudioWorklet for 16 kHz mono
  capture is standard, but permissions, echo cancellation defaults
  and sample-rate conversion quality vary by browser.

## Decision for 0.3.0

- The **subtitle engine is kept WASM-compatible**: pure data
  transformation, integer-ms cues, no filesystem, network, threads
  or platform APIs, so it can compile to WASM later without a
  rewrite. That is a design constraint, not a shipped feature.
- Everything else (engine wrapper, media pipeline, jobs, MCP) makes
  no WASM promise in 0.3.0.
- Diarization and an ASS editor are likewise later work, unrelated
  to WASM.

## What "later" would require before advertising

1. Verify the TinyASR WASM SIMD128 claim with AvaType packs:
   correctness (fa/en word-perfect on the validation clips),
   latency/RTF and memory in at least one desktop and one mobile
   browser, labelled with that evidence.
2. Model download + IndexedDB/OPFS storage with manifest
   verification and quota handling.
3. A media-decoding subset defined and documented honestly per
   browser, instead of implying FFmpeg parity.
4. Privacy review: a web page can be offline-capable (service
   worker) but is not offline by architecture the way the native
   apps are; that difference must be stated plainly.

Until then: unsupported. If a website claims to be "AvaType in the
browser", it is not this project.
