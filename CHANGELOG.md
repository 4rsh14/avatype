# Changelog

All notable changes to AvaType are documented here.
Format follows Keep a Changelog; versions follow SemVer.

## [0.6.0] - Unreleased

TinyTranslate any-to-any translation release (in development; not
yet published). Android versionCode 17 / iOS build 17.

### Added (TinyTranslate primary, Bergamot fallback)
- Direct any-to-any offline translation among all 73 speech
  languages (82 TinyTranslate languages with packs, incl. 9
  text-only): vendored zero-dependency TinyTranslate engine
  (`crates/tinytranslate`, Apache-2.0 code+models, pinned commit
  7a5531c; upstream web/ prebuilt wasm deliberately not shipped)
  with modular shared packs — core ~25 MB once, per language
  embedding ~3.4 MB + encoder ~7 MB + decoder ~7.4 MB; first
  direction ~47 MB, each extra language ~10 MB. Pinned
  compressed+extracted SHA-256 for all 247 files in
  models/tinytranslate-manifest.json; optional consent downloads
  only, resumable verified install, reference-counted deletion
  (shared core/language files other directions need survive).
- Bergamot fa<->en kept as the light/fast fallback (~15 MB per
  direction, ~5x faster at comparable fa<->en quality on the
  FLORES sample). Engine selection auto (TinyTranslate when
  installed, else Bergamot) / tinytranslate / bergamot; explicit
  choices never silently switch. Beam 1 (greedy) is the
  dictation default; beam 2/4 available in settings / `--beam`.
- Same pipeline contract as 0.5.9: partials stay source text,
  only finalized segments translate once before commit, language
  mismatch or failure inserts the original with the reason.
- Wired into desktop settings (73-language pickers, engine,
  beam, per-direction/core/language storage) + dictation,
  Android settings + IME, `avatype-agent translate --from X
  --to Y --engine ... --beam ...` for any pair, media subtitle
  local/tinytranslate/bergamot providers, and FFI/JNI/Swift
  bridge methods (iOS settings UI still a follow-up).
  Benchmark table + coverage matrix: docs/en/translation.md
  (+ fa) with the final benchmark table (direct fa->ar/fa->tr/
  de->fa rows included).

## [0.5.9] - 2027-01-01

Offline speech translation release. Android versionCode 16 /
iOS build 16.

### Added (speech translation, Bergamot fa<->en)
- Speak Persian, type English (or the reverse), fully offline:
  Mozilla Bergamot paired models (Firefox Translations,
  MPL-2.0) run on-device via the fxtranslate 0.5.1 Rust engine
  in its portable scalar configuration (SIMD kernel assumes
  i8mm/AVX2 without runtime dispatch; scalar runs everywhere).
- Optional consent downloads only, never bundled: fa->en
  15.4 MB / en->fa 15.2 MB, pinned compressed+extracted
  SHA-256 in models/translation-manifest.json, resumable
  verified install, storage visibility, deletion — same
  pattern as ASR packs. Download host fixed in code per
  manifest provider.
- Pipeline contract: streaming partials stay provisional
  source-language text; only finalized segments are translated,
  once, before commit; recognized-language mismatch or any
  failure inserts the original text with the reason shown.
  Sentence-wise translation, Persian ZWNJ/spacing post-process,
  SentencePiece byte-piece repair.
- Coverage honesty: speech 73 languages, translation pinned
  fa<->en only in 0.5.9 (upstream Bergamot: 118 English-axis
  directions / 61 languages; English pivot is a labelled
  follow-up; NLLB rejected for CC-BY-NC + ~1.8 GB).
- Wired into desktop settings + dictation, Android settings +
  IME, `avatype-agent translate` CLI, media subtitles via a
  local `bergamot` provider on the existing provider
  abstraction, and FFI/JNI/Swift bridge methods (iOS settings
  UI follow-up). Benchmark: 100 FLORES-200 devtest sentences
  per direction, scripts/benchmark-translation.py;
  docs/en/translation.md (+ fa).

### Fixed
- Desktop settings saves no longer reset the voice session
  config to defaults (fields the DTO does not carry are
  preserved).

## [0.5.8] - 2027-01-01

ASR speech-recall and keyboard uppercase fix release.
Android versionCode 15 / iOS build 15.

### Fixed (keyboard layout audit, RTL mirroring)
- Persian/Arabic/Urdu/Kurdish/Hebrew key rows rendered
  right-to-left, mirroring the standard order (Persian
  appeared to start چ ح خ ه ع from the left). Rows are
  physical positions and always render left-to-right now.
  Persian matches ISIRI/Gboard exactly (ض leftmost, top row
  ends ج, third row ظ ط ژ ز ر ذ د پ و چ, ژ its own key, no
  shift key, آ/ؤ/ئ + vowel marks on long-press).
- All 73 layouts audited against national standards:
  QWERTZ (de/cs/sk/hr/bs/sl/hu), AZERTY (fr), Turkish Q,
  Azerbaijani, Spanish ñ, Portuguese ç, Scandinavian/
  Estonian/Icelandic rows and Uzbek oʻ/gʻ keys replace
  generic QWERTY + long-press; Hindi/Marathi InScript;
  Indic/SE-Asian grids gained dependent-sign rows; Korean
  shifted tense jamo; Georgian/Macedonian/Serbian/
  Bulgarian/Urdu/Kurdish/Greek shift-layer letters on
  long-press. Broken rows fixed: Kazakh had lost
  й ц у к е н г ш з х, Urdu/Kurdish had duplicate keys and
  missing letters, Tajik duplicated ҷ, Bashkir crammed 15
  keys into the bottom row. Caseless layouts no longer get
  a dead shift key. Per-language basis and simplifications
  in docs/en/keyboard-design.md (+ fa).
- Desktop lockfile: zbus/zbus_macros 5.19.2 → 5.19.3
  (RUSTSEC-2026-0752, D-Bus service deadlock; the Security
  workflow audit job failure on this branch).

### Fixed (Android keyboard uppercase, cased scripts)
- Shift produced no uppercase in the generated Cyrillic
  (ba be bg kk ky mk mn ru sr tg tt uk), Greek, Armenian and
  Georgian layouts: their keys were built without a shifted
  form, so those keyboards were effectively lowercase-only
  in 0.5.7. Shifted label/output are now derived from the
  Unicode uppercase mapping for cased letters (incl. Greek
  final sigma and Georgian Mtavruli capitals); caseless
  scripts are unchanged. Covered by unit tests over every
  cased layout plus an invariant over all 71 generated
  layouts.

### Fixed (ASR speech recall, media/subtitles)
- Double VAD filtering: TinyASR's inner VAD now matches the media
  segmenter's threshold instead of re-filtering quiet dialogue at
  the model's stricter hysteresis; pause compression no longer
  deletes long "unvoiced" middles in the media path.
- Suspicious-gap recovery pass (loud/uncertain unsegmented audio
  re-decoded with gain + low threshold, cost-capped, hallucination
  gated) and empty-segment retry.
- Defaults from the synthetic labelled eval set: threshold factor
  0.4, pad 1.0 s, split context 2.5 s, per-segment gain
  normalization. All tunable via CLI/agent/MCP; unknown CLI flags
  are errors. See docs/en/asr-recall.md for the audit, benchmark
  table and honest limits.

## [0.5.7] - 2027-01-01

Android keyboard redesign release. Android versionCode 14 /
iOS build 14.

### Changed (Android keyboard UI/UX redesign)
- The oversized Speak/open-app bars are gone. Voice is a
  first-class mic button in the keyboard toolbar (visible
  beside suggestions too), with a dictation-language chip;
  setup problems show as one slim notice banner with an
  open-app action. While recording, a compact voice panel
  (state, live preview, pause/cancel/finish) replaces the
  key rows at keyboard height.
- Persian layout rebuilt: eleven keys per letter row (چ on
  the third row), balanced widths, optically centred
  glyphs, responsive geometry from width/orientation/height
  scale (about 262 dp total on a typical phone).
- Every one of the 73 voice-supported languages is now
  typeable: standard arrangements for Latin/Cyrillic/
  Arabic-script/Hebrew/Greek/Armenian/Georgian, alphabet
  grids for Indic/Ethiopic/SE-Asian scripts, kana, jamo,
  and Latin for Chinese/Cantonese (no candidate engine;
  documented). Globe tap cycles enabled languages,
  long-press opens the full 73-language picker. RTL
  mirroring for fa/ar/ur/ku/he.
- Toolbar is configurable (clipboard/emoji/cursor/settings
  toggles in Settings; voice always stays) and keys have
  optional haptic feedback. App UI strings remain complete
  in English/Persian/Arabic with documented English fallback
  for the other 70 languages.

## [0.5.6] - 2026-12-31

In-app updater release. Android versionCode 13 / iOS build 13.

### Added (in-app updater client, all shells)
- Android: throttled (6h) opt-out launch check of
  `version.json`, non-blocking banner with Later/Skip, in-app
  APK download with progress, SHA-256 + signing-certificate
  verification (installed app and pinned fingerprint,
  fail-closed), then the PackageInstaller session so Android
  shows its native update/cancel prompt. Debug package is
  never offered the signed release.
- Desktop: Tauri updater plugin (minisign-verified
  download+install with progress and relaunch prompt) for
  AppImage/Windows/macOS; deb/rpm and other non-AppImage
  Linux installs fall back to the `version.json` check with
  verified-download guidance and are never overwritten.
  Throttled opt-out launch check, Later/Skip banner fa/en/ar.
  Updater artifacts ship unsigned from CI and are signed in
  the local release step; `latest.json` is published on the
  project page.
- iOS main app: throttled opt-out `version.json` notice +
  project-page link; the keyboard extension does no network
  checks. iOS cannot self-update outside the App Store, and
  the app says so.

## [0.5.5] - 2026-12-31

Voice-typing experience release (Android IME first), built on
0.5.4's dictation-performance work. Android versionCode 12 /
iOS build 12.

### Added (core text synchronization)
- Prefix-diff text synchronizer (`text_sync`): minimal
  common-prefix/suffix range updates with grapheme-safe cut
  points (combining marks, Arabic harakat, ZWNJ/ZWJ, emoji),
  offsets in char/byte/UTF-16 units, committed vs provisional
  tracking, monotonic revisions with stale-hypothesis rejection,
  duplicate suppression, user-edit detection from the editor's
  actual text (append/prepend protected, inside edit freezes the
  region, cleared editor restarts it) and fallback decisions that
  always carry the text still to deliver — recognized text is
  never silently discarded.
- FFI/JNI surface: `avatype_text_sync_create/apply/reset/free`
  (JSON decisions) and `avatype_stream_create_configured`
  (final beam + low-CPU flag; beam <= 0 = upstream default 4,
  clamped 1..=16). Existing stream creation keeps its defaults.

### Added (session / VAD / decode config, paragraphs)
- One serializable `SessionConfig` (VAD + decode + paragraph,
  stored in `Settings.voice` with a serde default so older
  settings load unchanged): speech on/off hysteresis, pause vs
  end-of-speech silence, no-speech timeout, long-speech
  segmentation, pre-roll; `VadTracker` pure state machine.
- Two-stage decoding config: configurable final beam with
  low_end/balanced/accurate presets (beam 4 remains only the
  documented upstream default, to be benchmarked per device),
  wired through engine `session_configured` /
  `transcribe_configured`.
- Deterministic paragraph segmentation independent of the
  decoder (TinyPar stays the in-decoder path when a `.tpar`
  ships): respects existing breaks and fa/en discourse markers,
  never rewrites sentence text, idempotent.

### Added (Android voice UX + editor-safe dictation)
- IME dictation drives the core text synchronizer when its
  handle can be created (region-start tracking, editor region
  read-back before each hypothesis, update/no_change/fallback/
  frozen_preview/append_new applied as UTF-16 range edits);
  the pure-Kotlin provisional sync remains the fallback on
  builds without the native symbols.
- Minimal range partials, live preview in the recording bar,
  listening/paused/processing/completed/error states with a
  speech/silence indicator, user-edit/cursor detach (including a
  cursor-only move inside the composing span on the native path),
  final
  decode failure keeps the best partial, field-change/lifecycle
  stops save to history instead of discarding, and
  "nothing heard" is no longer an error state.
- Model management: indeterminate download progress + cancel,
  partial-download state with explicit Resume (one bounded
  attempt per tap, no auto-download/auto-retry), storage usage
  and free space, installed-verified/integrity notes. Strings
  en/fa/ar. Persian-model bundling evaluated and not adopted
  (documented decision; APK stays small, download is explicit).

### Added (Persian quality + benchmarks)
- Persian regression suite over the public API: punctuation
  spacing, ZWNJ preservation/repair, fa/ar normalization without
  destroying distinctions, mixed fa/en technical terms,
  numbers/dates in all three digit sets, sentence boundaries,
  RTL streaming insertion, verbatim byte-identity. It caught and
  fixed a real bug (space kept before …).
- `scripts/benchmark-dictation.py`: pack sizes, hypothesis
  editor-sync rewrite cost and batch CLI wall/RSS without a
  device; device metrics are planned, not invented.
- Docs EN/FA: voice-typing audit, core sync/session/paragraph
  guide, Android sync/voice/model UX.
- Update metadata pipeline: `scripts/generate-version-json.py`
  generates schema-v1 `version.json` from the actual release
  artifacts + signed Android APK (hashes/sizes computed, fail-
  closed on missing files) for publication on gh-pages with
  0.5.5; the in-app updater client that checks it ships next.

## [0.5.4] - 2026-12-31

### Changed (dictation performance)
- Smart dictation thread budget on every shell, replacing the
  hardcoded 4 engine threads: shared `auto` (default) / `low` /
  `balanced` / `max` modes in desktop Settings, Android
  Settings -> Dictation (carried in backup), iOS Settings and
  CLI `avatype transcribe --threads`. Desktop auto is ~3/4 of
  cores capped at 8 (16 threads -> 8, 4 -> 3); Android auto
  follows detected big cores capped at 4 (Galaxy A52s class:
  4, low 2, max 6); iOS auto is half the active processors
  clamped to 2..4. Mode changes reload the engine when idle,
  never mid-session. See `docs/en/dictation-performance.md`.
- Android long-dictation fallback segments now transcribe in
  parallel (2 workers auto, 3 max) over shared model weights
  via the core's parallel segment transcription, in bounded
  batches with deterministic ordered merge; live streaming
  stays a single realtime session.
- Efficiency tuning: `scripts/benchmark-sweep.py` ranks
  workers x engine-threads by speed-per-CPU-second. 4-core VM
  sweep: 2x1 best on wall time AND efficiency (98x realtime,
  8.4 CPU-s) vs pre-0.5.4 default shape 2x2 (90x, 9.2 CPU-s),
  so the default media budget is now efficiency-first
  (16 threads -> 6x1, 8 -> 3x1, 4 -> 2x1); the old 6x2 shape
  stays an explicit fast option. Official benchmark page
  (docs/en/benchmarks.md + fa) publishes the real i7-11700
  0.5.2 -> 0.5.3 table with tradeoffs (+54% CPU-seconds,
  +5C peak temp, accuracy ungraded, GPU unused).
- VAD safety: speech threshold lowered to 70% of the pack
  `vad_off` and span padding raised 0.35 s -> 0.6 s so quiet
  dialogue at segment starts is kept; quiet-onset fixture
  test added. No accuracy claim without reference subtitles.
- `scripts/benchmark-dictation.py` measures final-pass latency
  and peak RSS per thread budget. 4-core VM, 60 s synthetic
  audio: old hardcoded 4 threads 408 ms median, auto (3)
  322 ms, identical transcripts (VM numbers, decode-cost only).

## [0.5.3] - 2026-12-31

### Changed (media pipeline performance)
- Media transcription now runs speech segments **in parallel**
  on separate sessions sharing the model weights, with a smart
  thread budget (~3/4 of cores, capped, split workers x engine
  threads; never pins all cores by default). Overrides:
  `workers` / `engine_threads` request fields, agent/CLI
  `--workers/--engine-threads`, MCP arguments. Job results
  report the budget and segment/speech statistics.
- **VAD silence skipping**: the pack's Silero VAD segments
  speech (conservative threshold, padding, merge gap) and only
  speech spans are transcribed, timestamps mapped back exactly;
  fallback to fixed segments on VAD failure; `--no-vad` /
  `vad_skip_silence=false` disables it.
- **Streaming decode, bounded memory**: media is decoded to
  16 kHz mono in chunks (FFmpeg pipe or streaming WAV reader)
  instead of holding the whole file as an f32 buffer. On a
  60-minute synthetic file (4-core VM): peak RSS 554 MB ->
  90 MB, wall 42.7 s -> 17.6 s (synthetic audio; real-speech
  numbers need a real file — `scripts/benchmark-media.py`).

### Added (GPU investigation)
- GPU feasibility study (`docs/en/gpu.md`, `docs/fa/gpu.md`):
  TinyASR's quantized CPU kernels, where a GPU would and would
  not pay (batched media only; dictation stays CPU), and why
  Vulkan/WGSL is the recommended future path over CUDA/Metal/
  ONNX Runtime/ggml adoption.
- Optional, feature-gated GPU detection + backend abstraction
  (`avatype-agent gpu`, `gpu bench`, MCP `gpu_status`, 32 tools
  total): detects NVIDIA/DRM/Vulkan/Metal/Windows GPUs and
  reports the chosen backend with a reason code. No GPU kernel
  ships yet, so selection always resolves to CPU explicitly —
  no fake GPU usage, no size cost in core/mobile/APK
  (+42,656 B in the agent binary only).
  `scripts/bench-gpu.py` benchmarks detection/backend on your
  machine.

### Added (Android backup & migration)
- Settings → Backup & migration: export/import settings,
  personal dictionary, theme and installed-model list as one
  validated JSON file (share sheet included), so the one-time
  uninstall a differently-signed pre-0.5.1 debug build forces
  ("App not installed as package conflicts with an existing
  package") loses nothing except model re-download. Download
  page and troubleshooting docs (EN/FA) explain the exact
  error and the backup-first steps.

## [0.5.2] - 2026-12-31

### Changed (theme)
- New default look: **pure black premium** (`#000000` background,
  very dark gray surfaces, white text, violet demoted to a small
  accent; purple gradients removed as a default) across Android
  app/keyboard, desktop Voice/Mini Studio and overlay, iOS and
  the project page, after user feedback that the purple-gradient
  theme read as vibe-coded.
- Theme modes `pure-black` (default), `soft-dark`, `light`,
  `system`, Android `dynamic` (Material You) and `custom`, with
  curated accents (violet/mint/blue/amber/rose/white) plus
  contrast-checked custom accent colours and live-preview
  settings on Android and desktop. Existing explicit light/system
  choices are respected; old dark/no-choice migrates to
  pure-black. Recording colour stays semantically distinct from
  accent/danger in every mode (fallback colour + non-colour cues).
  All presets meet WCAG AA text contrast.

### Added (agent theming)
- Versioned JSON theme format v1 on the brand tokens (15 colour
  roles, optional radius/spacing, 64 KiB cap, data only) with
  shared validation in `avatype-core`: required roles, hex,
  contrast minimums, recording distinguishability (CIELAB
  ΔE >= 25 vs accent and danger). Invalid themes are rejected
  without touching the current theme.
- Import/export in Android and desktop settings;
  `avatype-agent theme list|current|validate|apply|export` CLI;
  MCP tools `validate_theme`, `list_theme_presets`, `apply_theme`,
  `export_theme` (31 tools total; server still off-by-default
  STDIO, no network listener).
- Agent theme guideline in English and Persian
  (`docs/en/theming.md`, `docs/fa/theming.md`) with a worked
  example; example themes `warm-paper`, `deep-ocean` and
  `graphite` in `brand/themes/`.

## [0.5.1] - 2026-12-30

### Changed (licence)
- AvaType's own code is relicensed to **Apache-2.0** for 0.5.1,
  after upstream TinyASR relicensed its code, quantized weights
  and float32 checkpoints from GPL-3.0-or-later to Apache-2.0 on
  2026-12-29 (commit `ded454f`). Releases ≤0.5.0 remain
  GPL-3.0-or-later for copies already distributed. Dependency
  audit found no copyleft blocking Apache-2.0 distribution
  (MPL-2.0 file-level components documented; FFmpeg stays
  external; Silero VAD MIT and YODAS v3 CC BY 3.0 unchanged).
  The vendored TinyASR snapshot was updated from pre-relicense
  `39021c5` to post-relicense `c2e03f2` (2026-12-29); the diff is
  licence/README only, with no code or API changes. The model
  manifest revision (pinned 2026-12-28, pre-relicense) still
  needs hash verification before any repin; the weights are
  Apache-2.0 upstream.

### Fixed (Android install-over-previous)
- Debug builds are now a separate testing app
  (`app.avatype.debug`, "AvaType Debug") that installs alongside
  the signed release (`app.avatype`, versionCode 8) and never
  blocks signed updates. A pre-0.5.1 debug install under
  `app.avatype` must be uninstalled once (data-loss warning in
  troubleshooting) before the signed build installs; after that,
  signed updates are in-place. CI now guards the install path
  (debug/release package separation, versionCode increase, pinned
  signing certificate).

### Changed (design)
- Gboard-grade Android keyboard: Material You dynamic color
  (Android 12+, dark fallback), real key surfaces with pressed
  states and key preview popup, one smart suggestion/toolbar
  strip, vector icons, modern bottom row with dedicated Persian
  ZWNJ key. All existing keyboard features preserved.
- Premium design-system pass: Material-3-aligned tokens across
  Android, desktop Voice Studio/Mini Studio and iOS; standardized
  voiceprint logo/icon set (Android adaptive + monochrome,
  desktop, iOS, favicon/OG); premium mobile-first project page
  (download links still point at the published v0.5.0 until
  0.5.1 is published).

## [0.5.0] - 2026-12-30

Multilingual model registry, code-switching, intent-aware
formatting, full Android keyboard, long/streaming recording,
standalone `avatype-agent`, redesigned download page and full
0.5.0 documentation. Published 2026-12-30 (GitHub Releases +
project page); no physical-device, emulator or real-client
testing yet.

### Fixed (multi-pack shells)
- All shells (desktop, Android, iOS) now derive language
  availability from installed packs for **every** multi-language
  pack, not only `en-fa`: a language is available if any installed
  pack covers it, selecting it reuses an installed covering pack
  (current preferred, else smallest installed), and download is
  offered only when nothing installed covers it. Overlaps
  (en via en-fa/en-km/en-es-it-pt/en-ru-uk, fa via en-fa/fa, bn
  via bn/gu-bn-pa-si-or-as) and deletion sync included; shell
  covering lists are parity-checked against the manifest
  (38 packs / 73 languages / 20 multi-language).

### Added (integration)
- Agent exposes the 0.5.0 core: MCP tools `format_text`,
  `detect_intent`, `language_availability` (27 tools total;
  verbatim byte-identical, registry read-only) and CLI
  `avatype-agent format [--intent <i>] [--stdin | <text...>]` +
  `avatype-agent registry [--language <code>]`, with protocol/CLI
  tests. Desktop MCP status now prefers `avatype-agent mcp` and
  falls back to the `avatype-mcp` alias.
- Android 17/sdk37 absorbed from PR #23 (head 2257d1a): the full
  keyboard and long recording land on compileSdk/targetSdk 37.

### Changed
- Android upgraded to compileSdk/targetSdk 37 (Android 17),
  minSdk unchanged at 26: edge-to-edge insets in MainActivity,
  ShareActivity and the IME, explicit predictive-back opt-in,
  NDK r30 for 16 KB page-size alignment (verified in CI),
  core-ktx 1.18.0 → 1.20.0 (appcompat 1.8.0, AGP 9.5.3, Gradle
  9.9.4 and JUnit 4.13.2 were already the latest stable).
  Emulator/physical verification on Android 17 is still pending.

### Added (core, Phase A+B)
- Phase A audit + implementation map (`docs/en/audit-0.5.0-baseline.md`,
  `docs/fa/audit-0.5.0-baseline.md`): baseline 41 core tests; root
  cause of per-language duplication identified above the download
  engine (no core registry/availability API, language-first shells
  pinning one pack per language, pack removal duplicated outside
  core).
- Multilingual model registry in `avatype-core`: one record per
  pack serving many languages, language availability derived from
  installed packs, `ensure_language` reusing an installed covering
  pack before downloading, core `remove_pack` with language-sync
  report and shared-asset retention, persisted
  `.avatype-registry.json` (schema v2) with legacy per-language
  migration and rebuild-from-disk; >2-language packs supported.
- Code-switching preservation post-processing: mixed fa/en and
  ar/en text stays mixed in one sentence, no forced single
  language, no translation/transliteration, Latin technical terms
  keep canonical casing in Persian text, Arabic orthography is not
  Persianized. TinyASR's one-language-per-session limit documented
  honestly; synthetic post-processing benchmark
  (`benchmarks/run_codeswitch_benchmark.py`, no acoustic claim).
- Intent-aware formatting pipeline (local, deterministic, no LLM):
  casual/formal/email/technical-report/notes/bullets/numbered/
  summary/verbatim/prose, intent detection, fa/en normalization
  (ی/ک, ZWNJ affixes, ، ؟ ؛), custom vocabulary/dictionary,
  configurable serde profiles, byte-identical verbatim,
  extractive-only summary labelled as such.
- Long-recording core logic: bounded-memory audio chunker and
  transcript chunk merger (ordering, duplicate suppression, fa/en
  boundary de-duplication, gap reporting), pause/resume/
  interruption session state machine with snapshot/restore,
  session-scoped temp chunk files with orphan listing. Shell
  recorder wiring (incl. Android 120 s cap removal) is a later
  phase; physical-device stability untested.
### Added
- Android full keyboard (voice stays primary): English QWERTY +
  standard Persian layouts with ZWNJ key and shifted forms,
  fa/en switch key + long-press space, shift/caps, symbols
  layer with fa punctuation (؟ ، ؛ « » ٪) and Persian digits,
  backspace long-press repeat, spacebar-drag cursor, suggestion
  strip over bundled fa/en wordlists (~9.4 KB assets) with
  personal dictionary, local clipboard history (capped,
  clearable, never from password fields or sensitive clips),
  categorized emoji picker with recents, keyboard height
  setting, dark-by-default design tokens. Password fields
  disable voice/suggestions/clipboard; no-suggestions fields
  get no strip. Docs: `docs/en/android-keyboard.md` +
  `docs/fa/android-keyboard.md`. Compiled + unit-tested;
  physical-device verification still pending.
- Android long recording: the fixed 120 s cap is removed.
  User max duration (2/5/10/30 min or unlimited, default
  unlimited) plus a 512 MB storage guard; 30 s segments with
  2 s overlap and bounded memory; live streaming primary with
  chunk-wise segment batch fallback merged without duplicated
  or missing boundary words; pause/resume; elapsed status;
  audio-focus-loss and mic-error interruption recovery keeping
  the transcript so far; segment temp files cleaned up. No new
  permissions, no foreground service.
### Added
- Standalone `avatype-agent` binary (crate renamed from
  `avatype-mcp` to `avatype-agent`, one shared library behind two
  thin binaries): CLI subcommands (`mcp`/`serve`, `transcribe`,
  `inspect`, `languages`, `models list|status|download|delete`,
  `status`/`doctor`, `config show|path`, `jobs
  list|status|cancel|retry`, `version`), `--json` machine-readable
  output (schema `avatype-agent/v1`) with structured errors and
  stable exit codes (0/2/1), JSON config file + environment
  overrides (`AVATYPE_AGENT_CONFIG`, `AVATYPE_AGENT_ROOTS`,
  `AVATYPE_MODEL_DIR`) with documented precedence
  (flags > env > config file > defaults), and graceful shutdown
  on stdin EOF, SIGINT and SIGTERM. No GUI, no daemon, no network
  listener: MCP over STDIO and the terminal are the only
  transports. A local HTTP API was evaluated and deliberately not
  built (MCP+CLI suffice; rationale in docs/en/agent.md and
  docs/fa/agent.md).
- Docs: docs/en/agent.md + docs/fa/agent.md (install from the
  release artifact `avatype-agent_<version>_<os>_<arch>.*`, CLI
  reference, generic MCP client config, security model,
  migration). Client compatibility is labelled honestly: tested
  with AvaType's own STDIO harness, not yet tested against
  specific third-party MCP clients.

### Changed
- `avatype-mcp` is now a deprecated alias binary: bare invocation
  still serves the same MCP surface (27 tools in 0.5.0 after the
  integration additions above) / 6 resources / 5 prompts over
  STDIO with the same defaults, so existing MCP client configs
  keep working; migrate to `avatype-agent mcp`. The MCP server
  name follows the binary invoked. `avatype mcp-info` now prints
  the `avatype-agent mcp` config.

### Fixed
- MCP tool arguments are now strictly validated: unknown
  arguments, wrong types, and negative/fractional/overflowing
  integers (e.g. an `audio_track` above u32 range silently
  truncating) are rejected with `invalid_argument` instead of
  being coerced or ignored; required prompt arguments must be
  present instead of silently substituting an empty string.
### Added (distribution & docs)
- All 74 READMEs updated for 0.5.0 (root English, Persian full,
  71 preliminary/machine-translated READMEs get the current English
  status note via `scripts/update-readmes-050.py`, CI-checked);
  stale unpublished/draft claims finalized at publish (v0.5.0 is
  the current release).
- Install guide (EN/FA) with three desktop paths: copyable
  AI-agent prompt, verified one-line installer, direct downloads.
- Verified installers `scripts/install.sh` / `scripts/install.ps1`
  (arch detection, SHA-256 verification against release
  `SHA256SUMS.txt`, `--dry-run`, `--agent` activates with 0.5.0
  agent archives) + fixture tests in CI.
- Agent-integration guide (EN/FA full set incl. per-OS pages and
  examples; honest stubs in the other 71 languages).
- Redesigned download page in `site/` (platform selector,
  3 desktop methods, Android/iOS honesty, fa RTL), activated for
  the real v0.5.0 artifacts at publish.
- Release workflow: distinct `AvaType-Agent-<version>-<os>-<arch>`
  archives (Linux/Windows/macOS arm64+x86_64) in the expected
  artifact set, covered by `SHA256SUMS.txt`; size budget tracks
  `avatype-agent` separately.
- 0.5.0 release notes (EN/FA, published); platform matrix
  updated for 0.5.0 scope.

## [0.4.0] - Unreleased

Visual identity, redesign and update-systems release. Not tagged or
published yet; physical-device testing is still pending, signing
limitations are unchanged (Android self-signed, macOS ad-hoc/not
notarized, Windows unsigned, iOS simulator only, no app stores),
and no update signing key is configured in this build.

### Added
- Brand identity: "voiceprint" logo (primary/light/dark/mono/
  recording/symbol + wordmarks, `brand/`), design tokens and design
  system docs (EN+FA) with computed WCAG contrast. Real app icons
  everywhere: desktop (png/ico/icns), Android adaptive icon
  (foreground/background/monochrome), iOS asset catalog. CI no
  longer overwrites committed icons with the fallback redraw.
- Desktop Voice Studio redesign: sidebar shell
  (Studio/Media/History/Models/Dictionary/Settings), dark theme by
  default with light/system options, live waveform/duration/
  transcript/insertion status, skippable first-run onboarding
  (never forced on returning users), organized Settings
  (Appearance/Language/Voice/Models/Dictionary/History/Updates/
  Privacy/Advanced), labelled demo mode for screenshots.
- Floating Mini Voice Studio (desktop, off by default): compact
  always-on-top window with Idle/Recording/Transcribing/Completed/
  Error states, live transcript preview, pin and geometry
  persistence, tray/Settings toggle. Wayland placement/always-on-top
  remain compositor decisions, documented not bypassed.
- Interface localization: Persian/English/Arabic UI on desktop,
  Android and iOS, auto-detected from the platform locale with a
  persisted override, separate from the spoken/dictation language;
  RTL for fa/ar; never inferred from country/SIM/IP/timezone.
  String-parity check scripts for Android and iOS.
- Android redesign: voice-first Home, local-only History, searchable
  Models with explicit download confirmation, Settings mirroring
  desktop, skippable onboarding, localized IME with explicit
  Stop/Cancel and editor-identity guard, text share target
  (preview → save to History/copy/discard; still media-free).
  Also fixes a bug where a finished dictation result was discarded.
- iOS redesign: Home/History/Models/Settings, skippable onboarding
  (keyboard step is instructions-only; iOS cannot detect
  enablement), searchable models, local-only App Group history,
  localized keyboard with explicit App Group/Full Access errors.
  Batch dictation and the extension microphone restriction are
  unchanged and stated in the UI.
- Update systems (`crates/avatype-update`): validated update
  metadata (channels, platform/arch/min-OS matching, staged
  rollout, withdrawn/rollback), opt-in preferences, resumable
  SHA-256-verified downloads, honest unverified-signature status
  when no key is configured, per-platform install handoff plans
  (nothing installs silently), and model-update catalog/consent/
  cleanup that never deletes a working model before its verified
  replacement. CLI: `update-check`, `model-status`,
  `model-cleanup`. Desktop Settings → Updates runs a real manual
  check against a metadata URL you configure (or
  `AVATYPE_UPDATE_METADATA_URL`); with none configured it checks
  nothing and says so. No background/automatic checks are scheduled
  in this build, and a check never downloads or installs.

### Fixed
- Codex review follow-ups (pre-merge): external-translation consent
  can no longer be bypassed by a `localhost.<domain>` endpoint
  (exact URL host parsing; userinfo credentials rejected);
  root-restricted (MCP) export/mux refuse a symlink at the output
  leaf instead of writing through it outside the root; WebM
  subtitle mux uses the `webvtt` encoder the WebM muxer accepts
  (was `srt`, which always failed); the desktop Media Studio
  external-translation option is wired end to end (endpoint/model
  fields, per-job consent, API key only via a named environment
  variable — never entered or stored); desktop subtitle export no
  longer overwrites silently (structured `output_exists` result,
  explicit overwrite confirmation); iOS rollback offers now plan an
  App Store handoff instead of an invalid-state error.

### Changed
- Version 0.4.0 everywhere (Android versionCode 6, iOS build 6);
  `scripts/check-versions.py` now also covers `avatype-update`.
- Desktop main window is larger (1020×780) for the Studio shell;
  existing settings/model installs migrate untouched (new fields
  default).

### Notes
- Evidence labels stay honest: desktop/Android/iOS redesigns are
  compiled/unit-checked as documented in `TESTING_MATRIX.md` and
  `docs/en/engineering-report-0.4.0.md`; no emulator or physical
  claim is made for 0.4.0 yet.
- Deferred: automatic update scheduling, download/install handoff
  in the shells (needs signing keys + per-platform consent flows),
  store submission, marketing screenshots/video.

## [0.3.0] - Unreleased

Media, subtitles and MCP release. Not tagged or published yet;
physical-device testing of 0.2.2 is still pending and no app-store
submission is included.

### Added
- Media engine (`crates/avatype-media`): inspect/metadata/audio-track
  selection/extraction/muxing via the user's system FFmpeg/FFprobe
  (optional system dependency, minimum 4.4, probed capabilities,
  typed missing/too-old/codec errors with per-OS install
  instructions; never bundled, never auto-installed). WAV
  transcription works without FFmpeg.
- Subtitle engine: integer-ms cues, movie/education/general/short-form
  segmentation profiles, SRT/WebVTT/TXT/JSON export and parsing,
  Persian RTL and mixed fa/en support.
- Translation provider abstraction, disabled by default (mock +
  user-configured OpenAI-compatible); cue timing/ids never modified.
- Job system: real progress, cancellation, retry, persistent
  metadata and restart recovery.
- Optional MCP server (`avatype-mcp`, STDIO, off by default, no
  daemon/listener): 24 tools, 6 resources, 5 prompts on the shared
  service layer, root-restricted filesystem, confirm gates.
- Desktop Media Studio and MCP settings section; CLI media commands
  (`inspect`, `transcribe-media`, `export-subtitles`, `jobs`,
  `mcp-info`, FFmpeg doctor preflight).
- Licensing audit (`THIRD_PARTY_LICENSES.md`,
  `LICENSE_COMPATIBILITY_REPORT.md`): distribution remains
  GPL-3.0-or-later because TinyASR code and models are GPL-3.0.
- Dependency-diet pass: core/CLI/mobile stay free of tokio/rmcp/
  Tauri/media weight; size budget script and baseline.

### Notes
- Android/iOS remain voice-typing focused: no FFmpeg, Media Studio
  or MCP dependency on mobile in 0.3.0.
- Models stay separate on-demand downloads, never in the installer.

## [0.2.2] - 2026-12-29

Hardening release from the A01–A38 engineering audit
(`ENGINEERING_AUDIT.md`). No new user-facing features; reliability,
data-safety and security fixes throughout. Physical-device testing
is still pending (`DEVICE_TESTING.md`); signing limitations are
unchanged from 0.2.1 (Android self-signed APK on the project page,
macOS ad-hoc/not notarized, Windows unsigned, iOS simulator only,
no app stores). This release adds a CycloneDX SBOM asset.

### Fixed
- Desktop paste shortcut: the Ctrl/Cmd modifier is now always
  released, even if the paste key click fails (previously it could
  stay stuck down and corrupt subsequent typing).
- Corrupt settings/history files are no longer silently reset and
  overwritten: last-good backup fallback, corrupt bytes quarantined
  for recovery, atomic fsynced writes, private permissions.
- WAV input validation (formats/channels/rates/truncation) and
  sample-rate guards; anti-aliased resampling (no more aliasing
  fold-back from 48 kHz microphones).
- Dictionary replacements are whole-phrase only (no rewriting
  inside longer words); Persian ZWNJ/spacing/ي-ك normalization.
- Language auto-detection now requires minimum confidence instead
  of silently guessing; model installs are serialized across
  processes; download cancellation works through the native API.
- Android: dictation result no longer discarded by a stuck
  "transcribing" state; microphone-permission feedback; IME
  state refresh. iOS: App Group failures are explicit errors
  instead of silent split state.
- Dependencies: enigo 0.6 / zbus 5.19.1 clear cargo-audit
  advisories; desktop lockfile now audited in CI.

## [0.2.1] - 2026-12-28

Installability and signing fix release. 0.2.0 shipped an unsigned
Android release APK, which Android refuses to install ("invalid
package"); that must never ship again.

### Fixed
- Android: a dedicated self-signed release keystore now exists
  (kept privately outside the repository; never committed). The
  signed, installable release APK is linked from the project page
  <https://4rsh14.github.io/avatype/> until the four `ANDROID_*`
  GitHub secrets (`ANDROID_KEYSTORE_BASE64`,
  `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`,
  `ANDROID_KEY_PASSWORD`) are added, after which CI signs release
  APK/AAB automatically. Signing certificate SHA-256 fingerprint:
  `77:5D:47:26:73:7B:BE:1A:DB:89:E4:70:73:9A:3F:EF:CE:AE:6D:05:15:4F:76:AB:64:6F:8A:3B:2D:1E:DB:50`.
  Releases no longer include unsigned release APK/AAB at all; when
  CI signing secrets are absent, the only Android file in the
  GitHub release is a debug-signed APK clearly named
  `installable-for-testing`.
- macOS: DMGs are ad-hoc signed (signing identity `-`) when no
  Apple certificate secrets are configured, so the app actually
  runs on Apple Silicon (unsigned arm64 apps are killed by macOS).
  Ad-hoc is not notarization: first launch still needs
  right-click → Open, and notarization requires a paid Apple
  Developer account.
- Linux/Wayland text insertion: insertion now tries `wl-copy`
  (wl-clipboard), `wtype` and `ydotool` in addition to the existing
  paths, and shows an explicit clipboard-only notice when no
  synthetic-input tool is available instead of failing silently.
  On Arch: `sudo pacman -S wl-clipboard wtype ydotool`.

### Added
- Android live streaming dictation: new FFI streaming session API
  (create/feed/poll-partial/finish/cancel/free, C + JNI, bounded,
  typed errors) wired into the Android app and IME — partial text
  updates live via composing text and the final text is committed
  on stop; batch transcription remains as automatic fallback.
  Streaming was previously desktop-only because the mobile FFI
  exposed only batch transcription, not because Android cannot
  stream. Evidence: unit + real-model local test + CI compile;
  on-device verification pending.
- Recording overlay: desktop shows a small always-on-top,
  non-focus-stealing recording pill (pulsing dot, level-reactive
  waveform, timer, inserted/copied state); Android shows an
  animated recording bar in the IME and app (no overlay
  permission). Wayland placement/focus remain compositor-controlled.
- App theme now matches the project site (dark #0e1217 background,
  #151a21 panels, #303947 borders, #ecf1f7 text, #42ddf4 turquoise
  accent) on desktop, Android and iOS.
- Telegram-style descriptive model list on desktop and Android:
  each language/pack is presented with a human-readable name and
  description instead of bare language codes.
- Diagnostics: clearer in-app/CLI diagnostic output for model,
  microphone and text-insertion problems, so failure reports carry
  the platform details needed to act on them.

### Changed
- Version synchronized to 0.2.1 across the Rust workspace, desktop
  app, Android (`versionCode` 3) and iOS (build 3). The vendored
  TinyASR crate keeps its upstream version 0.1.0.
- Windows bundles remain unsigned on purpose (no fake
  self-signing): expect a SmartScreen warning on first run and
  verify downloads against `SHA256SUMS.txt`.
- iOS remains a labelled simulator build in releases; there is no
  signed IPA without an Apple Developer account. The device route
  is sideloading a self-built app with AltStore/SideStore and a
  free Apple ID.

## [0.2.0] - 2026-12-28

First tagged-release candidate. This is a release-readiness pass, not
a store release: nothing is published to Google Play or the App
Store, and signing limitations are stated per artifact (see below).

### Added
- Rust core: verified model manager, audio pipeline, text
  normalization, dictionary, local settings/history.
- TinyASR engine integration (vendored, GPL-3.0-or-later) with
  streaming sessions, language detection and word timestamps.
- All 73 TinyASR language codes across 38 model packs (36.6-46.3 MB
  per pack download, SHA-256 verified, pinned manifest). Recognition
  quality is not claimed to be equal for every language; measured
  evidence so far covers Persian and English on synthetic speech.
- CLI: `download-model`, `languages`, `transcribe`, `doctor`.
- Tauri 2 desktop app (Linux/Windows/macOS): streaming dictation with
  live partials, tray, global shortcut, Wayland `--toggle`,
  insertion with clipboard fallback.
- Android app and voice-dictation IME keyboard (Kotlin over Rust
  FFI). Mobile dictation is batch mode (record, then transcribe);
  the keyboard is a voice keyboard, not a full QWERTY keyboard.
- iOS containing app and compliant keyboard extension. Keyboard
  extensions have no microphone access (Apple restriction, not
  bypassed): record in the app, insert from the keyboard.
- Documentation in all 73 languages (English and Persian maintained;
  other translations are preliminary/machine translations).
- Release-readiness checks: `scripts/check-versions.py` (every
  platform version field must agree with the tag) and
  `scripts/check-languages.py` (73-code/38-pack parity across the
  manifest and all platform registries), both wired into CI and
  release verification.
- CI/CD: tests, desktop bundles, Android APK/AAB, iOS simulator
  build, tagged releases with SHA-256 checksums.

### Changed
- Version synchronized to 0.2.0 across the Rust workspace, desktop
  app, Android (`versionCode` 2) and iOS (build 2). The vendored
  TinyASR crate keeps its upstream version 0.1.0.
- Release workflow: tag/version verification before building,
  precise per-platform artifact selection with architecture checks,
  macOS Intel cross-compiled on current runners, and explicit
  signing status per artifact. Without signing secrets, Android
  artifacts are unsigned, iOS ships only as a labelled simulator
  build, and desktop bundles are unsigned/unnotarized -- none of
  these are production-signed builds.
- Licence scanning in CI is fail-closed.

### Known limitations
- Test evidence is labelled compiled / unit / integration /
  emulator / physical; several platforms are compile-gated only and
  real-microphone accuracy is not yet measured.
- Branding is a generated placeholder icon; no screenshots yet.
