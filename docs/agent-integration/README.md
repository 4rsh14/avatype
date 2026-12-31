# AvaType for AI agents — MCP setup tutorial (0.5.0)

[فارسی](README.fa.md)

This tutorial is written so that **an AI agent can follow it end to
end by itself** to set up AvaType's MCP server for its user, and so
that a human can do the same steps manually. It covers the current
**0.5.0** line, the current published release (**v0.5.0**,
2026-12-30). Download the per-OS agent archive from GitHub
Releases, or build from source exactly as below.

> **Honest status up front.** The v0.5.0 GitHub Release carries
> downloadable per-OS `AvaType-Agent-<version>-<os>-<arch>`
> archives (SHA-256 covered by `SHA256SUMS.txt`); building from
> source below remains a supported alternative. In 0.5.0 the MCP server
> becomes the standalone **`avatype-agent`** binary (MCP stdio +
> CLI, no GUI/daemon/listener); the old **`avatype-mcp`** name
> keeps working as a deprecated alias with the same tools, so
> existing client configs do not break. Full reference suite:
> [../en/agent-integration/README.md](../en/agent-integration/README.md)
> (per-OS guides, examples) and [../en/agent.md](../en/agent.md).
> This tutorial is in English and Persian; the other 71 languages
> carry the updated READMEs and an honest agent-integration stub.

## What is what

| Piece | What it is |
|---|---|
| AvaType desktop/Android/iOS app | The voice-typing product end users install (0.5.0 release). Not needed for MCP. |
| `avatype-agent` | The standalone, optional agent binary: MCP over STDIO (`avatype-agent mcp`) plus a CLI (`transcribe`, `models`, `format`, `registry`, `doctor`, …) with `--json` output. An MCP client launches it as a child process; it exits when the client exits. No daemon, no port, no network listener, off by default. |
| `avatype-mcp` | Deprecated alias binary (pre-0.5.0 name): bare `avatype-mcp` serves the same MCP tools, so existing configs keep working. |
| `avatype` CLI | Optional companion binary: model download, `doctor` diagnostics, WAV/media transcription from a terminal. |
| Model packs | TinyASR speech models (38 packs, 73 languages), downloaded once from AvaType's pinned manifest with SHA-256 verification, then used fully offline. |
| MCP client | The AI assistant/editor the user already uses (Claude Desktop, Cursor, VS Code, Claude Code, …). It launches `avatype-agent mcp` and calls its tools. |

`avatype-agent` exposes **32 tools, 6 resources and 5 prompts** (0.5.3):
model management, media inspection, offline transcription,
subtitle creation/editing/export/muxing, job control, plus 0.5.0
`format_text` / `detect_intent` (intent-aware local formatting)
and `language_availability` (multilingual pack registry), plus
0.5.2 theme tools (`validate_theme`, `list_theme_presets`,
`apply_theme`, `export_theme`) for agent-designed themes —
guideline: [../en/theming.md](../en/theming.md). Full
reference: [../en/mcp-tool-reference.md](../en/mcp-tool-reference.md);
design and safety rules: [../en/mcp-integration.md](../en/mcp-integration.md).

## Prerequisites

- **Git** and a **Rust toolchain** (stable; install via
  [rustup](https://rustup.rs) if `cargo --version` fails). Building
  is a one-time step; the resulting binary has no Rust dependency.
- **Disk**: roughly 1–2 GB free for the source build, plus the
  model pack (the default English+Persian pack `en-fa` is a
  36.6 MB download).
- **Optional: FFmpeg/FFprobe ≥ 4.4** (system install) for
  audio/video *files* other than WAV. WAV transcription works
  without it. AvaType never bundles or auto-installs FFmpeg.
  An agent must **ask the user before installing system packages**.

Check what is already present:

```sh
git --version
cargo --version
ffmpeg -version   # optional; first line shows the version
ffprobe -version  # optional
```

If FFmpeg is missing and the user wants media-file support, the
usual commands are `sudo pacman -S ffmpeg` (Arch),
`sudo apt install ffmpeg` (Debian/Ubuntu), `sudo dnf install ffmpeg`
(Fedora), `brew install ffmpeg` (macOS/Homebrew),
`winget install Gyan.FFmpeg` or `choco install ffmpeg` (Windows).
Non-standard locations can be pointed to with the
`AVATYPE_FFMPEG=/absolute/path` and `AVATYPE_FFPROBE=/absolute/path`
environment variables.

## Step 1 — Clone and build

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-agent -p avatype-cli
```

This produces three binaries (`.exe` suffix on Windows):
`avatype-agent` (primary), `avatype-mcp` (deprecated alias) and
`avatype` (CLI), under `target/release/`.

Record the **absolute path** of `avatype-agent`; client configuration
below needs it. For example, on Linux/macOS from inside the clone:
`$PWD/target/release/avatype-agent`.

## Step 2 — Verify the binary

```sh
./target/release/avatype-agent --version
# avatype-agent 0.5.0

./target/release/avatype-agent --help
./target/release/avatype-agent doctor
```

`--help` documents the CLI commands and global flags
(`--json`, `--config`, `--data-dir`, `--model-dir`, `--root`).
Running `avatype-agent mcp` (or bare `avatype-mcp`) starts the
STDIO server and waits for an MCP client on stdin — it prints one
`ready on stdio` line to
**stderr** and nothing to stdout. That is correct behaviour, not a
hang; Ctrl-C or closing stdin ends it. Never wrap it in anything
that prints to stdout: stdout is the MCP protocol stream and extra
output corrupts it.

Optional but recommended smoke test — a real MCP handshake
(`initialize` → `tools/list` → read the capabilities resource),
without any client. On Linux/macOS:

```sh
printf '%s\n' \
 '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"smoke-test","version":"0"}}}' \
 '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
 '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
 '{"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":"avatype://capabilities"}}' \
 | ./target/release/avatype-agent mcp --root "$PWD"
```

Expect three JSON-RPC responses on stdout: an `initialize` result
naming server `avatype-agent`, a `tools/list` result with 31 tools,
and a capabilities document (formats, FFmpeg presence, provider
state). Diagnostics appear only on stderr.

## Step 3 — Install a first model pack

Transcription needs one model pack installed. Two equivalent ways:

**A. With the CLI (simplest before a client is configured):**

```sh
./target/release/avatype download-model en-fa   # English + Persian, 36.6 MB
./target/release/avatype doctor                 # model dir, per-file status, FFmpeg probe
./target/release/avatype languages              # all 73 languages and their packs
```

**B. Through MCP tools**, once a client is connected: call
`list_models` to see the 38 packs and install state, then
`download_model` with `{"pack_id": "en-fa"}` — it returns a job ID;
poll `get_job_status` until done, then `verify_model` /
`get_model_status` to confirm integrity.

Either way, downloads come only from AvaType's pinned manifest,
are resumable, SHA-256 verified and installed atomically. Models
live in the per-user data directory:

- Linux: `~/.local/share/avatype/models`
- macOS: `~/Library/Application Support/AvaType/models`
- Windows: `%LOCALAPPDATA%\AvaType\models`

Transcripts, subtitles, exports and job metadata live alongside
(`transcripts/`, `subtitles/`, `exports/`, `tmp/` in the parent
data directory). `AVATYPE_DATA_DIR` or `--data-dir` overrides the
data directory. After the model download, transcription is fully
offline.

## Step 4 — Configure the MCP client

Every client needs the same two things: the absolute path to
`avatype-agent` with the `mcp` subcommand, and one or more
`--root` directories the tools may access (for example the folder
holding the user's media). If no `--root` is given, the scope
defaults to the server's current working directory, or to the
`AVATYPE_AGENT_ROOTS` (legacy `AVATYPE_MCP_ROOTS`) path list
(`:`-separated on Linux/macOS, `;` on Windows). Existing configs
pointing at bare `avatype-mcp` keep working unchanged.

The examples below are the **standard configuration shapes** for
each client; they have **not been tested against every real
client** — if a client rejects one, check that client's current
MCP documentation for the exact file location and key names.
Replace `/absolute/path/to/avatype-agent` and `/path/to/media`
with real paths. On Windows use the `.exe` path and escape
backslashes in JSON (`"C:\\Users\\you\\avatype\\target\\release\\avatype-agent.exe"`),
or use forward slashes.

**Generic `mcpServers` shape** (many clients):

```json
{
  "mcpServers": {
    "avatype": {
      "command": "/absolute/path/to/avatype-agent",
      "args": ["mcp", "--root", "/path/to/media"]
    }
  }
}
```

**Claude Desktop** — same `mcpServers` shape in
`claude_desktop_config.json`
(macOS: `~/Library/Application Support/Claude/claude_desktop_config.json`;
Windows: `%APPDATA%\Claude\claude_desktop_config.json`), then
restart Claude Desktop.

**Cursor** — same `mcpServers` shape in `~/.cursor/mcp.json`
(global) or `.cursor/mcp.json` in a project, then restart/reload
Cursor and check its MCP settings page shows `avatype` connected.

**VS Code** — note the different top-level key (`servers`) and
explicit `type`, in `.vscode/mcp.json` in the workspace (or the
user-profile `mcp.json`):

```json
{
  "servers": {
    "avatype": {
      "type": "stdio",
      "command": "/absolute/path/to/avatype-agent",
      "args": ["mcp", "--root", "/path/to/media"]
    }
  }
}
```

**Claude Code** — either the CLI:

```sh
claude mcp add avatype -- /absolute/path/to/avatype-agent mcp --root /path/to/media
```

or a `.mcp.json` file in the project root with the generic
`mcpServers` shape above.

No API key or account is needed for AvaType itself. Never put a
translation API key in this configuration or in tool arguments:
translation is disabled by default and, if wanted, is configured
by the user in AvaType's own settings (the MCP tools only accept
the *name* of an environment variable holding a key, plus an
explicit external-translation confirmation).

## Ready-to-paste prompt for your AI agent

A user can hand their agent this prompt and let it do the setup:

```text
Set up AvaType's MCP server for me by following
https://github.com/4rsh14/avatype/blob/main/docs/agent-integration/README.md
(the agent tutorial; the agent binary builds from source until
0.5.0 publishes downloadable archives).

Rules:
- Check git/cargo first; ask me before installing any system
  package (Rust toolchain, FFmpeg) or using admin/sudo.
- Clone the repo, build with:
  cargo build --release -p avatype-agent -p avatype-cli
- Verify with `avatype-agent --version` and the initialize/tools-list
  smoke test from the tutorial; show me the result.
- Install the en-fa model pack (36.6 MB, SHA-256 verified) with
  `avatype download-model en-fa`, then run `avatype doctor`.
- Configure my MCP client with the absolute avatype-agent path,
  the `mcp` subcommand, and --root set to the folder I give you.
  Do not widen the root beyond what I approve.
- Test the connection: list the tools and read
  avatype://capabilities. Report exactly what worked and any
  error verbatim; do not claim success from compilation alone.
- No untrusted install scripts, no pipe-to-shell, no API keys in
  config or tool arguments.
```

## First workflows to try

Once connected, a user can simply ask their agent in natural
language. Under the hood these map to the tools shown:

- **"What can AvaType do here?"** → read `avatype://capabilities`,
  `list_models`, `list_supported_languages`.
- **"Transcribe this voice note."** → `transcribe_audio`
  (`{"path": "…/note.wav", "language": "fa"}`) returns a job ID;
  poll `get_job_status`, then `get_transcript`. WAV needs no
  FFmpeg; other formats use the system FFmpeg.
- **"Make subtitles for this movie."** → `inspect_media` →
  `list_audio_tracks` (if several) → `transcribe_media` with
  `{"path": "…", "profile": "movie", "create_subtitles": true}` →
  poll `get_job_status` → `get_subtitles` → `export_subtitles`
  with `{"format": "srt", "output_path": "…", "confirm": true}`.
  Optionally `mux_subtitles` (also `confirm: true`) to embed the
  track into a copy of the video; the source file is never
  modified in place.
- **"Download the Arabic model."** → `download_model`
  (`{"pack_id": "ar"}` — check `list_models` for exact pack IDs),
  poll, `verify_model`. One pack serves many languages:
  `language_availability` shows which installed pack covers a
  language (e.g. `en-fa` covers English + Persian), so no
  duplicate download is needed.
- **"Format this dictation as an email / bullets / verbatim."** →
  `format_text` (`{"text": "…", "intent": "email"}`) — local and
  deterministic, never invents facts; `verbatim` is byte-identical
  and `summary` is extractive only. CLI equivalent:
  `avatype-agent format --intent bullets --stdin`.

Long operations always return job IDs immediately; the agent
polls `get_job_status` (or `list_jobs`) instead of blocking.
The 5 built-in prompts (`transcribe_media`,
`create_movie_subtitles`, `translate_subtitles`,
`create_bilingual_subtitles`, `transcribe_meeting`) are canned
versions of these workflows that clients can offer directly.

## Security and permissions

- **STDIO only.** No daemon, port, network listener or polling.
  The client launches the server; when the client exits, it exits.
  Nothing runs in the background between sessions.
- **Filesystem scope.** Tools only access paths inside the
  `--root` directories (or `AVATYPE_AGENT_ROOTS` /
  legacy `AVATYPE_MCP_ROOTS`); `..` traversal
  and outside paths are rejected. Give the narrowest root that
  covers the user's media.
- **Confirmation for side effects.** Deleting a model, writing an
  export/muxed file, or extracting to a chosen output path
  requires `confirm: true` in the call; without it the tool
  refuses and describes what would happen. Agents must ask the
  user before confirming.
- **No shell.** Media work invokes FFmpeg with argument arrays;
  tool arguments can never become shell commands. There is no
  arbitrary-URL download tool — models come only from the pinned
  manifest.
- **Offline by default.** Transcription runs locally; no audio or
  transcript leaves the machine. The server writes no transcript
  content to its stderr diagnostics. The only network use is the
  model download the user asked for, and optional translation
  through a provider the user explicitly configured and confirmed
  per call (`confirm_external_translation`); the API key itself
  is never a tool argument, only an env-var name.
- **stdout is protocol only**; diagnostics go to stderr.

## Troubleshooting

- **Client shows no AvaType tools** — wrong/non-absolute binary
  path, client not restarted after editing config, or the config
  file/key shape differs for that client (VS Code uses `servers`,
  most others `mcpServers`). Run the binary with `--version` in a
  terminal first; then check the client's MCP log for the stderr
  line `avatype-agent 0.5.0 ready on stdio`.
- **`unknown argument … (try --help)`** — unknown flags are
  rejected, never ignored; there is no `--port`/`--host` (no
  listener exists). Tool arguments are strictly validated too:
  unknown keys, wrong types and out-of-range values are refused.
- **Protocol/JSON parse errors in the client** — something printed
  to the server's stdout (a wrapper script echoing, a shell profile
  banner). Point the client directly at the binary, no wrappers.
- **"path outside allowed roots"** — the file is not under a
  `--root`. Add that folder as another `--root` (with the user's
  approval) or move the file; do not widen to `/` or the home
  directory by default.
- **FFmpeg missing / too old / codec missing** — install system
  FFmpeg ≥ 4.4 (commands above) or set `AVATYPE_FFMPEG` /
  `AVATYPE_FFPROBE`; WAV transcription keeps working meanwhile.
  `avatype doctor` and `avatype://capabilities` report what was
  actually probed.
- **Model not installed** — run `avatype download-model <pack>`
  or the `download_model` tool; check with `get_model_status` /
  `avatype doctor`. A corrupt pack is reported as such; re-running
  the download repairs it (resumable, SHA-256 verified).
- **Windows path problems** — use the `.exe`, escape backslashes
  in JSON or use forward slashes, and quote paths with spaces via
  the JSON string (no extra shell quoting).
- **Job seems stuck** — poll `get_job_status` for real progress
  and error text; `cancel_job` / `retry_job` operate on the same
  persistent job metadata across restarts.

## Update and uninstall

- **Update:** `git pull` in the clone, rebuild with
  `cargo build --release -p avatype-agent -p avatype-cli`, and
  restart the client. Model packs update through the same
  manifest-verified download path. Migrating a client config from
  `avatype-mcp` to `avatype-agent mcp` is a one-line change
  (command + `mcp` arg); the alias keeps working in 0.5.0. When
  0.5.0 publishes, replace the source build with the per-OS
  `AvaType-Agent-<version>-<os>-<arch>` release archive (verify
  SHA-256 against `SHA256SUMS.txt`) or the repo installer
  (`scripts/install.sh --agent`).
- **Uninstall:** remove the `avatype` entry from the client's MCP
  configuration, delete the clone/`target` build, and optionally
  delete the data directory listed in Step 3 (models, transcripts,
  subtitles, exports, job metadata). Nothing else is installed:
  no service, no autostart, no registry entries.

## Honest limits (0.5.0)

- Experimental; exercised via the STDIO smoke test and unit/
  integration tests, **not yet verified against every real MCP
  client** — client config examples above are standard shapes.
- Agent archives are published with 0.5.0 but no
  signed/notarized agent artifact exists (Windows unsigned,
  macOS ad-hoc signed, not notarized); verify SHA-256.
- Formatting is deterministic heuristics (extractive summary,
  marker-based intent detection), not an LLM; mixed fa/en
  code-switching is preserved in post-processing, but the acoustic
  model runs one pack/language per session.
- Media tools depend on the user's FFmpeg build (codecs vary);
  WAV transcription is the FFmpeg-free path.
- Job progress is polled; there are no unsolicited push
  notifications beyond the MCP transport.
- No diarization or ASS editing tools, because those features do
  not exist yet — the server exposes only real functionality.
