#!/usr/bin/env python3
"""Dictation benchmarks that need no physical device (0.5.4 + 0.5.5).

Two families of measurement, merged from the 0.5.4 dictation-
performance work and the 0.5.5 voice-typing work. Nothing here
invents device numbers.

Thread-budget final-pass latency (0.5.4, default mode):
  python3 scripts/benchmark-dictation.py --binary target/release/avatype
  python3 scripts/benchmark-dictation.py --file ~/dictation.wav \
      --lang fa --repeats 5
  Measures the batch/final recognition pass (`avatype transcribe
  --threads ...`) for thread counts 1/2/4/auto (auto = the desktop
  budget for this machine; 4 = the pre-0.5.4 hardcoded budget).
  Reports median final-pass time (CLI stderr timing line, model
  load excluded), median wall time including load, and peak RSS.
  Transcripts must be identical across thread counts. The default
  synthetic file is harmonic bursts in silence: it exercises VAD +
  decode cost but is NOT speech. A model pack must already be
  installed; never downloads.

Voice-typing helpers (0.5.5):
  --manifest models/manifest.json [--pack ID ...]
      Real pack download sizes (required vs optional files), for
      the Persian-model bundling tradeoff.
  --partials FILE
      Editor-sync cost of a recorded hypothesis stream (JSONL,
      one {"t_ms": <int>, "text": "..."} per line): update count/
      frequency, time-to-first-partial, characters rewritten under
      full replacement vs common-prefix/suffix minimal-range.
  --cli PATH --wav FILE [--lang fa] [--runs N]
      Wall time and peak child RSS of `avatype transcribe`
      (process start + model load + batch decode) plus RTF.
      Batch only: time-to-first-partial and final-pass latency on
      Android still need an instrumented device run.

Stdlib only. ``--self-test`` checks the diff/statistics math.
"""

import argparse
import hashlib
import json
import math
import os
import platform
import re
import resource
import shutil
import statistics
import struct
import subprocess
import sys
import tempfile
import time
import wave

SAMPLE_RATE = 16_000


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

def make_synthetic(path: str, seconds: float) -> None:
    """Speech-like bursts: 2.5 s harmonic sweep, 0.7 s silence.

    Formant-ish stacked harmonics with a syllable-rate amplitude
    envelope, so VAD sees speech-shaped energy. Pure stdlib.
    """
    frames = bytearray()
    total = int(seconds * SAMPLE_RATE)
    burst = int(2.5 * SAMPLE_RATE)
    cycle = burst + int(0.7 * SAMPLE_RATE)
    for n in range(total):
        pos = n % cycle
        if pos >= burst:
            sample = 0.0
        else:
            t = n / SAMPLE_RATE
            f0 = 110.0 + 40.0 * math.sin(2 * math.pi * 0.4 * t)
            envelope = 0.55 + 0.45 * math.sin(2 * math.pi * 4.0 * t)
            fade = min(1.0, pos / 800.0, (burst - pos) / 800.0)
            sample = envelope * fade * (
                0.55 * math.sin(2 * math.pi * f0 * t)
                + 0.30 * math.sin(2 * math.pi * 2 * f0 * t)
                + 0.18 * math.sin(2 * math.pi * 3 * f0 * t)
                + 0.10 * math.sin(2 * math.pi * 5 * f0 * t)
            )
        frames += struct.pack("<h", int(max(-1.0, min(1.0, sample)) * 32767))
    with wave.open(path, "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(SAMPLE_RATE)
        wav.writeframes(bytes(frames))


def run_thread_once(binary: str, wav_path: str, lang: str, pack: str | None,
             threads: str) -> dict:
    cmd = [binary, "transcribe", wav_path, lang]
    if pack:
        cmd.append(pack)
    cmd += ["--threads", threads]
    time_v = shutil.which("time") if os.path.exists("/usr/bin/time") else None
    if time_v:
        cmd = ["/usr/bin/time", "-v"] + cmd
    started = time.perf_counter()
    proc = subprocess.run(cmd, capture_output=True, text=True)
    wall_s = time.perf_counter() - started
    if proc.returncode != 0:
        sys.exit(f"benchmark run failed ({' '.join(cmd)}):\n{proc.stderr}")
    timing = re.search(
        r"threads=(\d+) load_ms=([\d.]+) transcribe_ms=([\d.]+) audio_s=([\d.]+)",
        proc.stderr,
    )
    if not timing:
        sys.exit(f"no timing line in CLI stderr:\n{proc.stderr}")
    rss_mb = None
    rss = re.search(r"Maximum resident set size \(kbytes\): (\d+)", proc.stderr)
    if rss:
        rss_mb = int(rss.group(1)) / 1024.0
    else:
        # ru_maxrss is the max over all children so far (KiB on
        # Linux): an upper bound for this run, labelled as such.
        rss_mb = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / 1024.0
    return {
        "threads": int(timing.group(1)),
        "load_ms": float(timing.group(2)),
        "transcribe_ms": float(timing.group(3)),
        "audio_s": float(timing.group(4)),
        "wall_s": wall_s,
        "rss_mb": rss_mb,
        "transcript_sha": hashlib.sha256(proc.stdout.encode()).hexdigest()[:12],
        "transcript_len": len(proc.stdout.strip()),
    }


def run_thread_benchmark(args):
    binary = args.binary or "target/release/avatype"
    lang = args.lang or "en"
    pack = args.pack[0] if args.pack else None
    if not os.path.isfile(binary) or not os.access(binary, os.X_OK):
        sys.exit(f"binary not found/executable: {binary} "
                 "(build: cargo build --release -p avatype-cli)")
    tmp = None
    wav_path = args.file
    if wav_path is None:
        tmp = tempfile.NamedTemporaryFile(suffix=".wav", delete=False)
        tmp.close()
        make_synthetic(tmp.name, args.seconds)
        wav_path = tmp.name
        print(f"synthetic audio: {args.seconds:.0f} s harmonic bursts "
              "(not speech; decode-cost only)")
    else:
        print(f"audio file: {wav_path}")
    print(f"machine: {platform.machine()} {platform.system()} "
          f"{os.cpu_count()} cpus, lang={lang}, repeats={args.repeats}")
    try:
        rows = []
        for threads in [t.strip() for t in args.threads.split(",") if t.strip()]:
            runs = [run_thread_once(binary, wav_path, lang, pack, threads)
                    for _ in range(args.repeats)]
            rows.append((threads, runs))
            med = statistics.median(r["transcribe_ms"] for r in runs)
            wall = statistics.median(r["wall_s"] for r in runs)
            rss = max(r["rss_mb"] for r in runs)
            audio_s = runs[0]["audio_s"]
            print(f"threads={threads:>4} (engine {runs[0]['threads']}): "
                  f"final-pass median {med:8.1f} ms "
                  f"({audio_s / (med / 1000.0):6.1f}x realtime), "
                  f"wall median {wall:5.2f} s, peak RSS {rss:6.1f} MB, "
                  f"transcript {runs[0]['transcript_len']} chars "
                  f"sha {runs[0]['transcript_sha']}")
        shas = {r["transcript_sha"] for _, runs in rows for r in runs}
        if len(shas) != 1:
            sys.exit(f"FAIL: transcripts differ across thread counts: {shas}")
        print("transcripts identical across thread counts: yes")
    finally:
        if tmp is not None:
            os.unlink(tmp.name)
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--self-test", action="store_true")
    # 0.5.5 voice-typing helpers
    ap.add_argument("--manifest", metavar="PATH",
                    help="models/manifest.json to size packs from")
    ap.add_argument("--partials", metavar="FILE",
                    help="JSONL hypothesis stream to analyze")
    ap.add_argument("--cli", metavar="PATH", help="avatype CLI binary (batch wall/RSS mode)")
    ap.add_argument("--wav", metavar="FILE")
    ap.add_argument("--runs", type=int, default=3)
    # 0.5.4 thread-budget benchmark (default mode)
    ap.add_argument("--binary", help="avatype CLI binary (thread-budget mode; "
                    "default target/release/avatype)")
    ap.add_argument("--file", help="WAV file (default: synthetic)")
    ap.add_argument("--seconds", type=float, default=30.0,
                    help="synthetic audio length")
    ap.add_argument("--threads", default="1,2,4,auto",
                    help="comma list of counts/modes")
    ap.add_argument("--repeats", type=int, default=3)
    # shared
    ap.add_argument("--lang", default=None,
                    help="language (default fa for --cli, en for thread mode)")
    ap.add_argument("--pack", action="append", default=[],
                    help="pack id: limit --manifest output (repeatable) / "
                         "model pack for thread mode (first value)")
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
        result["cli_batch"] = run_cli(args.cli, args.wav,
                                      args.lang or "fa", args.runs)
    if result:
        json.dump(result, sys.stdout, ensure_ascii=False, indent=2)
        print()
        return 0
    return run_thread_benchmark(args)


if __name__ == "__main__":
    sys.exit(main())
