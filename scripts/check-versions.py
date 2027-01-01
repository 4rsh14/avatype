#!/usr/bin/env python3
"""Verify every AvaType version field agrees.

Usage:
    python3 scripts/check-versions.py            # against workspace version
    python3 scripts/check-versions.py 0.2.0      # against a version
    python3 scripts/check-versions.py v0.2.0     # against a release tag

Exits non-zero and prints every mismatch if anything disagrees.

Explicit exclusions: crates/tinyasr (vendored upstream TinyASR,
0.1.0) and crates/tinytranslate (vendored upstream TinyTranslate,
0.2.0); their crate versions are upstream's, not AvaType's, and
must NOT be bumped with AvaType releases. Reported for visibility.
Third-party dependency versions are likewise not checked.
"""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SEMVER = re.compile(r"^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$")

errors = []
notes = []


def read(rel):
    p = ROOT / rel
    if not p.exists():
        errors.append(f"{rel}: file missing")
        return ""
    return p.read_text(encoding="utf-8")


def check(label, found, expected):
    if found is None:
        errors.append(f"{label}: version field not found (expected {expected})")
    elif found != expected:
        errors.append(f"{label}: found {found!r}, expected {expected!r}")
    else:
        notes.append(f"ok  {label}: {found}")


def toml_package_version(text):
    """Version in the first [package]/[workspace.package] table."""
    section = None
    for line in text.splitlines():
        line = line.strip()
        if line.startswith("["):
            section = line.strip("[]")
        elif section in ("package", "workspace.package"):
            m = re.match(r'version\s*=\s*"([^"]+)"', line)
            if m:
                return m.group(1)
            if re.match(r"version\.workspace\s*=\s*true", line):
                return "workspace"
    return None


def main(argv):
    expected = None
    if len(argv) > 2:
        print(__doc__)
        return 2
    if len(argv) == 2:
        expected = argv[1].lstrip("v")
        if not SEMVER.match(expected):
            print(f"error: {argv[1]!r} is not a semver version or v-tag")
            return 2

    workspace_version = toml_package_version(read("Cargo.toml"))
    if expected is None:
        expected = workspace_version
        if expected is None or not SEMVER.match(expected or ""):
            print("error: could not read workspace version from Cargo.toml")
            return 1
    check("Cargo.toml [workspace.package] version", workspace_version, expected)

    # Workspace member crates must inherit the workspace version.
    for crate in ("avatype-core", "avatype-cli", "avatype-ffi", "avatype-media", "avatype-agent", "avatype-update"):
        rel = f"crates/{crate}/Cargo.toml"
        found = toml_package_version(read(rel))
        if found == "workspace":
            notes.append(f"ok  {rel}: version.workspace = true")
        else:
            check(f"{rel} version (must inherit workspace)", found, expected)

    # Vendored upstream: excluded on purpose, see module docstring.
    for vendored in ("tinyasr", "tinytranslate"):
        version = toml_package_version(read(f"crates/{vendored}/Cargo.toml"))
        notes.append(
            f"skip crates/{vendored}/Cargo.toml: vendored upstream "
            f"version {version!r} (not AvaType's; do not bump)"
        )

    # Desktop (Tauri) fields.
    try:
        tauri = json.loads(read("apps/desktop/src-tauri/tauri.conf.json"))
        check("apps/desktop/src-tauri/tauri.conf.json version",
              tauri.get("version"), expected)
    except json.JSONDecodeError as e:
        errors.append(f"tauri.conf.json: invalid JSON: {e}")
    check("apps/desktop/src-tauri/Cargo.toml version",
          toml_package_version(read("apps/desktop/src-tauri/Cargo.toml")), expected)
    try:
        pkg = json.loads(read("apps/desktop/package.json"))
        check("apps/desktop/package.json version", pkg.get("version"), expected)
        lock = json.loads(read("apps/desktop/package-lock.json"))
        check("apps/desktop/package-lock.json version", lock.get("version"), expected)
        root_pkg = lock.get("packages", {}).get("", {})
        check('apps/desktop/package-lock.json packages[""] version',
              root_pkg.get("version"), expected)
    except json.JSONDecodeError as e:
        errors.append(f"desktop package JSON invalid: {e}")

    # Android.
    gradle = read("apps/android/app/build.gradle.kts")
    m = re.search(r'versionName\s*=\s*"([^"]+)"', gradle)
    check("apps/android/app/build.gradle.kts versionName",
          m.group(1) if m else None, expected)
    m = re.search(r"versionCode\s*=\s*(\d+)", gradle)
    if not m or int(m.group(1)) < 1:
        errors.append("apps/android/app/build.gradle.kts versionCode: "
                      "missing or < 1 (must increase every release)")
    else:
        notes.append(f"ok  apps/android versionCode: {m.group(1)} "
                     "(must increase every release; not derivable from semver)")

    # iOS (XcodeGen spec; both targets must carry the same values).
    project = read("apps/ios/project.yml")
    marketing = re.findall(r"MARKETING_VERSION:\s*\"?([^\"\s]+)\"?", project)
    if not marketing:
        errors.append("apps/ios/project.yml: MARKETING_VERSION not found")
    for value in marketing:
        check("apps/ios/project.yml MARKETING_VERSION", value, expected)
    builds = re.findall(r"CURRENT_PROJECT_VERSION:\s*\"?(\d+)\"?", project)
    if not builds or any(int(b) < 1 for b in builds):
        errors.append("apps/ios/project.yml: CURRENT_PROJECT_VERSION missing "
                      "or < 1 (must increase every release)")
    elif len(set(builds)) != 1:
        errors.append(f"apps/ios/project.yml: CURRENT_PROJECT_VERSION "
                      f"disagrees across targets: {builds}")
    else:
        notes.append(f"ok  apps/ios CURRENT_PROJECT_VERSION: {builds[0]} "
                     f"({len(builds)} target(s); must increase every release)")

    # Cargo.lock entries for our own crates (vendored excluded, see
    # above). Required per lockfile: a missing entry is an error, not
    # a silent skip (a renamed crate would otherwise drop coverage).
    required_lock_packages = {
        "Cargo.lock": ("avatype-core", "avatype-cli", "avatype-ffi", "avatype-media", "avatype-agent", "avatype-update"),
        "apps/desktop/src-tauri/Cargo.lock": ("avatype-core", "avatype-media",
                                              "avatype-update", "avatype-desktop"),
    }
    for rel, names in required_lock_packages.items():
        text = read(rel)
        for name in names:
            m = re.search(
                r'\[\[package\]\]\s*\nname = "' + name + r'"\s*\nversion = "([^"]+)"',
                text)
            check(f"{rel} package {name}",
                  m.group(1) if m else None, expected)

    # iOS Info.plists must keep deferring to the XcodeGen build
    # settings checked above; a hardcoded version there would drift.
    for rel in ("apps/ios/AvaType/Info.plist",
                "apps/ios/AvaTypeKeyboard/Info.plist"):
        plist = read(rel)
        for key, placeholder in (
                ("CFBundleShortVersionString", "$(MARKETING_VERSION)"),
                ("CFBundleVersion", "$(CURRENT_PROJECT_VERSION)")):
            m = re.search(r"<key>" + key + r"</key>\s*<string>([^<]*)</string>",
                          plist)
            if m and m.group(1) == placeholder:
                notes.append(f"ok  {rel} {key}: {placeholder}")
            else:
                errors.append(
                    f"{rel} {key}: expected placeholder {placeholder}, "
                    f"found {m.group(1)!r}" if m else
                    f"{rel} {key}: not found")

    # README states the current version in prose; keep it honest.
    readme = read("README.md")
    m = re.search(r"^Version (\d+\.\d+\.\d+),", readme, re.M)
    check("README.md 'Version X.Y.Z' line",
          m.group(1) if m else None, expected)

    # Changelog must carry a section for the version being verified.
    changelog = read("CHANGELOG.md")
    if re.search(r"^## \[" + re.escape(expected) + r"\]", changelog, re.M):
        notes.append(f"ok  CHANGELOG.md: [{expected}] section present")
    else:
        errors.append(f"CHANGELOG.md: no '## [{expected}]' section")

    for line in notes:
        print(line)
    if errors:
        print(f"\nversion check FAILED for {expected}:", file=sys.stderr)
        for e in errors:
            print(f"  - {e}", file=sys.stderr)
        return 1
    print(f"\nall AvaType version fields agree on {expected}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
