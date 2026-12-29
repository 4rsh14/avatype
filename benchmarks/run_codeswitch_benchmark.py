#!/usr/bin/env python3
"""SYNTHETIC code-switching post-processing benchmark.

Reads hand-invented reference/hypothesis text pairs from
codeswitch_cases.json, runs each hypothesis through AvaType's real
Rust post-processing pipeline (the `codeswitch_postprocess` example
of avatype-core: code-switch preservation + Persian normalization,
casual intent), and reports CER/WER plus language-term preservation
for the raw hypothesis and the processed output.

This measures post-processing only. There is NO audio and NO
acoustic model involved, and no number here says anything about
TinyASR recognition accuracy, mixed-utterance hearing, accents,
speeds or recording conditions. A real acoustic code-switching
benchmark still needs recorded mixed fa/en speech with references;
until then those claims remain unmeasured (see
docs/en/model-management.md, "Code-switching").

Usage:
    python3 benchmarks/run_codeswitch_benchmark.py [--out-json PATH]
    python3 benchmarks/run_codeswitch_benchmark.py --self-test

Stdlib only. Requires cargo (builds the example once).
"""
import argparse
import json
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path.insert(0, str(HERE))
from run_benchmark import score  # noqa: E402  (shared CER/WER + normalization)


def script_of(ch):
    if "\u0600" <= ch <= "\u06ff" or "\u0750" <= ch <= "\u077f":
        return "arabic"
    if ch.isascii() and ch.isalpha():
        return "latin"
    return None


def terms(text, script):
    out, current = [], []
    for ch in text + " ":
        if ch.isalnum() or ch in "_\u200c":
            current.append(ch)
        else:
            if current:
                word = "".join(current)
                if any(script_of(c) == script for c in word):
                    out.append(word)
                current = []
    return out


def preservation(reference, hypothesis):
    """Fraction of reference Latin/Arabic-script terms present in hyp."""
    result = {}
    for script in ("latin", "arabic"):
        ref_terms = terms(reference, script)
        hyp_terms = terms(hypothesis, script)
        if script == "latin":
            hyp_set = {t.lower() for t in hyp_terms}
            kept = sum(1 for t in ref_terms if t.lower() in hyp_set)
        else:
            kept = sum(1 for t in ref_terms if t in hyp_terms)
        result[script] = {"total": len(ref_terms), "preserved": kept}
    total = sum(v["total"] for v in result.values())
    kept = sum(v["preserved"] for v in result.values())
    result["ratio"] = kept / total if total else 1.0
    return result


def postprocess(hypotheses):
    """Run hypotheses through the real Rust pipeline, one per line."""
    proc = subprocess.run(
        ["cargo", "run", "-q", "-p", "avatype-core",
         "--example", "codeswitch_postprocess"],
        input="\n".join(hypotheses) + "\n",
        capture_output=True, text=True, cwd=ROOT,
    )
    if proc.returncode != 0:
        raise SystemExit(
            "cargo example failed (is cargo on PATH?):\n" + proc.stderr[-2000:])
    lines = proc.stdout.splitlines()
    if len(lines) != len(hypotheses):
        raise SystemExit(
            f"pipeline returned {len(lines)} lines for {len(hypotheses)} inputs")
    return lines


def run(cases):
    processed = postprocess([c["hypothesis"] for c in cases])
    rows = []
    for case, out in zip(cases, processed):
        raw = score(case["reference"], case["hypothesis"])
        done = score(case["reference"], out)
        rows.append({
            "id": case["id"],
            "category": case["category"],
            "reference": case["reference"],
            "hypothesis_raw": case["hypothesis"],
            "hypothesis_processed": out,
            "wer_raw": raw["wer"], "cer_raw": raw["cer"],
            "wer_processed": done["wer"], "cer_processed": done["cer"],
            "word_edits_processed": done["word_edits"],
            "ref_words": done["ref_words"],
            "char_edits_processed": done["char_edits"],
            "ref_chars": done["ref_chars"],
            "preservation_raw": preservation(case["reference"], case["hypothesis"]),
            "preservation_processed": preservation(case["reference"], out),
        })
    return rows


def aggregate(rows):
    def micro(subset):
        ref_w = sum(r["ref_words"] for r in subset)
        ref_c = sum(r["ref_chars"] for r in subset)
        pres_total = sum(
            r["preservation_processed"][s]["total"]
            for r in subset for s in ("latin", "arabic"))
        pres_kept = sum(
            r["preservation_processed"][s]["preserved"]
            for r in subset for s in ("latin", "arabic"))
        return {
            "cases": len(subset),
            "wer_processed": (sum(r["word_edits_processed"] for r in subset) / ref_w
                              if ref_w else None),
            "cer_processed": (sum(r["char_edits_processed"] for r in subset) / ref_c
                              if ref_c else None),
            "preservation_processed": pres_kept / pres_total if pres_total else 1.0,
        }
    by_category = {}
    for category in sorted({r["category"] for r in rows}):
        by_category[category] = micro([r for r in rows if r["category"] == category])
    return {"overall": micro(rows), "by_category": by_category}


def self_test():
    failures = 0

    def check(name, condition):
        nonlocal failures
        print(f"{'ok  ' if condition else 'FAIL'} {name}")
        failures += 0 if condition else 1

    check("preservation full", preservation("امروز API را", "امروز API را")["ratio"] == 1.0)
    check("preservation dropped latin",
          preservation("امروز API را", "امروز را")["latin"]["preserved"] == 0)
    check("preservation latin case-insensitive",
          preservation("API GitHub", "api github")["ratio"] == 1.0)
    check("terms split scripts",
          terms("سلام API دنیا", "latin") == ["API"]
          and terms("سلام API دنیا", "arabic") == ["سلام", "دنیا"])
    data = json.loads((HERE / "codeswitch_cases.json").read_text(encoding="utf-8"))
    check("cases labelled synthetic", data["kind"] == "synthetic")
    check("categories covered",
          {"fa", "en", "fa-en", "ar-en", "technical"}
          <= {c["category"] for c in data["cases"]})
    print(f"self-test: {'FAILED' if failures else 'all passed'}")
    return 1 if failures else 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cases", default=str(HERE / "codeswitch_cases.json"))
    parser.add_argument("--out-json", default=None)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()

    data = json.loads(pathlib.Path(args.cases).read_text(encoding="utf-8"))
    assert data["kind"] == "synthetic", "refusing unlabelled benchmark cases"
    rows = run(data["cases"])
    agg = aggregate(rows)

    print("SYNTHETIC post-processing benchmark — no audio, no acoustic "
          "model, no TinyASR accuracy claim.")
    print(f"{'id':10} {'cat':10} {'WER raw->proc':>16} {'CER raw->proc':>16} "
          f"{'preservation':>12}")
    for r in rows:
        print(f"{r['id']:10} {r['category']:10} "
              f"{r['wer_raw']:.3f} -> {r['wer_processed']:.3f}   "
              f"{r['cer_raw']:.3f} -> {r['cer_processed']:.3f}   "
              f"{r['preservation_processed']['ratio']:.3f}")
    print()
    for scope, values in [("overall", agg["overall"])] + sorted(agg["by_category"].items()):
        print(f"{scope:10} cases={values['cases']} "
              f"WER={values['wer_processed']:.3f} CER={values['cer_processed']:.3f} "
              f"preservation={values['preservation_processed']:.3f}")
    if args.out_json:
        report = {
            "kind": "synthetic",
            "warning": data["warning"],
            "pipeline": "avatype-core format_text(casual): code-switch "
                        "preservation + Persian normalization",
            "results": rows,
            "aggregate": agg,
        }
        pathlib.Path(args.out_json).write_text(
            json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print(f"wrote {args.out_json}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
