# GPU investigation and optional offload (0.5.3, work item D)

Status labels used here follow the project honesty rules: **compiled /
unit-tested** means exactly that; nothing in this document is a claim
that GPU transcription works on physical hardware. The development VM
used for this work has **no GPU at all** (verified: no `/dev/nvidia*`,
no `/dev/dri`, 4 CPU cores), so no GPU kernel could be executed or
timed here, and no GPU speedup is claimed anywhere.

## Verdict in one paragraph

TinyASR is a small, custom, quantized **CPU** engine. On the
maintainer's i7-11700 it already subtitles at ~169× realtime using
~2.7 cores. A GPU can only help the *batched media* path, and only
after a substantial port of the quantized encoder linears to a GPU
compute API with the weights kept resident on the device. Dictation
(short, streaming, latency-bound) should stay on CPU permanently.
0.5.3 therefore ships **detection + backend abstraction + the hottest
kernel specified and reference-tested on CPU**, with clean CPU
fallback everywhere. It does **not** ship a GPU transcription path,
and it says so in every surface (`avatype-agent gpu`, MCP
`gpu_status`, `status`): a detected GPU is reported, never silently
"used".

## What actually dominates the compute

Inspected in this tree: `crates/tinyasr/src/kernels.rs` (~5,920
lines), `model.rs`, `zapformer.rs`.

- The encoder is a Zipformer/Zapformer stack. Per layer the work is
  dominated by `Linear` projections: feed-forward in/out
  (`ZapFfn`, dim → hidden → dim, SiLU between), attention
  `qkp_in_proj` / `vg_in_proj` / `out_proj`, and the conv-module
  in/out projections. Attention score/value products
  (`gemm_attn_qk`, `gemm_attn_wv`) are f32 GEMMs over the frame axis.
  Norms, bypass mixing, depthwise conv and activations are
  elementwise/rowwise and comparatively cheap.
- Weights are **group-quantized integers** in the `.tzf` pack: int4
  (two codes per byte, low nibble first, code = nibble − 8) or int8,
  with one f32 scale per (row, group); group divides k and is a
  multiple of 16 (`model.rs` `Ints`, `kernels.rs` `Quant`). Some
  layers keep f32 `Packed` weights; embeddings may be int8 per-row.
- The CPU kernels are the product: AVX-512 VNNI / AVX-VNNI / AVX2
  (`vpdpbusd`/`vpmaddubsw`), ARM i8mm/dotprod/NEON, WASM SIMD128,
  with activations quantized to int8 per row/group (and a 16-bit
  two-pass variant where int8 activations would cost accuracy).
  Any GPU port must reproduce this arithmetic closely enough that
  transcripts do not change; "dequantize to f32 and call cuBLAS"
  changes numerics and inflates the ~35 MiB pack to hundreds of MB
  of f32 weights.
- Sizes are small. Encoder dims come from the pack config
  (`encoder_dim`, layers, heads are per-pack values, not constants),
  but the whole pack is ~30–38 MiB and runtime RAM ~40–46 MB. A 55 s
  media chunk (the current media chunk length) is ~5,500 fbank
  frames before subsampling, so encoder linears run as GEMMs with
  m in the hundreds-to-thousands and n/k in the hundreds. That is
  batchable; a 3 s dictation utterance (m in the tens, streaming,
  chunk-causal) is not.

## Why batching decides everything

- **Dictation**: streaming, small m, latency budget per partial.
  Kernel-launch + PCIe round trips (even ~50–200 µs each, dozens of
  linears per layer × layers) plus keeping the GPU awake would cost
  more than the CPU work they replace. CPU stays.
- **Media**: many independent 55 s chunks. If (and only if) weights
  stay resident on the GPU and whole chunks (or several chunks) are
  batched per submission, PCIe traffic is activations only:
  a 55 s chunk's fbank/encoder activations are a few MB, trivial
  against PCIe 3.0 x16 (~12 GB/s practical) — transfer is **not**
  the bottleneck; kernel efficiency at these modest GEMM sizes and
  the sequential decoder/joiner (beam search, inherently serial)
  are. Amdahl: the encoder is the parallel part; decoding,
  VAD, fbank, subtitle segmentation stay on CPU regardless.
- The honest ceiling: CPU already does 169× realtime on ~2.7 of 16
  threads. Parallel chunk transcription on CPU (work item A) attacks
  the same wall with far less risk. GPU offload only wins after CPU
  parallelism saturates, or to free CPU cores / thermals — it is an
  optimization of an already-fast path, not a rescue.

## Hardware reality

- **GTX 1050 Ti** (maintainer's card): Pascal GP107, 4 GB GDDR5,
  ~2.1 TFLOPS FP32, no tensor cores, no FP16 acceleration worth
  using (FP16 at 1/64 rate on consumer Pascal), INT8 DP4A exists
  but is awkward to reach from portable APIs. 4 GB is plenty for a
  35 MiB pack. Vulkan 1.3 / CUDA 12.x drivers exist, but Pascal is
  the oldest architecture current CUDA toolkits still target, and
  driver support is on a deprecation path. Realistic gain over the
  i7-11700 for these GEMM shapes: modest at best, possibly negative
  once launch overhead and the serial decoder are counted. This is
  an estimate from the shapes above, **not a measurement** — run
  `scripts/bench-gpu.py` on that machine for numbers.
- **Integrated GPUs** (Intel UHD/Iris, AMD APUs, Apple Silicon):
  shared memory removes PCIe cost; Apple Silicon GPUs are genuinely
  strong. But iGPU FP32 throughput is comparable to the CPU cores
  next to it, and thermal/power budgets are shared. Metal on Apple
  Silicon is the most promising GPU target of all; Intel/AMD iGPUs
  under Vulkan are second.
- **Android**: Mali/Adreno Vulkan compute exists, but the APK must
  not grow for a media feature phones rarely run, thermals throttle
  sustained GPU work, and the IME path must never depend on it.
  GPU stays a desktop-media option; Android/iOS remain CPU.

## Options compared

| Option | Reach | Cost / risk |
|---|---|---|
| **Vulkan compute** (via `wgpu` or raw `ash`) | Win/Linux/Android, AMD/Intel/NVIDIA; MoltenVK on macOS (extra layer) | One shader codebase for the quantized linear; `wgpu` is a heavy dependency tree (tens of crates, MBs of binary) — conflicts with the size diet unless feature-flagged into a separate optional component. Raw Vulkan via dynamically loaded loader keeps base binaries clean but is a lot of unsafe FFI to maintain. |
| **CUDA** | NVIDIA only, Win/Linux | Best NVIDIA perf, worst reach; toolkit/driver versioning, per-arch cubins or PTX JIT, binary bloat, no macOS/Android. A second backend to maintain forever for one vendor. |
| **Metal** | macOS/iOS only | Clean API, great on Apple Silicon; another backend, and macOS is not the maintainer's platform. |
| **ONNX Runtime GPU** | CUDA/DirectML/CoreML EPs | Needs float (or re-quantized) ONNX graphs of a custom architecture — the float32 checkpoints must never ship to end users (AGENTS.md), runtime is tens of MB, and the Zapformer ops don't map 1:1. Rejected. |
| **ggml-style hand kernels** | Wherever ported | This is what a real port is: ggml proves quantized GPU kernels work, but adopting ggml means adopting its tensor/graph model and C++ build — a rewrite of the engine boundary, not an addition. The shader below borrows the idea (dequantize in-kernel), not the library. |
| **WebGPU/WGSL shaders** | Same as Vulkan/Metal/D3D12 via wgpu | WGSL is the portable shader language; the reference kernel in `crates/avatype-core/src/gpu.rs` is WGSL so it can target Vulkan/Metal/D3D12 through one stack later. Still needs the wgpu-sized dependency decision. |

Recommendation: **Vulkan/WGSL, feature-flagged, media-only, weights
resident, batched chunks** — and only after CPU parallelism (item A)
is measured, because it may make the GPU unnecessary on the target
machine. Do not add CUDA/Metal/ORT backends speculatively.

## What 0.5.3 implements (and what it does not)

Implemented, dependency-free, in `avatype-core` behind the
`gpu-probe` feature (enabled only by `avatype-agent`; core/mobile
base builds compile none of it):

- **Runtime detection with no hard dependency**: `nvidia-smi` CSV
  probe (2 s timeout, killed on expiry), Linux DRM sysfs vendor IDs
  (`/sys/class/drm/card*/device/vendor`), Vulkan loader presence
  (standard library paths, presence only — never dlopened),
  macOS `system_profiler` display parse, Windows
  `Get-CimInstance Win32_VideoController` CSV parse. Every probe
  reports ok/detail; absence is a normal result, not an error.
- **Backend abstraction**: `BackendPreference` (`auto|cpu|gpu`, CLI
  `--backend`, MCP argument, `AVATYPE_BACKEND` env),
  `Workload` (dictation vs media batch), and `select_backend`
  returning `Backend::Cpu` or `Backend::Gpu{..}` plus a stable
  reason code. In this build the GPU kernel is not compiled in, so
  selection always resolves to CPU with an explicit reason
  (`gpu_kernel_unavailable`, `no_gpu_detected`,
  `dictation_stays_cpu`, `preference_cpu`). When a kernel lands,
  only the availability gate changes; callers already handle both.
- **Surfaces**: `avatype-agent gpu [--backend …]`,
  `avatype-agent gpu bench`, a `gpu` summary inside
  `avatype-agent status`, and the MCP `gpu_status` tool. All report
  detected devices, loader presence, chosen backend and reason.
  Media job results are deliberately untouched in 0.5.3 (the media
  pipeline is being changed in parallel; backend reporting lives in
  status/gpu surfaces until integration).
- **The hottest kernel, specified**: group-quantized int4 linear
  (the encoder projection shape) as a WGSL compute shader
  (`QUANTIZED_LINEAR_WGSL`) plus a CPU reference implementation of
  exactly the same math (`quantized_linear_reference`), with unit
  tests proving the reference matches naive dequantize-then-multiply
  (int4 and int8, grouped scales, bias). The shader is
  **untested on GPU hardware** — no GPU exists in the build VM and
  no WGSL validator was available — and is labelled as such in code.
  It is a correctness-first baseline (one invocation per output
  element); a production version needs tiling/vectorized loads and
  on-hardware equivalence + timing before any use.
- **Benchmark**: `scripts/bench-gpu.py` (detection + backend choice
  + CPU reference-kernel timing; optional media file transcription
  timing through the agent). Runnable on a GPU-less machine: it
  shows the CPU fallback path.

Not implemented, plainly: no GPU execution, no GPU transcription, no
speedup claim, no change to dictation, no APK/binary growth in base
builds (probe code is feature-gated out of core/mobile; the agent
binary delta is measured in the release report).

## What remains for a real GPU backend

1. Decide the dependency: `wgpu` behind a non-default feature in a
   separate optional crate/component (never in core/mobile), or raw
   Vulkan loader FFI. Measure binary delta before committing.
2. Port all encoder linears + attention GEMMs, keep weights resident,
   batch media chunks; keep decoder/joiner/VAD/fbank on CPU.
3. Equivalence harness: same pack + fixtures, CPU vs GPU transcripts
   word-identical (or differences explained), on real hardware
   (1050 Ti, one iGPU, Apple Silicon) before enabling `auto`.
4. Only then let `select_backend` return `Gpu` for media batches
   above a measured chunk-count threshold; dictation stays CPU.
