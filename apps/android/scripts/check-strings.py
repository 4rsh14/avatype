#!/usr/bin/env python3
"""Missing-translation check for AvaType Android strings.

Verifies that values/ (English), values-fa/ and values-ar/ define
exactly the same string and plurals keys, that no value is empty,
and that format specifiers (%1$s, %2$d, …) match the English
source for every key/plural item. Exits non-zero on any drift.

Usage: python3 apps/android/scripts/check-strings.py
"""
import pathlib
import re
import sys
import xml.etree.ElementTree as ET

RES = pathlib.Path(__file__).resolve().parent.parent / "app/src/main/res"
LOCALES = {"en": "values", "fa": "values-fa", "ar": "values-ar"}
SPEC = re.compile(r"%\d+\$[a-zA-Z]")


def load(folder: str):
    path = RES / folder / "strings.xml"
    root = ET.parse(path).getroot()
    strings, plurals = {}, {}
    for el in root:
        if el.tag == "string":
            strings[el.get("name")] = el.text or ""
        elif el.tag == "plurals":
            plurals[el.get("name")] = {
                item.get("quantity"): item.text or "" for item in el
            }
    return strings, plurals


def main() -> int:
    data = {loc: load(folder) for loc, folder in LOCALES.items()}
    base_strings, base_plurals = data["en"]
    errors = []
    for loc, (strings, plurals) in data.items():
        for key in sorted(set(base_strings) - set(strings)):
            errors.append(f"{loc}: missing string {key}")
        for key in sorted(set(strings) - set(base_strings)):
            errors.append(f"{loc}: extra string {key} (not in en)")
        for key in sorted(set(base_plurals) - set(plurals)):
            errors.append(f"{loc}: missing plurals {key}")
        for key in sorted(set(plurals) - set(base_plurals)):
            errors.append(f"{loc}: extra plurals {key} (not in en)")
        for key, value in strings.items():
            if not value.strip():
                errors.append(f"{loc}: empty string {key}")
            if key in base_strings and SPEC.findall(value) != SPEC.findall(
                base_strings[key]
            ):
                errors.append(
                    f"{loc}: format specifiers differ for {key}: "
                    f"{SPEC.findall(value)} vs en {SPEC.findall(base_strings[key])}"
                )
        for key, items in plurals.items():
            if "other" not in items:
                errors.append(f"{loc}: plurals {key} lacks quantity=other")
            for qty, value in items.items():
                if not value.strip():
                    errors.append(f"{loc}: empty plurals {key}/{qty}")
                # A plural item may omit a specifier English uses
                # (e.g. Arabic zero/one/two spell the number out),
                # but must never invent one English does not have.
                if key in base_plurals:
                    allowed = set()
                    for en_value in base_plurals[key].values():
                        allowed.update(SPEC.findall(en_value))
                    invented = set(SPEC.findall(value)) - allowed
                    if invented:
                        errors.append(
                            f"{loc}: plurals {key}/{qty} invents "
                            f"specifiers {sorted(invented)}"
                        )
    if errors:
        print("check-strings: FAIL")
        for error in errors:
            print(" ", error)
        return 1
    print(
        f"check-strings: OK ({len(base_strings)} strings, "
        f"{len(base_plurals)} plurals x {len(LOCALES)} locales)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
