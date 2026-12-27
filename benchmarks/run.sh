#!/usr/bin/env bash
# Repeatable local benchmark: CLI transcription of the synthetic fa/en
# samples (Piper TTS). Conditions: release build, model already
# installed, 3 runs each, wall time includes process start + model load.
set -euo pipefail
cd "$(dirname "$0")/.."
BIN=target/release/avatype
[ -x "$BIN" ] || cargo build --release -p avatype-cli
for sample in .work/samples/fa16.wav .work/samples/en16.wav; do
  echo "== $sample"
  for i in 1 2 3; do
    python3 -c "import subprocess,sys,time,resource; t=time.time(); subprocess.run(sys.argv[1:]); print(f\"run: {time.time()-t:.2f}s wall, {resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss/1024:.0f} MB max RSS\")" \
      "$BIN" transcribe "$sample" auto 2>&1 | tail -2
  done
done
ls -lh target/release/avatype apps/desktop/src-tauri/target/release/avatype-desktop 2>/dev/null || true
