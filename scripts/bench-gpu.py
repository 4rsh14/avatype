#!/usr/bin/env python3
"""AvaType GPU/backend benchmark (0.5.3 work item D).

Reports GPU detection, the chosen ASR backend, and CPU reference
timing of the hottest kernel (group-quantized int4 linear). On a
machine with a GPU (e.g. i7-11700 + GTX 1050 Ti) it shows what was
detected; transcription still runs on CPU in this build — this
script never claims a GPU speedup.

Usage:
  python3 scripts/bench-gpu.py [--agent PATH] [--backend auto|cpu|gpu]
                               [--media FILE] [--lang fa|en|auto]
                               [--rows N --cols N --inner N --iters N]

--agent defaults to `avatype-agent` on PATH, else
target/release/avatype-agent. --media additionally times a real
transcription through the agent (needs an installed model pack).
Exit code 0 even with no GPU: CPU fallback is a normal result.
"""
import argparse
import json
import os
import shutil
import subprocess
import sys
import time


def find_agent(explicit):
    if explicit:
        return explicit
    on_path = shutil.which("avatype-agent")
    if on_path:
        return on_path
    local = os.path.join("target", "release", "avatype-agent")
    if os.path.exists(local):
        return local
    sys.exit("avatype-agent not found: build it (cargo build --release "
             "-p avatype-agent) or pass --agent PATH")


def run_json(agent, args):
    proc = subprocess.run([agent, "--json"] + args,
                          capture_output=True, text=True)
    if proc.returncode != 0:
        sys.exit(f"{agent} {' '.join(args)} failed "
                 f"({proc.returncode}): {proc.stderr.strip()}")
    return json.loads(proc.stdout)["data"]


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--agent")
    ap.add_argument("--backend", default="auto",
                    choices=["auto", "cpu", "gpu"])
    ap.add_argument("--media", help="optional media file to transcribe")
    ap.add_argument("--lang", default="auto")
    ap.add_argument("--rows", type=int, default=1375)
    ap.add_argument("--cols", type=int, default=512)
    ap.add_argument("--inner", type=int, default=512)
    ap.add_argument("--iters", type=int, default=20)
    args = ap.parse_args()
    agent = find_agent(args.agent)

    gpu = run_json(agent, ["gpu", "--backend", args.backend])
    devices = gpu["devices"]
    print("== detection ==")
    if devices:
        for d in devices:
            vram = f", {d['vram_mb']} MiB" if d.get("vram_mb") else ""
            driver = f", driver {d['driver']}" if d.get("driver") else ""
            print(f"  {d['name']} [{d['vendor']} via {d['source']}{vram}{driver}]")
    else:
        print("  no GPU detected")
    print(f"  vulkan loader: "
          f"{'present' if gpu['vulkan_loader_present'] else 'not found'}")
    for probe in gpu["probes"]:
        print(f"  probe {probe['source']}: "
              f"{'ok' if probe['ok'] else 'unavailable'} ({probe['detail']})")
    print("== backend choice ==")
    print(f"  preference={gpu['preference']} "
          f"gpu_kernel_available={gpu['gpu_kernel_available']}")
    print(f"  media:     {gpu['chosen_backend']} ({gpu['chosen_reason']})")
    print(f"  dictation: {gpu['dictation_backend']} "
          f"({gpu['dictation_reason']})")

    bench = run_json(agent, ["gpu", "bench", "--backend", args.backend,
                             "--rows", str(args.rows),
                             "--cols", str(args.cols),
                             "--inner", str(args.inner),
                             "--iters", str(args.iters)])["bench"]
    print("== cpu reference kernel (GPU kernel spec, CPU timing) ==")
    print(f"  {bench['rows']}x{bench['cols']}x{bench['inner']} "
          f"group={bench['group']} iters={bench['iters']}: "
          f"{bench['ms_per_iter']:.1f} ms/iter, "
          f"{bench['gmacs_per_sec']:.2f} GMAC/s")

    if args.media:
        print("== media transcription (CPU backend) ==")
        start = time.monotonic()
        data = run_json(agent, ["transcribe", args.media,
                                "--lang", args.lang])
        wall = time.monotonic() - start
        result = data.get("result") or {}
        duration = result.get("duration_s") or data.get("duration_s")
        rtf = f", {duration / wall:.1f}x realtime" if duration else ""
        print(f"  wall {wall:.2f}s{rtf} (backend: "
              f"{gpu['chosen_backend']}, {gpu['chosen_reason']})")

    print("note: no GPU execution in this build; see docs/en/gpu.md")


if __name__ == "__main__":
    main()
