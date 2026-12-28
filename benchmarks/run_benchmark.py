#!/usr/bin/env python3
"""Reproducible WER/CER/RTF benchmark harness for the AvaType CLI.

Stdlib only. Takes a JSON manifest of utterances, runs
`avatype transcribe <wav> <language> [pack]` for each, and reports
word/character error rates, real-time factor and wall time as JSON
plus a Markdown table.

Manifest format (a list, or {"entries": [...]}):

    [
      {"id": "fa-001", "audio": "samples/fa-001.wav",
       "reference": "سلام دنیا", "language": "fa"},
      {"audio": "samples/en-001.wav", "reference": "hello world",
       "language": "en", "pack": "en"}
    ]

`audio` is resolved relative to the manifest file. `id` defaults to
the audio basename, `language` defaults to "auto", `pack` is optional
(passed through to the CLI). The model pack must already be installed
(`avatype download-model <pack>`); this harness never downloads
models or datasets.

Usage:
    python3 benchmarks/run_benchmark.py MANIFEST.json \
        [--bin target/release/avatype] [--runs 3] \
        [--out-json results.json] [--out-md results.md] [--keep-zwnj]
    python3 benchmarks/run_benchmark.py --self-test

With --runs N>1 each utterance is transcribed N times; the transcript
of the first run is scored and wall time is the median (process start
+ model load included, matching benchmarks/run.sh conditions).

Normalization (applied to BOTH reference and hypothesis, documented
so numbers are comparable across runs):
  * Unicode NFC, lowercase
  * Arabic-script letter unification: ي->ی, ك->ک, ة->ه, ى->ی
    (Arabic vs Persian keyboard variants of the same letters)
  * Arabic diacritics (harakat, U+064B-U+0652, U+0670) and tatweel
    (U+0640) removed
  * ZWNJ (U+200C) removed by default -- Persian compounds are written
    with/without it inconsistently; pass --keep-zwnj to score it
  * punctuation (Unicode category P*) replaced by space
  * whitespace collapsed
WER = Levenshtein word edits / reference words.
CER = Levenshtein character edits / reference characters, spaces
excluded. Aggregates are micro-averaged (total edits / total
reference units), overall and per language. An empty reference is an
error entry, never a silent 0.
"""
import argparse
import json
import pathlib
import statistics
import subprocess
import sys
import time
import unicodedata
import wave

ROOT = pathlib.Path(__file__).resolve().parent.parent

_LETTER_MAP = {"ي": "ی", "ك": "ک", "ة": "ه", "ى": "ی"}
_STRIP = {chr(c) for c in range(0x064B, 0x0653)} | {"ٰ", "ـ"}


def normalize(text, keep_zwnj=False):
    text = unicodedata.normalize("NFC", text).lower()
    out = []
    for ch in text:
        if ch in _STRIP:
            continue
        if ch == "‌" and not keep_zwnj:  # ZWNJ
            continue
        ch = _LETTER_MAP.get(ch, ch)
        if unicodedata.category(ch).startswith("P"):
            ch = " "
        out.append(ch)
    return " ".join("".join(out).split())


def levenshtein(ref, hyp):
    """Edit distance between two sequences (words or characters)."""
    if len(ref) < len(hyp):
        ref, hyp = hyp, ref
    previous = list(range(len(hyp) + 1))
    for i, r in enumerate(ref, 1):
        current = [i]
        for j, h in enumerate(hyp, 1):
            current.append(min(previous[j] + 1,          # deletion
                               current[j - 1] + 1,       # insertion
                               previous[j - 1] + (r != h)))  # sub/match
        previous = current
    return previous[-1]


def score(reference, hypothesis, keep_zwnj=False):
    ref_n = normalize(reference, keep_zwnj)
    hyp_n = normalize(hypothesis, keep_zwnj)
    ref_words, hyp_words = ref_n.split(), hyp_n.split()
    if not ref_words:
        raise ValueError("empty reference after normalization")
    word_edits = levenshtein(ref_words, hyp_words)
    ref_chars, hyp_chars = ref_n.replace(" ", ""), hyp_n.replace(" ", "")
    char_edits = levenshtein(ref_chars, hyp_chars)
    return {
        "reference_normalized": ref_n,
        "hypothesis_normalized": hyp_n,
        "word_edits": word_edits, "ref_words": len(ref_words),
        "wer": word_edits / len(ref_words),
        "char_edits": char_edits, "ref_chars": len(ref_chars),
        "cer": char_edits / len(ref_chars) if ref_chars else 0.0,
    }


def wav_duration_seconds(path):
    try:
        with wave.open(str(path), "rb") as fh:
            rate = fh.getframerate()
            return fh.getnframes() / rate if rate else None
    except (wave.Error, EOFError, OSError):
        return None


def run_entry(entry, manifest_dir, binary, runs, keep_zwnj):
    audio = (manifest_dir / entry["audio"]).resolve()
    language = entry.get("language", "auto")
    result = {
        "id": entry.get("id", pathlib.Path(entry["audio"]).name),
        "audio": entry["audio"], "language": language,
        "reference": entry["reference"],
    }
    if not audio.is_file():
        result["error"] = f"audio file not found: {audio}"
        return result
    cmd = [str(binary), "transcribe", str(audio), language]
    if entry.get("pack"):
        cmd.append(entry["pack"])
    walls, hypothesis = [], None
    for _ in range(runs):
        start = time.perf_counter()
        proc = subprocess.run(cmd, capture_output=True, text=True)
        walls.append(time.perf_counter() - start)
        if proc.returncode != 0:
            result["error"] = (f"CLI exited {proc.returncode}: "
                               f"{proc.stderr.strip()[-500:]}")
            return result
        if hypothesis is None:
            hypothesis = proc.stdout.strip()
    duration = wav_duration_seconds(audio)
    wall = statistics.median(walls)
    result.update({
        "hypothesis": hypothesis,
        "wall_seconds_median": round(wall, 4),
        "wall_seconds_runs": [round(w, 4) for w in walls],
        "audio_seconds": round(duration, 4) if duration else None,
        "rtf": round(wall / duration, 4) if duration else None,
    })
    try:
        result.update(score(entry["reference"], hypothesis, keep_zwnj))
    except ValueError as exc:
        result["error"] = str(exc)
    return result


def aggregate(results):
    def micro(rows):
        ref_w = sum(r["ref_words"] for r in rows)
        ref_c = sum(r["ref_chars"] for r in rows)
        rtfs = [r["rtf"] for r in rows if r.get("rtf") is not None]
        return {
            "utterances": len(rows),
            "wer": (sum(r["word_edits"] for r in rows) / ref_w) if ref_w else None,
            "cer": (sum(r["char_edits"] for r in rows) / ref_c) if ref_c else None,
            "mean_rtf": round(statistics.mean(rtfs), 4) if rtfs else None,
        }
    ok = [r for r in results if "wer" in r]
    by_lang = {}
    for lang in sorted({r["language"] for r in ok}):
        by_lang[lang] = micro([r for r in ok if r["language"] == lang])
    return {"overall": micro(ok), "by_language": by_lang,
            "errors": sum(1 for r in results if "error" in r)}


def markdown(results, agg):
    def fmt(value, digits=3):
        return "n/a" if value is None else f"{value:.{digits}f}"
    lines = [
        "| id | lang | WER | CER | RTF | wall (s) | audio (s) |",
        "|---|---|---|---|---|---|---|",
    ]
    for r in results:
        if "error" in r:
            lines.append(f"| {r['id']} | {r['language']} | ERROR: "
                         f"{r['error']} | | | | |")
        else:
            lines.append(
                f"| {r['id']} | {r['language']} | {fmt(r['wer'])} | "
                f"{fmt(r['cer'])} | {fmt(r['rtf'])} | "
                f"{fmt(r['wall_seconds_median'], 2)} | "
                f"{fmt(r['audio_seconds'], 2)} |")
    lines += ["", "| scope | utterances | WER (micro) | CER (micro) | mean RTF |",
              "|---|---|---|---|---|"]
    for scope, a in [("overall", agg["overall"])] + sorted(agg["by_language"].items()):
        lines.append(f"| {scope} | {a['utterances']} | {fmt(a['wer'])} | "
                     f"{fmt(a['cer'])} | {fmt(a['mean_rtf'])} |")
    return "\n".join(lines) + "\n"


def self_test():
    cases = [
        # (reference, hypothesis, expected_wer, expected_cer or None)
        ("hello world", "hello world", 0.0, 0.0),
        ("hello world", "hello", 0.5, None),
        ("hello world", "hello brave world", 0.5, None),
        ("hello world", "hallo world", 0.5, 0.1),
        ("Hello, World!", "hello world", 0.0, 0.0),      # case+punct
        ("سلام دنیا", "سلام دنيا", 0.0, 0.0),             # ي -> ی
        ("کتاب", "كتاب", 0.0, 0.0),                       # ك -> ک
        ("می‌روم", "میروم", 0.0, 0.0),                    # ZWNJ dropped
        ("a b c d", "a x c", 0.5, None),                  # sub + del
        ("one", "", 1.0, 1.0),                            # empty hyp
    ]
    failures = 0
    for ref, hyp, want_wer, want_cer in cases:
        got = score(ref, hyp)
        ok = abs(got["wer"] - want_wer) < 1e-9 and (
            want_cer is None or abs(got["cer"] - want_cer) < 1e-9)
        print(f"{'ok  ' if ok else 'FAIL'} ref={ref!r} hyp={hyp!r} "
              f"wer={got['wer']:.3f} (want {want_wer}) "
              f"cer={got['cer']:.3f}" +
              ("" if want_cer is None else f" (want {want_cer})"))
        failures += not ok
    # ZWNJ kept on request: می‌روم vs میروم must differ.
    kept = score("می‌روم", "میروم", keep_zwnj=True)
    ok = kept["cer"] > 0
    print(f"{'ok  ' if ok else 'FAIL'} keep-zwnj cer={kept['cer']:.3f} (want > 0)")
    failures += not ok
    try:
        score("!!!", "hello")
        print("FAIL empty reference did not raise")
        failures += 1
    except ValueError:
        print("ok   empty reference raises")
    print(f"self-test: {'FAILED' if failures else 'all passed'} "
          f"({len(cases) + 2} checks)")
    return 1 if failures else 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("manifest", nargs="?", help="manifest JSON path")
    parser.add_argument("--bin", default=str(ROOT / "target/release/avatype"),
                        help="avatype CLI binary")
    parser.add_argument("--runs", type=int, default=1)
    parser.add_argument("--out-json", default=None)
    parser.add_argument("--out-md", default=None)
    parser.add_argument("--keep-zwnj", action="store_true")
    parser.add_argument("--self-test", action="store_true",
                        help="run WER/CER unit checks (no model/audio needed)")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if not args.manifest:
        parser.error("manifest is required (or use --self-test)")
    manifest_path = pathlib.Path(args.manifest).resolve()
    data = json.loads(manifest_path.read_text(encoding="utf-8"))
    entries = data["entries"] if isinstance(data, dict) else data
    if not entries:
        print("error: manifest has no entries", file=sys.stderr)
        return 2
    binary = pathlib.Path(args.bin)
    if not binary.is_file():
        print(f"error: CLI binary not found: {binary} "
              f"(build: cargo build --release -p avatype-cli)",
              file=sys.stderr)
        return 2
    results = [run_entry(e, manifest_path.parent, binary,
                         max(1, args.runs), args.keep_zwnj) for e in entries]
    agg = aggregate(results)
    report = {"manifest": str(manifest_path), "binary": str(binary),
              "runs_per_utterance": max(1, args.runs),
              "keep_zwnj": args.keep_zwnj,
              "results": results, "aggregate": agg}
    table = markdown(results, agg)
    print(table)
    if args.out_json:
        pathlib.Path(args.out_json).write_text(
            json.dumps(report, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8")
        print(f"wrote {args.out_json}", file=sys.stderr)
    if args.out_md:
        pathlib.Path(args.out_md).write_text(table, encoding="utf-8")
        print(f"wrote {args.out_md}", file=sys.stderr)
    return 1 if agg["errors"] else 0


if __name__ == "__main__":
    sys.exit(main())
