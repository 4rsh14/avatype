#!/usr/bin/env python3
"""Benchmark AvaType dictation final-pass latency vs thread budget.

Measures the batch/final recognition pass (`avatype transcribe
--threads ...`) — the same engine load + decode the desktop
dictation finish and the mobile long-dictation final pass run —
for thread counts 1/2/4/auto (auto = the 0.5.4 desktop budget for
this machine; 4 = the pre-0.5.4 hardcoded budget, i.e. the
"before" number on any machine).

Examples:
  # Synthetic 30 s speech-like WAV, release binary:
  python3 scripts/benchmark-dictation.py --binary target/release/avatype

  # A real recording (the honest test), Persian, more repeats:
  python3 scripts/benchmark-dictation.py --file ~/dictation.wav \
      --lang fa --repeats 5

Notes:
- Reports median final-pass time (parsed from the CLI's stderr
  timing line, so model load is excluded), median wall time
  including load, and peak RSS (/usr/bin/time -v when available,
  else ru_maxrss of children).
- Transcripts must be identical across thread counts; a mismatch
  is reported as a failure (thread count must never change text).
- The synthetic file is harmonic bursts in silence: it exercises
  VAD + decode cost but is NOT speech — do not read transcript
  quality into it. Numbers are labelled with the machine; a VM
  number is not an i7-11700 or Galaxy A52s number.
- A model pack must already be installed; never downloads.
"""

import argparse
import hashlib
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


def run_once(binary: str, wav_path: str, lang: str, pack: str | None,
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


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", default="target/release/avatype")
    parser.add_argument("--file", help="WAV file (default: synthetic)")
    parser.add_argument("--lang", default="en")
    parser.add_argument("--pack", help="model pack id (default: CLI choice)")
    parser.add_argument("--seconds", type=float, default=30.0,
                        help="synthetic audio length")
    parser.add_argument("--threads", default="1,2,4,auto",
                        help="comma list of counts/modes")
    parser.add_argument("--repeats", type=int, default=3)
    args = parser.parse_args()

    if not os.path.isfile(args.binary) or not os.access(args.binary, os.X_OK):
        sys.exit(f"binary not found/executable: {args.binary} "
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
          f"{os.cpu_count()} cpus, lang={args.lang}, repeats={args.repeats}")

    try:
        rows = []
        for threads in [t.strip() for t in args.threads.split(",") if t.strip()]:
            runs = [run_once(args.binary, wav_path, args.lang, args.pack, threads)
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


if __name__ == "__main__":
    main()
