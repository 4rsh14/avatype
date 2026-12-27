# Security policy

## Reporting

Please report vulnerabilities privately via GitHub Security Advisories
on this repository. Do not open a public issue for an unpatched
vulnerability.

## Scope notes

- AvaType is offline-first: the only default network activity is the
  first-launch model download from the pinned manifest, verified by
  SHA-256 before installation.
- Model files are treated as untrusted input: checksums are verified,
  archive extraction is path-safe, and corrupt files are rejected.
- Recordings are held in memory and never persisted by default.
- No telemetry, analytics, accounts or API keys.
