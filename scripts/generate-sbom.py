#!/usr/bin/env python3
"""Generate a CycloneDX 1.5 JSON SBOM from AvaType's lockfiles.

Stdlib only, no network, no cargo plugin: parses the committed
lockfiles directly so the SBOM always describes exactly what was
locked, not what a resolver would pick today.

Covered:
  * Cargo.lock                       (core / CLI / FFI / vendored TinyASR)
  * apps/desktop/src-tauri/Cargo.lock (Tauri desktop shell)
  * apps/desktop/package-lock.json    (desktop frontend, npm)

NOT covered (stated honestly, see also the SBOM metadata properties):
  * Android Gradle dependencies (no Gradle lockfile is committed;
    versions are pinned in apps/android build files only)
  * iOS Swift dependencies (none beyond system frameworks today)
  * System libraries linked by Tauri/WebKitGTK, the Rust toolchain,
    and downloaded TinyASR model packs (pinned separately by the
    model manifest with SHA-256)
  * Transitive dependency *relationships* (this is a flat component
    inventory, not a dependency graph) and licences (the security
    workflow's cargo-license step is the licence gate)

Usage:
    python3 scripts/generate-sbom.py [--version X.Y.Z] [--out PATH]

Default output: stdout. The serial number is derived deterministically
from the component set, so regenerating from unchanged lockfiles
produces byte-identical output except for the timestamp (which
honours SOURCE_DATE_EPOCH for reproducible builds).
"""
import argparse
import datetime
import hashlib
import json
import os
import pathlib
import re
import sys
import urllib.parse
import uuid

ROOT = pathlib.Path(__file__).resolve().parent.parent

CARGO_LOCKS = ("Cargo.lock", "apps/desktop/src-tauri/Cargo.lock")
NPM_LOCK = "apps/desktop/package-lock.json"

COVERAGE_NOTE = (
    "Flat component inventory from Cargo.lock, "
    "apps/desktop/src-tauri/Cargo.lock and "
    "apps/desktop/package-lock.json. Excludes Android Gradle and iOS "
    "dependencies (no committed lockfiles), system libraries, the "
    "toolchain, and TinyASR model packs (SHA-256 pinned in the model "
    "manifest). No dependency graph or licence data."
)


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


def cargo_component(pkg, lock_rel):
    name, version = pkg["name"], pkg["version"]
    comp = {
        "type": "library",
        "bom-ref": f"cargo:{lock_rel}:{name}@{version}",
        "name": name,
        "version": version,
        "purl": "pkg:cargo/{}@{}".format(
            urllib.parse.quote(name, safe=""),
            urllib.parse.quote(version, safe="")),
        "properties": [{"name": "avatype:source-lockfile", "value": lock_rel}],
    }
    if pkg.get("checksum"):
        comp["hashes"] = [{"alg": "SHA-256", "content": pkg["checksum"]}]
    if pkg.get("source"):
        comp["properties"].append(
            {"name": "avatype:cargo-source", "value": pkg["source"]})
    else:
        # No registry source: a workspace/path crate (ours, or the
        # vendored TinyASR). Mark it so consumers do not treat it as
        # an external dependency.
        comp["properties"].append(
            {"name": "avatype:local-or-vendored", "value": "true"})
    return comp


def npm_components(lock_rel):
    path = ROOT / lock_rel
    if not path.exists():
        return []
    data = json.loads(path.read_text(encoding="utf-8"))
    components = []
    for install_path, info in sorted(data.get("packages", {}).items()):
        if not install_path or not info.get("version"):
            continue  # "" is the root project itself
        # node_modules/@scope/name or nested node_modules/a/node_modules/b
        name = install_path.rsplit("node_modules/", 1)[-1]
        version = info["version"]
        comp = {
            "type": "library",
            "bom-ref": f"npm:{lock_rel}:{install_path}@{version}",
            "name": name,
            "version": version,
            "purl": "pkg:npm/{}@{}".format(
                urllib.parse.quote(name, safe="/@"),
                urllib.parse.quote(version, safe="")),
            "properties": [
                {"name": "avatype:source-lockfile", "value": lock_rel}],
        }
        integrity = info.get("integrity", "")
        if integrity.startswith("sha512-"):
            import base64
            digest = base64.b64decode(integrity[len("sha512-"):]).hex()
            comp["hashes"] = [{"alg": "SHA-512", "content": digest}]
        components.append(comp)
    return components


def workspace_version():
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    section = None
    for line in text.splitlines():
        line = line.strip()
        if line.startswith("["):
            section = line.strip("[]")
        elif section == "workspace.package":
            m = re.match(r'version\s*=\s*"([^"]+)"', line)
            if m:
                return m.group(1)
    return "0.0.0"


def build_sbom(version):
    components = []
    for lock_rel in CARGO_LOCKS:
        text = (ROOT / lock_rel).read_text(encoding="utf-8")
        pkgs = parse_cargo_lock(text)
        if not pkgs:
            raise SystemExit(f"error: no packages parsed from {lock_rel}")
        components.extend(cargo_component(p, lock_rel) for p in pkgs)
    components.extend(npm_components(NPM_LOCK))
    components.sort(key=lambda c: c["bom-ref"])

    refs = [c["bom-ref"] for c in components]
    if len(refs) != len(set(refs)):
        raise SystemExit("error: duplicate bom-ref generated")

    epoch = os.environ.get("SOURCE_DATE_EPOCH")
    if epoch:
        moment = datetime.datetime.fromtimestamp(
            int(epoch), tz=datetime.timezone.utc)
    else:
        moment = datetime.datetime.now(tz=datetime.timezone.utc)
    serial_seed = hashlib.sha256(
        "\n".join(refs).encode("utf-8")).hexdigest()
    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": f"urn:uuid:{uuid.UUID(serial_seed[:32])}",
        "version": 1,
        "metadata": {
            "timestamp": moment.strftime("%Y-%m-%dT%H:%M:%SZ"),
            "tools": [{
                "vendor": "AvaType",
                "name": "scripts/generate-sbom.py",
                "version": version,
            }],
            "component": {
                "type": "application",
                "bom-ref": f"avatype@{version}",
                "name": "AvaType",
                "version": version,
                "licenses": [{"license": {"id": "Apache-2.0"}}],
            },
            "properties": [
                {"name": "avatype:sbom-coverage", "value": COVERAGE_NOTE},
                {"name": "avatype:license-note",
                 "value": "AvaType own code Apache-2.0 from 0.5.1 "
                          "(<=0.5.0 GPL-3.0-or-later). Vendored "
                          "TinyASR snapshot update to a "
                          "post-relicense upstream commit is "
                          "pending; see NOTICE."},
            ],
        },
        "components": components,
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--version", default=None,
                        help="AvaType version (default: workspace version)")
    parser.add_argument("--out", default=None, help="output path (default: stdout)")
    args = parser.parse_args(argv)
    version = (args.version or workspace_version()).lstrip("v")
    sbom = build_sbom(version)
    text = json.dumps(sbom, indent=2, ensure_ascii=False) + "\n"
    if args.out:
        pathlib.Path(args.out).write_text(text, encoding="utf-8")
        print(f"wrote {args.out}: {len(sbom['components'])} components",
              file=sys.stderr)
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
