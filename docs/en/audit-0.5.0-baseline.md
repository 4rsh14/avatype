# 0.5.0 baseline audit — Phase A (core) + implementation map for Phase B

Status labels: **unit** = Rust unit tests in this repo, **compiled** =
builds only, **physical/emulator** = real-device evidence. Nothing in
this document claims physical-device behaviour.

Baseline (2026-12-30, worktree `wt050/core`, based on the 0.5.0 version
bump): `cargo test -p avatype-core` → **41 passed, 0 failed** (plus
0 doc-tests). That is the number Phase B must not regress.

## What exists today

### Model catalog and downloads (`manifest.rs`, `model_manager.rs`)

- `models/manifest.json` (embedded): **38 packs, 73 language codes**.
  Pack sizes by language count: 18 single-language, 11 with 2, 4 with
  3, 2 with 4, 3 with 6 languages (e.g. `bg-sr-hr-bs-sl-mk`,
  `gu-bn-pa-si-or-as`, `nl-sv-no-da-is-af`). Default pack `en-fa`
  covers English + Persian in one ~36.6 MB download. Only three
  languages are covered by more than one pack: `en` (4 packs), `fa`
  (2), `bn` (2).
- The manifest is already pack-centric: one `Pack { id, languages[],
  files[] }` record per model, pinned Hugging Face revision, SHA-256
  per compressed file, validation rejects duplicate pack ids,
  duplicate languages inside a pack, unsafe paths, float32
  checkpoints, and shared filenames (VAD/TinyLID/tinypar) whose
  contents disagree between packs.
- `ModelManager::ensure_pack` is idempotent **per file**: a verified
  installed file is reported `AlreadyInstalled` and never
  re-downloaded; downloads are resumable, checksum-verified,
  decompressed under a cap and atomically renamed; a per-file sidecar
  (`<file>.avatype.json`) records extracted size+SHA-256. Installs are
  serialized in-process and cross-process (advisory file lock).
- `is_installed(pack)` = every required file present **and** verified.
  There is **no persisted registry** and **no language-availability
  API** in core: installed state is re-derived from files+sidecars on
  every query, and each surface re-derives "is language X available,
  and via which pack?" on its own.

### Where the per-language duplication actually comes from (root cause)

The download engine does **not** download `en-fa` twice for English
and Persian. The duplication risk is one layer up, in how
language-first surfaces map a language to a pack:

1. Android (`Languages.kt`) and desktop (`languages.ts`) carry a
   generated **language → exactly one pack** table. For `en`/`fa`
   both rows point at `en-fa`, so that pair is fine. But the table
   pins one pack per language even when another installed pack
   already covers it: `bn` is pinned to the `bn` pack although
   `gu-bn-pa-si-or-as` also covers Bengali; `en` is pinned to `en-fa`
   although `en-es-it-pt`, `en-km` and `en-ru-uk` also cover English.
   A user who installed `en-es-it-pt` and then picks English in a
   language-first list can be offered (and trigger) a second,
   redundant pack download, because core offers no
   "ensure this **language**, reusing any installed covering pack"
   operation for surfaces to call.
2. CLI and the media service each hand-roll the correct logic
   ("smallest installed pack covering the language, else smallest
   covering pack") — duplicated, and absent from the FFI/Android path.
3. Pack **removal** is implemented twice outside core
   (`avatype-media` service `remove_model`, `avatype-update`
   `cleanup_pack`), with slightly different file sets (the media one
   leaves `.gz.part` files; the update one removes them). Core itself
   cannot remove a pack, so "delete syncs every dependent language"
   has no single implementation or test.
4. There is no single registry record per pack that a surface can
   render: pack list, per-language availability and update/delete
   consequences are assembled ad hoc per surface (JSON in media,
   status structs in update, generated tables in the shells), which
   is exactly how a multilingual pack ends up *looking* like several
   per-language models.

**Root-cause fix (Phase B):** put the registry in core — one record
per pack serving many languages, language availability **derived**
from installed packs, `ensure_language` that reuses an installed
covering pack before downloading anything, and core-owned
`remove_pack` reporting which languages lose/gain availability.
Surfaces then render core state instead of inventing their own.

### Languages and recognition (`languages.rs`, `engine.rs`, TinyASR)

- 73-code registry with English/native names and RTL flags;
  `packs_for_language` returns covering packs smallest-first;
  `resolve_language` is pack-aware with no silent fallback language;
  TinyLID detection is confidence-gated (≥0.40, uncalibrated).
- TinyASR recognizes in **exactly one language per session**
  (`Session::new` / `Transcription::new` take one code; the vendored
  `one_lang` explicitly rejects `"fa,en"`-style multi-language
  requests). Language choice happens once, before recognition
  (explicit, or tinylid once). A multilingual pack therefore does
  **not** promise intra-utterance code-switching: whether a `fa`
  session emits Latin technical terms (API, Rust, GitHub) depends on
  that model's vocabulary/writing rules and is **not verified** by any
  test or benchmark in this repo today. Prior measured evidence
  (docs/en/tinyasr-validation.md) is synthetic Piper TTS fa and en
  separately, word-perfect; no mixed fa/en utterance has been run.
- Text post-processing (`text.rs`) is already mixed-script safe:
  whole-phrase dictionary (longest-first, no cascade, ZWNJ-aware
  boundaries) and `normalize_spacing` (ي/ك→ی/ک, ZWNJ spacing,
  fa punctuation spacing, decimals/`example.com` preserved). It never
  transliterates or translates. There is no intent/formatting layer,
  no verbatim guarantee, and no code-switching test suite.

### Long recording

- Core has no chunk-merger, pause/resume or interruption-recovery
  logic. The 120 s cap lives in Android `Recorder.kt`
  (`MAX_SECONDS = 120`, another phase); desktop accumulates a whole
  recording in memory. `audio.rs` provides mono/resample/ring buffer/
  silence detection/WAV reading only. `dictation.rs` is a lifecycle
  state machine without pause/resume or chunking.

### Storage / on-disk state that must not break

- Model dir: installed files + per-file sidecars + `.gz.part`
  partials + `.avatype-install.lock`. Settings/history are separate
  (`storage.rs`, schema v1 with backup/quarantine recovery). Any new
  registry file must be additive: existing installs (files+sidecars)
  must be recognized with **no re-download**, and a missing/corrupt
  registry must rebuild from verified on-disk state, never delete or
  distrust installed models.

## Phase B implementation map (core only)

| Brief § | Core work | New/changed |
|---|---|---|
| 2 | Pack registry: one record/pack, derived language availability, `ensure_language` reuse-first, core `remove_pack` with language-sync report, persisted registry (`.avatype-registry.json`, schema v2) with migration from legacy per-language records and rebuild-from-disk; >2-language packs | `src/registry.rs`, `model_manager.rs` hooks, tests |
| 3 | Code-switching post-processing that preserves mixed fa/en + Latin technical terms, never forces one language, never translates; honest TinyASR limits doc; synthetic benchmark harness (CER/WER/language-preservation through post-processing) | `src/codeswitch.rs`, `benchmarks/codeswitch_synthetic.py`, docs |
| 4 | Intent-aware formatting pipeline: intent detection, fa/en normalization, custom vocabulary, output rules, configurable profiles, true verbatim, extractive-only summary | `src/format.rs`, tests |
| 6 (core) | Chunked transcript merger (bounded buffer, ordering, overlap de-duplication fa+en), pause/resume + interruption-recovery state machine, temp-file lifecycle helpers | `src/long_recording.rs`, tests |
| 12 | Unit tests for all of the above; gates: core tests, fmt, clippy, language/version scripts | — |

Out of scope here (other phases): `apps/`, `avatype-mcp`,
`avatype-cli`, READMEs, Android keyboard/recorder UI, agent binary,
download page. Core APIs are exposed so those phases can call them;
existing duplicated logic in media/update is left working and can
adopt the core APIs in its own phase.

## Honest limits carried into 0.5.0

- Intra-utterance code-switching is bounded by TinyASR's
  one-language-per-session design; post-processing can preserve mixed
  text, it cannot make the acoustic model hear a language it was not
  started in. No mixed-utterance acoustic measurement exists yet.
- Formatting is deterministic and local; "summary" is extractive
  re-formatting only — no facts are invented, and it is labelled as
  such. There is no local LLM in core.
- Long-recording core logic is pure/unit-tested; real microphone,
  audio-focus and multi-hour stability are shell/device concerns,
  untested here.
