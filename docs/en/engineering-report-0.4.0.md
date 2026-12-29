# AvaType 0.4.0 engineering report

Integration/QA report for the 0.4.0 identity + redesign + updates
release, branch `feat/avatype-0.4.0-redesign` (base `a3c31fa`, the
0.3.0 merge). **Not tagged, not published, no store submission.**
Evidence labels throughout: **compiled / unit / integration /
emulator / physical**. Nothing in this report claims emulator or
physical evidence for 0.4.0, because none was run.

## A. Features

- **Identity** (`3113741`, `5e35ea5`): voiceprint logo variants,
  wordmarks, tokens (`brand/`), design-system docs EN+FA, real
  icons for desktop/Android adaptive/iOS.
- **Desktop** (`f623453`, `feb2e98`, `f7f359c`): Voice Studio
  sidebar shell, onboarding, organized Settings, floating Mini
  Studio (backend window + UI), fa/en/ar locale files, frontend
  prefs, labelled demo mode. Existing Tauri command/event contracts
  preserved.
- **Mobile** (`65a5b41`, `1c8ef9f`): Android tabs/onboarding/
  locale/share target + IME improvements and a discarded-result bug
  fix; iOS tabs/onboarding/fa-en-ar/tokens, localized keyboard.
- **Updates** (`10818be`, `279bb92`): `crates/avatype-update`
  (metadata, preferences, manager, model updates), CLI
  `update-check`/`model-status`/`model-cleanup`, updates docs and
  signing checklist EN+FA.
- **Integration** (this phase): desktop manual update check wired
  to the crate (`check_for_updates`), `mini` window capability,
  CI icon-step wording + fallback-redraw fix, version 0.4.0
  everywhere, `avatype-update` added to CI fmt/clippy and to
  `check-versions.py`, docs (this report, release notes,
  localization, testing matrix).

## B. Branding

Voiceprint mark: waveform bars resolving into a transcript line +
cursor dot; dark tile `#101117`, accent `#A78BFA`, recording mint
`#5EEAD4` rationed to live/done states. Variants: primary, light,
dark, mono, recording, symbol, wordmarks (SVG + PNG renders in
`brand/`). Committed desktop icons are the brand renders;
`scripts/generate-icon.py` is now only a missing-icons fallback
(it previously overwrote committed icons in CI with its smaller
pure-Python render — verified and fixed in integration; both the
keep-committed and `--force` paths were run, from repo root and
from `apps/desktop` as release CI invokes it). Marketing
screenshots/video: **not produced** (demo mode exists to capture
the real UI; deferred, see J).

## C. Platform status

| Platform | 0.4.0 state | Evidence |
|---|---|---|
| Linux desktop | Voice Studio + Mini Studio, manual update check | compiled (frontend build, Tauri check/clippy), unit (shell tests compile; run in CI) |
| Windows/macOS desktop | same shell | compiled in CI only; not run here |
| Android app + IME | redesign, share target | compiled by phase evidence (kotlinc + aapt2 link, 10 JVM unit tests, strings parity); full Gradle build is CI-only |
| iOS app + keyboard | redesign | strings parity + Swift syntax parse by phase evidence; compile is CI simulator-only |
| CLI | + update/model commands | unit + integration (fixture `update-check` run locally, see G) |

Standing limits unchanged: Wayland shortcut/placement/insertion
are compositor-controlled; iOS keyboard has no microphone (batch,
App Group insert); Android has no foreground service/overlay;
macOS ad-hoc/not notarized; Windows unsigned; iOS simulator-only
without Apple credentials; no Play/App Store presence.

## D. Localization

Interface fa/en/ar on all shells, auto-detected (explicit >
per-app > system > dictation language > English; never
country/SIM/IP/timezone), RTL for fa/ar, separate from the spoken
language. Gates: desktop TypeScript key parity (fa source of
truth), Android `check-strings.py` (147 strings, 3 plurals × 3
locales), iOS `check-strings.py` (120 keys × 3 locales) — all
passing in integration. Docs EN+FA maintained; other doc languages
are preliminary machine translations. Arabic UI strings have not
had a native-speaker review. Detail: [localization.md](localization.md).

## E. Updates

`avatype-update` is real, unit-tested logic: validated metadata
(channel/platform/arch/min-OS, staged rollout, withdrawn/
rollback), opt-in preferences, resumable SHA-256-verified
downloads, install handoff plans, model-update catalog/consent/
cleanup. Desktop wiring (integration): Settings → Updates →
"Check now" invokes `check_for_updates`, which resolves the
metadata URL from `AVATYPE_UPDATE_METADATA_URL` or the Settings
field, fetches over HTTPS via the crate, and returns structured
status (`not_configured` / `up_to_date` / `update_available` /
`rollback_available` / `not_offered` / `no_matching_release` /
`error`) with notes, artifact format/size and signature state.
Honesty rules enforced in code and tests: no URL ⇒ no network
request and never "up to date"; no signing key configured ⇒
signature is `unverified_no_signature` or `unverified_no_key`,
never verified; a check never downloads or installs; automatic
checks are **not scheduled** in this build (the auto/manual/off
preference is stored only). CLI `update-check` shares the same
logic. Deferred: shell download/install handoff, Tauri updater
plugin + keys, Android/iOS in-app flows, metadata hosting — the
maintainer checklist is in [updates.md](updates.md).

## F. Builds

Local integration host (Linux x86_64, offline, existing lockfiles):

- Desktop frontend `npm run build` (tsc + vite): **pass**,
  `dist` 356,550 bytes (budget 512 KiB).
- CLI release binary: 4,519,888 bytes (budget 8 MiB).
- MCP release binary: 6,360,896 bytes (budget 12 MiB).
- Desktop binary: **not built locally** — linking needs GTK/WebKit
  dev libraries this host lacks (the Tauri test binary fails to
  link for the same reason). `scripts/check-sizes.py` reports the
  stale pre-0.4.0 artifact (22,097,992 bytes, Dec 28) as within
  the 32 MiB budget; that is **not** 0.4.0 evidence. CI builds the
  real bundles.
- Android Gradle / iOS simulator: **CI-only** (Gradle dependency
  download and Xcode are unavailable on this host); phase evidence
  is kotlinc/aapt2 (Android) and syntax parse (iOS).
- `check-sizes.py`: pass for CLI/MCP/frontend as measured above.

## G. Tests

Run in integration, exact results:

- `cargo test --workspace --release` (offline): **143 passed,
  0 failed** — core 41, ffi 12, media 17 unit + 3 integration,
  mcp 1 protocol integration, update 35, tinyasr 32 unit + 2
  doc-tests, cli/mcp unit 0.
- `cargo fmt --check` (workspace crates incl. `avatype-update`,
  and src-tauri): pass. Vendored tinyasr excluded from fmt/clippy
  as before (upstream code; known pre-existing dead-code/manifest
  warnings there are not gated).
- `cargo clippy --all-targets --no-deps -- -D warnings` for the
  six workspace crates and for src-tauri: pass. Two pre-existing
  manifest warnings remain (unused `workspace.package.repository`,
  tinyasr license/license-file) — warnings only, not introduced by
  0.4.0. CI fmt/clippy lists now include `avatype-update` (they
  omitted it; integration fix).
- Tauri shell: `cargo check --all-targets` + clippy pass, so the
  29 `#[test]`s (incl. 4 new update-wiring tests) compile; running
  them locally is blocked by the GTK/WebKit link issue above, CI
  runs `cargo test --release` for the shell.
- `scripts/check-versions.py`: pass at 0.4.0 (see I).
  `scripts/check-languages.py`: pass (73 codes / 38 packs).
  Android/iOS `check-strings.py`: pass (counts in D).
- CLI integration spot-check: `avatype update-check` against a
  local fixture metadata file correctly reported
  `0.4.0 -> 0.5.0`, artifact details and
  "signature present (not verified by this check)", downloading
  nothing.
- Accessibility/i18n QA is code-inspection only (see
  `TESTING_MATRIX.md`): computed AA contrast table, focus-visible
  ring, live regions, reduced-motion handling, ≥44px targets with
  two flagged exceptions (34px mini icon buttons, 11–11.5px badge
  text), modal without focus trap/Esc, long-string risks in
  segmented controls/nav. No screen-reader or device pass yet.

## H. Known issues

- No physical/emulator/simulator-run evidence for any 0.4.0
  redesign; real-microphone accuracy still unmeasured beyond
  fa/en synthetic speech.
- Desktop binary and Tauri test execution depend on CI (host
  lacks GTK/WebKit dev libs); Android Gradle and iOS compile are
  CI-only, so integration could not catch Gradle/Xcode-specific
  breakage locally.
- Update install handoff, automatic scheduling, signing keys and
  metadata hosting do not exist yet; the desktop check is
  check-only by design.
- Mini Studio polls `get_mini_state` (~4×/s) for elapsed/level
  sampling; it now also listens to `mini-pin` events (capability
  added), but a full event-driven snapshot is deferred until
  GUI-verifiable. The overlay window still has no capability
  entry and relies on its poll fallback.
- A11y flags from inspection: mini icon buttons 34px (< 44px
  floor), badge/chip text 11–11.5px (< 12px floor), download
  modal lacks focus trap and Esc handling, segmented controls may
  overflow with long fa/ar labels at narrow widths.
- Arabic UI strings lack native-speaker review; interface
  languages beyond fa/en/ar do not exist.
- Signing/store status unchanged (see C); ydotool decision and
  Android CI signing secrets remain maintainer items from 0.3.0.

## I. Versioning

0.4.0 in every field `scripts/check-versions.py` verifies: Cargo
workspace (all six crates inherit, incl. `avatype-update`), Tauri
config + crate, desktop `package.json` + lockfile root fields,
Android `versionName 0.4.0` / `versionCode 6` (was 5), iOS
`MARKETING_VERSION 0.4.0` / `CURRENT_PROJECT_VERSION 6` (was 5,
both targets), both `Cargo.lock` files, README version line,
CHANGELOG `[0.4.0]` section. Vendored tinyasr stays at upstream
0.1.0 by design. Historical 0.3.0 mentions (changelog, audits,
test fixtures) intentionally untouched.

## J. Release readiness

**Implemented + verified** (compiled/unit/integration as labelled):
brand + icons, design tokens/docs, desktop Voice Studio + Mini
Studio frontend and backend, fa/en/ar localization with parity
gates, update crate + CLI commands, desktop manual update check
with honest not-configured/unverified states, version metadata,
CI icon-step fix, size budgets for CLI/MCP/frontend.

**Implemented, not fully verified**: Android redesign (phase
kotlinc/aapt2 + JVM tests; Gradle/emulator/physical pending), iOS
redesign (syntax/strings only; simulator compile is CI, launch
never run), desktop shell runtime behaviour (mic, insertion,
mini window, update check against a live HTTPS endpoint),
Windows/macOS builds, accessibility beyond code inspection.

**Partial**: updates (check-only in shells; no scheduling, no
download/install handoff, no keys/hosting), mini event sync
(pin event + polling), marketing assets (demo mode only).

**Deferred**: tagging/publishing 0.4.0, store submission, signing
keys/notarization, automatic update checks, screenshots/promo
video, interface languages beyond fa/en/ar, emulator/simulator
test jobs, physical-device test pass.

Release is **not** ready to tag until at minimum: CI is green on
this branch (Android Gradle, iOS simulator, desktop bundles,
Tauri shell tests), and the maintainer decides on physical-device
testing and the update signing/hosting checklist. Nothing here
authorizes a tag, release or store submission.
