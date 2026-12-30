# Dependency diet and size budget (0.3.0)

AvaType is meant to stay very small and light. Heavy things are
separated or externalized; small Rust crates stay inside.

## Classification

| Component | Class | Why |
|---|---|---|
| TinyASR (vendored, zero deps) | keep-inside | The engine itself; Apache-2.0 upstream since 2026-12-29, vendored snapshot update pending, see licensing docs |
| serde / serde_json / sha2 / flate2 | keep-inside | Tiny, security-critical (integrity), portability; externalizing to system libs would hurt updates for negligible size |
| ureq (+rustls on mobile, system native-tls on desktop) | keep-inside / system TLS | Model download + optional translation HTTP only |
| FFmpeg / FFprobe | **system/external** | Heavy native tool; user installs it, AvaType detects/probes/calls it, never bundles or auto-installs |
| System WebView (Tauri) | system/external | No bundled Chromium/Electron |
| Audio/clipboard/input system libraries (cpal/arboard/enigo backends) | system/external | OS facilities |
| MCP server (tokio + rmcp) | optional component | Separate `avatype-mcp` binary; weight never enters core/CLI/mobile |
| Media + translation (`avatype-media`) | optional component | Desktop/CLI/MCP only; core and mobile do not depend on it |
| Desktop UI (Tauri + React) | optional component | Desktop only; frontend dist ~292 KB total, React runtime ~228 KB of it |
| JNI bridge | optional component | Android only |
| Model packs (36–46 MB each) | separate download | On-demand from pinned manifest, never in repo/installer |
| 73-language docs (~4.3 MB) | repo-only | Not shipped in binaries |

Guarantees, verified with `cargo tree`: `avatype-core` depends only
on serde, serde_json, sha2, flate2, ureq and vendored TinyASR — no
tokio, rmcp, Tauri, React or media code. Android/iOS build only
`avatype-ffi` over the core, so they gain no media/MCP/FFmpeg weight
in 0.3.0. A future mobile variant with bundled media libraries would
be a separate decision with its own licensing/size review.

## Frontend decision

React is ~228 KB of the ~292 KB desktop dist. Preact or vanilla
would save most of that, but the UI just grew a Media Studio; a
framework rewrite in 0.3.0 is risk without user-visible benefit
(desktop binary is tens of MB either way, dominated by Tauri/native
code). Decision: keep React in 0.3.0, revisit if dist size ever
matters more than stability.

## Release profile

`opt-level = 3`, thin LTO, `codegen-units = 1`, symbols stripped.
Panic stays `unwind` because FFI/job panic guards use
`catch_unwind`. Fat LTO was not adopted: build time grows a lot on
small machines for a small size win, and ASR speed must not regress
for a few KB (see PERFORMANCE_BASELINE.md measurements).

## Size budget

`scripts/check-sizes.py` reports artifact sizes against budgets
(CLI 8 MB, MCP 12 MB, frontend dist 512 KB, desktop binary 32 MB)
and fails only on >25% overrun. CI runs it on Linux. Measured
numbers live in `PERFORMANCE_BASELINE.md`.
