# Testing (0.3.0 media/MCP, 0.4.0 redesign/updates)

How media, subtitle, MCP, redesign and update work is tested, and how evidence
is labelled. Project rule, unchanged: never claim a platform or
feature works without test evidence labelled **compiled / unit /
integration / emulator / physical**. No fabricated numbers:
performance or accuracy figures only appear with the measurement
that produced them.

## Layers

- **Unit tests** (`cargo test --workspace`): cue model invariants,
  profile segmentation, SRT/WebVTT/TXT/JSON export+parse
  round-trips, path validation, FFmpeg argument construction,
  translation timing-immutability (including rejecting a provider
  that changes cue count), job state transitions, MCP tool argument
  validation and confirmation gating.
- **Integration tests**: end-to-end pipelines over generated media —
  inspect → extract → transcribe → subtitles → export; mux into a
  copy and re-probe it; MCP server driven over real STDIO with
  tool/resource/prompt calls; job cancel/retry and metadata
  persistence across a restart.
- **Regression tests**: every fixed bug gets a test that fails
  without the fix; subtitle round-trip fixtures and transcript
  fixtures are kept in-repo so format changes are visible in diffs.
- **CI gates**: format, Clippy, workspace tests, TypeScript check,
  version parity (`scripts/check-versions.py`) and 73-language /
  38-pack parity (`scripts/check-languages.py`) must pass; desktop
  and mobile build workflows compile every shell.

## Test media must be rights-clean

- Fixtures are generated (sine tones, synthetic speech, generated
  colour-bar/silent video) or explicitly licensed for redistribution.
  No copyrighted film, music or broadcast clips in the repo or CI,
  however convenient.
- Generated media is produced by FFmpeg in the test setup where
  possible, so fixtures stay small and their provenance is obvious.
- Tests that need FFmpeg check for it and skip with a clear message
  when absent — a skip is reported as a skip, never as a pass, and
  the typed "FFmpeg not found" path has its own test.

## Evidence labelling

- A feature is **implemented** when code exists and its unit tests
  pass; **integration-tested** only where the pipeline test actually
  ran (including FFmpeg where relevant); **experimental** when it
  works but coverage is thin (for example muxing across arbitrary
  user FFmpeg builds).
- Platform claims carry their level: compiled in CI is not
  emulator-tested, and neither is physical-device tested. Android
  and iOS media features do not exist in 0.3.0, so no evidence level
  is claimed for them at all.
- Release notes state the level per feature/platform, and known
  gaps (unverified frame rates, untested hardware) are listed
  rather than smoothed over. See
  [platform-support.md](platform-support.md).

## What is not tested (honest list)

- Arbitrary user FFmpeg builds and exotic codecs: only the formats
  in [media-processing.md](media-processing.md) with a mainstream
  FFmpeg build are integration-tested.
- Recognition accuracy beyond Persian/English synthetic speech;
  real-microphone accuracy is still to be measured.
- Every MCP client: the server is tested over STDIO against the
  protocol, and labelled experimental until exercised against
  multiple real clients.
- Long-form media (multi-hour files) performance is not benchmarked
  in 0.3.0; no numbers are claimed for it.

## 0.4.0 additions

- **Update logic** (`crates/avatype-update`, 35 unit tests):
  metadata validation/evaluation, rollout bucketing, withdrawn/
  rollback, preferences/no-nag logic, resumable verified download,
  handoff plans, model-update consent/cleanup, path guards. The
  desktop `check_for_updates` mapping (not-configured honesty,
  never-verified signature) has 4 shell unit tests; the CLI
  `update-check` was run against a fixture metadata file in
  integration. No live HTTPS endpoint, download or install flow is
  integration-tested yet.
- **Localization parity**: desktop locale keys are type-checked
  (fa source of truth); Android/iOS string tables are gated by
  `check-strings.py` scripts, wired into CI in integration.
- **Redesign shells**: frontend typecheck+build and demo-mode
  rendering; Android kotlinc/aapt2 + 10 JVM unit tests (phase
  evidence, Gradle is CI-only); iOS syntax parse + strings parity
  (simulator compile is CI-only, never launched). No emulator,
  simulator-run or physical evidence exists for 0.4.0 yet.
- **Accessibility/i18n QA** is code inspection only so far; the
  findings and flagged risks live in `TESTING_MATRIX.md`.
- Full gate results with exact counts:
  [engineering-report-0.4.0.md](engineering-report-0.4.0.md).
