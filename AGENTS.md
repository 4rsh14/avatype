# AGENTS.md

Offline-first voice typing, Rust core + Tauri 2, TinyASR engine.
Read docs/en/research.md and docs/en/architecture.md before changing code.

Rules:
- No cloud, account, telemetry or API key in core functionality.
- Apache-2.0 for AvaType's own code from 0.5.1 (releases <=0.5.0
  were GPL-3.0-or-later and stay so for copies already distributed);
  keep NOTICE attribution current. The vendored TinyASR is the
  post-relicense upstream commit c2e03f2 under Apache-2.0 (see
  crates/tinyasr/VENDORED.md); keep it on a post-relicense commit.
  The vendored TinyTranslate (crates/tinytranslate, Apache-2.0
  code+models, pinned commit in its VENDORED.md) is the primary
  any-to-any translation engine; never ship its upstream web/
  prebuilt wasm. Bergamot fa<->en stays the light/fast fallback.
- Never claim a platform works without test evidence labelled
  compiled/unit/integration/emulator/physical.
- Model downloads only from the pinned manifest with SHA-256; never
  download float32 checkpoints for end users.
- Wayland and iOS-keyboard limitations are documented, never bypassed.
- Docs ship in English and Persian together.

## MCP setup for agents

AI agents setting up AvaType MCP for a user: follow
`docs/agent-integration/README.md` end to end (Persian:
`docs/agent-integration/README.fa.md`). In 0.4.0 `avatype-mcp`
builds from source only; ask the user before installing system
packages, keep `--root` as narrow as approved, and never put API
keys in client config or tool arguments.
