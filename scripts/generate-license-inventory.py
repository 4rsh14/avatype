#!/usr/bin/env python3
"""Generate a licence inventory for AvaType from its committed lockfiles.

Stdlib only, no network, no cargo/npm plugins: parses the committed
lockfiles and the pinned model manifest directly, so the inventory
describes exactly what is locked/pinned, not what a resolver or a
registry would return today.

Inputs (relative to the repository root):
  * Cargo.lock                        (core / CLI / FFI / vendored TinyASR)
  * apps/desktop/src-tauri/Cargo.lock (Tauri desktop shell)
  * apps/desktop/package-lock.json    (desktop frontend, npm)
  * models/manifest.json              (TinyASR model packs, pinned by SHA-256)

Licence honesty rules (see LICENSE_COMPATIBILITY_REPORT.md):
  * Cargo.lock carries NO licence field. For registry crates this script
    therefore reports "see crate metadata" instead of inventing a licence.
    Resolving real crate licences needs crate metadata (e.g. the
    cargo-license step in CI, or each crate's licence files).
  * package-lock.json (lockfileVersion 3) DOES carry a per-package
    "license" field; it is reported verbatim when present.
  * Model-pack licences come from NOTICE / the manifest, not from the
    weights themselves. Files whose licence is not stated there are
    flagged as unverified rather than guessed.
  * A small set of components that never appear in a lockfile (FFmpeg as
    an external system binary, the YODAS training corpus, the optional
    rmcp MCP SDK) is listed explicitly and marked as such.

Usage:
    python3 scripts/generate-license-inventory.py [--format json|markdown]
                                                  [--root PATH] [--out PATH]

Default output: SPDX-ish JSON on stdout. "SPDX-ish" means the field
names follow SPDX conventions (name, version, licenseConcluded-style
values, checksums, purl); it is NOT a validated SPDX document. Use
scripts/generate-sbom.py for the CycloneDX SBOM.
"""
import argparse
import json
import pathlib
import re
import sys
import urllib.parse

ROOT = pathlib.Path(__file__).resolve().parent.parent

CARGO_LOCKS = ("Cargo.lock", "apps/desktop/src-tauri/Cargo.lock")
NPM_LOCK = "apps/desktop/package-lock.json"
MODEL_MANIFEST = "models/manifest.json"
TRANSLATION_MANIFEST = "models/translation-manifest.json"
TINYTRANSLATE_MANIFEST = "models/tinytranslate-manifest.json"

# Local/path crates have no registry source in Cargo.lock. Their licences
# are known from this repository itself (workspace Cargo.toml, NOTICE,
# crates/tinyasr/VENDORED.md), so they are stated with that provenance
# instead of "see crate metadata".
LOCAL_CRATE_LICENSES = {
    "avatype-core": ("Apache-2.0", "workspace Cargo.toml / LICENSE"),
    "avatype-cli": ("Apache-2.0", "workspace Cargo.toml / LICENSE"),
    "avatype-ffi": ("Apache-2.0", "workspace Cargo.toml / LICENSE"),
    "avatype-media": ("Apache-2.0", "workspace Cargo.toml / LICENSE"),
    "avatype-agent": ("Apache-2.0", "workspace Cargo.toml / LICENSE"),
    "avatype-update": ("Apache-2.0", "workspace Cargo.toml / LICENSE"),
    "avatype-desktop": ("Apache-2.0", "apps/desktop/src-tauri/Cargo.toml / LICENSE"),
    # Vendored snapshot is the post-relicense upstream commit
    # c2e03f2 (2026-12-29); upstream relicensed to Apache-2.0 on
    # 2026-12-29 (ded454f).
    "tinyasr": ("Apache-2.0",
                "vendored post-relicense snapshot @c2e03f2, "
                "crates/tinyasr/VENDORED.md, crates/tinyasr/LICENSE "
                "and NOTICE"),
    "tinytranslate": ("Apache-2.0",
                      "vendored snapshot @7a5531c, "
                      "crates/tinytranslate/VENDORED.md, "
                      "crates/tinytranslate/LICENSE and NOTICE"),
}

UNKNOWN_CARGO = "see crate metadata (not recorded in Cargo.lock)"
UNKNOWN_NPM = "see package metadata (not recorded in package-lock.json)"
UNKNOWN_MODEL = "not stated in manifest/NOTICE - verify before redistribution"


def component(name, version, ecosystem, source, license_, license_source,
              **extra):
    comp = {
        "name": name,
        "version": version,
        "ecosystem": ecosystem,
        "source": source,
        "license": license_,
        "licenseSource": license_source,
    }
    comp.update(extra)
    return comp


def parse_cargo_lock(text):
    """Yield dicts for each [[package]] in a Cargo.lock."""
    packages = []
    current = None
    for raw in text.splitlines():
        line = raw.strip()
        if line == "[[package]]":
            if current:
                packages.append(current)
            current = {}
        elif current is not None:
            m = re.match(r'(name|version|source|checksum)\s*=\s*"([^"]*)"', line)
            if m:
                current[m.group(1)] = m.group(2)
            elif line.startswith("["):
                packages.append(current)
                current = None
    if current:
        packages.append(current)
    return [p for p in packages if p.get("name") and p.get("version")]


def cargo_components(root, lock_rel, warnings):
    path = root / lock_rel
    if not path.exists():
        warnings.append(f"missing input, skipped: {lock_rel}")
        return []
    out = []
    for pkg in parse_cargo_lock(path.read_text(encoding="utf-8")):
        name, version = pkg["name"], pkg["version"]
        if name in LOCAL_CRATE_LICENSES and not pkg.get("source"):
            license_, license_source = LOCAL_CRATE_LICENSES[name]
            source = "local path crate (this repository)"
        else:
            license_, license_source = UNKNOWN_CARGO, "absent from Cargo.lock"
            source = pkg.get("source", "local path crate (this repository)")
        extra = {"lockfile": lock_rel}
        if pkg.get("checksum"):
            extra["checksumSha256"] = pkg["checksum"]
        if pkg.get("source"):
            extra["purl"] = "pkg:cargo/{}@{}".format(
                urllib.parse.quote(name, safe=""),
                urllib.parse.quote(version, safe=""))
        out.append(component(name, version, "cargo", source,
                             license_, license_source, **extra))
    return out


def npm_components(root, lock_rel, warnings):
    path = root / lock_rel
    if not path.exists():
        warnings.append(f"missing input, skipped: {lock_rel}")
        return []
    data = json.loads(path.read_text(encoding="utf-8"))
    out = []
    for install_path, info in sorted(data.get("packages", {}).items()):
        if not install_path or not info.get("version"):
            continue  # "" is the root project itself
        name = install_path.rsplit("node_modules/", 1)[-1]
        version = info["version"]
        if info.get("license"):
            license_ = info["license"]
            license_source = "package-lock.json license field"
        else:
            license_, license_source = UNKNOWN_NPM, "absent from package-lock.json"
        extra = {
            "lockfile": lock_rel,
            "dev": bool(info.get("dev")),
            "purl": "pkg:npm/{}@{}".format(
                urllib.parse.quote(name, safe="/@"),
                urllib.parse.quote(version, safe="")),
        }
        if info.get("integrity"):
            extra["integrity"] = info["integrity"]
        out.append(component(name, version, "npm",
                             info.get("resolved", "npm registry"),
                             license_, license_source, **extra))
    return out


def model_components(root, manifest_rel, warnings):
    path = root / manifest_rel
    if not path.exists():
        warnings.append(f"missing input, skipped: {manifest_rel}")
        return []
    data = json.loads(path.read_text(encoding="utf-8"))
    src = data.get("source", {})
    revision = src.get("revision", "unpinned")
    origin = "{}:{}@{}".format(src.get("provider", "unknown"),
                                src.get("repo", "unknown"), revision)
    out = []

    engine = data.get("engine", {})
    if engine.get("name"):
        out.append(component(
            engine["name"] + " (engine, vendored source)",
            engine.get("commit", "unknown"), "model-engine",
            engine.get("repo", origin),
            engine.get("license", UNKNOWN_MODEL),
            "models/manifest.json engine.license / NOTICE",
            lockfile=manifest_rel,
            note="Vendored in crates/tinyasr; see crates/tinyasr/VENDORED.md. "
                 "Downloaded model weights are listed separately below."))

    # One component per pack (the .tzf weights), plus each distinct
    # shared auxiliary file once (Silero VAD, tinylid, tinypar).
    shared = {}
    for pack in data.get("packs", []):
        languages = ",".join(pack.get("languages", []))
        for f in pack.get("files", []):
            install_as = f.get("install_as", f.get("path", ""))
            if src.get("provider") == "github-raw":
                # TinyTranslate modular packs (0.6.0): Apache-2.0
                # code+models, optional consent download, not
                # bundled. One component per language pack.
                if install_as.endswith(".ttpack") and "_in" not in install_as \
                        and "-in." not in install_as and "-out." not in install_as:
                    out.append(component(
                        f"tinytranslate-model-{pack.get('id', '?')}",
                        revision, "model-weights", origin,
                        "Apache-2.0",
                        "NOTICE (TinyTranslate models, downloaded at "
                        "runtime with user consent, not bundled; "
                        "provenance: Hy-MT3/Qwen3.8 teachers, "
                        "FineWeb/HPLT/Wikipedia/Aya datasets)",
                        lockfile=manifest_rel,
                        languages=languages,
                        file=f.get("path"),
                        checksumSha256=f.get("sha256"),
                        bytes=f.get("bytes")))
            elif src.get("provider") == "mozilla-translations":
                # Bergamot paired translation models (0.5.9):
                # MPL-2.0, optional consent download, not bundled.
                if install_as.endswith("-model.bin"):
                    out.append(component(
                        f"bergamot-model-{pack.get('id', '?')}",
                        revision, "model-weights", origin,
                        "MPL-2.0",
                        "NOTICE (Mozilla Firefox Translations models, "
                        "downloaded at runtime with user consent, "
                        "not bundled)",
                        lockfile=manifest_rel,
                        languages=languages,
                        file=f.get("path"),
                        checksumSha256=f.get("sha256"),
                        bytes=f.get("bytes")))
            elif install_as.endswith(".tzf"):
                out.append(component(
                    f"tinyasr-model-{pack.get('id', '?')}",
                    revision, "model-weights", origin,
                    "Apache-2.0",
                    "NOTICE (TinyASR INT4 models, downloaded at runtime, "
                    "not bundled; upstream Apache-2.0 since 2026-12-29, "
                    "pinned HF revision predates the relicense and "
                    "repinning still needs hash verification)",
                    lockfile=manifest_rel,
                    languages=languages,
                    file=f.get("path"),
                    checksumSha256=f.get("sha256"),
                    bytes=f.get("bytes")))
            elif install_as not in shared:
                shared[install_as] = f
    for install_as, f in sorted(shared.items()):
        if "silero" in install_as:
            license_ = "MIT"
            license_source = "NOTICE (Silero VAD, downloaded at runtime)"
            name = "silero-vad model"
        else:
            # tinylid.bin / tinypar.tpar ship in models/ in the same
            # pinned repo; upstream's Apache-2.0 statement covers
            # tinyasr including the quantized models in models/.
            # Same pinned-revision caveat as the .tzf weights.
            license_ = "Apache-2.0"
            license_source = ("NOTICE (upstream TinyASR Apache-2.0 "
                              "statement covering models/; pinned HF "
                              "revision predates the relicense)")
            name = install_as
        out.append(component(
            name, revision, "model-weights", origin, license_,
            license_source, lockfile=manifest_rel, file=f.get("path"),
            checksumSha256=f.get("sha256"), bytes=f.get("bytes")))
    return out


def external_components():
    """Components that appear in no lockfile. Listed, never hidden."""
    return [
        component(
            "ffmpeg / ffprobe (external system binaries)", "system-provided",
            "external-binary",
            "user/system installation; NOT bundled, NOT linked (0.3.0 "
            "invokes them as separate processes)",
            "depends on build: LGPL-2.1-or-later for a default build, "
            "GPL-2.0-or-later / GPL-3.0-or-later if built with "
            "--enable-gpl (e.g. libx264/libx265); some builds are "
            "non-redistributable (--enable-nonfree)",
            "FFmpeg licence documentation; verify per build with "
            "`ffmpeg -version` / `-buildconf`",
            note="If AvaType ever bundles FFmpeg, that build's licence "
                 "obligations attach to the distribution. See "
                 "LICENSE_COMPATIBILITY_REPORT.md."),
        component(
            "YODAS v3 (ESPnet) training corpus", "v3", "training-data",
            "training data for TinyASR models; not shipped in AvaType",
            "CC-BY-3.0", "NOTICE",
            note="Attribution obligation travels with the models; keep "
                 "the NOTICE credit."),
        component(
            "rmcp (MCP Rust SDK, if used by the 0.3.0 STDIO MCP server)",
            "see Cargo.lock when added", "cargo-conditional",
            "crates.io (only if/when added as a dependency; then it also "
            "appears in the cargo section above)",
            "Apache-2.0", "upstream crate metadata (verify at pin time)",
            note="Conditional entry: present so the MCP addition is not "
                 "silently unlicensed. Remove if a different SDK (or a "
                 "hand-rolled protocol implementation) is used."),
        component(
            "optional translation providers (0.3.0)", "user-configured",
            "external-service",
            "disabled by default; user supplies endpoint and any API key; "
            "no keys shipped, no provider code bundled",
            "provider terms of service apply to the user's own use; no "
            "licence is granted or needed by AvaType itself",
            "design constraint (AGENTS.md: no cloud/account/API key in "
            "core functionality)",
            note="If a provider SDK is ever bundled, it must be added to "
                 "the lockfiles and this inventory."),
    ]


def build_inventory(root):
    warnings = []
    components = []
    for lock_rel in CARGO_LOCKS:
        components.extend(cargo_components(root, lock_rel, warnings))
    components.extend(npm_components(root, NPM_LOCK, warnings))
    components.extend(model_components(root, MODEL_MANIFEST, warnings))
    components.extend(model_components(root, TRANSLATION_MANIFEST, warnings))
    components.extend(model_components(root, TINYTRANSLATE_MANIFEST, warnings))
    components.extend(external_components())
    components.sort(key=lambda c: (c["ecosystem"], c["name"].lower(),
                                   str(c["version"]), c.get("lockfile", "")))
    return {
        "format": "avatype-license-inventory (SPDX-ish, not validated SPDX)",
        "generatedBy": "scripts/generate-license-inventory.py",
        "distributionLicense": "Apache-2.0",
        "distributionNote": (
            "AvaType's own code is Apache-2.0 from 0.5.1 (releases "
            "<=0.5.0 were GPL-3.0-or-later). Components below keep "
            "their own licences. The vendored TinyASR snapshot is "
            "the post-relicense upstream commit c2e03f2 (Apache-2.0). "
            "See LICENSE_COMPATIBILITY_REPORT.md and "
            "THIRD_PARTY_LICENSES.md."),
        "inputs": list(CARGO_LOCKS) + [NPM_LOCK, MODEL_MANIFEST,
                                      TRANSLATION_MANIFEST,
                                      TINYTRANSLATE_MANIFEST],
        "warnings": warnings,
        "componentCount": len(components),
        "components": components,
    }


def _md_cell(value):
    return str(value if value is not None else "").replace("|", "\\|") \
        .replace("\n", " ")


def render_markdown(inv):
    lines = [
        "# AvaType licence inventory (generated)",
        "",
        "Generated by `scripts/generate-license-inventory.py` from the "
        "committed lockfiles and `models/manifest.json`. Do not edit by "
        "hand; regenerate instead.",
        "",
        f"Distribution licence: **{inv['distributionLicense']}**. "
        + inv["distributionNote"],
        "",
        f"Components: {inv['componentCount']}",
        "",
    ]
    if inv["warnings"]:
        lines.append("Warnings:")
        lines.extend(f"- {w}" for w in inv["warnings"])
        lines.append("")
    ecosystems = []
    for comp in inv["components"]:
        if comp["ecosystem"] not in ecosystems:
            ecosystems.append(comp["ecosystem"])
    for eco in ecosystems:
        lines += [f"## {eco}", "",
                  "| Name | Version | Source | Licence | Licence source |",
                  "|---|---|---|---|---|"]
        for comp in inv["components"]:
            if comp["ecosystem"] != eco:
                continue
            lines.append("| {} | {} | {} | {} | {} |".format(
                _md_cell(comp["name"]), _md_cell(comp["version"]),
                _md_cell(comp["source"]), _md_cell(comp["license"]),
                _md_cell(comp["licenseSource"])))
        lines.append("")
    return "\n".join(lines).rstrip() + "\n"


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="Generate AvaType's licence inventory from lockfiles.")
    parser.add_argument("--format", choices=("json", "markdown"),
                        default="json", help="output format (default: json)")
    parser.add_argument("--root", default=str(ROOT),
                        help="repository root (default: parent of scripts/)")
    parser.add_argument("--out", default=None,
                        help="output path (default: stdout)")
    args = parser.parse_args(argv)

    inv = build_inventory(pathlib.Path(args.root))
    if inv["componentCount"] == len(external_components()):
        print("error: no lockfile/manifest components parsed; "
              "is --root the repository root?", file=sys.stderr)
        for w in inv["warnings"]:
            print(f"  {w}", file=sys.stderr)
        return 2
    text = (json.dumps(inv, indent=2, ensure_ascii=False) + "\n"
            if args.format == "json" else render_markdown(inv))
    if args.out:
        pathlib.Path(args.out).write_text(text, encoding="utf-8")
        print(f"wrote {args.out}: {inv['componentCount']} components",
              file=sys.stderr)
    else:
        sys.stdout.write(text)
    for w in inv["warnings"]:
        print(f"warning: {w}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
