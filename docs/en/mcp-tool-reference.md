# MCP tool reference (0.5.2)

Reference for the `avatype-mcp` STDIO server. Design and safety
rules are in [mcp-integration.md](mcp-integration.md). Conventions
that apply to every tool:

- Paths must be user-provided or under user-configured roots;
  anything else is rejected.
- **Confirmation required** marks tools that delete, overwrite or
  write exported/muxed files: the call must carry the explicit
  confirmation argument or it refuses and describes the action.
- **Job** marks long operations: they return a job ID immediately;
  poll `get_job_status`. Short operations return their result
  directly.
- Errors are typed MCP errors with a readable message.

## Tools (31)

### Languages and models

| Tool | Behaviour |
|---|---|
| `list_supported_languages` | The 73 supported languages and which of the 38 packs cover each |
| `list_models` | Catalog from the pinned manifest, with install state per pack |
| `get_model_status` | One pack's status: installed / missing / corrupt / unverified |
| `download_model` | **Job.** Download a pack from the pinned manifest, resumable, SHA-256 verified, atomic install |
| `verify_model` | Re-check an installed pack's files against manifest SHA-256 |
| `remove_model` | **Confirmation required.** Delete an installed pack from disk |

### Media inspection and extraction

| Tool | Behaviour |
|---|---|
| `inspect_media` | Container and stream summary for a media file (via FFprobe) |
| `list_audio_tracks` | Audio tracks only: index, codec, channels, sample rate, language tag if present |
| `extract_audio` | **Job, confirmation required** for the output file. Decode a chosen track to an audio file / engine format |
| `get_media_metadata` | Detailed metadata (duration, tags, stream properties) |

### Transcription

| Tool | Behaviour |
|---|---|
| `transcribe_audio` | **Job.** Transcribe an audio file with an installed model pack |
| `transcribe_media` | **Job.** Extract + transcribe a media file in one job. Optional `workers` / `engine_threads` (1–32, product ≤ 64) and `vad_skip_silence` (default true) tune the parallel pipeline; see media-processing.md |
| `get_transcript` | Fetch a finished job's transcript, with word timestamps |
| `export_transcript` | **Confirmation required.** Write transcript to a file (TXT/JSON) |

### Subtitles

| Tool | Behaviour |
|---|---|
| `create_subtitles` | Build cues from a transcript under a profile (`movie` / `education` / `general` / `short-form`) |
| `get_subtitles` | Fetch a cue set (integer-ms timings, text) |
| `edit_subtitle_cue` | Edit one cue's text and/or timing, validated against cue invariants |
| `translate_subtitles` | **Job.** Translate cue text via the user-configured provider; timing never modified; fails cleanly if no provider is configured |
| `export_subtitles` | **Confirmation required.** Write SRT / WebVTT / TXT / JSON |
| `mux_subtitles` | **Job, confirmation required.** Mux a subtitle track into a copy of a video via FFmpeg; source never modified in place |

### Jobs

| Tool | Behaviour |
|---|---|
| `get_job_status` | State, real progress, error if failed, result references if done |
| `list_jobs` | Recent jobs from persistent metadata, newest first |
| `cancel_job` | Cancel a running job; stops the underlying work |
| `retry_job` | Re-run a failed/cancelled job with its original parameters |

### Formatting and language availability (0.5.0)

| Tool | Behaviour |
|---|---|
| `format_text` | Local deterministic intent formatting of a transcript (verbatim mode is byte-for-byte) |
| `detect_intent` | Classify the formatting intent of a text locally |
| `language_availability` | Which languages are usable from installed packs, without redundant downloads |

### Themes (0.5.2)

Theme files are data only (see [theming.md](theming.md) for the
format, validation rules and the agent guideline).

| Tool | Behaviour |
|---|---|
| `validate_theme` | Validate theme JSON passed as data; returns contrast table or a specific error, never throws for bad content |
| `list_theme_presets` | Presets, curated accents, installed custom themes and the current selection |
| `apply_theme` | **Confirmation required.** Apply a preset, installed custom theme, or theme JSON passed as data; invalid themes leave the current theme untouched |
| `export_theme` | Export a preset/custom/current theme as JSON; writing to a path requires confirmation and an allowed root |

## Resources (6)

Read-only reference data, no side effects:

| URI | Contents |
|---|---|
| `avatype://capabilities` | What this build can do: tools, formats, FFmpeg presence, provider state |
| `avatype://supported-languages` | 73 languages and their packs |
| `avatype://model-catalog` | 38 packs from the pinned manifest, sizes and install state |
| `avatype://subtitle-formats` | Supported subtitle formats and profiles |
| `avatype://workflow/transcription` | Guide: inspect → extract → transcribe → export |
| `avatype://workflow/subtitle-translation` | Guide: subtitles → translate → bilingual/export/mux |

## Prompts (5)

Workflow starters a client can offer the user. They contain
instructions for the client, never credentials or file contents:

| Prompt | Workflow |
|---|---|
| `transcribe_media` | Inspect a media file, pick track/model, transcribe, export |
| `create_movie_subtitles` | Transcribe and build `movie`-profile subtitles |
| `translate_subtitles` | Translate an existing cue set, timing untouched |
| `create_bilingual_subtitles` | Original + translated cues with identical timing |
| `transcribe_meeting` | Transcribe a recording and export a readable transcript |

## Notes

- No tool accepts a translation API key or endpoint; provider
  configuration is the user's, in AvaType settings.
- Model tools can only fetch packs in the pinned manifest — there
  is no arbitrary-URL download tool.
- Diarization and ASS editing have no tools in 0.3.0 because the
  features do not exist yet.
