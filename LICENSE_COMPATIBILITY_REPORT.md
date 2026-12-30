# Licence compatibility report — AvaType

Status: engineering audit, **not legal advice**.

## 0.5.1 update (2026-12-30) — supersedes the 0.3.0 conclusions below

What changed: upstream TinyASR relicensed its code, quantized
model weights and float32 checkpoints from GPL-3.0-or-later to
**Apache-2.0 on 2026-12-29** (commit `ded454f`; the app-store
licence exception added a day earlier was removed). That was the
only copyleft component forcing AvaType's distribution licence
(the old §2/§3 analysis). AvaType's own code therefore moves to
**Apache-2.0 from 0.5.1**. Releases ≤0.5.0 remain
GPL-3.0-or-later for copies already distributed; nothing below
rewrites that history.

Dependency audit for Apache-2.0 distribution (full detail in
`THIRD_PARTY_LICENSES.md`):

- Rust root lockfile (180 locked) and desktop lockfile (521
  locked): no third-party copyleft-only crate. Permissive
  MIT/Apache-2.0/BSD/ISC/Zlib/Unlicense/0BSD/Unicode-3.0/
  CDLA-Permissive-2.0/BSL-1.0, `r-efi` taken under its
  MIT/Apache-2.0 alternative, and five file-level **MPL-2.0**
  crates in the desktop tree (`cssparser`, `cssparser-macros`,
  `dtoa-short`, `selectors`, `option-ext` via `dom_query`/`dirs`).
  MPL-2.0 §3.2/§3.3 permit executable distribution inside a
  larger Apache-2.0 work with source-availability information and
  notices kept; no Exhibit B "Incompatible With Secondary
  Licenses" marking was found on their source files.
- npm (85 locked): the 12 MPL-2.0 entries are `lightningcss` +
  platform binaries, `dev: true` via Vite — build-time only, not
  bundled into the shipped frontend.
- Android: AndroidX Apache-2.0 ships; JUnit 4 EPL-1.0 is
  test-only. iOS: Apple frameworks only, no third-party Swift deps.
- FFmpeg stays external/unbundled (§5 analysis unchanged);
  Silero VAD MIT and YODAS v3 CC BY 3.0 attribution stay.
- The CI licence gate now fails on copyleft-only Rust deps
  (dual-licensed crates pass on a permissive OR-alternative;
  MPL-2.0 is noted, not failed).

**Vendored TinyASR updated (2026-12-30):** the vendored snapshot
moved from pre-relicense `39021c5` to post-relicense upstream
`c2e03f2` (2026-12-29, HEAD at fetch time; relicense commit
`ded454f`). The verified diff `39021c5` → `c2e03f2` touches only
`Cargo.toml` (licence field), `LICENSE` (GPL-3.0 → Apache-2.0)
and `README.md` (licence line, Zipformer mention, RAM figure);
`src/` and `include/` are byte-identical, so there are no code
or API changes. The CI licence gate now passes on the vendored
crate. See `crates/tinyasr/VENDORED.md`.

**One caveat remains (not a distribution blocker):** the pinned
Hugging Face model revision (`7a22af6…`, pinned 2026-12-28)
predates the relicense. Weights are Apache-2.0 upstream, but
repinning needs post-relicense file hashes verified against
`models/manifest.json` — not done, and the pin must not move
silently.

Store distribution: the old §8 GPL/store conflict no longer
applies to 0.5.1+ under Apache-2.0; it still describes ≤0.5.0.
Store publication remains a project decision, not a licence one.

---

## Historical report — AvaType 0.3.0 (superseded above)


Prepared for the 0.3.0
media/MCP work on branch `feat/avatype-0.3.0-media-mcp`. Where this
report says "open question", a qualified lawyer (or the external review
noted at the end) needs to decide; the code should not silently assume
an answer.

Bottom line up front:

- **AvaType as distributed is GPL-3.0-or-later, and must stay labelled
  that way.** The vendored TinyASR engine and its model weights are
  GPL-3.0-or-later and are combined with AvaType's own code into single
  binaries/apps. Relabelling the distribution MIT/Apache-2.0 would be
  false and would breach the GPL. Nothing in 0.3.0 changes this.
- The 0.3.0 additions (FFmpeg as an external process, an optional MCP
  STDIO server, optional user-configured translation providers) are all
  compatible with staying GPL, **provided** FFmpeg is not bundled
  without a deliberate, build-specific licence decision.
- Permissive relicensing of AvaType's *own* code is possible only in
  the narrow sense of option B below, and it does not make any shipped
  AvaType binary permissively licensed while TinyASR is inside it.

## 1. What is actually being distributed

Separate the pieces, because they have different owners and licences:

| Piece | Owner / origin | Licence | Combined how |
|---|---|---|---|
| AvaType's own code (`crates/avatype-core`, `avatype-cli`, `avatype-ffi`, desktop shell, Android/iOS apps, frontend, scripts, docs) | Arshia Sadat and contributors | GPL-3.0-or-later (workspace `Cargo.toml`, `LICENSE`) | — |
| TinyASR engine source | dkaraush/tinyasr @ `39021c5`, vendored unmodified except `Cargo.toml` packaging fields (`crates/tinyasr/VENDORED.md`) | GPL-3.0-or-later | Statically linked (rlib/staticlib) into the same binaries as AvaType's code; `avatype-core` depends on it by path, feature `tinyasr` on by default |
| TinyASR INT4 model weights (38 packs / 73 language codes) | TelegramMessenger (Hugging Face), trained primarily on YODAS v3 | GPL-3.0-or-later | Not bundled; downloaded at runtime from the pinned, SHA-256-verified manifest (`models/manifest.json`) |
| Silero VAD model | Silero Team | MIT | Downloaded at runtime with each pack |
| `tinylid.bin`, `tinypar.tpar` | Same pinned Hugging Face repo | **Not stated** in `NOTICE`/manifest | Downloaded at runtime with each pack |
| YODAS v3 corpus | ESPnet | CC BY 3.0 | Training data only; not shipped |
| Rust crates (643 lockfile entries across both `Cargo.lock` files) | Various | Per crate, mostly MIT/Apache-2.0; `Cargo.lock` records no licence | Linked in |
| npm packages (85 locked) | Various | MIT / Apache-2.0 / MPL-2.0 / ISC / BSD-3-Clause per `package-lock.json` | Frontend bundle / build-time |
| FFmpeg/FFprobe (0.3.0) | FFmpeg project + codec libraries | Build-dependent (see §5) | **External process only**; not bundled, not linked |
| rmcp MCP SDK (0.3.0, if used) | modelcontextprotocol/rust-sdk | Apache-2.0 (verify at pin time) | Linked in, if adopted |
| Translation providers (0.3.0) | User's chosen provider | Provider ToS | Network service, off by default, user-configured, no keys shipped |

Inventory: `scripts/generate-license-inventory.py` (774 entries at the
time of writing) and `THIRD_PARTY_LICENSES.md`. The script deliberately
reports "see crate metadata" for registry crates because `Cargo.lock`
carries no licence field; inventing per-crate licences from memory
would be worse than admitting the gap. Real per-crate licences should
come from crate metadata (the CI cargo-license step the SBOM script
already references) before any release that claims a full licence list.

## 2. Own code vs vendored TinyASR

These must not be conflated:

- **AvaType's own code** is the project's to license. Today it is
  offered under GPL-3.0-or-later. The copyright holder(s) could in
  principle offer *their own code* under additional or different terms
  for future versions — subject to contributor rights: any external
  contribution accepted under GPL-3.0-or-later without a CLA/assignment
  stays GPL-only unless that contributor agrees otherwise. There is no
  CLA in the repo today, so assume every contributor retains copyright
  in their contribution.
- **TinyASR** is someone else's GPL-3.0-or-later work. AvaType has no
  right to relicense it, sublicense it permissively, or remove its
  notices. The same applies to the model weights.
- Because the two are combined into one program (static linking, shared
  data structures, `avatype-core` calling TinyASR's API in-process),
  the combined work distributed to users is a derivative/combined work
  under GPL-3.0 §5: the whole must be licensed under GPL-3.0-or-later,
  with corresponding source available. That is the current, correct
  state. MIT/Apache-2.0 components inside do not weaken this; GPL-3.0
  is compatible with receiving MIT/Apache-2.0 code, and those
  components keep their own licences for anyone extracting them.

## 3. The three options

### Option A — Stay GPL for the whole distribution (recommended, current)

Keep AvaType GPL-3.0-or-later end to end: own code, TinyASR, models.

- Pros: legally straightforward; matches `LICENSE`, `NOTICE`, workspace
  metadata, the SBOM, and every public claim made so far; no contributor
  or upstream permission needed; FFmpeg/MCP/translation additions fit
  (see §5–§7); users get source, which suits an offline/privacy tool.
- Cons: anyone embedding AvaType into a proprietary product cannot;
  app-store distribution has friction (see §8); some downstream
  packagers avoid GPL-3.0.
- Obligations to actually honour: ship `LICENSE` + `NOTICE`, preserve
  third-party notices, make corresponding source for each binary
  release available (exact tag/commit), mark modifications to TinyASR
  if it is ever modified (currently vendored unmodified — keep it that
  way, or document changes in `VENDORED.md`), no additional restrictions
  (GPL-3.0 §7/§10): no terms that stop recipients exercising GPL rights.

### Option B — Permissive own code, GPL components "clearly separated"

Idea: relicense AvaType's own code MIT/Apache-2.0 and keep TinyASR GPL,
hoping separation (separate crate, separate process, separate download)
keeps the permissive part clean.

What separation does and does not do:

- **Separate crate / static linking (today's shape): does not help.**
  Linking GPL code into a binary makes the distributed binary a
  combined work under GPL-3.0 §5 regardless of crate boundaries.
  Labelling such a binary MIT/Apache would misstate recipients' rights
  and breach TinyASR's licence. The own-code *source files* could be
  dual-offered, but every shipped app containing TinyASR would still be
  GPL as a whole, so user-facing claims would barely change while
  confusion (and mislabelling risk) grows.
- **Separate process:** GPL analysis turns on whether the two programs
  are genuinely independent works communicating at arm's length
  (generic IPC, no shared internal data structures, each useful alone)
  versus one program split across a process boundary to evade copyleft.
  The FSF's long-standing position is that intimate communication
  (shared complex data structures, one program designed solely as a
  plugin/frontend for the other) can still make a combined work. A
  hypothetical "avatype-ui (MIT) + tinyasr-daemon (GPL)" where the UI
  exists only to drive that daemon, ships in the same installer, and
  exchanges internal structures would be exactly the contested case.
  Process separation is a real technique (see FFmpeg, §5, where the
  tool is a general-purpose independent program), but it is not a
  magic word, and rearchitecting AvaType around it purely for licence
  optics would need legal review of the actual interface.
- **Separate download (models already work this way):** not bundling
  the weights means AvaType's installer does not itself redistribute
  them; the user fetching them from the pinned upstream takes them
  under GPL-3.0-or-later. That reduces AvaType's redistribution
  obligations for the weights; it does not change the licence of the
  engine code already linked into the app.
- Even in the best case, option B only frees the own-code source for
  reuse in other projects. It does not produce a permissively licensed
  AvaType app while the ASR engine is TinyASR. If that reuse is the
  actual goal, dual-licensing own code (GPL-3.0-or-later OR MIT) with
  explicit "binaries containing TinyASR are GPL" wording is the honest
  form — and it needs every contributor's agreement or a CLA going
  forward, plus care that no TinyASR-derived code (headers, copied
  snippets, API-shaped glue that is itself derivative) leaks into the
  permissive part. Whether the `avatype-core` abstraction layer is
  clean of TinyASR derivation is an open question (§9).

### Option C — Replace TinyASR, or dual-license with permission

- **Replace the engine** with a permissively licensed ASR (and
  permissively licensed weights): the only route to a genuinely
  permissive AvaType distribution. Costs: accuracy/size/language
  coverage (73 codes at ~30–38 MiB/pack is TinyASR's whole point),
  re-validation on every platform, new model pipeline. A product
  decision, not a paperwork decision.
- **Dual-license / permission from TinyASR's copyright holder(s):**
  only the holder(s) can grant terms beyond GPL-3.0-or-later, for the
  engine and separately for the weights (and the weights' holder may
  not be identical to the engine's; YODAS CC BY attribution would
  remain regardless). **No one has been contacted, and this audit does
  not contact anyone.** If Arshia ever wants this, it is his explicit
  decision and outreach, with any grant recorded in writing in the repo.
- Until one of those happens, any claim that AvaType (the app) is
  MIT/Apache-licensed is false and must not appear in READMEs, store
  listings, package metadata, or release notes.

## 4. Model-weight licensing

- Weights are GPL-3.0-or-later per `NOTICE`. Downloading at runtime
  from the pinned manifest keeps AvaType from redistributing them in
  the installer, but: (a) the app must still tell users the models'
  licence (in-app/docs, not just repo files); (b) anyone mirroring or
  bundling packs — including a future offline installer or store asset
  pack — becomes a GPL redistributor of the weights and needs source/
  licence/notice compliance for them; what "corresponding source" means
  for model weights (training code? training data? the float32
  checkpoint?) is genuinely unsettled and is an open question (§9).
  AvaType must never download float32 checkpoints for end users
  (existing project rule), which also means it cannot casually promise
  weight "source" it does not have.
- Silero VAD (MIT): preserve its copyright/licence notice wherever the
  model is redistributed or described.
- `tinylid.bin` / `tinypar.tpar`: licence unstated in `NOTICE`/manifest.
  They ship in the same pinned repo as the GPL weights, so GPL is
  plausible, but plausible is not verified. The inventory flags them;
  resolve and record the licence before any redistribution of packs.
- YODAS v3 (CC BY 3.0): attribution obligation; keep the `NOTICE`
  credit and the docs credit. CC BY 3.0 is compatible with GPL
  distribution of the resulting models as an attribution-only term, but
  note CC licences are not software licences and the interaction with
  model weights is another §9 item.

## 5. FFmpeg / FFprobe (0.3.0 media features)

Design constraint being audited: FFmpeg/FFprobe are invoked as
**external system binaries** — not bundled, not linked, not downloaded
by AvaType. Keep it that way unless a deliberate decision below is made.

### Build-configuration analysis

FFmpeg's own code is mostly LGPL-2.1-or-later; optional parts are GPL.
The licence of a given `ffmpeg` binary depends on how it was built:

| Build | Licence of that binary | Redistributable? |
|---|---|---|
| Default (no `--enable-gpl`, no nonfree libs) | LGPL-2.1-or-later (some components LGPL-3.0/Apache/BSD mix; check `-buildconf`) | Yes, under LGPL terms |
| `--enable-gpl` (required for libx264, libx265, libxvid, etc.) | GPL-2.0-or-later, or GPL-3.0-or-later if `--enable-version3` also set (many distro/static builds set both) | Yes, under GPL terms, with corresponding source |
| `--enable-nonfree` (e.g. some codec SDKs) | Nonfree; FFmpeg's licence forbids redistribution of the resulting binary | **No** |
| Static "full" builds from third-party sites | Usually GPL-3.0-or-later, sometimes nonfree | Only per that build's terms; verify, never assume |

So "FFmpeg is LGPL" and "FFmpeg is GPL" are both incomplete statements.
The only truthful claim names a specific build. AvaType's docs must say
"FFmpeg's licence depends on your build" (as `docs/en/licensing.md`
does), never a flat licence name.

### External process invocation (current design)

- Running a general-purpose, independently installed program as a
  separate process, communicating via command-line arguments and media
  files/pipes, is the classic arm's-length pattern: AvaType and FFmpeg
  remain separate works. AvaType does not become subject to FFmpeg's
  licence, and FFmpeg does not become subject to AvaType's GPL, merely
  because one invokes the other. This holds for LGPL and GPL FFmpeg
  builds alike, because nothing is linked or combined into one binary.
- AvaType also does not redistribute FFmpeg in this design, so it owes
  no FFmpeg source/notice obligations as a redistributor. It should
  still credit FFmpeg, tell users a system FFmpeg is required for media
  features, and surface a clear error when it is absent (also a UX and
  store-review point).
- Caveats: this analysis assumes no FFmpeg libraries are linked
  (no libavcodec/libavformat bindings), no FFmpeg code is copied in,
  and AvaType does not download a specific FFmpeg build on the user's
  behalf. Any of those changes reopens the analysis. Driving FFmpeg
  through an ever-more-intimate private protocol would also weaken the
  arm's-length claim; files/CLI are the safe interface.

### If FFmpeg were ever bundled

Bundling makes AvaType a redistributor of that exact build:

- LGPL build: ship licence + notices, provide corresponding source (or
  a valid written offer), and honour LGPL relinking/replacement rights
  for the library parts — awkward inside signed/mobile app bundles.
- GPL build (`--enable-gpl`, e.g. for libx264/libx265 encoding):
  the bundle as a whole must satisfy GPL for the FFmpeg parts,
  including corresponding source for the exact build and its codec
  libraries. AvaType already being GPL-3.0-or-later makes this
  *compatible* in principle (GPL-3.0-or-later FFmpeg + GPL-3.0-or-later
  AvaType), but a GPL-2.0-only build would not be. Version details
  matter; "GPL" alone is not enough.
- Nonfree build: must never be bundled.
- Mobile stores additionally restrict shipping arbitrary executables;
  bundling FFmpeg on Android/iOS is a separate platform-policy problem.
- Recommendation: do not bundle. If a platform has no system FFmpeg,
  degrade media features gracefully rather than smuggling a binary in.

### Codec patent note

Copyright licence ≠ patent licence. H.264/H.265 (HEVC), AAC and similar
codecs are covered by patent pools; FFmpeg's LGPL/GPL grant does not
license those patents, and libx264/libx265 being GPL does not clear
them either. Using a system FFmpeg means the patent posture is largely
the system/distro's and the user's; bundling or commercially
distributing encoders would need separate patent analysis (and
territory matters). AvaType should avoid marketing claims like "free
H.265 encoding" and prefer patent-friendlier defaults (e.g. AV1/VP9,
Opus, FLAC) where the media features allow. Open question for legal
review if encoding features grow.

## 6. MCP STDIO server (0.3.0)

- An optional, off-by-default STDIO MCP server inside AvaType: the
  server code is AvaType's own (GPL-3.0-or-later as part of the
  distribution). The MCP specification itself imposes no copyleft.
- If the rmcp SDK is used: Apache-2.0 per upstream metadata — compatible
  with GPL-3.0 distribution, notices preserved, and it will show up in
  `Cargo.lock`/inventory like any crate. Verify the licence at the
  pinned version; do not trust this report's memory of it. The
  inventory carries a conditional rmcp entry so the addition cannot
  land unlicensed; remove that entry if a hand-rolled implementation is
  chosen instead.
- STDIO transport means the MCP client launches AvaType as a subprocess.
  That does not make the client a derivative of AvaType or vice versa;
  they are separate programs communicating over a documented protocol.
  Tool outputs (transcripts) are the user's data, not GPL-licensed
  output — GPL does not claim program output that contains no part of
  the program.

## 7. Optional translation providers (0.3.0)

- Disabled by default, user-configured endpoint/key, no keys shipped,
  no provider SDK bundled: no licence is needed from or granted by
  AvaType, and core functionality stays cloud-free per `AGENTS.md`.
- The user's use of a provider is governed by that provider's terms
  (data handling, quotas, output rights). Docs must say text leaves the
  device only when the user enables this, and name that the provider's
  terms apply. Privacy docs (`docs/en/privacy.md`) and licensing docs
  must not contradict each other here.
- If a provider SDK/client library is ever bundled, or a default
  provider/key is ever shipped, this section must be redone: SDK
  licence, ToS redistribution limits, and the "no API key in core"
  rule all bite at once.

## 8. Store distribution vs GPL

Nothing here authorizes store publication; that remains gated on
Arshia's explicit release decision and credentials. The audit notes
only the licence friction:

- **Apple App Store:** historically the sharpest conflict. App Store
  terms impose usage restrictions (device limits, Apple's standard
  EULA/DRM) that the FSF considers incompatible with GPL's
  no-additional-restrictions rule; GPL apps have been removed over
  this. Distributing a GPL-3.0 app through the App Store without
  additional permission from *all* copyright holders — including
  TinyASR's — is legally contested. AvaType cannot grant itself that
  permission for TinyASR. Treat iOS store distribution as blocked
  pending legal review / upstream permission, exactly as the project
  already gates it. (Simulator/TestFlight-style limited distribution
  has its own terms; do not assume it solves the GPL issue.)
- **Google Play:** Play's developer terms are less directly in conflict
  with GPL than Apple's, and GPL apps do ship there, but the developer
  still owes GPL compliance (source availability, notices, no extra
  restrictions on recipients' GPL rights) and must not let Play's
  delivery/DRM settings impose restrictions the GPL forbids. Model
  downloads at runtime also interact with Play policy on downloading
  executable/asset content; that is policy, not licence, but it can
  block release just as effectively.
- **Direct distribution** (GitHub Releases, project site, F-Droid-style
  repos): the cleanest fit for GPL. F-Droid in particular expects
  exactly this licence posture, though its build-from-source rules
  would need the TinyASR vendoring and model-download design reviewed.
- Any store listing must state GPL-3.0-or-later accurately and link
  source; a store "licence" field that forces a permissive label is a
  reason not to list, not a reason to mislabel.

## 9. Open questions for legal review

1. `tinylid.bin` / `tinypar.tpar` licence: confirm from upstream and
   record it in `NOTICE`/manifest; until then, no pack redistribution.
2. "Corresponding source" for GPL model weights: what must accompany a
   redistributed pack, and can AvaType satisfy it for weights it only
   downloads?
3. In-app notices: must MIT/Apache/BSD/MPL notices be embedded in the
   apps themselves, or is shipping `NOTICE` + `THIRD_PARTY_LICENSES.md`
   + inventory with each release and linking source sufficient?
4. MPL-2.0 npm packages: confirm none is marked "Incompatible With
   Secondary Licenses", and whether build-time-only MPL tooling needs
   any notice in shipped artifacts.
5. Per-crate licence resolution: replace "see crate metadata" with a
   generated, checked list (cargo-license or equivalent) and a CI gate
   that fails on copyleft-incompatible or unknown licences. Which
   licences are allow-listed?
6. Option B hygiene, only if pursued: is `avatype-core`'s abstraction
   free of TinyASR derivation? Contributor consent/CLA for any
   dual-licensing of own code?
7. FFmpeg: confirm the external-process design stays unbundled on
   every platform (especially Windows/macOS installers, where bundling
   is tempting); patent posture if H.264/H.265/AAC encoding is exposed.
8. Stores: App Store GPL conflict and Google Play terms/policy for
   runtime model downloads — written advice before any submission.
9. Android Gradle / iOS dependencies: no committed lockfiles, so the
   inventory is blind there. Add lockfiles or a manual list.
10. Trademark/name: "TinyASR", "Silero", "FFmpeg" names in docs/store
    listings — nominative use is normal, but confirm no endorsement is
    implied.

## 10. NOTICE consistency

`NOTICE` was **not edited** by this audit. It is accurate as far as it
goes (TinyASR engine + weights GPL-3.0-or-later, Silero MIT, YODAS
CC BY 3.0, Rust/frontend deps retain their licences, icon/fonts). For
0.3.0 it will need, in the same change that lands the features:

- an FFmpeg line: external system binary, not bundled, licence depends
  on the user's build;
- an rmcp line if the SDK is adopted (Apache-2.0);
- a translation-providers line: optional, user-configured, provider
  terms apply, no keys shipped;
- the resolved licence for `tinylid.bin` / `tinypar.tpar` once known;
- a pointer to `THIRD_PARTY_LICENSES.md` and the generated inventory.

Until those land, `NOTICE` describes the pre-0.3.0 distribution
correctly; do not ship 0.3.0 binaries with the old `NOTICE` unchanged.

## 11. External review integration

A separate external review (Mavis) is expected. This section is the
merge point so findings land in one place instead of forking the audit:

- Reviewer / date / scope: _pending_
- Findings that agree with this report: _pending_
- Findings that disagree, and resolution: _pending_
- New open questions added to §9: _pending_
- Changes made to `THIRD_PARTY_LICENSES.md`, `NOTICE`, or the docs as a
  result: _pending_

When integrating: keep §1's piece-by-piece table as the shared fact
base, record disagreements explicitly rather than silently overwriting,
and update `docs/en/licensing.md` + `docs/fa/licensing.md` together
(docs ship in English and Persian together, per `AGENTS.md`).
