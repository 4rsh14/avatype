#!/usr/bin/env python3
"""Write docs/<lang>/agent-integration/README.md stubs (71 langs).

EN and FA carry the full agent-integration guide; every other
language gets a short stub that says so honestly (preliminary /
machine-translated structure, may lag) and links the maintained
guides. Idempotent.
"""
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
STUB = """# AvaType agent integration (avatype-agent)

> Preliminary/machine-translated structure note: the full
> agent-integration guide is maintained in
> [English](../../en/agent-integration/README.md) and
> [Persian](../../fa/agent-integration/README.md); this page may
> lag and is not a full translation yet. Improvements welcome.

`avatype-agent` (0.5.1 is the current published release;
0.5.2 in development adds theme tools) is AvaType's
standalone no-GUI binary for AI agents: MCP over stdio plus a CLI,
fully offline after a one-time model download. It evolves the
0.3.0 `avatype-mcp` binary, whose name keeps working as an alias.
Start with the English or Persian guide above for download,
install (Linux/Windows/macOS), model/language setup, copyable MCP
client config, examples, troubleshooting, update/uninstall,
security, offline behaviour and honest limitations.
"""

count = 0
for lang_dir in sorted((ROOT / "docs").iterdir()):
    if not lang_dir.is_dir() or lang_dir.name in ("en", "fa", "assets", "agent-integration"):
        continue
    target = lang_dir / "agent-integration" / "README.md"
    target.parent.mkdir(exist_ok=True)
    if not target.exists() or target.read_text(encoding="utf-8") != STUB:
        target.write_text(STUB, encoding="utf-8")
        count += 1
print(f"agent-integration stubs written/updated: {count}")
