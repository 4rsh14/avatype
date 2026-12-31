# Voice-typing audit (stage A, 2026-12-31)

Audit of AvaType's voice-typing path — Android IME first — against
the 0.5.5 commission stages B–G, with
[Prot0nX/PixelBoard](https://github.com/Prot0nX/PixelBoard) studied
as a TinyASR-integration reference. Reference only: no PixelBoard
or Gboard code was copied, and nothing here depends on Google
closed-source components.

- **Base audited:** `dev` at `cff23d0` (0.5.3 + site links).
  0.5.4 (dictation perf) is in flight on its own branches; the
  implementation branch for stages B–G must rebase onto the 0.5.4
  result before merging, because both touch the Android dictation
  path.
- **Method:** source inspection of this repo plus PixelBoard's
  public README and `docs/TINYASR.md` (fetched 2026-12-31).
  PixelBoard behaviour below is what its documentation claims,
  not behaviour we ran. No physical-device claim is made for
  either project; AvaType's on-device dictation remains
  **unconfirmed on real hardware** (see `DEVICE_TESTING.md`).

## Architecture map (current)

```text
Android IME (apps/android/.../AvaTypeImeService.kt)
  mic tap ─► LiveTranscriber.start(lang)          (Streaming.kt)
         └► Recorder.start(onChunk, onSegment)    (Recorder.kt)
              16 kHz mono AudioRecord, 4096-byte reads (128 ms)
              ├─ onChunk ─► single-thread executor queue
              │     └► StreamingSession.feed ─► JNI streamFeed
              │           └► avatype-ffi StreamState (committed+partial)
              │                 └► avatype-core StreamingSession
              │                       └► tinyasr::Session (VAD+EOU inside)
              ├─ poll every 300 ms ─► streamPollPartial (whole string)
              │     └► InputConnection.setComposingText(partial, 1)
              └─ onSegment (30 s, overlap) ─► LongDictation temp files
                    └─ batch fallback only, merged by ChunkMerge.kt
  stop ─► live.finish ─► commitText(final) | null ─► batch segments
Engine: EngineHolder caches one native engine per pack (threads=4),
  model packs in app storage via core ModelManager (pinned
  manifest, SHA-256, resumable, atomic install).
Text: FFI applies text::normalize_spacing only. codeswitch.rs,
  format.rs and the user Dictionary exist in core but are not on
  the Android path.
```

Core pieces: `crates/avatype-core/src/{engine,dictation,text,
codeswitch,format,model_manager,manifest}.rs`,
`crates/avatype-ffi/src/lib.rs` (C API + JNI),
`crates/tinyasr/src/{session,vad,tinypar}.rs` (vendored,
Apache-2.0). Android: `AvaTypeImeService.kt`, `Streaming.kt`,
`Recorder.kt`, `EngineHolder.kt`, `LongDictation.kt`,
`RecordingBar.kt`, `ModelPacks.kt`, `Native.kt`.

## What PixelBoard is (and is not)

Prot0nX/PixelBoard is a fork (created 2026-12-31) of
Akshayykadam/PixelBoard: a **patched Gboard** APK (124 MB,
arm64-only) with a TinyASR layer added by the fork. Its patch
code is **GPL-3.0**; TinyASR/tinylid are Apache-2.0, Silero VAD
MIT. The Gboard base is Google closed source — the exact thing
AvaType must stay independent of — so only the fork's documented
TinyASR integration *patterns* are transferable, never code and
never the Rambler/Gemini features. Documented patterns
(`docs/TINYASR.md`, README):

1. **Editor sync:** `TinyAsrEditorSession` — "verified
   common-prefix diffing" so live preview updates touch only the
   changed range and never duplicate partials across editors.
2. **Two-stage decode:** live preview + accurate second pass at
   `beam=4`, `tinypar` paragraphing for long text (>300 chars).
3. **Silence/session:** hybrid Silero VAD + neural EOU event +
   adaptive noise floor instead of a fixed audio threshold;
   configurable AudioFocus behaviour (duck/pause/off) and
   hardware `NoiseSuppressor`.
4. **Zero-wait start:** mic-touch check served from an in-memory
   cache (no disk I/O); `AudioRecord` starts **in parallel** with
   model load so the first half-second is not lost; native models
   cached 3 minutes for back-to-back dictation, freed immediately
   on `onTrimMemory`.
5. **Context biasing:** ~300 chars before the cursor plus a user
   vocabulary are sent to `tinyasr_session_set_context`
   (offline, in-RAM only).
6. **TinyLID auto language:** optional ~3.7 MB `tinylid.bin`;
   opening audio is buffered and replayed into the detected
   language's model without losing words.
7. **Model management:** Full build bundles the Persian v2 model
   (`fa.tzf.gz` + VAD + tinypar) with offline restore if deleted;
   Slim build is ~34 MB smaller and downloads/imports any of 75
   languages. Downloader is a persistent singleton independent of
   the settings screen: HTTP Range resume (`.part`), pause/
   resume/cancel, search, SHA-256 **and** git-blob SHA-1
   verification of a pinned catalog, HTTPS-only mirrors (http
   allowed for LAN), storage breakdown + one-tap temp cleanup,
   local `.tzf`/`.tzf.gz` import.
8. **UX:** Material 3 floating voice bar (dark/light, RTL-aware),
   engine switch (TinyASR offline ↔ Gboard/Rambler) from the bar
   itself, automatic fallback to Gboard for languages without an
   installed model.
9. **Performance:** JNI bridge pins prime/performance cores
   (`cpu_capacity`, `cpuinfo_max_freq` fallback, 75% threshold,
   max 4 threads), zero-alloc empty push, 16 KB page-aligned
   `arm64-v8a` `.so`, `ZIP_STORED` native libs.

## Stage-by-stage: exists / incomplete / missing

### B. Streaming + prefix-diff text synchronization

| | State | Where |
|---|---|---|
| Streaming session, ordered feed, generation guard, sticky failure → batch fallback | **Exists** | `Streaming.kt` (`LiveTranscriber`, `StreamingSession`), `Recorder.kt` |
| Committed vs provisional words | **Exists in FFI, hidden from Kotlin** — `StreamState` tracks `committed` + `partial`, but `streamPollPartial` returns one merged string, so the IME cannot style or protect the committed part | `crates/avatype-ffi/src/lib.rs` `StreamState::apply_events/poll_text` |
| Prefix-diff / minimal-range editor updates | **Missing** — every partial (300 ms poll) replaces the whole composing region: `setComposingText(partial, 1)`; final `commitText(outcome, 1)` likewise | `AvaTypeImeService.kt` onPartial / `postDictationResult` |
| Cursor-move / user-edit safety mid-dictation | **Missing** — no `onUpdateSelection` override; only editor identity (`package\|fieldId\|fieldName`) is checked per partial. If the user taps elsewhere in the same field or edits the composing text, the next partial/final can land at the wrong place or duplicate text (untested on device) | `AvaTypeImeService.kt` `sameEditor()` |
| Editor lifecycle (finish/hide/switch discards, never commits into another field) | **Exists** | `onFinishInput`, `onWindowHidden`, `onStartInputView` |
| Batch-edit grouping (`beginBatchEdit`) | **Missing** | — |
| Fallback when streaming fails | **Exists** — 30 s segments kept in parallel, merged with overlap dedup | `LongDictation.kt`, `ChunkMerge.kt` |

### C. VAD / session lifecycle / paragraphs

| | State | Where |
|---|---|---|
| Silero VAD inside the TinyASR session; core `SpeechVad` cursor (512-sample probs) | **Exists** (core/desktop/media); Android never calls `SpeechVad` | `crates/avatype-core/src/engine.rs`, `crates/tinyasr/src/vad.rs` |
| EOU (end-of-utterance) events | **Dropped** — `Event::Eou` is mapped in core, then ignored in FFI `apply_events`; no silence auto-stop, no per-utterance commit, no adaptive noise floor | `crates/avatype-ffi/src/lib.rs` |
| Session segmentation | **Fixed 30 s segments** (batch fallback only), not speech-aware | `Recorder.kt`, `ChunkMerge.kt` `SegmentPlanner` |
| Paragraphing (`tinypar`) | **Effectively off on Android** — `tinypar.tpar` is `optional` in the manifest and the FFI install path uses `ensure_pack(..., include_optional=false)`, so it is not downloaded; engine loads it only if the file happens to exist. `format.rs` paragraph shaping is also not on the Android path | `models/manifest.json`, `crates/avatype-ffi/src/lib.rs`, `engine.rs` `load_files` |
| Persian RTL/ZWNJ/mixed fa-en text rules | **Partial** — `normalize_spacing` (ZWNJ spacing, ي/ك→ی/ک, fa punctuation) runs in FFI; `codeswitch.rs`/`format.rs`/Dictionary do not reach Android | `crates/avatype-core/src/text.rs` |
| Pause/resume, audio-focus interruption recovery | **Exists** | `Recorder.kt`, `LongDictation.kt` `AudioFocusGuard` |

### D. Two-stage decoding

| | State | Where |
|---|---|---|
| Fast partials + accurate final | **Exists inside TinyASR** — FFI hardcodes `low_cpu=true`: mid-sentence refreshes decode greedy (beam 1), sentence-end/finish use `opt.beam` | `crates/avatype-ffi/src/lib.rs` `avatype_stream_create`, `crates/tinyasr/src/session.rs` |
| Beam width | **Hardcoded, unbenchmarked** — `DEFAULT_BEAM = 4` for final and batch; no config surface, no beam sweep data | `crates/tinyasr/src/lib.rs`, `engine.rs` `transcribe` |
| Safe final replacement, no duplicates | **Partial** — `Replace` events swap committed words in FFI; final text = committed (partial tail only if nothing committed). Editor-side replacement is whole-composing `commitText` (see B) | `StreamState::final_text` |
| No UI freeze | **Exists by construction** — finish runs on the stream executor; result posted to UI. Unmeasured on device | `Streaming.kt` `finish` |
| Context biasing (dictionary / pre-cursor text) | **Missing on Android** — core supports `set_dictionary_phrases` → `set_context_phrases`, but FFI/Android never set it | `engine.rs` `session()` |

### E. Android voice UX

| | State | Where |
|---|---|---|
| Integrated recording bar: waveform level, elapsed, pause/cancel, transcribing/inserted states | **Exists** (3 states: RECORDING/TRANSCRIBING/INSERTED) | `RecordingBar.kt`, `AvaTypeImeService.kt` |
| Live preview | **Composing text only** — no in-keyboard preview; editors with weak composing support show nothing until commit (untested) | `AvaTypeImeService.kt` |
| Floating/minimizable voice bar, engine/language switch from the bar | **Missing** (language cycles from the voice row before recording; disabled during) | `AvaTypeImeService.kt` |
| Speech-activity indicator beyond RMS level bars; silence/no-speech state | **Partial** — level bars exist; "nothing heard" only after stop | `RecordingBar.kt`, `WaveformView.kt` |
| Error recovery states (mic denied, no model, password field, interrupted, fallback) | **Exists** as status text + open-app button | `AvaTypeImeService.kt` `toggleRecording` |
| Themes/sizes/orientation | **Exists** theme system; input-view recreation mid-dictation handled; no floating-window mode | `Theme.kt`, `ThemeSpec.kt` |

### F. Performance

| | State | Where |
|---|---|---|
| Parallel capture during model load | **Exists** — `live.start` before `recorder.start`; chunks queue on the executor behind engine load, fed in order | `Streaming.kt`, `AvaTypeImeService.kt` |
| Thread config | **Hardcoded 4** — no SoC/big-core awareness, no user setting, no measurement behind the number | `EngineHolder.kt` `createEngine(..., 4)` |
| Core affinity | **None** (no blind pinning — keep it that way until measured; see adopt/reject) | — |
| Model lifecycle | **Cached forever** — one engine per pack kept until pack switch; no idle eviction, no `onTrimMemory` handling anywhere in the app | `EngineHolder.kt` |
| Allocations per chunk | **Several** — `Recorder` allocates a `FloatArray` per 128 ms read; JNI `samples()` allocates a `Vec<f32>` copy per feed; FFI `refresh_text` clones all words per event batch; poll allocates the full hypothesis string every 300 ms even when unchanged length grows | `Recorder.kt`, `crates/avatype-ffi/src/lib.rs` |
| Buffering | Segment `ByteArrayOutputStream` + temp files for fallback; bounded memory by design | `Recorder.kt`, `LongDictation.kt` |
| Benchmarks | Batch WER/CER/RTF harness exists; **no streaming latency, CPU, RAM, or model-load numbers for Android** | `benchmarks/`, `PERFORMANCE_BASELINE.md` |

### G. QA

Exists: core dictation state-machine tests
(`crates/avatype-core/src/dictation.rs`), FFI stream-state tests
(commit/replace/partial/cancel), `ChunkMergeTest`,
`ModelPacksTest`, `KeyboardCoreTest`, batch benchmark harness
with documented normalization (`benchmarks/run_benchmark.py`).
Missing: any test of `Streaming.kt`/`LiveTranscriber`, IME
composing behaviour, hypothesis-replacement at the editor,
prefix-diff (feature absent), VAD/EOU session behaviour, silence
and long-speech streaming, editor-loss mid-final, mixed fa/en +
ZWNJ regression suite on the Android text path, model-failure
recovery in the IME, memory cleanup (engine eviction) — and all
streaming performance measurements (plan below).

### Model management / first run

Core is strong: pinned manifest + SHA-256, resumable `.part`
downloads, atomic install, cancellation, integrity-verified
`is_installed`, progress events with an aggregator
(`crates/avatype-core/src/model_manager.rs`). Gaps on Android:
the JNI `ensureModel` passes **no progress callback**, so the UI
download is indeterminate (`MainActivity.kt` "downloadingPack
(indeterminate)") despite core/C-API progress existing; no
storage-breakdown or pack-delete UI in the app (sizes are shown
before download via `ModelPacks.kt`); no local `.tzf` import; no
mirror choice. Downloads never start silently — consent flow
exists. Optional files (tinypar) are silently skipped (see C).

## Adopt / reject from PixelBoard

**Adopt (patterns, reimplemented):**

1. **Verified common-prefix editor sync** — the single biggest
   gap (stage B). Diff old vs new hypothesis, verify the editor
   still holds what we wrote, touch only the changed range,
   fall back to full composing replace on mismatch.
2. **EOU + VAD session signals** — stop dropping `Event::Eou`;
   use it (with VAD probabilities) for utterance commit,
   silence state in the UI, and optional auto-stop. Adaptive
   noise floor only if measurements show fixed thresholds fail.
3. **tinypar actually installed** — make paragraphing a real,
   user-visible option (download the 0.68 MiB optional file with
   the pack or on toggle), instead of silently absent.
4. **Context biasing** — wire the existing core dictionary +
   ~300 pre-cursor chars into the Android session; offline,
   in-RAM, user-controllable. Direct Persian quality win
   (names, technical terms).
5. **Model-cache lifecycle** — keep the engine warm briefly for
   back-to-back dictation, evict on `onTrimMemory`/idle instead
   of caching forever.
6. **Download progress + storage visibility** — surface the
   progress the core already emits through JNI; show installed
   size per pack and allow deleting a pack.
7. **In-keyboard live preview** as a complement to composing
   text (editors without composing support), inside the existing
   recording bar — not a floating overlay (no overlay
   permission is a documented AvaType property).

**Reject:**

1. **Patched-Gboard base / Rambler / Gemini anything** — closed
   source, cloud, and the opposite of AvaType's independence.
2. **GPL-3.0 patch code** — patterns only; AvaType is Apache-2.0
   and must not absorb GPL code.
3. **Blind big-core pinning** — PixelBoard pins prime/performance
   cores; the commission explicitly says no blind pinning.
   Measure thread counts/affinity on a real device first
   (stage F benchmark), then decide with data.
4. **Automatic fallback to another engine for missing models** —
   AvaType has no second engine and must never silently route
   speech elsewhere; honest "download this pack" state instead.
5. **Bundling the Persian model into the main APK** — see the
   size tradeoff below; offer it as a separate edition/asset
   instead.
6. **Dual SHA-256+SHA-1 catalog** — SHA-256 pinned manifest is
   sufficient; a second digest adds maintenance, not security.
   LAN/http mirrors likewise stay out unless a user need appears
   (HTTPS pinned source only).

## Persian-model bundling tradeoff (real sizes)

From `models/manifest.json` (download bytes; reproduce with
`scripts/benchmark-dictation.py --manifest models/manifest.json`):

| Item | Bytes | MiB |
|---|---:|---:|
| `en-fa.tzf.gz` | 30,111,631 | 28.72 |
| `fa.tzf.gz` | 35,815,690 | 34.16 |
| `silero_vad.onnx.gz` | 1,936,861 | 1.85 |
| `tinylid.bin.gz` | 3,877,996 | 3.70 |
| `tinypar.tpar.gz` (optional) | 714,826 | 0.68 |
| **en-fa pack, required total** | **35,926,488** | **34.26** |
| **fa pack, required total** | **41,630,547** | **39.70** |
| Current signed Android APK (0.5.3) | 12,773,148 | 12.18 |

The `.gz` assets are already compressed, so bundling adds
roughly their full size to the APK (stored, not recompressed).
Bundling the full en-fa pack would take the APK from ~12.2 MiB
to ~46.5 MiB (≈3.8×); the fa-only pack is worse (≈51.9 MiB) and
loses English. PixelBoard can absorb +34 MB because its base is
already a 124 MB Gboard; for AvaType, whose identity is a small
lightweight keyboard, that trade destroys the product's main
size advantage for every user including non-Persian ones, and
every app update re-downloads the model. It also needs new code:
manifest integrity (`is_installed`) expects all required files
in app storage, so a bundled model needs an extract/restore path
(PixelBoard's "offline restore") plus delete/reclaim semantics.

**Decision recommended:** do not bundle into the main APK.
Instead: (1) keep first-run consent download of en-fa (34.26
MiB, resumable, verified) with real progress; (2) optionally
publish a separate clearly-labelled "AvaType FA edition" APK
with en-fa + tinypar bundled for offline/sideload use, same
signing key and package rules permitting; (3) revisit only if
install-funnel data shows the download step losing users.

## Benchmark plan

Never invent results: every number below is either measured by
the named method or reported as not measured. Existing batch
harness: `benchmarks/run_benchmark.py` (WER/CER/RTF, documented
normalization). New helper: `scripts/benchmark-dictation.py`
(stdlib only) covering what needs no device.

| Metric | Method | Needs device? | Status |
|---|---|---|---|
| Pack/APK sizes | `--manifest` mode + release APK bytes | No | Done above |
| Editor-sync rewrite cost (full replace vs minimal range), update frequency, revision rate | `--partials` mode over a logged hypothesis stream (JSONL `t_ms`+`text`); shell-side logging hook to add in stage B | No (log from any run) | Script ready, no real log yet |
| Batch wall time / RTF / peak RSS incl. model load | `--cli` mode wrapping `avatype transcribe` | No (desktop) | Script ready |
| Time-to-first-partial | Instrument IME: mic tap → first non-empty partial applied; log timestamps, report median/p90 over ≥20 utterances, cold vs warm engine | **Yes** | Not measured |
| Final latency | Stop tap → `commitText` returns; same logging | **Yes** | Not measured |
| CPU / peak RAM during dictation | `dumpsys`/profiler sampling on device during 60 s dictation; compare threads=2/4/6 and beam=1/2/4/6 final pass | **Yes** | Not measured |
| Model load time | Engine create cold (process start) vs warm (cached), per pack | **Yes** (desktop proxy via `--cli`) | Not measured |
| Beam sweep quality/latency | Fixed fa/en dataset (below) × beam 1/2/4/6, WER/CER + final latency; pick beam from data, not habit | Desktop for quality, device for latency | Not measured |
| Recognition quality | Fixed dataset: licensed fa/en sets (FLEURS/Common Voice fa+en subsets) + a small in-repo regression list (ZWNJ compounds, mixed fa/en technical terms, numbers/dates, colloquial Persian); score with `run_benchmark.py` normalization, `--keep-zwnj` variant reported separately | No | Harness ready, no published numbers |

Device runs belong on the maintainer's Galaxy A52s (the only
real-hardware target named so far) with results labelled
physical-device; emulator numbers, if ever taken, are labelled
emulator and never mixed with physical ones.

## Priority order implied by this audit

1. B: prefix-diff editor sync + cursor/user-edit safety +
   committed/provisional split across FFI.
2. C/D: surface EOU, install tinypar, context biasing,
   beam/thread measurement before changing either default.
3. E: in-bar live preview, silence state.
4. F: engine eviction on trim/idle, allocation trims in the
   feed/poll path.
5. Model UX: JNI progress, storage visibility, pack delete.
6. G throughout: tests named in stage G land with each change,
   not after.
