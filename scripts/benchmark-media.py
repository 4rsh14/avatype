#!/usr/bin/env python3
"""Benchmark AvaType media transcription: wall time, realtime factor,
peak RSS and CPU% for one or more binaries / option sets.

Examples:
  # Synthetic 30-minute file (speech-like bursts + silence), new binary:
  python3 scripts/benchmark-media.py --binary target/release/avatype-agent

  # Before/after on the same file (e.g. a 0.5.2 build vs this one):
  python3 scripts/benchmark-media.py \
      --binary /path/to/old/avatype-agent --label old \
      --binary target/release/avatype-agent --label new

  # Your own file (the real test — e.g. Arshia's 2h6m video):
  python3 scripts/benchmark-media.py --file ~/video.mkv \
      --binary target/release/avatype-agent --lang fa \
      --extra-args "--workers 6 --engine-threads 2"

Notes:
- Uses `avatype-agent transcribe --json` (add --subtitles via
  --extra-args to include subtitle segmentation, as in the
  2h6m/44.78s reference run).
- Peak RSS / CPU% come from /usr/bin/time -v when available
  (Linux); otherwise resource.getrusage of the child.
- The synthetic file is harmonic bursts in silence: it exercises
  decode, VAD segmentation and the recognizer's decode cost, but
  it is NOT speech — do not read transcript quality into it.
  Numbers are labelled with the machine they ran on; a VM number
  is not an i7-11700 number.
- A model pack must already be installed (default en-fa); the
  benchmark never downloads anything.
"""

import argparse
import json
import os
import platform
import re
import resource
import subprocess
import sys
import tempfile
import time


def make_synthetic(path: str, minutes: float) -> None:
    """Speech-like bursts: 4 s harmonic sweep, 2 s silence, repeat.

    Generated with ffmpeg lavfi so no fixture file is committed.
    """
    total = int(minutes * 60)
    # One 6 s cycle, looped by stream_loop on a generated segment.
    cycle = path + ".cycle.wav"
    subprocess.run(
        [
            "ffmpeg", "-hide_banner", "-nostdin", "-v", "error", "-y",
            "-f", "lavfi",
            "-i",
            "aevalsrc=0.35*sin(2*PI*(180+90*sin(2*PI*0.7*t))*t)"
            "+0.2*sin(2*PI*(360+180*sin(2*PI*0.7*t))*t)"
            "+0.1*sin(2*PI*(720+240*sin(2*PI*1.3*t))*t)"
            ":s=16000:d=4",
            "-f", "lavfi", "-i", "anullsrc=r=16000:cl=mono",
            "-filter_complex", "[1]atrim=0:2[sil];[0][sil]concat=n=2:v=0:a=1",
            "-ac", "1", "-ar", "16000", cycle,
        ],
        check=True,
    )
    loops = max(0, (total + 5) // 6 - 1)
    subprocess.run(
        [
            "ffmpeg", "-hide_banner", "-nostdin", "-v", "error", "-y",
            "-stream_loop", str(loops), "-i", cycle,
            "-t", str(total), "-ac", "1", "-ar", "16000", path,
        ],
        check=True,
    )
    os.unlink(cycle)


def probe_duration_s(path: str) -> float:
    out = subprocess.run(
        [
            "ffprobe", "-hide_banner", "-v", "error",
            "-show_entries", "format=duration",
            "-of", "csv=p=0", path,
        ],
        capture_output=True, text=True, check=True,
    )
    return float(out.stdout.strip())


def run_once(binary: str, media: str, lang: str, extra: list[str],
             data_dir: str | None, model_dir: str | None) -> dict:
    cmd = [binary, "--json"]
    if data_dir:
        cmd += ["--data-dir", data_dir]
    if model_dir:
        cmd += ["--model-dir", model_dir]
    cmd += ["transcribe", media, "--lang", lang, *extra]
    use_gnu_time = os.path.exists("/usr/bin/time")
    if use_gnu_time:
        cmd = ["/usr/bin/time", "-v", *cmd]
    start = time.monotonic()
    # wait4 gives THIS child's rusage; RUSAGE_CHILDREN would report
    # the max over every earlier benchmark run in this process.
    with tempfile.TemporaryFile(mode="w+") as out_f, \
            tempfile.TemporaryFile(mode="w+") as err_f:
        proc = subprocess.Popen(cmd, stdout=out_f, stderr=err_f, text=True)
        _, status, usage = os.wait4(proc.pid, 0)
        returncode = os.waitstatus_to_exitcode(status)
        out_f.seek(0)
        err_f.seek(0)
        stdout, stderr = out_f.read(), err_f.read()
    wall = time.monotonic() - start

    class Proc:
        pass

    proc = Proc()
    proc.stdout, proc.stderr, proc.returncode = stdout, stderr, returncode
    if proc.returncode != 0:
        sys.stderr.write(proc.stdout[-2000:] + proc.stderr[-2000:])
        raise SystemExit(f"benchmark run failed ({binary}): exit {proc.returncode}")
    peak_rss_mb = None
    cpu_pct = None
    if use_gnu_time:
        m = re.search(r"Maximum resident set size \(kbytes\): (\d+)", proc.stderr)
        if m:
            peak_rss_mb = int(m.group(1)) / 1024
        m = re.search(r"Percent of CPU this job got: (\d+)%", proc.stderr)
        if m:
            cpu_pct = float(m.group(1))
    if peak_rss_mb is None:
        peak_rss_mb = usage.ru_maxrss / 1024  # KiB on Linux
        cpu_pct = 100.0 * (usage.ru_utime + usage.ru_stime) / max(wall, 1e-9)
    # The agent prints job JSON; surface pipeline stats when present.
    pipeline = None
    words = None
    try:
        payload = json.loads(proc.stdout[proc.stdout.index("{"):])
        data = payload.get("data", payload)
        result = data.get("job", {}).get("result") or {}
        pipeline = result.get("pipeline")
        words = result.get("word_count")
    except (ValueError, AttributeError):
        pass
    return {
        "wall_s": wall,
        "peak_rss_mb": peak_rss_mb,
        "cpu_pct": cpu_pct,
        "pipeline": pipeline,
        "word_count": words,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", action="append", required=True,
                        help="avatype-agent binary (repeat for before/after)")
    parser.add_argument("--label", action="append", default=[],
                        help="label per --binary (same order)")
    parser.add_argument("--file", help="media file (default: synthetic)")
    parser.add_argument("--minutes", type=float, default=30.0,
                        help="synthetic duration in minutes (default 30)")
    parser.add_argument("--lang", default="en")
    parser.add_argument("--runs", type=int, default=1)
    parser.add_argument("--data-dir", help="agent data dir (default: agent default)")
    parser.add_argument("--model-dir", help="model dir (default: agent default)")
    parser.add_argument("--extra-args", default="",
                        help='extra transcribe flags, e.g. "--workers 6 --no-vad"')
    args = parser.parse_args()

    labels = args.label + [os.path.basename(b) for b in args.binary[len(args.label):]]
    extra = args.extra_args.split() if args.extra_args else []

    tmp = None
    media = args.file
    if media is None:
        tmp = tempfile.mkdtemp(prefix="avatype-bench-")
        media = os.path.join(tmp, "synthetic.wav")
        print(f"generating {args.minutes:g} min synthetic file...", flush=True)
        make_synthetic(media, args.minutes)
    duration = probe_duration_s(media)
    print(f"machine: {platform.machine()} {platform.system()} "
          f"cpus={os.cpu_count()} file={media} duration={duration:.0f}s")
    print(f"{'label':<24} {'wall s':>8} {'xRT':>7} {'peak RSS MB':>12} {'CPU %':>7}  pipeline")
    for binary, label in zip(args.binary, labels):
        for run in range(args.runs):
            result = run_once(binary, media, args.lang, extra, args.data_dir, args.model_dir)
            suffix = f"#{run + 1}" if args.runs > 1 else ""
            print(
                f"{label + suffix:<24} {result['wall_s']:>8.2f} "
                f"{duration / result['wall_s']:>6.0f}x "
                f"{result['peak_rss_mb']:>12.0f} {result['cpu_pct']:>7.0f}  "
                f"{json.dumps(result['pipeline']) if result['pipeline'] else '-'}"
                f" words={result['word_count']}",
                flush=True,
            )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
