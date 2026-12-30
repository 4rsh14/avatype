#!/usr/bin/env python3
"""Validate 73-language / 38-pack parity across every registry copy.

Sources compared:
  - models/manifest.json                                  (packs)
  - crates/avatype-core/src/languages.rs                  (code/name/RTL)
  - apps/desktop/src/languages.ts                         (code/name)
  - apps/android/.../app/avatype/Languages.kt             (code/name/pack)
  - apps/ios/Shared/Languages.swift                       (code/name/pack)

Checks: exactly 73 unique language codes, 38 packs and 20
multi-language packs; every registry lists the same codes with the
same English/native names; every code is recognizable by at least
one manifest pack and every pack language is registered; manifest
integrity (SHA-256 shape, no path traversal, no float32 checkpoints,
positive sizes); RTL flags in the Rust registry match the known RTL
set.

Shell registries (TS/Kotlin/Swift) carry code/english/native/packs/
rtl where `packs` is EVERY manifest pack covering the language,
smallest download first (matching core `packs_for_language`): a
language is available when any covering pack is installed, so
pinning one pack per language is a parity failure. Covering lists
must match the manifest exactly, order included. The legacy
single-`pack` syntax is still parsed so a not-yet-migrated shell
fails with precise covering mismatches instead of a parse error.

Exits non-zero on any mismatch.
"""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
EXPECTED_CODES = 73
EXPECTED_PACKS = 38
EXPECTED_MULTI_PACKS = 20
# Languages whose primary script in AvaType is right-to-left.
# ku = Sorani Kurdish (Arabic script) as shipped in the ku pack.
EXPECTED_RTL = {"ar", "fa", "he", "ku", "ur"}

errors = []
warnings = []


def read(rel):
    p = ROOT / rel
    if not p.exists():
        errors.append(f"{rel}: file missing")
        return ""
    return p.read_text(encoding="utf-8")


def parse_rust():
    text = read("crates/avatype-core/src/languages.rs")
    entries = {}
    for rtl, code, en, native in re.findall(
            r'lang(_rtl)?\("([^"]+)",\s*"([^"]+)",\s*"([^"]+)"\)', text):
        if code in entries:
            errors.append(f"languages.rs: duplicate code {code}")
        entries[code] = {"english": en, "native": native, "rtl": bool(rtl)}
    return entries


def quoted_list(raw):
    return re.findall(r'"([^"]+)"', raw or "")


def parse_ts():
    text = read("apps/desktop/src/languages.ts")
    entries = {}
    for code, en, native, packs_raw, pack, rtl in re.findall(
            r'\{\s*code:\s*"([^"]+)",\s*english:\s*"([^"]+)",\s*native:\s*"([^"]+)",'
            r'\s*(?:packs:\s*\[([^\]]*)\]|pack:\s*"([^"]+)"),\s*rtl:\s*(true|false)\s*\}',
            text):
        if code in entries:
            errors.append(f"languages.ts: duplicate code {code}")
        entries[code] = {"english": en, "native": native,
                         "packs": quoted_list(packs_raw) if packs_raw else [pack],
                         "rtl": rtl == "true"}
    return entries


def parse_kotlin():
    text = read("apps/android/app/src/main/java/app/avatype/Languages.kt")
    entries = {}
    for code, en, native, packs_raw, pack, rtl in re.findall(
            r'DictationLanguage\("([^"]+)",\s*"([^"]+)",\s*"([^"]+)",'
            r'\s*(?:packs\s*=\s*)?(?:listOf\(([^)]*)\)|"([^"]+)"),'
            r'\s*(?:rtl\s*=\s*)?(true|false)\)',
            text):
        if code in entries:
            errors.append(f"Languages.kt: duplicate code {code}")
        entries[code] = {"english": en, "native": native,
                         "packs": quoted_list(packs_raw) if packs_raw else [pack],
                         "rtl": rtl == "true"}
    return entries


def parse_swift():
    text = read("apps/ios/Shared/Languages.swift")
    entries = {}
    for code, en, native, packs_raw, pack, rtl in re.findall(
            r'DictationLanguage\(code:\s*"([^"]+)",\s*english:\s*"([^"]+)",'
            r'\s*native:\s*"([^"]+)",\s*(?:packs:\s*\[([^\]]*)\]|pack:\s*"([^"]+)"),'
            r'\s*rtl:\s*(true|false)\)',
            text):
        if code in entries:
            errors.append(f"Languages.swift: duplicate code {code}")
        entries[code] = {"english": en, "native": native,
                         "packs": quoted_list(packs_raw) if packs_raw else [pack],
                         "rtl": rtl == "true"}
    return entries


def main():
    try:
        manifest = json.loads(read("models/manifest.json"))
    except json.JSONDecodeError as e:
        print(f"models/manifest.json: invalid JSON: {e}", file=sys.stderr)
        return 1
    packs = manifest.get("packs", [])
    if manifest.get("manifest_version") != 1:
        errors.append(f"manifest_version is {manifest.get('manifest_version')!r}, expected 1")
    if len(packs) != EXPECTED_PACKS:
        errors.append(f"manifest: {len(packs)} packs, expected {EXPECTED_PACKS}")
    multi_packs = [p for p in packs if len(p.get("languages", [])) > 1]
    if len(multi_packs) != EXPECTED_MULTI_PACKS:
        errors.append(f"manifest: {len(multi_packs)} multi-language packs, "
                      f"expected {EXPECTED_MULTI_PACKS}")
    pack_ids = [p.get("id") for p in packs]
    if len(set(pack_ids)) != len(pack_ids):
        errors.append("manifest: duplicate pack ids")
    pack_languages = {}
    manifest_codes = set()
    for pack in packs:
        pid = pack.get("id")
        langs = pack.get("languages", [])
        if not langs:
            errors.append(f"manifest pack {pid}: no languages")
        if len(set(langs)) != len(langs):
            errors.append(f"manifest pack {pid}: duplicate languages {langs}")
        pack_languages[pid] = set(langs)
        manifest_codes.update(langs)
        files = pack.get("files", [])
        if not files:
            errors.append(f"manifest pack {pid}: no files")
        for f in files:
            if not re.fullmatch(r"[0-9a-f]{64}", f.get("sha256", "")):
                errors.append(f"manifest pack {pid}: bad sha256 for {f.get('path')}")
            if ".." in f.get("install_as", "") or "/" in f.get("install_as", ""):
                errors.append(f"manifest pack {pid}: unsafe install_as {f.get('install_as')!r}")
            if "checkpoint" in f.get("path", ""):
                errors.append(f"manifest pack {pid}: float32 checkpoint must "
                              f"never ship to end users: {f.get('path')}")
            if not isinstance(f.get("bytes"), int) or f["bytes"] <= 0:
                errors.append(f"manifest pack {pid}: bad byte size for {f.get('path')}")

    registries = {
        "languages.rs": parse_rust(),
        "languages.ts": parse_ts(),
        "Languages.kt": parse_kotlin(),
        "Languages.swift": parse_swift(),
    }
    reference = registries["languages.rs"]
    if len(reference) != EXPECTED_CODES:
        errors.append(f"languages.rs: {len(reference)} codes, expected {EXPECTED_CODES}")
    if manifest_codes != set(reference):
        errors.append(
            "manifest vs languages.rs code mismatch: "
            f"manifest-only={sorted(manifest_codes - set(reference))} "
            f"registry-only={sorted(set(reference) - manifest_codes)}")

    for name, entries in registries.items():
        if len(entries) != EXPECTED_CODES:
            errors.append(f"{name}: {len(entries)} codes, expected {EXPECTED_CODES}")
        if set(entries) != set(reference):
            errors.append(
                f"{name} vs languages.rs: missing={sorted(set(reference) - set(entries))} "
                f"extra={sorted(set(entries) - set(reference))}")
            continue
        for code, entry in entries.items():
            for field in ("english", "native"):
                if entry[field] != reference[code][field]:
                    errors.append(
                        f"{name}: {code} {field} {entry[field]!r} != "
                        f"languages.rs {reference[code][field]!r}")
            if entry.get("rtl") != reference[code]["rtl"]:
                errors.append(
                    f"{name}: {code} rtl {entry.get('rtl')!r} != "
                    f"languages.rs {reference[code]['rtl']!r}")
            covering = entry.get("packs")
            if covering is not None:
                # Exact covering list, smallest download first
                # (stable sort: ties keep manifest order, like core).
                expected = [p["id"] for p in sorted(
                    (p for p in packs if code in pack_languages.get(p["id"], set())),
                    key=lambda p: sum(f["bytes"] for f in p["files"]))]
                if covering != expected:
                    errors.append(
                        f"{name}: {code} covering packs {covering} != "
                        f"manifest covering packs {expected} "
                        f"(smallest first; every covering pack must be listed)")

    rtl = {c for c, e in reference.items() if e["rtl"]}
    if rtl != EXPECTED_RTL:
        errors.append(f"languages.rs RTL set {sorted(rtl)} != expected "
                      f"{sorted(EXPECTED_RTL)}")

    sizes = {p["id"]: sum(f["bytes"] for f in p["files"]) for p in packs}
    print(f"manifest: {len(packs)} packs ({len(multi_packs)} multi-language), "
          f"{len(manifest_codes)} unique codes, "
          f"pack download sizes {min(sizes.values()) / 1e6:.1f}-"
          f"{max(sizes.values()) / 1e6:.1f} MB")
    for name, entries in registries.items():
        print(f"{name}: {len(entries)} codes")
    print(f"RTL codes (languages.rs): {sorted(rtl)}")
    for w in warnings:
        print(f"warning: {w}")
    if errors:
        print("\nlanguage parity check FAILED:", file=sys.stderr)
        for e in errors:
            print(f"  - {e}", file=sys.stderr)
        return 1
    print("language parity ok: 73 codes / 38 packs / 20 multi-language packs, "
          "covering lists exact across all registries")
    return 0


if __name__ == "__main__":
    sys.exit(main())
