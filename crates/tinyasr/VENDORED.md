# Vendored TinyASR

Source of dkaraush/tinyasr at commit
c2e03f26442ab2e4b9e14c3919a85eede2f86d84 (2026-12-29, API
version 10), vendored unmodified except Cargo.toml packaging
fields (`publish = false`, lint allowances; upstream's
`include`/`readme`/`profile.release` fields are not carried
over). Vendored because the crates.io release (0.1.0) is API
version 9 with a different interface, and a git dependency
clones ~1.5 GB of models. Licence of this snapshot: Apache-2.0
(see LICENSE). Models are NOT vendored; they are downloaded and
verified by avatype-core's model manager.

## Relicense history

Upstream relicensed TinyASR (code, quantized weights, float32
checkpoints) from GPL-3.0-or-later to Apache-2.0 on 2026-12-29
(commit ded454f, "License update from GPL-v3 to Apache 2.0",
after 8bdecc4 "license exception for app stores", which
ded454f removed again; c2e03f2 was HEAD at fetch time, a README
Zipformer mention). AvaType's own code moved to Apache-2.0 for
0.5.1 on that basis, and this vendored tree was updated from
the pre-relicense commit 39021c5 to c2e03f2 for 0.5.1.

Verified diff 39021c5 → c2e03f2 (2026-12-30): 3 files changed
(`Cargo.toml`, `LICENSE`, `README.md`; 206 insertions, 679
deletions). `Cargo.toml` only flips the licence field to
Apache-2.0 (dropping `license-file`); `LICENSE` is rewritten
from GPL-3.0 to Apache-2.0; `README.md` changes the licence
line, adds a Zipformer mention and updates a RAM figure.
`src/` and `include/` are byte-identical between the two
commits (blob-hash verified) — no code or API changes. The
README itself is not vendored. Upstream ships no NOTICE file;
attribution is kept in AvaType's root `NOTICE`.

Model caveat: the pinned Hugging Face revision in
`models/manifest.json` (7a22af6, pinned 2026-12-28) predates
the relicense. The weights are Apache-2.0 upstream, but the pin
must not move until post-relicense file hashes are verified
against the manifest.
