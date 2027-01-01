# AvaType 0.5.9 release notes

Offline speech translation release: speak Persian, type
English — or speak English, type Persian — with Mozilla
Bergamot paired models running on-device.
Android versionCode 16 / iOS build 16.

## What is new

- **Speech translation, opt-in and offline.** Enable it in
  desktop or Android settings and pick the spoken (source) and
  typed (target) languages. Streaming partials stay provisional
  source-language text; only the finalized segment is
  translated, exactly once, before insertion/commit. A
  recognized-language mismatch or any translation failure
  inserts the original text and shows the reason — committed
  text is never silently corrupted or swallowed.
- **Pinned Bergamot models, optional downloads.** fa→en
  (15.4 MB download / 21.9 MB installed) and en→fa (15.2 /
  21.6 MB), MPL-2.0, from Mozilla's public Firefox Translations
  registry, pinned compressed+extracted SHA-256 in
  `models/translation-manifest.json`, resumable verified
  install and deletion with storage visibility — the same
  pattern as ASR packs. Nothing is bundled; no cloud, account
  or API key. Engine: `fxtranslate` 0.5.1 (Rust, MPL-2.0) in
  its portable scalar configuration, because the SIMD kernel
  assumes i8mm/AVX2 without runtime dispatch and would crash
  on phones without i8mm.
- **Honest coverage.** Speech recognition covers 73 languages;
  translation in 0.5.9 pins fa↔en only. Bergamot upstream
  publishes 118 English-axis directions for 61 languages;
  other directions are not pinned yet, English-pivot two-leg
  translation is a labelled follow-up, and NLLB was rejected
  (CC-BY-NC, ~1.8 GB). Full matrix: docs/en/translation.md.
- **Measured quality/latency.** 100 FLORES-200 devtest
  sentences per direction through the real agent path:
  fa→en chrF++ 60.66, 173 ms/sentence;
  en→fa chrF++ 55.31, 180 ms/sentence
  (build host, scalar kernel; Mozilla's full-devtest numbers
  for these models are chrF++ 58.3 / 51.3). Reproduce with
  `scripts/benchmark-translation.py`.
- **Everywhere the core goes.** Desktop settings + dictation
  hook, Android settings card + IME finalized-segment hook,
  `avatype-agent translate` CLI (text/--stdin/status/download/
  delete), a local `bergamot` provider for media subtitles
  through the existing provider abstraction, and FFI/JNI/Swift
  bridge methods. iOS settings UI wiring is a follow-up.
- Desktop settings saves no longer reset the voice session
  config (it was rebuilt from defaults on every save).

## Honest limits

Evidence is compiled/unit/integration plus the FLORES sample
above; physical Galaxy A52s verification (keyboard translation
on a real phone, latency on Snapdragon 778G) is still pending,
as is the 0.5.8 signed-APK hosting this release builds on.
Translation quality is a 17M-parameter tiny model's: names,
numbers, idioms and mixed fa/en speech can mistranslate, and
the original text is the fallback only when translation fails,
not when it is merely wrong. Model hosting is Mozilla's public
registry bucket; mirroring to AvaType-controlled hosting is a
release follow-up (hashes pin content either way).
