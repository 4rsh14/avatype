# AvaType Engineering Audit — 0.2.2 hardening (2026-12-29)

Scope: full-repo audit against the A01–A38 issue list from the
2026-12-28 external review, verified item-by-item against the code
at `6917cce` (post-0.2.1). Many items were already fixed by the
0.2.0/0.2.1 audit rounds; those are marked **already fixed** with
evidence instead of being reworked. Fixes landed on
`fix/avatype-0.2.2-hardening` in per-milestone commits.

Evidence labels: compiled / unit / integration / simulator /
emulator / physical. Nothing in this audit claims physical-device
behaviour; see `DEVICE_TESTING.md` for the checklists that close
that gap.

## Confirmed defects found and fixed in this round

| ID | Sev | Component / file | Defect (evidence) | Fix | Test |
|---|---|---|---|---|---|
| A01 | P0 | core `audio::read_wav_pcm16` | Only RIFF magic checked; zero channels, µ-law/MP3-in-WAV, truncated data, data-before-fmt all silently read as 16-bit mono | Full fmt/data validation; PCM 8/16/24/32 + float32 + extensible; typed error code 7 | unit: malformed matrix + format variants |
| A02 | P0 | core `audio::resample` | rate 0 → infinite output length (capacity-overflow panic/OOM); absurd rates unbounded | Sample-rate window 4–384 kHz; invalid → empty audio | unit regression |
| A04/A20 | P0/P1 | core `storage` | Corrupt settings/history JSON read as defaults, then overwritten on next save = silent data loss; fixed tmp name; no fsync | `.bak` fallback, corrupt quarantine (`<name>.corrupt-<ts>`), unique tmp + fsync + atomic rename + dir fsync, 0600/0700 | unit: corrupt/backup/quarantine/permissions |
| A07 | P0 | docs en/fa | `architecture.md` claimed Android foreground service; code has none. fa also claimed Tauri mobile + batch-only Android | en/fa corrected (no FGS, Android streaming, iOS batch) | grep audit; 71 other languages still stale (roadmap) |
| A08 | P1 | core `audio::resample` | Linear-interp decimation aliased >Nyquist content at full amplitude (12 kHz tone @48k → 4 kHz) | Windowed-sinc anti-alias decimation | unit: tone attenuation + in-band pass |
| A09 | P1 | core `RingBuffer` | `Vec`+drain memmoved whole buffer per push; not fixed-capacity | True circular buffer, alloc once | unit: wrap/oversize/zero-cap |
| A10 | P1 | core `model_manager` | Installs serialized in-process only; app+CLI could collide on shared `.part` | OS advisory flock `.avatype-install.lock`, cancellable wait, auto-release on death | unit: second holder blocks → cancel |
| A11 | P1 | core `atomic_replace` | Remove-then-rename fallback: crash window with no file at dest (comment about Windows rename was also wrong) | Rename-with-retry; std rename replaces on Windows | unit (existing install tests) |
| A12 | P1 | FFI + shells | Download cancellation did not exist through native API (`cancel` hardcoded false) | Cancel-token C API + JNI + Kotlin/Swift wiring; code 9, `.part` kept | unit FFI pre-cancelled; shells compile-gated |
| A13 | P1 | core/desktop/FFI LID | Detection confidence discarded everywhere; 0.05-confidence guess chose language | `DEFAULT_MIN_LID_CONFIDENCE=0.40` gate (documented uncalibrated), error 10 below it | unit threshold matrix |
| A14 | P1 | core `Dictionary` | Substring replace despite whole-phrase docs («تایپ» fired in «تایپیست»); rules cascaded | Single-pass longest-match, Unicode/ZWNJ boundaries, no rescan | unit fa/en |
| A19 | P1 | iOS `AvaTypeBridge` | App Group failure silently fell back to Application Support / no-op defaults (split state) | Throwing `appGroupUnavailable`, explicit UI errors | compile-gated (CI simulator); device checklist I1/I2/I5 |
| — | P1 | Android `MainActivity` | Finish-result guard always true → result discarded, mic stuck "transcribing" | Generation-only guard (matches IME) | compile-gated; device checklist |
| — | P1 | deps | Desktop lockfile never audited: RUSTSEC-2026-0186 memmap2 (enigo 0.2), RUSTSEC-2026-0724 zbus | enigo 0.6, zbus 5.19.1; desktop audit added to CI fail-closed | `cargo audit` both lockfiles clean |
| A05 | P0 | FFI batch entries | Panics unwound across C ABI in ensure/installed/create/detect/transcribe; unbounded batch length formed slice over caller pointer | `guard()` panic→error 12 everywhere; 30-min batch cap checked pre-slice | unit oversize; existing FFI suite |
| A03 | P0 | model manager | Planted `.part` symlink would be appended through; tmp/sidecar `File::create` follows symlinks | Symlinked `.part` discarded; `create_new` temps | unit symlink test (unix) |

## Already fixed before this round (verified, not reworked)

- **A06 false insertion success**: session-aware insertion plan,
  honest `Inserted/Pasted/CopiedOnly/Failed` outcomes, Wayland never
  uses enigo, copied-only surfaces a user notice. Residual: paste
  injection success = tool exit 0 (cannot verify the target app
  pasted); wl-copy still-foreground after 500 ms counts as copied
  (it is serving the selection then).
- **A03 core**: pinned manifest + SHA-256 (compressed and extracted
  sidecar), path/install_as validation, decompression ratio+size
  caps, Content-Range validation, resume/retry/backoff, corrupt
  repair. Redirects: ureq follows (needed for HF CDN); content is
  checksum-pinned so redirect target cannot substitute bytes.
  Residual TOCTOU verify→load: local attacker with write access to
  the model dir can swap files after verification; engine load
  still parses defensively and fails typed, not silently.
- **Streaming bounds, typed FFI errors, pack-aware language
  resolution, restrictive CSP, 73/38 parity, version sync** — 0.2.0/0.2.1.

## Partial / documented-only

| ID | State |
|---|---|
| A12 UI | Native cancel works; Android/iOS still have no cancel *button* calling it |
| A15 | Core `DictationMachine` + desktop boundary wiring; mobile shells not migrated; desktop flags still drive capture |
| A16/A17 | No physical Android/iOS testing possible here; `DEVICE_TESTING.md` checklists instead |
| A18 | targetSdk stays 34: target-35 edge-to-edge needs insets work + device verification; no Play deadline applies (stores unauthorized). Procedure documented in `apps/android/README.md` |
| A21/A22 | WER/CER/RTF harness + methodology in `benchmarks/`; no dataset run, no numbers claimed |
| A23 | ZWNJ/ي-ك/punctuation/quote rules done; digit conversion + spoken-numbers→numerals deliberately not (corruption risk without data) |
| A24 | Code-switching: single language per session by engine design; documented limitation |
| A25 | Silero VAD in engine + energy `SilenceDetector`; no auto-stop UX yet |
| A26/A27/A29 | Dictionary+context phrases, descriptive model list, insertion diagnostics exist; advanced vocab UI / free-space+last-check / unified diagnostics page not built |
| A28 | keep-history toggle + clear deletes backup/quarantine; no retention policy or history encryption |
| A31 | Malformed-input unit tests added; no fuzzing harness yet |
| A32 | Integration tests: model-manager local-HTTP suite, FFI streaming; full mic→IME path needs devices |
| A33 | Benchmark harness; no perf-regression CI gate |
| A34 | CycloneDX SBOM in release (lockfile-derived, coverage limits stated); signing unchanged (see SECURITY_AUDIT) |
| A35 | Reproducible builds not attempted |
| A36 | Settings schema v1 + migration; history keeps legacy array format (compat) with backup/quarantine protection |
| A37 | C header + module ownership/error docs, incl. cancel token |
| A38 | CI timeouts/least-privilege added; OS/API matrix not expanded (flaky-job risk > benefit now) |
| A30 | Undo last insertion not built: cannot verify focus/target app, blind backspaces could delete user text elsewhere |

## Baseline vs after (measured locally, this machine)

- Rust workspace tests: 71 → 87 passing (core 26→41, FFI 11→12,
  tinyasr 32, CLI 2). Desktop shell: 23 tests.
- `cargo fmt --check` (our crates + desktop), clippy `-D warnings`
  (our crates + desktop): clean before and after. Vendored
  tinyasr remains excluded from fmt/clippy by design (upstream).
- Frontend `tsc && vite build`: passes.
- `cargo audit`: root lockfile clean; desktop lockfile had 2
  vulnerabilities → clean after dep bumps (unmaintained warnings
  for zvariant remain).
- SBOM generator: 730 components from committed lockfiles.
- Benchmark harness self-test: 12/12 WER/CER checks.
