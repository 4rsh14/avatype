# Offline speech translation (0.6.0)

Speak one language, type another — direct any-to-any among all
73 AvaType speech languages, fully offline. AvaType translates
the finalized dictation segment on-device before inserting it.
No cloud, no account, no API key; after the optional model
download nothing leaves the device.

Two local engines:

- **TinyTranslate (primary)** — a vendored zero-dependency Rust
  engine (`crates/tinytranslate`, Apache-2.0 code and models)
  with modular packs: one shared core plus per-language
  embedding/encoder/decoder files. It translates **directly**
  between any two of its 82 languages (which include all 73
  speech languages, plus ca, cy, gl, jv, mt, ne, ps, so, tl for
  text) — no English pivot, so fa→de is one model pass, not two.
- **Bergamot (light/fast fallback)** — Mozilla's paired Marian
  models (Firefox Translations, MPL-2.0) via the `fxtranslate`
  Rust engine, pinned for fa↔en only. On the same benchmark
  sample it is ~5× faster than TinyTranslate at comparable
  fa↔en quality and about a third of the first-download size,
  so it stays as the low-latency option for that pair.

Engine selection is **Auto** by default: TinyTranslate when its
packs for the direction are installed, otherwise an installed
Bergamot pair. Choosing an engine explicitly is honoured
exactly — a missing model reports the reason and inserts your
original text, it never silently switches engines.

## How it behaves

- **Opt-in, off by default.** Enable it in desktop Settings →
  Speech translation, or Android Settings → Speech translation,
  and pick any spoken (source) and typed (target) language,
  the engine, and the TinyTranslate beam width.
- **Beam 1 is the dictation default.** Greedy decoding measured
  nearly identical quality to beam 2/4 (within ~0.2–0.4 chrF++)
  at much lower latency; raise it in settings / `--beam` when
  quality matters more than speed.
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
  rejoining of «می»/«نمی» («می روم» → «می‌روم»).

## Models: optional downloads, pinned hashes

Models are **never bundled**. Every download is a separate
consent action, verified exactly like ASR packs: pinned
compressed and extracted SHA-256, resumable download, atomic
install, storage size shown before and after, deletable from the
same settings section. Files live in `<model-dir>/translation/`.

TinyTranslate packs are modular and shared
(`models/tinytranslate-manifest.json`, upstream commit
`7a5531ca12c0712394664dd7dc9f94d888c9a6c5`, fetched from
raw.githubusercontent.com at that pinned commit):

| Piece | Download (gz) | Needed for |
|---|---:|---|
| Shared core | ~25 MB | every direction, downloaded once |
| Per language: embedding | ~3.4 MB | that language as source or target |
| Per language: encoder (`_in`) | ~7 MB | that language as source |
| Per language: decoder (`_out`) | ~7.4 MB | that language as target |

A direction src→tgt needs five files (core, src embedding,
src encoder, tgt embedding, tgt decoder): the **first direction
is ~47 MB**, each additional language adds ~10 MB, and the
reverse direction reuses the embeddings. Deleting a direction
or a language is reference-counted — shared core/language files
another downloaded direction still needs are kept. The settings
UI prices a direction by the files still missing, so the consent
number is what will actually be fetched.

Bergamot pairs (`models/translation-manifest.json`):

| Direction | Download | Installed | Architecture | Licence |
|---|---:|---:|---|---|
| fa → en | 15.4 MB | 21.9 MB | Bergamot tiny (6-layer encoder, 2-layer SSRU decoder, int8) | MPL-2.0 |
| en → fa | 15.2 MB | 21.6 MB | Bergamot tiny | MPL-2.0 |

Bergamot source: Mozilla's public Firefox Translations model
registry (`mozilla/translations`, registry pinned 2027-01-01).
The engine is `fxtranslate` 0.5.1, built in its portable scalar
configuration: the SIMD kernel assumes i8mm/AVX2 with no runtime
dispatch, which would crash on phones without i8mm, so AvaType
deliberately trades some speed for a kernel that runs
everywhere. TinyTranslate, by contrast, detects CPU features at
runtime (including ARM dotprod on phones like the Galaxy A52s).

TinyTranslate model provenance (upstream attribution): teacher
models Tencent Hy-MT3 and Qwen3.8; training datasets FineWeb,
FineWeb2, HPLT, Wikipedia, Aya and OpenAssistant. Code and
models are Apache-2.0; see `crates/tinytranslate/VENDORED.md`,
`NOTICE` and `THIRD_PARTY_LICENSES.md`. The upstream `web/`
prebuilt wasm is deliberately not shipped.

## Coverage: speech = translation (73), plus 9 text-only

| Coverage | Directions | Languages |
|---|---:|---:|
| Speech recognition (TinyASR) | — | 73 |
| TinyTranslate (primary) | any-to-any direct (82×81) | 82, incl. all 73 speech languages |
| Bergamot pinned in AvaType (fallback) | 2 (fa→en, en→fa) | 2 |
| Bergamot published upstream (not pinned here) | 118 English-axis | 61 |

So every language you can dictate in, you can also translate
from and to, directly. The 9 extra TinyTranslate languages
(ca, cy, gl, jv, mt, ne, ps, so, tl) have no speech pack, but
work as translation source/target for text (CLI, subtitles).
NLLB remains rejected: CC-BY-NC licence and ~1.8 GB distilled
size contradict the lightweight, permissively-licensed product.

## Quality and latency (measured)

Benchmark: 100 sentences stride-sampled across the FLORES-200
devtest set (indices 0..990 step 10; CC-BY-SA-4.0, not
vendored), same sample and scoring as the Bergamot benchmark,
4 threads on the build host (Linux x86_64), peak RSS ~68 MB,
model load 0.2–0.6 s, zero empty outputs. chrF++ is
corpus-level; BLEU-4 uses simple regex tokenization (not
sacrebleu 13a). Reproduce with `scripts/benchmark-translation.py
--engine tinytranslate|bergamot --beam N`.

| Engine / direction | Beam | chrF++ | BLEU-4 (simple tok.) | Latency |
|---|---:|---:|---:|---:|
| TinyTranslate fa → en | 1 | 59.68 | 30.65 | 836 ms/sentence |
| TinyTranslate fa → en | 2 | 59.87 | 30.91 | 1059 ms/sentence |
| TinyTranslate fa → en | 4 | 60.05 | 31.06 | 1642 ms/sentence |
| TinyTranslate en → fa | 1 | 55.10 | 28.86 | 877 ms/sentence |
| TinyTranslate en → fa | 2 | 55.38 | 29.20 | 1203 ms/sentence |
| TinyTranslate en → fa | 4 | 55.16 | 29.18 | 2287 ms/sentence |
| TinyTranslate fa → ar (direct) | 2 | 46.29 | 14.49 | 1397 ms/sentence |
| TinyTranslate fa → tr (direct) | 2 | 49.27 | 18.29 | 1327 ms/sentence |
| TinyTranslate de → fa (direct) | 2 | 49.74 | 21.56 | 1632 ms/sentence |
| Bergamot fa → en | — | 60.66 | 32.1 | 173 ms/sentence |
| Bergamot en → fa | — | 55.31 | 28.5 | 180 ms/sentence |

Single-threaded, TinyTranslate fa→en beam 2 measured
1329 ms/sentence — the 4-thread budget is worth having, and
beam 1 remains the dictation default.

Honest reading: for fa↔en quality is comparable (TinyTranslate
chrF++ slightly below fa→en, en→fa beam 2 slightly above;
en→fa BLEU above Bergamot); Bergamot is ~5× faster and ~⅓ the
first download,
which is why it stays. TinyTranslate's value is direct
any-to-any coverage, at roughly 0.9 s per sentence at beam 1 —
noticeable after a finalized segment, acceptable for dictation,
and the reason beam 1 is the default. FLORES is formal written
text, not dictation speech — treat these as orientation, not a
dictation-quality claim. Everyday sentences translate cleanly;
known small-model weaknesses: dropped discourse words in
unpunctuated input, occasional literal idioms, register shifts
(formal/informal «شما/تو»), names/numbers in mixed-language
speech.

## Where it is wired

- **Desktop**: Settings → Speech translation (enable, source/
  target pickers over all 73 speech languages, engine, beam,
  selected-direction + core + per-language download/delete with
  sizes, Bergamot pairs, coverage note); dictation translates
  the finalized segment before insertion.
- **Android keyboard**: same settings card in the app (language
  picker dialog over 73, engine, beam); the IME translates the
  finalized segment on the finishing thread before commit.
  Physical-device verification is pending, as with the rest of
  the keyboard.
- **CLI/agent**: `avatype-agent translate [--from X] [--to Y]
  [--engine auto|tinytranslate|bergamot] [--beam 1..4]
  <text…>|--stdin`, `translate status|download|delete` — any
  pair, not just fa↔en.
- **Media subtitles**: local providers `local` (auto),
  `tinytranslate` and `bergamot` on the existing
  translation-provider abstraction (same packs, no text leaves
  the device); the optional user-configured OpenAI-compatible
  provider is unchanged.
- **iOS**: FFI/Swift bridge methods (status, engine-aware
  ensure/delete/translate) exist and compile; settings UI
  wiring in the containing app is a follow-up, and the keyboard
  extension still cannot access the microphone (Apple
  restriction).

## Honest limits

- Translation quality is a small on-device model's, not a cloud
  LLM's. The original is one fallback away only when translation
  *fails*, not when it is merely wrong — review important text.
- Code-switching speech (fa/en mixed) is recognized as one
  language and translated as that language; mixed segments may
  lose the embedded other-language words.
- TinyTranslate latency on a phone is unmeasured until physical
  testing; the numbers above are the build host. Bergamot
  remains the safer choice for fa↔en speed on weak hardware.
- Model hosting is upstream GitHub (TinyTranslate, pinned
  commit) and Mozilla's registry bucket (Bergamot). Mirroring
  the pinned files to AvaType-controlled hosting is a release
  follow-up; hashes pin the content either way.
