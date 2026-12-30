# avatype-agent examples

All examples assume a model pack is installed
(`avatype-agent models download en-fa`). Output shapes are
documented in [../agent.md](../agent.md); JSON output carries a
`schema` version field.

## Transcribe a file (CLI, JSON)

```sh
avatype-agent transcribe meeting.wav --language auto --json
```

## Discover models and languages

```sh
avatype-agent models list --json
avatype-agent languages --json
```

## Format a transcript locally (no cloud LLM)

```sh
avatype-agent format --intent email < raw.txt
avatype-agent format --intent bullets < raw.txt
avatype-agent format --intent verbatim < raw.txt   # byte-identical
```

## MCP smoke test (stdio)

```sh
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"smoke","version":"0"}}}' | avatype-agent serve
```

## MCP client config (generic stdio client)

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

Named third-party clients are not yet tested by the maintainer;
see [README.md](README.md#8-clients).
