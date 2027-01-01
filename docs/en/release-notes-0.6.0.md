# AvaType 0.6.0 release notes

TinyTranslate any-to-any translation release: speak one
language, type another — direct among all 73 speech languages,
fully offline. Bergamot fa↔en stays as the light/fast fallback.
Android versionCode 17 / iOS build 17. In development; not yet
published.

## What is new

- **TinyTranslate primary engine.** Vendored zero-dependency
  Rust engine (`crates/tinytranslate`, Apache-2.0 code+models,
  pinned commit `7a5531c`; upstream `web/` prebuilt wasm
  deliberately not shipped) translating directly any-to-any
  among 82 languages, including all 73 AvaType speech languages
  (plus ca, cy, gl, jv, mt, ne, ps, so, tl for text). No English
  pivot.
- **Modular shared packs, optional downloads.** Shared core
  ~25 MB once; per language embedding ~3.4 MB + encoder ~7 MB +
  decoder ~7.4 MB. First direction ~47 MB, each extra language
  ~10 MB. All 247 files pinned with compressed+extracted
  SHA-256 in `models/tinytranslate-manifest.json`; resumable
  verified install, storage visibility, reference-counted
  deletion. Nothing bundled; no cloud, account or API key.
- **Bergamot kept as light/fast fallback.** fa↔en ~15 MB per
  direction, ~5× faster at comparable fa↔en quality on the
  FLORES sample. Engine selection Auto (TinyTranslate when
  installed, else Bergamot) / TinyTranslate / Bergamot; beam 1
  (greedy) is the dictation default, beam 2/4 in settings.
- **Same pipeline contract.** Partials stay source text; only
  finalized segments translate, once, before commit; language
  mismatch or failure inserts the original with the reason.
- **Wired everywhere.** Desktop + Android settings (73-language
  pickers, engine, beam, per-direction/core/language storage),
  `avatype-agent translate --from X --to Y --engine ... --beam
  ...` for any pair, media subtitle `local`/`tinytranslate`/
  `bergamot` providers, FFI/JNI/Swift bridge (iOS settings UI
  still a follow-up).
- **Measured quality/latency.** 100 FLORES-200 devtest
  sentences (stride sample, same scoring as Bergamot),
  4 threads, build host, peak RSS ~68 MB, zero empty outputs:
  TinyTranslate fa→en beam 1 chrF++ 59.68 / BLEU 30.65,
  836 ms/sentence (beam 4: 60.05/31.06, 1642 ms); en→fa beam 1
  55.10/28.86, 877 ms (beam 2: 55.38/29.20, 1203 ms). Direct
  non-English beam 2: fa→ar 46.29, fa→tr 49.27, de→fa 49.74
  chrF++. Bergamot fa→en 60.66/32.1, 173 ms; en→fa 55.31/28.5,
  180 ms. Verdict: comparable quality, ~5× slower, ~2×
  download — primary any-to-any with beam 1 dictation default,
  Bergamot light/fast fallback. Full table:
  docs/en/translation.md.

## Honest limits

- Phone latency unmeasured until physical testing; numbers
  above are the build host.
- Small on-device model quality, not a cloud LLM; review
  important text.
- iOS settings UI follow-up; keyboard extension cannot access
  the microphone (Apple restriction). Nothing on any store;
  macOS ad-hoc signed/unnotarized, Windows checksums, iOS
  simulator-only.
