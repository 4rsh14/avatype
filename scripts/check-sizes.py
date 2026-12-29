#!/usr/bin/env python3
"""Report AvaType artifact sizes against the size budget.

AvaType is meant to stay very small and light: models are separate
on-demand downloads, FFmpeg is a system dependency, MCP is a separate
optional binary, and the 73-language docs are repo-only (not shipped
in binaries). This script measures what actually ships.

Usage:
    python3 scripts/check-sizes.py [--release-dir target/release]

Budgets (Linux x86_64 release, stripped) fail only on egregious
regression (>25% over budget); everything is always reported.
Missing artifacts are reported as missing, not silently skipped.
"""
import argparse
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# name -> (relative path candidates, budget bytes or None)
ARTIFACTS = {
    "CLI (avatype)": (["target/release/avatype", "target/release/avatype.exe"], 8 * 1024 * 1024),
    "Agent (avatype-agent, optional)": (
        ["target/release/avatype-agent", "target/release/avatype-agent.exe"],
        12 * 1024 * 1024,
    ),
    "MCP alias (avatype-mcp, deprecated)": (
        ["target/release/avatype-mcp", "target/release/avatype-mcp.exe"],
        12 * 1024 * 1024,
    ),
    "Desktop frontend dist": (["apps/desktop/dist"], 512 * 1024),
    "Desktop binary (avatype-desktop)": (
        [
            "apps/desktop/src-tauri/target/release/avatype-desktop",
            "apps/desktop/src-tauri/target/release/avatype-desktop.exe",
        ],
        32 * 1024 * 1024,
    ),
}


def size_of(path: pathlib.Path) -> int:
    if path.is_dir():
        return sum(p.stat().st_size for p in path.rglob("*") if p.is_file())
    return path.stat().st_size


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--strict", action="store_true",
                        help="fail if a budgeted artifact is missing")
    args = parser.parse_args()
    failures = []
    print(f"{'artifact':42} {'size':>12} {'budget':>12}  status")
    for name, (candidates, budget) in ARTIFACTS.items():
        found = next((ROOT / c for c in candidates if (ROOT / c).exists()), None)
        if found is None:
            print(f"{name:42} {'missing':>12} {budget:>12}  not built")
            if args.strict:
                failures.append(f"{name}: missing")
            continue
        size = size_of(found)
        status = "ok"
        if size > budget * 1.25:
            status = "OVER BUDGET (>25%)"
            failures.append(f"{name}: {size} > budget {budget} by >25%")
        elif size > budget:
            status = "over budget (within 25% grace)"
        print(f"{name:42} {size:>12} {budget:>12}  {status}")
    # Repo-only weight, for honesty: docs are not shipped in binaries.
    docs = size_of(ROOT / "docs") if (ROOT / "docs").exists() else 0
    print(f"\nrepo docs (73 languages, NOT shipped in binaries): {docs} bytes")
    print("models: separate on-demand downloads (36-46 MB per pack), never in repo/installer")
    print("ffmpeg: system dependency, not bundled")
    if failures:
        print("\nsize check FAILED:", file=sys.stderr)
        for f in failures:
            print(f"  - {f}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
