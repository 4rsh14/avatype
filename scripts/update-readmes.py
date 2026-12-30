#!/usr/bin/env python3
"""Update every translated README's status note to AvaType 0.5.1.

The 71 preliminary/machine-translated READMEs under docs/<lang>/
carry a translated body that may lag, plus an English status note
at the end that is kept current per release. This script replaces
that note (whatever version it currently names) with the 0.5.1
note below, in every docs/<lang>/README.md except en/ (index page)
and fa/ (fully maintained). Idempotent: running it again replaces
the 0.5.1 note with itself.

The root README.md (English) and docs/fa/README.md (Persian) are
maintained by hand and are not touched here.

Usage: python3 scripts/update-readmes.py [--check]
  --check  exit non-zero if any README lacks the current note.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NOTE_RE = re.compile(
    r"\n---\n\n> \*\*AvaType [0-9]+\.[0-9]+\.[0-9]+ status note.*\Z",
    re.DOTALL,
)

NOTE = """
---

> **AvaType 0.5.1 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.0 is the current published release**
> (2026-12-30, GPL-3.0-or-later) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.5.1 is in
> development** (not yet published): it relicenses AvaType to
> Apache-2.0 after upstream TinyASR relicensed its code and model
> weights, makes Android debug builds a separate testing app
> (`app.avatype.debug`) so they never block signed updates, and
> redesigns the Android keyboard and project page with a premium
> Material-3-aligned design system. 0.5.0 features: multilingual
> model packs registered once for all their languages (73 language
> codes across 38 packs, 36.6-46.3 MB per pack), mixed
> Persian/English code-switching preserved in one sentence,
> intent-aware local formatting (no cloud LLM), a full Android
> keyboard (English QWERTY + Persian layout, clipboard, emoji,
> suggestions) with voice dictation still primary, long/streaming
> recording without the old fixed 120-second cap, and
> `avatype-agent`, a standalone no-GUI binary exposing AvaType
> over MCP (stdio) and a CLI for AI agents. Desktop installs get
> three paths on the download page: a copyable AI-agent install
> prompt, a verified one-line installer, and direct release
> downloads with SHA-256 checksums. Honest limits: recognition
> quality is not claimed equal for all 73 languages (measured
> evidence covers Persian/English synthetic speech); iOS keyboard
> extensions cannot access the microphone (Apple restriction) and
> iOS ships as a labelled simulator build only; Android's signed
> APK is self-signed and hosted on the project page; macOS is
> ad-hoc signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
"""


def targets():
    for readme in sorted((ROOT / "docs").glob("*/README.md")):
        if readme.parent.name in ("en", "fa", "assets", "agent-integration"):
            continue
        yield readme


def main(argv):
    check = "--check" in argv
    changed, missing = [], []
    for readme in targets():
        text = readme.read_text(encoding="utf-8")
        if NOTE.strip() in text:
            continue
        if not NOTE_RE.search(text):
            missing.append(str(readme.relative_to(ROOT)))
            continue
        if not check:
            readme.write_text(
                NOTE_RE.sub("\n" + NOTE, text), encoding="utf-8"
            )
        changed.append(str(readme.relative_to(ROOT)))
    print(f"readmes with current 0.5.1 note: "
          f"{len(list(targets())) - len(changed) - len(missing)}"
          f"/{len(list(targets()))}")
    if changed:
        print(("would update: " if check else "updated: ")
              + ", ".join(changed))
    if missing:
        print("ERROR: no status note found in: " + ", ".join(missing))
        return 1
    return 1 if (check and changed) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
