# Model management

AvaType recognition runs on TinyASR INT4 model packs. Nothing is
bundled: you download only the pack(s) you need, once, and then
everything works offline. This behaviour predates 0.3.0; 0.3.0 adds
MCP tools over the same manager (see
[mcp-tool-reference.md](mcp-tool-reference.md)).

## Catalog

- **38 packs covering 73 languages.** Persian + English ship as one
  combined default pack (`en-fa`); most other packs cover one or a
  few related languages.
- Pack sizes are roughly **36.6–46.3 MB**. Only `.tzf.gz` runtime
  packs are ever downloaded — never float32 checkpoints.
- Exactly one language per recognition; `auto` runs language
  identification (tinylid) first, then recognises in that language.
- Recognition quality is **not** claimed equal for all 73 languages;
  measured evidence covers Persian and English.

## Pinned manifest and verification

- The catalog is `models/manifest.json` in the repository: source
  (Hugging Face `TelegramMessenger/TinyASR`), pinned revision,
  per-pack files, sizes and **SHA-256** for every file.
- Downloads are resumable and cancellable, verified against the
  manifest hash, and installed atomically (download → verify →
  rename), so a partial or corrupt download never looks installed.
- Manual/offline install from local files is supported; files are
  still verified against the manifest before use.
- Per-file status is explicit: `installed`, `missing`, `corrupt`
  (hash mismatch) or `unverified`. `avatype doctor` reports it; MCP
  exposes it as `get_model_status` / `verify_model`.
- There is no arbitrary-URL download path, in the UI, CLI or MCP.

## Where models live

| Platform | Location |
|---|---|
| Linux | `~/.local/share/avatype/models/` |
| Windows | `%LOCALAPPDATA%\AvaType\models\` |
| macOS | `~/Library/Application Support/AvaType/models/` |
| Android | App-private storage |
| iOS | App container / App Group |

## Managing packs

- CLI: `avatype languages` lists languages and packs;
  `avatype download-model [pack]` downloads (default `en-fa`);
  `avatype doctor` checks installed files.
- Desktop: pack picker in settings, with download progress and
  removal.
- MCP: `list_models`, `get_model_status`, `download_model` (job),
  `verify_model`, `remove_model` (confirmation required).
- Removing a pack deletes its files; re-downloading later is always
  possible from the same pinned manifest. Removing the pack a
  running job is using is refused until the job finishes.

## Licence note

TinyASR code and models were relicensed to Apache-2.0 upstream on
2026-12-29, and AvaType's own code is Apache-2.0 from 0.5.1
(≤0.5.0 was GPL-3.0-or-later). Attribution is in NOTICE. The
pinned Hugging Face revision predates the relicense; repinning
still needs post-relicense file hashes verified against the
manifest — do not silently repin. Model packs must not be
relabelled under a different licence.

## Multilingual registry (0.5.0 core)

One model pack is **one registry record serving many languages** —
`en-fa` is a single model, not an English model plus a Persian
model, and packs with more than two languages (up to six today)
work the same way. The core registry (`crates/avatype-core/src/registry.rs`)
is the single implementation surfaces use:

- `registry_snapshot()` — one record per pack (38), installed state
  derived from verified files on disk.
- `language_availability(code)` / `installed_languages()` — language
  availability **derived** from installed packs. There is no
  per-language installed flag to drift out of sync.
- `ensure_language(code)` — reuses any installed pack covering the
  language before downloading anything (with `en-es-it-pt`
  installed, ensuring English downloads nothing); otherwise the
  smallest covering pack is downloaded once and every language it
  serves becomes available together. Ensuring a second language of
  an installed pack never re-downloads or duplicates a record.
- `remove_pack(pack_id)` — deletes the pack's files (shared
  VAD/TinyLID/tinypar assets are kept while another installed pack
  needs them) and reports which of its languages remain available
  via other packs and which do not, so all dependent language
  states sync from one result. A pack update (new manifest files
  and/or languages for the same pack id) likewise syncs every
  dependent language at once; only changed files are downloaded.
- A persisted index (`.avatype-registry.json`, schema v2, keyed by
  pack id so duplicates are structurally impossible) is maintained
  by ensure/remove. It is an index, never the source of truth:
  availability always comes from verified files + sidecars, a
  missing/corrupt index is rebuilt from disk, legacy per-language
  records (schema v1) are migrated by grouping them under their
  pack, and pre-0.5.0 installs are recognized with no re-download.

Evidence label: **unit** (registry tests with a local counting HTTP
server prove download counts, delete/update sync, >2-language
packs, migration and rebuild). This is generic over all 20
multi-language packs, not just `en-fa`: every shell (desktop,
Android, iOS) now derives language availability from installed
packs — a language is available if **any** installed pack covers
it, selecting it reuses an installed covering pack (current pack
preferred, else smallest installed), and a download is offered
only when no installed pack covers it (smallest covering pack).
Overlap languages resolve the same way: English via `en-fa`,
`en-km`, `en-es-it-pt` or `en-ru-uk`; Persian via `en-fa` or
`fa`; Bengali via `bn` or `gu-bn-pa-si-or-as`. Deleting one
covering pack keeps the language available while another remains.
Shell covering lists are parity-checked against the manifest by
`scripts/check-languages.py` (38 packs / 73 languages / 20
multi-language). No shell has an in-app pack-delete UI yet;
deletion sync is via rescan/selection repair plus core
`remove_pack`. Physical-device verification is still pending.

## Code-switching: what is and is not supported (0.5.0)

Honest limits, verified from the vendored TinyASR source:

- TinyASR recognizes in **exactly one language per session**.
  `Session::new`/`Transcription::new` take one language code;
  multi-language requests are rejected. Choosing happens once,
  before recognition (explicit choice, or tinylid once).
- A multilingual pack therefore means the pack serves several
  languages **across sessions**. It does not guarantee that a
  single mixed fa/en utterance is heard in both languages. Whether
  a `fa` session emits Latin technical terms (API, Rust, GitHub)
  depends on that model's vocabulary/writing rules and is
  **not yet measured** — no mixed-utterance acoustic benchmark
  exists in this repo, and no such accuracy is claimed.
- What 0.5.0 core does guarantee is the post-processing half
  (`codeswitch.rs` + `format.rs`): mixed fa/en (and ar/en) text
  that recognition produced is preserved as mixed in one sentence.
  Nothing forces a single language, transliterates or translates;
  Latin technical terms inside Persian text keep canonical casing
  (api→API, github→GitHub in mixed context), Persian terms inside
  English stay Persian, Arabic orthography (ي/ك/ة) is not
  Persianized, and Persian normalization (ی/ک, ZWNJ affixes,
  ، ؟ ؛) applies around the Latin terms, not through them.
- `benchmarks/run_codeswitch_benchmark.py` measures exactly that
  post-processing on **synthetic** hand-written reference/hypothesis
  pairs (fa, en, fa-en, ar-en, technical vocabulary) through the
  real Rust pipeline: CER/WER and language-term preservation. It
  involves no audio and no acoustic model, and its numbers must
  never be quoted as recognition accuracy. A real benchmark needs
  recorded mixed speech with references (varied speed/accent/
  conditions) — planned, not done.

## Intent-aware formatting (0.5.0 core)

`format.rs` is a local, deterministic pipeline over finished
transcript text — transcription and rewriting stay separate, there
is no LLM and no invented content. Intents: casual, formal, email,
technical report, notes, bullets, numbered list, summary, verbatim,
prose; detection from explicit markers or a configured
`FormatProfile` (serde: dictionary, custom vocabulary, Persian
normalization, capitalization, terminal punctuation, digit style,
summary length). Verbatim is byte-identical passthrough. Summary is
**extractive only** — highest-scoring sentences kept verbatim in
original order, labelled as such; abstractive summarization is not
claimed. Evidence label: **unit**.

## Long recording (0.5.0 core logic)

`long_recording.rs` provides the shell-independent logic: a
bounded-memory audio chunker (chunk + overlap), a transcript chunk
merger (out-of-order buffering with an explicit bound, duplicate
suppression, fa/en boundary-overlap de-duplication so no words are
duplicated or lost at chunk seams, gap reporting), a
pause/resume/interruption session state machine with serde
snapshot/restore for recovery (a session snapshotted while
recording restores as *interrupted*, never a surprise hot mic), and
session-scoped temp chunk files with orphan listing. Removing
Android's 120 s recorder cap and wiring capture/audio-focus is the
Android phase; multi-hour stability on a physical device is
**untested** here. Evidence label: **unit**.
## 0.5.0: multilingual packs & code-switching

A multilingual pack (e.g. en-fa) is one registry record serving
all its languages: download/register once, no duplicates,
update/delete syncs every dependent language. Mixed
Persian/English dictation is preserved in one sentence by
language-aware post-processing; the acoustic model still runs
one pack at a time and its limits are documented here as phases
land. See [release-notes-0.5.0.md](release-notes-0.5.0.md).
