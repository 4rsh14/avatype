#!/usr/bin/env python3
"""Sweep workers x engine-threads for the media pipeline and rank
by speed-per-CPU-second (efficiency), not wall time alone.

The 0.5.3 real-machine run (i7-11700, 2h6m video) was 1.91x
faster in wall time but spent +54% total CPU-seconds: more
threads buy wall time at rising CPU cost. This sweep finds
where the knee is on YOUR machine so defaults can favour
efficiency, with a fast mode kept as an explicit option.

Examples:
  python3 scripts/benchmark-sweep.py --binary target/release/avatype-agent
  python3 scripts/benchmark-sweep.py --binary avatype-agent \
      --file ~/video.mkv --lang fa --combos 1x4,2x2,3x2,4x2,6x2,6x1

Notes:
- Synthetic default file is harmonic bursts + silence (decode
  cost only, NOT speech); use --file with real speech for
  decisions. A model pack must already be installed; nothing
  is downloaded.
- CPU-seconds = wall x CPU% / 100 from child rusage. Efficiency
  = realtime factor / CPU-seconds (higher is better). Judge by
  wall + CPU-s + transcript words together, never wall alone.
"""

import argparse
import importlib.util
import os
import platform
import statistics
import sys
import tempfile

spec = importlib.util.spec_from_file_location(
    "benchmark_media",
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "benchmark-media.py"),
)
bm = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bm)

DEFAULT_COMBOS = "1x1,1x2,1x4,2x1,2x2,3x1,3x2,4x1,4x2,6x1,6x2,8x1"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", required=True, help="avatype-agent binary")
    parser.add_argument("--file", help="media file (default: synthetic)")
    parser.add_argument("--minutes", type=float, default=10.0)
    parser.add_argument("--lang", default="en")
    parser.add_argument("--runs", type=int, default=2)
    parser.add_argument("--combos", default=DEFAULT_COMBOS,
                        help="workers x engine-threads list, e.g. 2x2,6x2")
    parser.add_argument("--data-dir")
    parser.add_argument("--model-dir")
    parser.add_argument("--extra-args", default="",
                        help='extra flags for every run, e.g. "--subtitles"')
    args = parser.parse_args()

    combos = []
    for part in args.combos.split(","):
        w, t = part.strip().lower().split("x")
        combos.append((int(w), int(t)))

    media = args.file
    if media is None:
        tmp = tempfile.mkdtemp(prefix="avatype-sweep-")
        media = os.path.join(tmp, "synthetic.wav")
        print(f"generating {args.minutes:g} min synthetic file...", flush=True)
        bm.make_synthetic(media, args.minutes)
    duration = bm.probe_duration_s(media)
    print(f"machine: {platform.machine()} {platform.system()} "
          f"cpus={os.cpu_count()} file={media} duration={duration:.0f}s "
          f"runs={args.runs} (median)")
    print(f"{'workers':>7} {'threads':>7} {'wall s':>8} {'xRT':>7} "
          f"{'CPU-s':>8} {'eff xRT/CPU-s':>13} {'RSS MB':>7} {'words':>6}")

    rows = []
    for workers, threads in combos:
        extra = ["--workers", str(workers), "--engine-threads", str(threads)]
        if args.extra_args:
            extra += args.extra_args.split()
        results = [
            bm.run_once(args.binary, media, args.lang, extra,
                        args.data_dir, args.model_dir)
            for _ in range(args.runs)
        ]
        wall = statistics.median(r["wall_s"] for r in results)
        cpu_s = statistics.median(
            r["wall_s"] * (r["cpu_pct"] or 0) / 100.0 for r in results)
        rss = max(r["peak_rss_mb"] for r in results)
        words = results[-1]["word_count"]
        xrt = duration / wall
        eff = xrt / cpu_s if cpu_s > 0 else 0.0
        rows.append((workers, threads, wall, xrt, cpu_s, eff, rss, words))
        print(f"{workers:>7} {threads:>7} {wall:>8.2f} {xrt:>6.0f}x "
              f"{cpu_s:>8.1f} {eff:>13.2f} {rss:>7.0f} {str(words):>6}",
              flush=True)

    best_eff = max(rows, key=lambda r: r[5])
    best_wall = min(rows, key=lambda r: r[2])
    print(f"\nbest efficiency: {best_eff[0]} workers x {best_eff[1]} threads "
          f"({best_eff[3]:.0f}x realtime, {best_eff[4]:.1f} CPU-s)")
    print(f"best wall time:  {best_wall[0]} workers x {best_wall[1]} threads "
          f"({best_wall[3]:.0f}x realtime, {best_wall[4]:.1f} CPU-s)")
    print("Default budgets should sit near the efficiency knee; "
          "keep the wall-time winner as an explicit fast option.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
