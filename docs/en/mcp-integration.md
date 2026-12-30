# MCP integration (0.3.0)

> **Setting this up (human or AI agent)?** Start with the
> step-by-step tutorial:
> [../agent-integration/README.md](../agent-integration/README.md)
> ([فارسی](../agent-integration/README.fa.md)). This page covers
> design and safety rules; the tool list is in
> [mcp-tool-reference.md](mcp-tool-reference.md).

0.3.0 adds an optional Model Context Protocol (MCP) server so an
MCP client (an AI assistant or editor) can drive AvaType's model
management, media transcription and subtitle tools. It lives in
`crates/avatype-mcp` and builds a separate binary: **`avatype-mcp`**
(the CLI remains `avatype`).

## Design rules

- **Off by default.** Nothing starts it except an MCP client the
  user configured, or the user running it manually.
- **STDIO only.** The client launches `avatype-mcp` as a child
  process and speaks MCP over its stdin/stdout. There is no daemon,
  no network listener, no port, and no polling. When the client
  exits, the server exits.
- **stdout is protocol only.** Logs and diagnostics go to stderr;
  anything else on stdout would corrupt the protocol stream.
- **Same core, same rules.** Tools wrap `avatype-core` and
  `avatype-media`; model downloads still come only from the pinned
  manifest with SHA-256 verification, and translation still requires
  a user-configured provider (disabled by default).

## Configuring a client

Point the client's MCP server configuration at the binary, in the
usual shape (exact keys depend on the client):

```json
{
  "mcpServers": {
    "avatype": {
      "command": "avatype-mcp",
      "args": []
    }
  }
}
```

Use an absolute path to `avatype-mcp` if it is not on the client's
`PATH`. No API key or account is needed for AvaType itself. If a
translation provider is wanted, it is configured in AvaType's own
settings by the user — never passed through MCP tool arguments.

## Safety model

An MCP client is an agent acting with the user's filesystem access,
so the server constrains what tools may touch:

- **Filesystem scope**: tools only access paths the user provided in
  the call or under roots the user configured for the server. Paths
  outside that scope are rejected, including via `..` traversal.
- **Confirmation for destructive/export actions**: tools that delete
  (e.g. removing a model), overwrite, or write exported/muxed files
  require an explicit confirmation argument in the call. Without it
  they refuse and say what would happen.
- **Long operations return job IDs** (transcription, extraction,
  download, translation, muxing). The client polls `get_job_status`
  or lists jobs; `cancel_job` and `retry_job` operate on the same
  persistent job metadata the desktop app uses.
- **No shell**: media work goes through the same argument-array
  FFmpeg invocation as everywhere else; tool arguments can never
  become shell commands.
- Errors are typed and returned as MCP errors with a human-readable
  message (for example, FFmpeg missing, model not installed, path
  outside allowed roots) rather than crashes or empty results.

## Surface

24 tools, 6 resources and 5 prompts in 0.3.0 (27 tools in
0.5.0: + `format_text`, `detect_intent`, `language_availability`;
31 tools in 0.5.2: + `validate_theme`, `list_theme_presets`,
`apply_theme`, `export_theme` — theme files are data only,
validated for contrast and recording-state distinguishability;
see [theming.md](theming.md)).
The full list with per-tool
behaviour is in [mcp-tool-reference.md](mcp-tool-reference.md).
Resources (`avatype://…`) expose read-only reference data —
capabilities, languages, model catalog, subtitle formats and two
workflow guides. Prompts are canned workflow starters (transcribe
media, movie subtitles, translate subtitles, bilingual subtitles,
transcribe a meeting) that a client can offer the user; they
contain instructions, not credentials or file contents.

## Honest limits

- The server is only as available as the client that launches it;
  there is no always-on service and no remote/multi-user mode.
- Media tools need the user's FFmpeg/FFprobe, same as Media Studio.
- Job progress is polled by the client; 0.3.0 does not push
  unsolicited notifications beyond what the MCP transport carries.
- Experimental until exercised against multiple real MCP clients;
  labelled as such in release notes.

## 0.5.0: avatype-agent

The MCP server evolves into the standalone `avatype-agent`
binary (MCP stdio + CLI); `avatype-mcp` keeps working as a
deprecated alias, so existing client configs are unchanged.
Guide: [agent-integration/](agent-integration/README.md);
binary reference: [agent.md](agent.md).
