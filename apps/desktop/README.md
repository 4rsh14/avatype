# AvaType desktop shell (Tauri 2)

React/TypeScript frontend in `src/`, Rust shell in `src-tauri/`
(microphone capture, streaming dictation via avatype-core, text
insertion, tray, global shortcut, recording overlay).

```sh
npm ci
npm run build          # tsc + vite (Tauri embeds dist/)
cargo test --manifest-path src-tauri/Cargo.toml --release
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --no-deps -- -D warnings
```

Platform notes: Wayland insertion goes through the clipboard
(wl-copy/wtype/ydotool) and never claims success it cannot verify;
X11/macOS/Windows use synthetic typing with clipboard fallback.
See `docs/en/platforms.md` and `DEVICE_TESTING.md` (Linux L1–L6).

CI note: macOS desktop jobs are capacity-queued; a cancelled job is re-run, never counted as a pass.
Re-runs are for runner-capacity cancellations only; code changes go through the normal gates.
