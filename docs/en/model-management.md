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

TinyASR code and models are GPL-3.0-or-later, which is why the whole
AvaType distribution is GPL-3.0-or-later. Attribution is in NOTICE.
Model packs must not be relabelled under a different licence.

## 0.5.0: multilingual packs & code-switching

A multilingual pack (e.g. en-fa) is one registry record serving
all its languages: download/register once, no duplicates,
update/delete syncs every dependent language. Mixed
Persian/English dictation is preserved in one sentence by
language-aware post-processing; the acoustic model still runs
one pack at a time and its limits are documented here as phases
land. See [release-notes-0.5.0.md](release-notes-0.5.0.md).
