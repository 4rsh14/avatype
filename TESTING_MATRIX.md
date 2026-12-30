# Testing matrix

What is actually verified, how, and where — based on the workflows
and tests in this repository. Evidence labels follow the project
rule: **compiled / unit / integration / emulator / physical**. A
green CI badge is never, by itself, "works on a device".

Honest summary (0.4.0 integration): Rust logic is unit-tested
(143 workspace release tests passing locally) and the desktop
frontend builds; mobile redesigns are compile/strings-gated with
full Gradle/iOS builds in CI only. There are **no** emulator/
simulator test runs (the iOS simulator build is compile-only and
never launched), **no** frontend test runner, and physical-device
evidence is limited to the maintainer's manual testing of earlier
versions — no 0.4.0 physical claim. Real-microphone recognition
accuracy is not yet measured (see `benchmarks/README.md`).
Detail: `docs/en/engineering-report-0.4.0.md`.

## Per component

| Component | Compiled | Unit | Integration | Emulator / simulator run | Physical |
|---|---|---|---|---|---|
| `crates/avatype-core` | CI: ubuntu/windows/macos (`ci.yml` rust job) | 41 tests, `cargo test --workspace --release` | — | n/a | manual only (pre-0.4.0) |
| `crates/avatype-cli` | same | **0 tests** | manual fixture run of `update-check` in 0.4.0 integration | n/a | manual only |
| `crates/avatype-ffi` | same + Android (3 ABIs) + iOS targets in mobile/release jobs | 12 tests (host only; JNI/Swift bridges not exercised) | — | no | manual only |
| `crates/avatype-media` | workspace | 17 tests | 3 integration tests (pipelines; FFmpeg-dependent paths skip clearly when absent) | n/a | manual only |
| `crates/avatype-mcp` | workspace | 0 unit | 1 STDIO protocol integration test | n/a | manual only |
| `crates/avatype-update` | workspace + desktop shell | 35 tests (metadata, preferences, manager, model updates, paths, version) | CLI `update-check` fixture run; desktop command mapping unit-tested in shell | n/a | no |
| `crates/tinyasr` (vendored) | built as workspace member | 32 tests + 2 doc-tests (excluded from fmt/clippy only) | — | n/a | manual only |
| Desktop frontend (`apps/desktop/src`) | `tsc` + `vite build` (dist 356,550 B vs 512 KiB budget) | **none** (no test runner in `package.json`); locale key parity via TypeScript types | demo mode renders real UI with labelled sample data (not a test) | n/a | manual only |
| Tauri shell (`apps/desktop/src-tauri`) | clippy+check locally; full bundles in `desktop-build.yml`/`release.yml` CI | 29 `#[test]`s compile locally, run in CI `tauri-check` (`cargo test --release`); local run blocked by missing GTK/WebKit dev libs | — | n/a | manual only |
| Android app + IME | `assembleDebug/Release` + `bundleRelease` in CI (minSdk 26, targetSdk 37, compileSdk 37, NDK r30); 16 KB page-size alignment checked in CI | 10 JVM tests (locale/history) in `app/src/test`, run by CI `testDebugUnitTest` + `lintDebug` | strings parity script (147 + 3 plurals × 3 locales) | **no emulator job** | maintainer's Galaxy A52s, manual, pre-0.4.0 |
| iOS app + keyboard | unsigned simulator build (`macos-latest`, iOS 17.0) in CI/release; signed IPA only with secrets; phase evidence: Swift syntax parse | **none** (no XCTest target) | strings parity script (120 keys × 3 locales) | build only, **never launched** in CI | none yet |

Test counts are from the 0.4.0 integration run
(`cargo test --workspace --release`: 143 passed, 0 failed) and
`grep -rc '#\[test\]' crates apps/desktop/src-tauri/src`.

## Cross-cutting gates (CI)

| Gate | Where | Notes |
|---|---|---|
| Version parity (all platform fields + tag) | `ci.yml`, `code-quality.yml`, `release.yml` verify | `scripts/check-versions.py`; covers `avatype-update` since 0.4.0 integration |
| 73-language / 38-pack parity | same | `scripts/check-languages.py` |
| Interface-string parity fa/en/ar | `ci.yml` checks job; desktop via `tsc` | `apps/android/scripts/check-strings.py`, `apps/ios/scripts/check-strings.py` (wired into CI in 0.4.0 integration) |
| fmt + clippy `-D warnings` (our crates incl. `avatype-update`; vendored TinyASR excluded) | `ci.yml`, `code-quality.yml` | `avatype-update` added in 0.4.0 integration (was omitted) |
| Logo icons present (committed artwork kept) | `ci.yml`, `desktop-build.yml`, `release.yml` | `scripts/generate-icon.py` fallback-redraws only if missing/`--force` |
| Size budgets | `scripts/check-sizes.py` | CLI 8 MiB, MCP 12 MiB, frontend 512 KiB, desktop bin 32 MiB; 0.4.0 local: CLI 4,519,888 B, MCP 6,360,896 B, dist 356,550 B, desktop bin CI-only |
| RustSec audit (root + desktop lockfiles) | `security.yml` | fail-closed |
| Licence compatibility (Apache-2.0 distribution), fail-closed | `security.yml` | `cargo-license`, both lockfiles |
| Secret-pattern scan (tracked files) | `security.yml` | complements GitHub secret scanning |
| CycloneDX SBOM from lockfiles | `security.yml` artifact; release asset + `SHA256SUMS.txt` | `scripts/generate-sbom.py`; Android/iOS/system deps excluded, stated in the SBOM |
| Release artifact set validation | `release.yml` publish | expected files per signing mode, unsigned Android rejected, name collisions rejected, SHA-256 checksums; publish needs all platform jobs |
| Dependabot (cargo, npm, gradle, github-actions) | `.github/dependabot.yml` | weekly |

## Accessibility / i18n QA (0.4.0, code inspection only)

No screen-reader, device or large-font pass has run; this is what
inspecting the code establishes, with risks flagged rather than
smoothed over:

- **Contrast**: computed WCAG table in `docs/en/design-system.md`;
  all text pairs ≥ 4.5:1, focus ≥ 3:1. Colour is never the only
  signal (recording = mint + waveform + timer + text label).
- **Focus/keyboard (desktop)**: global `:focus-visible` 2px ring;
  native buttons/inputs/selects throughout; live regions
  (`role=status/alert`, `aria-live=polite` transcript) announce
  state. Risk: the download-confirm modal has `role=alertdialog`
  + autofocus but **no focus trap and no Esc handling** — keyboard
  users can tab behind it.
- **Touch targets**: desktop main controls `min-height: 44px`,
  Android ≥ 44dp, iOS ≥ 44pt by construction. Exception flagged:
  Mini Studio icon buttons are 34×34px, below the 44px floor.
- **Text size**: badge/chip text at 11–11.5px is below the design
  system's 12px floor.
- **Reduced motion**: desktop `prefers-reduced-motion` disables
  phase/waveform/bar animation and transitions (the only
  transitions in the stylesheet); state still reads via text/timer.
- **Long strings / RTL**: logical properties, `dir=auto` on user
  text, bidi isolation for versions/paths; nav scrolls
  horizontally at narrow widths, cue table scrolls, transcripts
  wrap. Risks: segmented controls (`inline-flex`, nowrap labels)
  may overflow with long fa/ar strings; update release notes render
  in a plain paragraph, so note line breaks collapse. Arabic
  strings have had no native-speaker review.
- **Mobile**: Android `contentDescription` on key controls, iOS
  `accessibilityLabel` on keyboard buttons — present in code,
  unverified with TalkBack/VoiceOver.

## Known gaps (deliberately not papered over)

- **No emulator/simulator test execution** anywhere. Android API
  coverage is compile-time only; iOS is a single simulator
  destination, never launched. Deferred as slow/flaky on hosted
  runners; first cheap step when wanted: an Android
  `connectedDebugAndroidTest` smoke test or an iOS simulator
  launch-and-screenshot step, each with real tests to run.
- **Android JVM unit tests are not a CI step yet** — they exist
  and were run by the mobile phase; wiring a Gradle test task into
  `mobile-build.yml` is a small, obvious follow-up. (String-parity
  scripts were wired into `ci.yml` in 0.4.0 integration.)
- **Tauri shell tests run in CI, not on every dev host**: linking
  needs GTK/WebKit dev libraries; the 0.4.0 integration host could
  compile but not run them.
- **No frontend test runner**: desktop UI correctness rests on
  TypeScript, the build, demo-mode rendering and manual use.
- **No MSRV / pinned-toolchain job**: CI uses
  `dtolnay/rust-toolchain@stable` (floating); no `rust-version`
  is declared.
- **Actions are tag-pinned, not SHA-pinned** (e.g.
  `actions/checkout@v7`). SHAs could not be verified offline when
  this was written; Dependabot keeps tags fresh. SHA-pinning with
  verified hashes remains the stronger posture.
- **Accuracy**: no published WER/CER for any language yet; the
  harness in `benchmarks/` exists, a licensed dataset run does not.
- **Physical**: essentially the maintainer's own devices, manual,
  unscripted, and pre-0.4.0 for the redesigns. Wayland insertion,
  Windows/macOS first-run, mini-window behaviour and iOS device
  behaviour are not systematically covered.
