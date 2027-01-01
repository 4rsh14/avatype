#!/usr/bin/env python3
"""Run the media/subtitle pipeline over an evaluation manifest.

For each item: `avatype transcribe-media <wav> --lang <lang> [extra]`,
then `avatype export-subtitles <id> --format srt`. Writes <id>.srt
files plus run.json (wall time, peak RSS of the transcribe process,
pipeline stats from the job result) into --out. Score afterwards
with score_subtitles.py. Extra CLI flags (e.g. --no-vad, threshold
sweeps) pass through after `--`.
"""
import argparse
import json
import os
import resource
import subprocess
import sys
import time


def run(cmd, env):
    start = time.monotonic()
    proc = subprocess.run(cmd, capture_output=True, text=True, env=env)
    wall = time.monotonic() - start
    rss_kb = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    return proc, wall, rss_kb


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--manifest", required=True)
    ap.add_argument("--binary", default="target/release/avatype")
    ap.add_argument("--out", required=True)
    ap.add_argument("--data-dir", default="/tmp/avatype-eval-data")
    ap.add_argument("extra", nargs="*", help="flags after -- passed to transcribe-media")
    args = ap.parse_args()
    extra = [a for a in args.extra if a != "--"]
    os.makedirs(args.out, exist_ok=True)
    env = dict(os.environ, AVATYPE_DATA_DIR=args.data_dir)
    with open(args.manifest, encoding="utf-8") as f:
        manifest = json.load(f)
    base = os.path.dirname(os.path.abspath(args.manifest))
    records = []
    for item in manifest["items"]:
        audio = os.path.join(base, item["audio"])
        proc, wall, rss = run(
            [args.binary, "transcribe-media", audio, "--lang", item["language"],
             "--workers", "2", "--engine-threads", "1", *extra], env)
        record = {"id": item["id"], "wall_s": round(wall, 3),
                  "peak_rss_mb_children_cumulative": round(rss / 1024, 1),
                  "returncode": proc.returncode}
        if proc.returncode != 0:
            record["error"] = (proc.stderr or proc.stdout)[-500:]
            records.append(record)
            print(f"{item['id']}: FAILED rc={proc.returncode}")
            continue
        job = json.loads(proc.stdout)
        result = job.get("result") or {}
        record["pipeline"] = result.get("pipeline")
        record["word_count"] = result.get("word_count")
        record["cue_count"] = result.get("cue_count")
        sub_id = result.get("subtitle_id")
        srt_path = os.path.join(args.out, item["id"] + ".srt")
        if sub_id:
            if os.path.exists(srt_path):
                os.remove(srt_path)
            exp, _, _ = run([args.binary, "export-subtitles", sub_id,
                             "--format", "srt", "--out", srt_path], env)
            if not os.path.exists(srt_path):
                # export may print to stdout instead of writing --out
                with open(srt_path, "w", encoding="utf-8") as f:
                    f.write(exp.stdout if exp.returncode == 0 else "")
                if exp.returncode != 0:
                    record["export_error"] = (exp.stderr or exp.stdout)[-300:]
        else:
            with open(srt_path, "w", encoding="utf-8") as f:
                f.write("")
        records.append(record)
        print(f"{item['id']}: {wall:.2f}s words={record['word_count']} cues={record['cue_count']}")
    total_audio = sum(i["duration_s"] for i in manifest["items"])
    total_wall = sum(r["wall_s"] for r in records)
    summary = {"items": len(records), "audio_s": round(total_audio, 1),
               "wall_s": round(total_wall, 2),
               "rtf": round(total_wall / total_audio, 4) if total_audio else None,
               "extra_flags": extra, "records": records}
    with open(os.path.join(args.out, "run.json"), "w", encoding="utf-8") as f:
        json.dump(summary, f, ensure_ascii=False, indent=1)
    print(f"total wall {total_wall:.1f}s for {total_audio:.1f}s audio (RTF {summary['rtf']})")
    return 1 if any(r["returncode"] != 0 for r in records) else 0


if __name__ == "__main__":
    sys.exit(main())
