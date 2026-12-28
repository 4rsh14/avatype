# Testing matrix

What is actually verified, how, and where — based on the workflows
and tests in this repository. Evidence labels follow the project
rule: **compiled / unit / integration / emulator / physical**. A
green CI badge is never, by itself, "works on a device".

Honest summary: Rust core logic is unit-tested on three desktop OSes
and everything else is mostly **compiled**-gated. There are **no**
Android/iOS unit or UI tests, **no** emulator/simulator test runs
(the iOS simulator build is compile-only), **no** frontend tests,
and physical-device evidence is limited to the maintainer's manual
testing (see `docs/en/engineering-report.md`). Real-microphone
recognition accuracy is not yet measured (see `benchmarks/README.md`).

## Per component

| Component | Compiled | Unit | Integration | Emulator / simulator run | Physical |
|---|---|---|---|---|---|
| `crates/avatype-core` | CI: ubuntu/windows/macos (`ci.yml` rust job) | 26 `#[test]`s, `cargo test --workspace --release` on all 3 OSes | — (no `tests/` dir) | n/a | manual only |
| `crates/avatype-cli` | same | **0 tests** | — | n/a | manual only |
| `crates/avatype-ffi` | same + Android (3 ABIs) + iOS device/sim targets in mobile/release jobs | 11 `#[test]`s (host only; JNI/Swift bridges not exercised) | — | no | manual only |
| `crates/tinyasr` (vendored) | built as workspace member | 35 `#[test]`s run in CI (excluded from fmt/clippy only) | — | n/a | manual only |
| Desktop frontend (`apps/desktop/src`) | `tsc --noEmit` + `vite build` in CI | **none** (no test runner in `package.json`) | — | n/a | manual only |
| Tauri shell (`apps/desktop/src-tauri`) | clippy+compile on Linux in CI; full bundles in `desktop-build.yml` (linux/windows/macos-arm64/macos-x86_64-cross) and `release.yml` | 23 `#[test]`s exist but **no workflow runs them** (CI clippy-compiles `--all-targets`; `cargo test --workspace` does not include the shell) | — | n/a | manual only |
| Android app + IME | `assembleDebug/Release` + `bundleRelease` in CI (minSdk 26, targetSdk 34, compileSdk 36) | **none** (no `test/` or `androidTest/` sources; no lint/test Gradle task in CI) | — | **no emulator job** | maintainer's Galaxy A52s, manual |
| iOS app + keyboard | unsigned simulator build (`macos-latest`, deployment target iOS 17.0) in CI/release; signed IPA only with secrets | **none** (no XCTest target) | — | build only, **never launched** in CI | none yet |

Test counts are `#[test]` occurrences in `src/` at the time of
writing; recount with `grep -rc '#\[test\]' crates apps/desktop/src-tauri/src`.

## Cross-cutting gates (CI)

| Gate | Where | Notes |
|---|---|---|
| Version parity (all platform fields + tag) | `ci.yml`, `code-quality.yml`, `release.yml` verify | `scripts/check-versions.py` |
| 73-language / 38-pack parity | same | `scripts/check-languages.py` |
| fmt + clippy `-D warnings` (our crates; vendored TinyASR excluded) | `ci.yml`, `code-quality.yml` | |
| RustSec audit (root + desktop lockfiles) | `security.yml` | desktop lockfile added 2026-12; fail-closed |
| Licence compatibility (GPL-3.0-or-later), fail-closed | `security.yml` | `cargo-license`, both lockfiles |
| Secret-pattern scan (tracked files) | `security.yml` | complements GitHub secret scanning |
| CycloneDX SBOM from lockfiles | `security.yml` artifact; release asset + `SHA256SUMS.txt` | `scripts/generate-sbom.py`; Android/iOS/system deps excluded, stated in the SBOM |
| Release artifact set validation | `release.yml` publish | expected files per signing mode, unsigned Android rejected, name collisions rejected, SHA-256 checksums; publish needs all platform jobs |
| Dependabot (cargo, npm, gradle, github-actions) | `.github/dependabot.yml` | weekly |

## Known gaps (deliberately not papered over)

- **No emulator/simulator test execution** anywhere. Android API
  level coverage is compile-time only (single compileSdk); iOS is a
  single simulator destination, never launched. Adding emulator jobs
  was assessed and deferred: they are slow/flaky on hosted runners,
  and a flaky gate is worse than an honestly documented gap. First
  cheap step when wanted: an Android `connectedDebugAndroidTest`
  smoke test or an iOS simulator launch-and-screenshot step, each
  with real tests to run — today there are none to execute.
- **Tauri shell unit tests never run in CI** (23 tests compile under
  clippy `--all-targets` only). Running them needs the Linux system
  deps already installed in the `tauri-check` job; a
  `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml`
  step there is the obvious fix, left to the desktop owner because
  GUI-adjacent tests may need a display/xvfb decision.
- **No MSRV / pinned-toolchain job**: CI uses `dtolnay/rust-toolchain@stable`
  (floating). A new stable can break CI without a code change; that
  is also the early-warning value. No `rust-version` is declared.
- **Actions are tag-pinned, not SHA-pinned** (e.g. `actions/checkout@v7`,
  `dtolnay/rust-toolchain@stable` is a branch). SHAs could not be
  verified offline when this was written, and inventing them would
  be worse; Dependabot's github-actions ecosystem keeps tags fresh.
  SHA-pinning with verified hashes remains the stronger posture.
- **Accuracy**: no published WER/CER for any language yet; the
  harness in `benchmarks/` exists, a licensed dataset run does not.
- **Physical**: essentially the maintainer's own devices, manual,
  unscripted. Wayland text insertion, Windows/macOS first-run, and
  iOS device behaviour in particular are not systematically covered.
