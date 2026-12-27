# AGENTS.md

Offline-first voice typing, Rust core + Tauri 2, TinyASR engine.
Read docs/en/research.md and docs/en/architecture.md before changing code.

Rules:
- No cloud, account, telemetry or API key in core functionality.
- GPL-3.0-or-later; keep NOTICE attribution current.
- Never claim a platform works without test evidence labelled
  compiled/unit/integration/emulator/physical.
- Model downloads only from the pinned manifest with SHA-256; never
  download float32 checkpoints for end users.
- Wayland and iOS-keyboard limitations are documented, never bypassed.
- Docs ship in English and Persian together.
