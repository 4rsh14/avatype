#!/usr/bin/env python3
"""Dictation benchmark helpers that need no physical device.

What this measures (and only this — nothing here invents device
numbers; see docs/en/voice-typing-audit.md for the full plan):

1. ``--manifest``: real pack download sizes from
   ``models/manifest.json`` (required vs optional files), for the
   Persian-model bundling tradeoff.
2. ``--partials FILE``: editor-sync cost of a recorded hypothesis
   stream. Input is JSONL, one ``{"t_ms": <int>, "text": "..."}``
   per line (``t_ms`` optional), as a shell would log each partial
   it applied. Reports update count/frequency, time-to-first-
   partial (when timestamps exist), and characters rewritten under
   two strategies: today's full ``setComposingText`` replacement
   vs a common-prefix/suffix minimal-range update. This is the
   measurable proxy for stage-B prefix-diff work; it says nothing
   about a specific editor's rendering cost.
3. ``--cli PATH --wav FILE [--lang fa] [--runs N]``: wall time and
   peak child RSS of ``avatype transcribe`` (process start + model
   load + batch decode) on this machine, plus RTF from the WAV
   header. Batch only: the CLI has no streaming mode, so
   time-to-first-partial and final-pass latency on Android still
   need an instrumented device run (plan in the audit doc).

Stdlib only. ``--self-test`` checks the diff/statistics math.
"""

import argparse
import json
import os
import statistics
import subprocess
import sys
import time
import wave


def common_prefix(a: str, b: str) -> int:
    n = min(len(a), len(b))
    i = 0
    while i < n and a[i] == b[i]:
        i += 1
    return i


def common_suffix(a: str, b: str, limit: int) -> int:
    n = min(len(a), len(b)) - limit
    i = 0
    while i < n and a[len(a) - 1 - i] == b[len(b) - 1 - i]:
        i += 1
    return i


def minimal_range_chars(old: str, new: str) -> int:
    """Chars an editor must delete+insert to turn old into new when
    only the differing middle range is touched."""
    p = common_prefix(old, new)
    s = common_suffix(old, new, p)
    return (len(old) - p - s) + (len(new) - p - s)


def analyze_partials(rows):
    texts = [r["text"] for r in rows]
    times = [r["t_ms"] for r in rows if r.get("t_ms") is not None]
    full = sum(len(t) for t in texts)
    minimal = 0
    prev = ""
    revisions = 0
    for t in texts:
        minimal += minimal_range_chars(prev, t)
        if prev and not t.startswith(prev):
            revisions += 1
        prev = t
    out = {
        "updates": len(texts),
        "final_chars": len(texts[-1]) if texts else 0,
        "revisions_not_pure_appends": revisions,
        "chars_sent_full_replace": full,
        "chars_touched_minimal_range": minimal,
        "rewrite_ratio_minimal_over_full": (minimal / full) if full else None,
    }
    if len(times) == len(rows) and times:
        out["time_to_first_partial_ms"] = times[0]
        out["stream_span_ms"] = times[-1] - times[0]
        if len(times) > 1:
            gaps = [b - a for a, b in zip(times, times[1:])]
            out["update_interval_ms"] = {
                "median": statistics.median(gaps),
                "min": min(gaps),
                "max": max(gaps),
            }
            span_s = (times[-1] - times[0]) / 1000.0
            out["updates_per_second"] = (
                (len(times) - 1) / span_s if span_s > 0 else None
            )
    return out


def manifest_sizes(path):
    with open(path, encoding="utf-8") as fh:
        manifest = json.load(fh)
    packs = {}
    for pack in manifest["packs"]:
        required = sum(f["bytes"] for f in pack["files"] if not f.get("optional"))
        optional = sum(f["bytes"] for f in pack["files"] if f.get("optional"))
        packs[pack["id"]] = {
            "languages": pack["languages"],
            "required_bytes": required,
            "optional_bytes": optional,
            "required_mib": round(required / 1048576, 2),
            "files": [
                {"path": f["path"], "bytes": f["bytes"],
                 "optional": bool(f.get("optional"))}
                for f in pack["files"]
            ],
        }
    return packs


def wav_seconds(path):
    with wave.open(path, "rb") as w:
        return w.getnframes() / w.getframerate()


def run_cli(cli, wav, lang, runs):
    audio_s = wav_seconds(wav)
    walls, rss_kib, transcript = [], [], ""
    for _ in range(runs):
        start = time.perf_counter()
        proc = subprocess.run(
            [cli, "transcribe", wav, lang],
            capture_output=True, text=True,
        )
        walls.append(time.perf_counter() - start)
        if proc.returncode != 0:
            raise SystemExit(
                f"avatype transcribe failed ({proc.returncode}): "
                f"{proc.stderr.strip()}"
            )
        transcript = proc.stdout.strip()
        try:
            import resource
            rss_kib.append(
                resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
            )
        except (ImportError, OSError):
            pass
    median = statistics.median(walls)
    return {
        "note": "batch CLI: process start + model load + decode; "
                "not streaming latency, not a phone",
        "audio_seconds": round(audio_s, 3),
        "runs": runs,
        "wall_seconds_median": round(median, 3),
        "wall_seconds_all": [round(w, 3) for w in walls],
        "rtf_median": round(median / audio_s, 4) if audio_s else None,
        "peak_child_rss_kib_max": max(rss_kib) if rss_kib else None,
        "transcript_chars": len(transcript),
    }


def self_test():
    assert common_prefix("سلام دنیا", "سلام جهان") == 5
    assert minimal_range_chars("", "سلام") == 4
    assert minimal_range_chars("سلام", "سلام دنیا") == 5
    assert minimal_range_chars("abc", "axc") == 2
    assert minimal_range_chars("same", "same") == 0
    rows = [
        {"t_ms": 400, "text": "سلام"},
        {"t_ms": 700, "text": "سلام دنیا"},
        {"t_ms": 1000, "text": "سلام جهان"},
    ]
    stats = analyze_partials(rows)
    assert stats["updates"] == 3
    assert stats["time_to_first_partial_ms"] == 400
    assert stats["revisions_not_pure_appends"] == 1
    assert stats["chars_touched_minimal_range"] < stats["chars_sent_full_replace"]
    print("self-test ok")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--manifest", metavar="PATH",
                    help="models/manifest.json to size packs from")
    ap.add_argument("--pack", action="append", default=[],
                    help="limit --manifest output to this pack id (repeatable)")
    ap.add_argument("--partials", metavar="FILE",
                    help="JSONL hypothesis stream to analyze")
    ap.add_argument("--cli", metavar="PATH", help="avatype CLI binary")
    ap.add_argument("--wav", metavar="FILE")
    ap.add_argument("--lang", default="fa")
    ap.add_argument("--runs", type=int, default=3)
    args = ap.parse_args(argv)

    if args.self_test:
        self_test()
        return 0
    result = {}
    if args.manifest:
        packs = manifest_sizes(args.manifest)
        if args.pack:
            packs = {k: packs[k] for k in args.pack if k in packs}
        result["packs"] = packs
    if args.partials:
        with open(args.partials, encoding="utf-8") as fh:
            rows = [json.loads(line) for line in fh if line.strip()]
        result["partials"] = analyze_partials(rows)
    if args.cli:
        if not args.wav:
            ap.error("--cli needs --wav")
        result["cli_batch"] = run_cli(args.cli, args.wav, args.lang, args.runs)
    if not result:
        ap.error("nothing to do: pass --self-test, --manifest, "
                 "--partials, or --cli/--wav")
    json.dump(result, sys.stdout, ensure_ascii=False, indent=2)
    print()
    return 0


if __name__ == "__main__":
    sys.exit(main())
