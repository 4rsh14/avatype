# Agent integration: avatype-agent

Status: **published (0.5.0, 2026-12-30)**. Download the per-OS
`AvaType-Agent-<version>-<os>-<arch>` archive from GitHub
Releases (verify SHA-256), or build `avatype-agent` from source
(below). The MCP
surface itself is **implemented** since 0.3.0 as `avatype-mcp`;
0.5.0 renames/evolves it into `avatype-agent` and keeps
`avatype-mcp` working as a deprecated alias — existing MCP client
configs keep working unchanged.

## 1. What it is

`avatype-agent` is a standalone, GUI-free binary that gives an AI
agent (or any program) offline speech-to-text and related text
operations on the user's own machine:

- **MCP server over stdio** (primary interface): the client spawns
  the binary and speaks Model Context Protocol over stdin/stdout.
- **CLI** (secondary): one-shot commands with human or JSON output.
- No daemon, no background process, no network listener, no
  account, no telemetry. It runs only while your client runs it.
- Recognition is fully offline (TinyASR INT4 models on CPU). The
  only network use ever is a model download you explicitly start.

## 2. Architecture

```text
AI agent / MCP client ──stdio (MCP)──▶ avatype-agent ──▶ avatype-core
        │                                    │            (models, ASR,
        └──CLI (one-shot, JSON)──────────────┘             formatting)
                                                   └──▶ avatype-media
                                                        (files/subtitles,
                                                         system FFmpeg
                                                         optional)
```

- **Desktop app** = GUI voice typing for humans (Tauri).
- **avatype-agent** = headless binary for programs/agents.
- **MCP** = the protocol the agent binary speaks over stdio.
- **Models** = speech model packs (36.6–46.3 MB each) shared by
  desktop and agent; a multilingual pack (e.g. en-fa) is one pack
  serving several languages, registered/downloaded once.
- **Client** = your AI agent / editor / script that spawns the
  binary. AvaType ships no client and claims compatibility only
  where tested (see Testing).

The agent reuses the same Rust core as the desktop; there is no
second implementation of transcription or formatting.

## 3. Operating systems & requirements

| OS | Status |
|---|---|
| Linux x86_64 | Implemented (built/tested on the dev host) |
| Windows x86_64 | CI-built; not physically tested by the maintainer |
| macOS arm64 / x86_64 | CI-built; ad-hoc signed, not notarized; not physically tested |
| Android / iOS | Unsupported (agent is desktop/server only; mobile stays voice typing) |

Requirements: 64-bit OS above, ~50 MB disk for the binary plus
36.6–46.3 MB per model pack, CPU only (no GPU). FFmpeg/FFprobe are
optional system dependencies for media-file transcription beyond
WAV; they are never bundled or auto-installed, and core
transcription never depends on them.

## 4. Download

- **Published releases (v0.4.0 and earlier):** no agent archive
  exists; `avatype-mcp` was built from source. Do not trust any
  link claiming a v0.4.0 agent download.
- **From 0.5.0 (when published):** each GitHub Release carries
  `AvaType-Agent-<version>-linux-x86_64.tar.gz`,
  `AvaType-Agent-<version>-windows-x86_64.zip`,
  `AvaType-Agent-<version>-macos-arm64.tar.gz` and
  `AvaType-Agent-<version>-macos-x86_64.tar.gz`, covered by the
  release `SHA256SUMS.txt`. Verify before running.
- **From source (today):**

```sh
git clone https://github.com/4rsh14/avatype && cd avatype
cargo build --release -p avatype-agent   # binary: target/release/avatype-agent
./target/release/avatype-agent --version
```

## 5. Install & setup

Per-OS guides: [Linux](linux.md) · [Windows](windows.md) ·
[macOS](macos.md). Short version: unpack the archive, put
`avatype-agent` somewhere on `PATH` (or reference it by absolute
path in the client config), then download a model pack:

```sh
avatype-agent models list          # packs, languages, installed state
avatype-agent models download fa   # or: en, en-fa, de, ... (38 packs)
avatype-agent doctor               # environment + model status
```

Or use the repo installer with `--agent` (see
[../install.md](../install.md)); it activates for agent archives
once a release containing them is published.

## 6. Models & languages

73 language codes across 38 packs. A pack is registered once and
serves all its languages (en-fa = English + Persian in one pack);
downloading a second language from an installed pack downloads
nothing, and deleting/updating a pack updates every dependent
language state. Model downloads come only from the pinned manifest
(`models/manifest.json`) with SHA-256 verification. Details:
[../model-management.md](../model-management.md).

## 7. MCP usage

Start the server exactly as your client will:

```sh
avatype-agent serve        # MCP over stdio; logs (if any) go to stderr
# equivalently, the legacy alias:
avatype-mcp                # same binary behaviour, deprecated name
```

Copyable client config (generic MCP stdio client; adjust the path):

```json
{
  "mcpServers": {
    "avatype": {
      "command": "/absolute/path/to/avatype-agent",
      "args": ["serve"]
    }
  }
}
```

Tools/resources/prompts are documented in
[../mcp-tool-reference.md](../mcp-tool-reference.md) and the binary
reference [../agent.md](../agent.md). Only real capabilities are
exposed: transcription (audio/file), model/language discovery and
management, configuration, text operations (including 0.5.0 intent
formatting), and status. There is no arbitrary-shell tool.

## 8. Clients

Tested: the project's own scripted stdio harness (initialize,
tools/list, representative calls, invalid input, shutdown) — see
Testing. Specific third-party clients (editors, agent frameworks)
are **not yet tested** by the maintainer; the config above follows
the standard MCP stdio shape, but treat any named-client claim you
see elsewhere as unverified until this page says otherwise.

## 9. Testing your setup

```sh
avatype-agent --version
avatype-agent doctor --json
avatype-agent transcribe sample.wav --language fa --json
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"smoke","version":"0"}}}' | avatype-agent serve
```

The last command should print one JSON-RPC response line on stdout
and exit cleanly on EOF.

## 10. Examples

Minimal end-to-end (CLI):

```sh
avatype-agent models download en-fa
avatype-agent transcribe meeting.wav --language auto --json
avatype-agent format --intent bullets < transcript.txt
```

Minimal end-to-end (MCP): spawn `avatype-agent serve`, send
`initialize`, then `tools/list`, then call the transcription tool
with a WAV path — exact schemas in
[../mcp-tool-reference.md](../mcp-tool-reference.md). More examples:
[examples.md](examples.md).

## 11. Troubleshooting

- *Client shows no tools* — check the command path is absolute and
  executable; run `avatype-agent serve` manually and send the
  smoke-test line above.
- *Model not found* — `avatype-agent models list`; download the
  pack for your language; a multilingual pack covers all its
  languages.
- *Media file rejected* — non-WAV files need system FFmpeg ≥ 4.4
  on `PATH` (`avatype-agent doctor` reports it); WAV always works.
- *Garbled stdout* — nothing but MCP JSON-RPC may go to stdout in
  serve mode; file a bug with stderr attached (it contains no
  transcript content by default).
- More: [../troubleshooting.md](../troubleshooting.md).

## 12. Update & uninstall

Update: replace the binary with the newer release archive (verify
SHA-256); config and models are kept. The agent never auto-updates
or phones home. Uninstall: delete the binary, its config
directory, and (optionally) downloaded models — paths are printed
by `avatype-agent doctor`. No service or registry entry is created.

## 13. Security

Local by default: stdio only, no listening socket, no remote
exposure. No arbitrary shell execution; file access is restricted
and path-validated (traversal/symlink escapes rejected); arguments
are validated with structured errors; transcript/content is not
logged by default; no telemetry. A local HTTP API was evaluated
and deliberately not built — MCP + CLI cover the use cases without
opening a network surface (rationale in [../agent.md](../agent.md)).

## 14. Offline behaviour

After the one-time model download, everything works fully offline:
recognition, formatting, file transcription (WAV; other formats
via local FFmpeg). Nothing in the agent requires an account, API
key, or cloud service.

## 15. Limitations (honest)

- Recognition quality is measured for Persian/English synthetic
  speech; equal quality across all 73 languages is not claimed.
- Mixed Persian/English code-switching is preserved by
  post-processing, but the acoustic model is still one pack at a
  time; limits are documented in
  [../model-management.md](../model-management.md).
- Intent formatting is local and deterministic; it reformats, it
  does not rewrite with an LLM and never invents facts. Summary
  intent is extractive.
- Windows/macOS agent builds are CI-built, not physically tested.
- No streaming-microphone MCP tool: the agent transcribes audio
  you give it; live dictation is the desktop/mobile apps' job.

## Developer section

Build: `cargo build --release -p avatype-agent` (crate renamed from `avatype-mcp` in 0.5.0;
binaries `avatype-agent` + deprecated `avatype-mcp` alias).
Tests: `cargo test -p avatype-agent` includes CLI and scripted-stdio
MCP integration tests. Schemas are stable within a major version;
JSON output is versioned (`schema` field). Contributions:
[../../../CONTRIBUTING.md](../../../CONTRIBUTING.md).
