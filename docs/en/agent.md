# AvaType agent (`avatype-agent`, 0.5.0)

`avatype-agent` is AvaType's standalone, GUI-free binary for
terminals and AI assistants: a CLI plus an MCP (Model Context
Protocol) server over STDIO. It is **Implemented** in 0.5.0 and
replaces the 0.3.0 `avatype-mcp` binary as the primary name;
`avatype-mcp` remains as a deprecated alias (see
[Migration](#migration-from-avatype-mcp)).

Design rules, unchanged from 0.3.0:

- **Off by default.** Nothing starts it except you, a script, or an
  MCP client you configured. No daemon, no background process.
- **STDIO only.** MCP runs over the child process's stdin/stdout.
  There is no network listener, no port, no polling. When the
  client disconnects (stdin EOF) or the process receives
  SIGINT/SIGTERM, it shuts down cleanly with exit code 0.
- **Local-first.** Transcription is offline with the same pinned,
  SHA-256-verified model packs as the apps. No account, no
  telemetry, no cloud. The only network uses are model downloads
  from the pinned manifest (when you ask) and a translation
  provider *you* explicitly configure (disabled by default).
- **FFmpeg is an optional system dependency**, never bundled and
  never auto-installed. WAV transcription works without it; other
  media formats need your system FFmpeg/FFprobe, and errors say so
  with install instructions.
- **No GUI dependency.** The agent shares `avatype-core` /
  `avatype-media` with the desktop app but links no UI code, and
  the voice-typing core carries no agent/MCP weight.

## Install

Download the agent artifact for your OS/architecture from the
GitHub Release (`avatype-agent_<version>_<os>_<arch>.*`), verify
its SHA-256 against the release checksums, unpack, and put
`avatype-agent` on your `PATH` (or reference it by absolute path).
The archive also contains the deprecated `avatype-mcp` alias.
No installer, admin rights, account or API key is required.
Models are downloaded separately on first use
(`avatype-agent models download en-fa`) into the same model
directory the desktop app uses, so an existing install is shared.

## CLI reference

```text
avatype-agent [--json] [--config <path>] [--data-dir <dir>]
              [--model-dir <dir>] [--root <dir>]... <command> [args]
```

| Command | Behaviour |
|---|---|
| `mcp` / `serve` | Serve MCP over stdin/stdout (see below) |
| `transcribe <file> [--lang fa\|en\|auto] [--pack <id>] [--track <n>] [--profile general\|movie\|education\|short_form] [--subtitles] [--no-wait]` | Transcribe audio/video offline; waits for the job and prints the transcript (`--no-wait` returns the job immediately) |
| `inspect <file>` | Media format, duration, streams (needs system FFmpeg) |
| `languages` | The 73 supported languages and their model packs |
| `format [--intent <i>] [--stdin \| <text...>]` | Intent-aware local formatting (deterministic, no LLM; verbatim byte-identical, summary extractive; default intent = detect) |
| `registry [--language <code>]` | Multilingual pack registry snapshot / one language's availability (one pack, many languages) |
| `models list` | The 38 pinned model packs with install status |
| `models status <pack>` | Per-file integrity status of one pack |
| `models download <pack>` | Download a pack (pinned manifest, SHA-256 verified) |
| `models delete <pack> --confirm` | Remove an installed pack; shared assets kept. Refuses without `--confirm` |
| `translate [--from X] [--to Y] [--engine auto\|tinytranslate\|bergamot] [--beam 1..4] [--stdin \| <text...>]` | Offline translation of text, any pair among the 73 speech languages (TinyTranslate primary any-to-any, Bergamot fa↔en fallback; `--stdin` = one segment per line). Never downloads implicitly |
| `translate status` | Engines, install state, storage, coverage (speech 73; TinyTranslate 82 any-to-any; Bergamot pinned fa↔en) |
| `translate download [--from X] [--to Y] [--engine ...]` | Download+verify one direction (this command is the consent; shared TinyTranslate files fetched once) |
| `translate delete [--from X] [--to Y] [--engine ...] --confirm` | Remove one downloaded direction (shared files other directions need stay) |
| `status` / `doctor` | Version, config/data/model paths, FFmpeg preflight, installed packs |
| `config show` | Effective configuration and where each value came from |
| `config path` | Default config file path |
| `jobs list\|status\|cancel\|retry [job-id]` | Inspect/control persistent jobs |
| `version`, `--version`, `-V` | Print version |
| `--help`, `-h` | Help |

Global flags (`--json`, `--config`, `--data-dir`, `--model-dir`,
`--root`) may appear before or after the command. Unknown flags
are rejected, never silently ignored.

### JSON output and errors

With `--json`, stdout carries exactly one JSON object:

```json
{"schema":"avatype-agent/v1","command":"languages","data":{"count":73,"languages":[…]}}
```

`data` is the command's result (for `models`/`languages`/`jobs`
the same shapes the MCP tools return). Errors go to stderr as:

```json
{"schema":"avatype-agent/v1","error":{"code":"not_found","message":"unknown model pack …"}}
```

Stable error `code` values: `usage`, `invalid_argument`,
`output_exists`, `invalid_path`, `path_not_allowed`,
`unsupported_format`, `ffmpeg_missing`, `ffmpeg_too_old`,
`codec_missing`, `probe_failed`, `process_failed`, `timeout`,
`cancelled`, `not_found`, `translation_failed`, `core_error`,
`io_error`, `json_error`, `job_failed`. Exit codes: `0` success,
`2` usage/invalid argument, `1` other runtime failure. In human
mode results are on stdout and progress/diagnostics on stderr;
transcript content is never written to logs.

## Configuration

Precedence, highest first, per setting: **CLI flags > environment
> config file > defaults**.

| Setting | Flag | Environment | Config key |
|---|---|---|---|
| Config file | `--config` | `AVATYPE_AGENT_CONFIG` | — |
| Data dir | `--data-dir` | `AVATYPE_DATA_DIR` | `data_dir` |
| Model dir | `--model-dir` | `AVATYPE_MODEL_DIR` | `model_dir` |
| Filesystem roots | `--root` (repeatable) | `AVATYPE_AGENT_ROOTS`, legacy `AVATYPE_MCP_ROOTS` (path list) | `roots` (array) |

The default config file is `$XDG_CONFIG_HOME/avatype/agent.json`
(Linux, usually `~/.config/avatype/agent.json`),
`~/Library/Application Support/AvaType/agent.json` (macOS) or
`%APPDATA%\AvaType\agent.json` (Windows). It is read only when it
exists, and only by `avatype-agent` (the legacy alias never picks
it up implicitly). An explicitly named config file that is
missing, malformed, or contains unknown keys is an error, so
typos cannot silently do nothing:

```json
{
  "data_dir": "/path/to/data",
  "model_dir": "/path/to/models",
  "roots": ["/path/to/media"]
}
```

No secrets belong in this file. Translation API keys are read
from an environment variable named per request, as before.

Filesystem scope: MCP serving is restricted to the configured
roots, defaulting to the current working directory. Plain CLI
commands run as you, unrestricted, unless roots are configured
(flag/env/config), in which case the same restriction applies.

## MCP configuration

Point any MCP client's stdio server configuration at the binary.
Generic shape (exact keys depend on the client):

```json
{
  "mcpServers": {
    "avatype": {
      "command": "avatype-agent",
      "args": ["mcp", "--root", "/path/to/your/media"]
    }
  }
}
```

Use an absolute path for `command` if the binary is not on the
client's `PATH`. On Windows the command is `avatype-agent.exe`.
No API key or account is needed for AvaType itself.

**Compatibility honesty:** this configuration is **tested** with
AvaType's own scripted STDIO test harness (initialize,
tools/list, tool calls, invalid input, EOF and SIGTERM shutdown
for both binaries). It is **not yet tested** against specific
third-party MCP clients in 0.5.0, so no per-client compatibility
is claimed; the server implements the standard MCP stdio
transport via the official Rust SDK (`rmcp`).

The MCP surface keeps the 0.3.0 tools and adds three 0.5.0 core
tools (`format_text`, `detect_intent`, `language_availability`):
31 tools, 6 resources, 5 prompts (0.5.2 adds the four
theme tools `validate_theme`, `list_theme_presets`,
`apply_theme`, `export_theme` — see [theming.md](theming.md)) — see
[mcp-tool-reference.md](mcp-tool-reference.md)
and [mcp-integration.md](mcp-integration.md). Long operations
return job IDs; poll `get_job_status`.

## Security model

- **No shell tool.** There is no arbitrary-command execution.
  FFmpeg is invoked with argument arrays only; tool arguments can
  never become shell commands.
- **Restricted filesystem.** MCP paths are canonicalized and must
  stay inside the configured roots; `..` traversal and symlink
  escapes (including a symlinked output leaf) are rejected.
- **Confirmation gates.** Destructive/export side effects
  (`remove_model`, `mux_subtitles`, exports/extractions to an
  explicit `output_path`) require `confirm: true`. Exports
  without an explicit path go to AvaType's own data directory.
  `download_model` needs no confirmation but can only fetch packs
  from the pinned, SHA-256-verified manifest.
- **Strict argument validation.** Unknown arguments, wrong types,
  negative/fractional/overflowing integers and oversized values
  are rejected with `invalid_argument` instead of being coerced
  or ignored. Required prompt arguments must be present.
- **Translation stays opt-in.** Disabled by default; external
  providers require explicit user configuration plus
  `confirm_external_translation: true`. Loopback detection parses
  the URL authority strictly, so `localhost` in a subdomain, path
  or userinfo never counts as local.
- **No content logging.** Diagnostics (stderr) carry versions,
  roots and lifecycle events only — never transcript or subtitle
  text. No telemetry, no account, local by default.

## Why no local HTTP API?

Evaluated for 0.5.0 and **not built**, deliberately. MCP over
stdio already covers AI-assistant integration with the client's
own process lifecycle (no always-on listener to secure, no port,
no auth token to manage), and the CLI with `--json` covers
scripts and other local programs. An HTTP API would add a network
surface, authentication, versioning and a daemon-like lifecycle
for no capability those two lack, against AvaType's
small/light/local-first direction. If a future use case truly
needs it, it must be localhost-only, token-authenticated,
validated and versioned — and opt-in.

## Migration from `avatype-mcp`

- Existing client configs keep working: bare `avatype-mcp`
  (optionally `--root`/`--data-dir`, now also `--model-dir`/
  `--config`) still serves the same 31 tools / 6 resources /
  5 prompts over STDIO, with the same defaults (roots = cwd,
  `AVATYPE_MCP_ROOTS` honoured).
- Recommended: change the client config to
  `"command": "avatype-agent", "args": ["mcp", …]` (keep your
  `--root` arguments). The reported MCP server name follows the
  binary: `avatype-agent` vs `avatype-mcp`.
- `avatype-mcp --help` / `--version` still work and note the
  deprecation. The alias is deprecated, not removed, in 0.5.0;
  removal would be announced in a later release.
- New in 0.5.0: CLI subcommands, `--json`, config file,
  `AVATYPE_AGENT_ROOTS` / `AVATYPE_MODEL_DIR`, SIGTERM graceful
  shutdown, stricter tool-argument validation.

## Honest limits

- The agent is only as available as the process that launches it;
  there is no always-on service and no remote/multi-user mode.
- Media tools need your system FFmpeg/FFprobe (WAV excepted).
- Job progress is polled; no unsolicited push notifications.
- Intent-aware formatting is exposed as CLI `format` and MCP
  `format_text`/`detect_intent`; it is deterministic heuristics
  (extractive summary, marker-based detection), not an LLM.
- Third-party MCP client compatibility is untested (see above);
  physical-device testing of release artifacts is pending.
