# Offline speech translation (0.5.9)

Speak Persian, type English — or speak English, type Persian —
fully offline. AvaType translates the finalized dictation segment
on-device with Mozilla's Bergamot paired models (the Firefox
Translations models) before inserting it. No cloud, no account,
no API key; after the optional model download nothing leaves the
device.

## How it behaves

- **Opt-in, off by default.** Enable it in desktop Settings →
  Speech translation, or Android Settings → Speech translation,
  and pick the spoken (source) and typed (target) languages.
- **Partials are provisional source text.** While you speak, the
  live preview/composing text stays in the language you are
  speaking. Only the finalized segment is translated, exactly
  once, before it is committed/inserted. Committed text is never
  rewritten by translation afterwards.
- **Language mismatch never guesses.** Translation runs only when
  the recognized language matches the configured source. If
  auto-detection heard a different language, the original text is
  inserted untouched.
- **Failure falls back to your words.** If the model is not
  downloaded, the engine fails, or the output is empty, the
  original finalized text is inserted and the reason is shown.
  Translation can never silently corrupt or swallow dictation.
- **Sentence-wise.** Long finalized segments are split into
  sentences, translated one by one, and reassembled, so nothing
  truncates at the model's length window. Persian output gets
  the same spacing normalization as dictation, plus ZWNJ
  rejoining of «می»/«نمی» («می روم» → «می‌روم») and repair of
  SentencePiece byte pieces (e.g. Persian digits).

## Models: optional downloads, pinned hashes

Models are **never bundled**. Each direction is a separate
consent download, verified exactly like ASR packs: pinned
compressed and extracted SHA-256 in
`models/translation-manifest.json`, resumable download, atomic
install, storage size shown before and after, deletable from the
same settings section. Files live in `<model-dir>/translation/`.

| Direction | Download | Installed | Architecture | Licence |
|---|---:|---:|---|---|
| fa → en | 15.4 MB | 21.9 MB | Bergamot tiny (6-layer encoder, 2-layer SSRU decoder, int8) | MPL-2.0 |
| en → fa | 15.2 MB | 21.6 MB | Bergamot tiny | MPL-2.0 |

Source: Mozilla's public Firefox Translations model registry
(`mozilla/translations`, registry pinned 2027-01-01). The engine
is `fxtranslate` 0.5.1, a Rust reimplementation of the Firefox
Translations inference engine (MPL-2.0), built in its portable
scalar configuration: the SIMD kernel assumes i8mm/AVX2 with no
runtime dispatch, which would crash on phones without i8mm, so
AvaType deliberately trades some speed for a kernel that runs
everywhere. Enabling SIMD safely needs upstream runtime dispatch
(follow-up).

## Coverage: speech ≠ translation

AvaType recognizes **73 languages** (38 TinyASR packs).
Translation coverage is narrower and English-axis, because
Bergamot models are *paired*: a direction exists only as
`x → en` or `en → x`, never arbitrary any-to-any.

| Coverage | Directions | Languages |
|---|---:|---:|
| Pinned and usable in AvaType 0.5.9 | 2 (fa→en, en→fa) | 2 |
| Published upstream by Mozilla (not yet pinned here) | 118 | 61 |

Upstream directions cover af, ar, az, be, bg, bn, bs, ca, cs, da,
de, el, en, es, et, eu, fa, fi, fr, gl, gu, hbs, he, hi, hr, hu,
id, is, it, ja, kn, ko, lt, lv, ml, mr, ms, nb, nl, nn, no, pl,
pt, ro, ru, sk, sl, sq, sr, sv, ta, te, th, tl, tr, ug, uk, ur,
vi, zh, zh_hant — each to/from English (a few one-way). Pinning
another pair is a registry entry plus hash verification; the
architecture is already generic. Two-leg English-pivot
translation (fa → en → de) is a planned follow-up, not silently
implied: it would double latency and compound errors, so it will
be labelled as pivoted when it ships. NLLB was evaluated and
rejected: CC-BY-NC licence and ~1.8 GB distilled size contradict
the lightweight, permissively-licensed product.

## Quality and latency (measured)

Benchmark: 100 sentences stride-sampled across the FLORES-200
devtest set (CC-BY-SA-4.0, not vendored; reproduce with
`scripts/benchmark-translation.py`), translated through the real
`avatype-agent translate` path on the build host (Linux x86_64,
portable scalar kernel). chrF++ is corpus-level; BLEU-4 uses
simple regex tokenization (not sacrebleu 13a), so compare chrF++
against Mozilla's published FLORES numbers, not BLEU.

| Direction | chrF++ | BLEU-4 (simple tok.) | Latency |
|---|---:|---:|---:|
| fa → en | 60.66 | 32.1 | 173 ms/sentence |
| en → fa | 55.31 | 28.5 | 180 ms/sentence |

Mozilla's own full-devtest FLORES metrics for these exact models:
fa→en chrF++ 58.3 / BLEU 32.1; en→fa chrF++ 51.3 / BLEU 23.7.
Our 100-sentence sample is noisier and FLORES is formal written
text, not dictation speech — treat both as orientation, not a
dictation-quality claim. Everyday sentences translate cleanly
(«لطفاً این فایل را برای من بفرست» → "Please send me this
file."); known weaknesses are the usual small-model ones:
dropped discourse words in unpunctuated input, occasional
literal idioms, and register shifts (formal/informal «شما/تو»).

## Where it is wired

- **Desktop**: Settings → Speech translation (enable, source/
  target, per-pair download/delete with sizes, coverage note);
  dictation translates the finalized segment before insertion.
- **Android keyboard**: same settings card in the app; the IME
  translates the finalized segment on the finishing thread
  before commit. Physical-device verification is pending, as
  with the rest of the keyboard.
- **CLI/agent**: `avatype-agent translate [--from fa] [--to en]
  <text…>|--stdin`, `translate status|download|delete`.
- **Media subtitles**: the existing translation-provider
  abstraction gained a local `bergamot` provider (same models,
  no text leaves the device); the optional user-configured
  OpenAI-compatible provider is unchanged.
- **iOS**: FFI/Swift bridge methods exist and compile; settings
  UI wiring in the containing app is a follow-up, and the
  keyboard extension still cannot access the microphone (Apple
  restriction).

## Honest limits

- Only fa↔en is pinned in 0.5.9. Selecting anything else is
  rejected with the pinned list, never silently stored.
- Translation quality is a 17M-parameter tiny model's, not a
  cloud LLM's. Names, numbers and mixed-language speech can
  mistranslate; the original is one fallback away only when
  translation *fails*, not when it is merely wrong — review
  important text.
- Code-switching speech (fa/en mixed) is recognized as one
  language and translated as that language; mixed segments may
  lose the embedded other-language words.
- Model hosting is Mozilla's public registry bucket. Mirroring
  the pinned files to AvaType-controlled hosting is a release
  follow-up; hashes pin the content either way.
