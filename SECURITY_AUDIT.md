# AvaType Security Audit — 0.2.2 (2026-12-29)

Offline-first, no cloud/account/telemetry/API key in core. This
document states what is protected, what is not, and the signing
reality. It does not overclaim.

## Model supply chain

- Downloads only from the embedded pinned manifest (Hugging Face
  repo at a pinned 40-hex revision), SHA-256 of the compressed
  file verified before decompression; extracted size/hash recorded
  in a sidecar and re-verified before a pack counts as installed.
  Corrupt/unverified installs are repaired, never trusted.
- Manifest validation rejects traversal/absolute/backslash paths,
  non-`.gz` or checkpoint/float32 paths, duplicate/conflicting
  filenames, implausible sizes, unpinned revisions.
- Decompression is size- and ratio-capped (zip-bomb guard); gzip
  has no archive entries and the destination name comes from the
  validated manifest, so no extraction traversal surface.
- HTTP: HTTPS with bundled webpki roots (desktop native-tls);
  redirects followed (HF CDN requires it) but bytes are
  checksum-pinned; Content-Range/Content-Length validated;
  oversize bodies discarded; proxy env honoured with NO_PROXY.
- Symlink hardening (0.2.2): planted `.part` symlink discarded,
  temp/sidecar files `create_new`, cross-process install flock.
- Residual: TOCTOU between verify and engine load for a local
  attacker who can already write the model directory. Mitigation
  is OS account isolation; load failures are typed errors.

## User data

- Stored locally only: settings, dictionary, optional history
  (500-entry cap, toggleable), downloaded models. Audio is never
  persisted. No telemetry, no crash reporting, no accounts.
- 0.2.2: settings/history files 0600, data dir 0700 (Unix);
  corrupt files quarantined instead of destroyed; clearing
  history also deletes backup/quarantine copies.
- Logs: dictation text is not logged. Desktop stderr carries
  operational messages only (insertion outcome, shortcut failure,
  state-machine violations). History encryption is **not**
  implemented; protection is OS file permissions + device
  encryption. Secure deletion beyond unlink is not claimed
  (flash wear-levelling makes it unreliable anyway).

## FFI / native boundary

- Ownership contract documented per function (module docs + C
  header): caller frees strings/handles exactly once; nulls
  checked; stream handles keep models alive; feed/poll/finish/
  cancel serialized; free must not race other calls.
- 0.2.2: every entry point converts Rust panics to error 12
  (no unwinding across C ABI); batch/stream lengths capped
  before touching caller buffers; download cancellation token.
- Not provided: magic-number handle validation. A caller passing
  a freed/forged handle is UB by contract, as with most C APIs;
  shells hold handles in exactly one owner each.

## Dependencies / CI

- `cargo audit` on root **and** desktop lockfiles in CI,
  fail-closed (desktop audit added 0.2.2; it immediately found
  memmap2/zbus advisories, fixed by enigo 0.6 / zbus 5.19.1).
  Unmaintained-crate warnings (zvariant family) remain visible.
- Licence check fail-closed in security workflow. Secret scan in
  security workflow. Workflow tokens least-privilege
  (`contents: read` default; write only where needed),
  `persist-credentials: false`, job timeouts (0.2.2).
- Actions are tag-pinned, not SHA-pinned (documented gap; SHAs
  were not verifiable offline, and inventing them is worse).
- Release SBOM: CycloneDX from committed Cargo/npm lockfiles,
  checksum-covered; Android/iOS/system deps not included and
  that limit is stated in the SBOM and release notes.

## Signing reality (honest labels)

- Android: self-signed release APK/AAB hosted on the project
  page (keystore held privately by the maintainer, never in
  repo/CI). GitHub Release carries only a clearly-named
  debug-signed testing APK until `ANDROID_*` secrets are set.
  Unsigned builds are never presented as installable.
- macOS: ad-hoc signed, **not notarized** — Gatekeeper will warn.
- Windows: unsigned installers; verify via SHA256SUMS.
- iOS: simulator build only; no IPA, no TestFlight/App Store.
- No Google Play / App Store publication (needs credentials +
  explicit maintainer authorization).
- Checksums (SHA256SUMS.txt) cover every release asset incl. SBOM.
