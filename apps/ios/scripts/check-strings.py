#!/usr/bin/env python3
"""Missing-translation check for AvaType iOS strings.

Verifies the en/fa/ar tables in Shared/InterfaceLanguage.swift
define exactly the same keys, with no empty values and matching
%N$s/%N$d format specifiers. Exits non-zero on any drift.

Usage: python3 apps/ios/scripts/check-strings.py
"""
import pathlib
import re
import sys

SOURCE = (
    pathlib.Path(__file__).resolve().parent.parent
    / "Shared/InterfaceLanguage.swift"
)
TABLE = re.compile(
    r"static let (en|fa|ar): \[String: String\] = \[(.*?)\n    \]",
    re.S,
)
ENTRY = re.compile(r'"([a-z0-9_]+)": "((?:[^"\\]|\\.)*)"')
SPEC = re.compile(r"%\d+\$[a-zA-Z]")


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    tables = {}
    for lang, body in TABLE.findall(text):
        tables[lang] = dict(ENTRY.findall(body))
    errors = []
    if set(tables) != {"en", "fa", "ar"}:
        errors.append(f"expected en/fa/ar tables, found {sorted(tables)}")
        tables.setdefault("en", {})
    base = tables.get("en", {})
    for lang, table in tables.items():
        for key in sorted(set(base) - set(table)):
            errors.append(f"{lang}: missing {key}")
        for key in sorted(set(table) - set(base)):
            errors.append(f"{lang}: extra {key} (not in en)")
        for key, value in table.items():
            if not value.strip():
                errors.append(f"{lang}: empty {key}")
            if key in base and SPEC.findall(value) != SPEC.findall(base[key]):
                errors.append(f"{lang}: format specifiers differ for {key}")
    if errors:
        print("check-strings: FAIL")
        for error in errors:
            print(" ", error)
        return 1
    print(f"check-strings: OK ({len(base)} keys x 3 locales)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
