//! GPU detection and backend selection (0.5.3 work item D).
//!
//! Dependency-free and feature-gated (`gpu-probe`, enabled only by
//! `avatype-agent`): base core/mobile builds compile none of this, so
//! the APK and voice-typing binaries carry no GPU weight.
//!
//! Honesty contract: this module *detects* GPUs and *selects* a
//! backend. No GPU kernel is compiled into this build
//! ([`GPU_KERNEL_AVAILABLE`] is `false`), so selection always
//! resolves to [`Backend::Cpu`] with an explicit reason code. A
//! detected GPU is reported, never silently "used". See
//! `docs/en/gpu.md` for the feasibility study and what remains.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// Whether a GPU transcription kernel is compiled into this build.
/// Flipping this is the *only* change needed in selection logic when
/// a real backend lands; callers already handle both backends.
pub const GPU_KERNEL_AVAILABLE: bool = false;

/// Minimum media chunks in one batch before GPU offload could pay
/// for launch/transfer overhead (design value from docs/en/gpu.md;
/// must be re-measured on real hardware before any GPU enablement).
pub const GPU_MIN_MEDIA_CHUNKS: usize = 4;

/// User/agent backend preference: CLI `--backend`, MCP argument, or
/// the `AVATYPE_BACKEND` environment variable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendPreference {
    #[default]
    Auto,
    Cpu,
    Gpu,
}

impl BackendPreference {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "cpu" => Some(Self::Cpu),
            "gpu" => Some(Self::Gpu),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
        }
    }

    /// Preference from `AVATYPE_BACKEND`; invalid values are ignored
    /// (reported by callers that parse user input strictly).
    pub fn from_env() -> Self {
        std::env::var("AVATYPE_BACKEND")
            .ok()
            .and_then(|v| Self::parse(&v))
            .unwrap_or_default()
    }
}

/// What the backend would run. Dictation is streaming/latency-bound
/// and stays on CPU by design, GPU or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workload {
    Dictation,
    MediaBatch { chunks: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Apple,
    Other,
}

impl GpuVendor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Nvidia => "nvidia",
            Self::Amd => "amd",
            Self::Intel => "intel",
            Self::Apple => "apple",
            Self::Other => "other",
        }
    }

    /// PCI vendor id (Linux DRM sysfs `device/vendor`).
    pub fn from_pci_id(id: u32) -> Self {
        match id {
            0x10de => Self::Nvidia,
            0x1002 => Self::Amd,
            0x8086 => Self::Intel,
            0x106b => Self::Apple,
            _ => Self::Other,
        }
    }

    fn from_name(name: &str) -> Self {
        let n = name.to_ascii_lowercase();
        if n.contains("nvidia") || n.contains("geforce") || n.contains("quadro") {
            Self::Nvidia
        } else if n.contains("amd") || n.contains("radeon") {
            Self::Amd
        } else if n.contains("intel") {
            Self::Intel
        } else if n.contains("apple") {
            Self::Apple
        } else {
            Self::Other
        }
    }
}

/// One detected GPU. Fields are best-effort per probe source; absence
/// of a field is `None`, never invented.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GpuDevice {
    pub name: String,
    pub vendor: GpuVendor,
    pub vram_mb: Option<u64>,
    pub driver: Option<String>,
    /// Probe that found it: `nvidia-smi`, `drm-sysfs`,
    /// `system_profiler`, `win32-videocontroller`.
    pub source: String,
}

/// Outcome of one probe attempt, reported verbatim so "no GPU" is
/// distinguishable from "probe failed".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProbeAttempt {
    pub source: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GpuReport {
    pub devices: Vec<GpuDevice>,
    /// Vulkan loader library found at a standard path (presence
    /// only; never dlopened by this probe).
    pub vulkan_loader_present: bool,
    pub probes: Vec<ProbeAttempt>,
}

/// The backend a workload will actually run on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Backend {
    Cpu,
    Gpu { device_index: usize },
}

impl Backend {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu { .. } => "gpu",
        }
    }
}

/// Selection result with a stable machine-readable reason code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendChoice {
    pub backend: Backend,
    /// One of: `preference_cpu`, `dictation_stays_cpu`,
    /// `batch_too_small`, `no_gpu_detected`,
    /// `gpu_kernel_unavailable`, `gpu_selected`.
    pub reason: String,
}

/// Choose a backend. Pure function of (preference, report, workload,
/// kernel availability) so every branch is unit-testable without
/// hardware. `kernel_available` is a parameter (not read from the
/// const) precisely so tests can cover the future GPU path.
pub fn select_backend(
    pref: BackendPreference,
    report: &GpuReport,
    workload: Workload,
    kernel_available: bool,
) -> BackendChoice {
    let cpu = |reason: &str| BackendChoice {
        backend: Backend::Cpu,
        reason: reason.to_string(),
    };
    if pref == BackendPreference::Cpu {
        return cpu("preference_cpu");
    }
    if workload == Workload::Dictation {
        return cpu("dictation_stays_cpu");
    }
    if let Workload::MediaBatch { chunks } = workload {
        if chunks < GPU_MIN_MEDIA_CHUNKS && pref == BackendPreference::Auto {
            return cpu("batch_too_small");
        }
    }
    if report.devices.is_empty() {
        return cpu("no_gpu_detected");
    }
    if !kernel_available {
        return cpu("gpu_kernel_unavailable");
    }
    BackendChoice {
        backend: Backend::Gpu { device_index: 0 },
        reason: "gpu_selected".to_string(),
    }
}

/// Convenience: selection for this build.
pub fn choose(pref: BackendPreference, report: &GpuReport, workload: Workload) -> BackendChoice {
    select_backend(pref, report, workload, GPU_KERNEL_AVAILABLE)
}

// ---------------------------------------------------------------------
// Probes. All best-effort, no hard dependency, short timeouts.
// ---------------------------------------------------------------------

const PROBE_TIMEOUT: Duration = Duration::from_secs(2);

/// Run a probe command with a hard timeout; `None` on spawn failure,
/// timeout (child killed), or non-zero exit.
fn run_probe(program: &str, args: &[&str]) -> Option<String> {
    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                let out = child.wait_with_output().ok()?;
                return String::from_utf8(out.stdout).ok();
            }
            Ok(None) => {
                if start.elapsed() > PROBE_TIMEOUT {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => return None,
        }
    }
}

/// Parse `nvidia-smi --query-gpu=name,memory.total,driver_version
/// --format=csv,noheader,nounits` output.
pub fn parse_nvidia_smi(csv: &str) -> Vec<GpuDevice> {
    csv.lines()
        .filter_map(|line| {
            let mut parts = line.split(',').map(str::trim);
            let name = parts.next().filter(|s| !s.is_empty())?;
            let vram_mb = parts.next().and_then(|s| s.parse::<u64>().ok());
            let driver = parts.next().filter(|s| !s.is_empty()).map(str::to_string);
            Some(GpuDevice {
                name: name.to_string(),
                vendor: GpuVendor::Nvidia,
                vram_mb,
                driver,
                source: "nvidia-smi".to_string(),
            })
        })
        .collect()
}

/// Parse macOS `system_profiler SPDisplaysDataType` output
/// (`Chipset Model:` lines).
pub fn parse_system_profiler(text: &str) -> Vec<GpuDevice> {
    text.lines()
        .filter_map(|line| {
            let name = line.trim().strip_prefix("Chipset Model:")?.trim();
            if name.is_empty() {
                return None;
            }
            Some(GpuDevice {
                vendor: GpuVendor::from_name(name),
                name: name.to_string(),
                vram_mb: None,
                driver: None,
                source: "system_profiler".to_string(),
            })
        })
        .collect()
}

/// Parse Windows `Get-CimInstance Win32_VideoController | Select
/// Name,AdapterRAM,DriverVersion | ConvertTo-Csv -NoTypeInformation`.
pub fn parse_win32_videocontroller(csv: &str) -> Vec<GpuDevice> {
    csv.lines()
        .skip(1) // header
        .filter_map(|line| {
            let fields: Vec<String> = split_csv_line(line);
            let name = fields.first().filter(|s| !s.is_empty())?;
            let vram_mb = fields
                .get(1)
                .and_then(|s| s.parse::<u64>().ok())
                .map(|bytes| bytes / (1024 * 1024));
            let driver = fields.get(2).filter(|s| !s.is_empty()).cloned();
            Some(GpuDevice {
                vendor: GpuVendor::from_name(name),
                name: name.clone(),
                vram_mb,
                driver,
                source: "win32-videocontroller".to_string(),
            })
        })
        .collect()
}

/// Minimal CSV line splitter (quoted fields, `""` escapes) — enough
/// for PowerShell `ConvertTo-Csv` output.
fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|s| s.trim().to_string()).collect()
}

/// Linux DRM sysfs: `/sys/class/drm/card<N>/device/vendor`.
#[cfg(target_os = "linux")]
fn probe_drm_sysfs(report: &mut GpuReport) {
    let root = Path::new("/sys/class/drm");
    let entries = match std::fs::read_dir(root) {
        Ok(e) => e,
        Err(err) => {
            report.probes.push(ProbeAttempt {
                source: "drm-sysfs".into(),
                ok: false,
                detail: format!("{}: {err}", root.display()),
            });
            return;
        }
    };
    let mut found = 0usize;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        // card0, card1, ... but not card0-DP-1 connectors.
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let vendor_path = entry.path().join("device/vendor");
        let Ok(raw) = std::fs::read_to_string(&vendor_path) else {
            continue;
        };
        let id = u32::from_str_radix(raw.trim().trim_start_matches("0x"), 16).unwrap_or(0);
        let vendor = GpuVendor::from_pci_id(id);
        found += 1;
        // nvidia-smi already gave richer data for NVIDIA cards.
        if vendor == GpuVendor::Nvidia
            && report.devices.iter().any(|d| d.vendor == GpuVendor::Nvidia)
        {
            continue;
        }
        report.devices.push(GpuDevice {
            name: format!("{} GPU (PCI vendor 0x{id:04x})", vendor.as_str()),
            vendor,
            vram_mb: None,
            driver: None,
            source: "drm-sysfs".into(),
        });
    }
    report.probes.push(ProbeAttempt {
        source: "drm-sysfs".into(),
        ok: true,
        detail: format!("{found} DRM card(s)"),
    });
}

fn vulkan_loader_present() -> bool {
    const PATHS: &[&str] = &[
        "/usr/lib/libvulkan.so.1",
        "/usr/lib/x86_64-linux-gnu/libvulkan.so.1",
        "/usr/lib64/libvulkan.so.1",
        "/usr/local/lib/libvulkan.dylib",
        "/opt/homebrew/lib/libvulkan.dylib",
        "C:\\Windows\\System32\\vulkan-1.dll",
    ];
    PATHS.iter().any(|p| Path::new(p).exists())
}

/// Detect GPUs on this machine. Never fails: every probe outcome is
/// recorded in the report.
pub fn detect() -> GpuReport {
    let mut report = GpuReport {
        vulkan_loader_present: vulkan_loader_present(),
        ..Default::default()
    };

    match run_probe(
        "nvidia-smi",
        &[
            "--query-gpu=name,memory.total,driver_version",
            "--format=csv,noheader,nounits",
        ],
    ) {
        Some(csv) => {
            let devices = parse_nvidia_smi(&csv);
            report.probes.push(ProbeAttempt {
                source: "nvidia-smi".into(),
                ok: true,
                detail: format!("{} device(s)", devices.len()),
            });
            report.devices.extend(devices);
        }
        None => report.probes.push(ProbeAttempt {
            source: "nvidia-smi".into(),
            ok: false,
            detail: "not found, failed, or timed out".into(),
        }),
    }

    #[cfg(target_os = "linux")]
    probe_drm_sysfs(&mut report);

    #[cfg(target_os = "macos")]
    match run_probe("system_profiler", &["SPDisplaysDataType"]) {
        Some(text) => {
            let devices = parse_system_profiler(&text);
            report.probes.push(ProbeAttempt {
                source: "system_profiler".into(),
                ok: true,
                detail: format!("{} device(s)", devices.len()),
            });
            report.devices.extend(devices);
        }
        None => report.probes.push(ProbeAttempt {
            source: "system_profiler".into(),
            ok: false,
            detail: "failed or timed out".into(),
        }),
    }

    #[cfg(target_os = "windows")]
    match run_probe(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "Get-CimInstance Win32_VideoController | Select-Object Name,AdapterRAM,DriverVersion | ConvertTo-Csv -NoTypeInformation",
        ],
    ) {
        Some(csv) => {
            let devices = parse_win32_videocontroller(&csv);
            report.probes.push(ProbeAttempt {
                source: "win32-videocontroller".into(),
                ok: true,
                detail: format!("{} device(s)", devices.len()),
            });
            report.devices.extend(devices);
        }
        None => report.probes.push(ProbeAttempt {
            source: "win32-videocontroller".into(),
            ok: false,
            detail: "failed or timed out".into(),
        }),
    }

    report
}

// ---------------------------------------------------------------------
// Hottest kernel, specified: group-quantized linear (encoder
// projection shape). CPU reference + WGSL source, same math.
// ---------------------------------------------------------------------

/// Quantization scheme of a `.tzf` linear, mirroring
/// `tinyasr::model::Ints`: int4 codes in -8..=7 packed two per byte
/// (low nibble first) or int8 codes, one f32 scale per (row, group).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantBits {
    Int4,
    Int8,
}

/// CPU reference for the GPU kernel below: `out[m][n] =
/// sum_k act[m][k] * code[n][k] * scale[n][k/group] (+ bias[n])`.
///
/// `codes` is the raw packed byte buffer in row-major (n × k) order
/// exactly as stored in `.tzf`; `scales` is n × (k/group).
/// Returns `None` on shape mismatch. This is the equivalence oracle
/// a future GPU implementation must match on real hardware.
#[allow(clippy::too_many_arguments)] // kernel spec: mirrors the WGSL bindings
pub fn quantized_linear_reference(
    act: &[f32],
    m: usize,
    k: usize,
    codes: &[u8],
    n: usize,
    group: usize,
    bits: QuantBits,
    scales: &[f32],
    bias: Option<&[f32]>,
) -> Option<Vec<f32>> {
    if m == 0 || n == 0 || k == 0 || group == 0 || !k.is_multiple_of(group) {
        return None;
    }
    let groups = k / group;
    let code_bytes = match bits {
        QuantBits::Int4 => n.checked_mul(k)?.div_ceil(2),
        QuantBits::Int8 => n.checked_mul(k)?,
    };
    if act.len() != m.checked_mul(k)?
        || codes.len() != code_bytes
        || scales.len() != n.checked_mul(groups)?
        || bias.is_some_and(|b| b.len() != n)
    {
        return None;
    }
    let code = |row: usize, col: usize| -> i32 {
        match bits {
            QuantBits::Int4 => {
                let byte = codes[(row * k + col) / 2];
                let nibble = if col % 2 == 0 { byte & 0x0f } else { byte >> 4 };
                i32::from(nibble) - 8
            }
            QuantBits::Int8 => i32::from(codes[row * k + col] as i8),
        }
    };
    let mut out = vec![0.0f32; m * n];
    for (r, out_row) in out.chunks_exact_mut(n).enumerate() {
        let act_row = &act[r * k..(r + 1) * k];
        for (j, o) in out_row.iter_mut().enumerate() {
            let mut acc = bias.map_or(0.0, |b| b[j]);
            for g in 0..groups {
                let scale = scales[j * groups + g];
                let mut partial = 0.0f32;
                for (offset, &a) in act_row[g * group..(g + 1) * group].iter().enumerate() {
                    partial += a * code(j, g * group + offset) as f32;
                }
                acc += partial * scale;
            }
            *o = acc;
        }
    }
    Some(out)
}

/// WGSL compute shader for the int4 group-quantized linear above.
///
/// **UNTESTED ON GPU HARDWARE.** The build VM has no GPU and no WGSL
/// validator was available; this source is a correctness-first
/// specification (one invocation per output element, dequantize
/// in-kernel, nibble order matching `.tzf`: low nibble first,
/// code = nibble − 8). A production version needs tiling and
/// vectorized loads, plus on-hardware equivalence against
/// [`quantized_linear_reference`] and timing, before any use.
/// Bindings: 0 = activations f32[m*k], 1 = packed codes u32 words
/// (little-endian bytes), 2 = scales f32[n*(k/group)],
/// 3 = bias f32[n] (zeros when absent), 4 = out f32[m*n],
/// 5 = params {m, n, k, group}.
pub const QUANTIZED_LINEAR_WGSL: &str = r#"
struct Params { m: u32, n: u32, k: u32, group: u32 }
@group(0) @binding(0) var<storage, read> act: array<f32>;
@group(0) @binding(1) var<storage, read> codes: array<u32>;
@group(0) @binding(2) var<storage, read> scales: array<f32>;
@group(0) @binding(3) var<storage, read> bias: array<f32>;
@group(0) @binding(4) var<storage, read_write> out: array<f32>;
@group(0) @binding(5) var<uniform> p: Params;

fn code_at(idx: u32) -> i32 {
    // int4, two codes per byte, low nibble first, code = nibble - 8.
    let byte = (codes[idx / 8u] >> ((idx % 8u) / 2u * 8u)) & 0xffu;
    let nibble = select(byte >> 4u, byte & 0x0fu, idx % 2u == 0u);
    return i32(nibble) - 8;
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let total = p.m * p.n;
    let id = gid.x;
    if (id >= total) { return; }
    let row = id / p.n;
    let col = id % p.n;
    let groups = p.k / p.group;
    var acc = bias[col];
    for (var g = 0u; g < groups; g++) {
        var partial = 0.0;
        for (var c = g * p.group; c < (g + 1u) * p.group; c++) {
            partial += act[row * p.k + c] * f32(code_at(col * p.k + c));
        }
        acc += partial * scales[col * groups + g];
    }
    out[id] = acc;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn report_with_gpu() -> GpuReport {
        GpuReport {
            devices: vec![GpuDevice {
                name: "NVIDIA GeForce GTX 1050 Ti".into(),
                vendor: GpuVendor::Nvidia,
                vram_mb: Some(4096),
                driver: Some("550.00".into()),
                source: "nvidia-smi".into(),
            }],
            vulkan_loader_present: true,
            probes: vec![],
        }
    }

    #[test]
    fn selection_cpu_fallback_reasons() {
        let gpu = report_with_gpu();
        let none = GpuReport::default();
        // Explicit CPU preference wins over everything.
        assert_eq!(
            select_backend(
                BackendPreference::Cpu,
                &gpu,
                Workload::MediaBatch { chunks: 100 },
                true
            )
            .reason,
            "preference_cpu"
        );
        // Dictation never goes to GPU, even with kernel + device.
        let c = select_backend(BackendPreference::Gpu, &gpu, Workload::Dictation, true);
        assert_eq!(c.backend, Backend::Cpu);
        assert_eq!(c.reason, "dictation_stays_cpu");
        // Small auto batch stays CPU; explicit gpu preference does not.
        assert_eq!(
            select_backend(
                BackendPreference::Auto,
                &gpu,
                Workload::MediaBatch { chunks: 1 },
                true
            )
            .reason,
            "batch_too_small"
        );
        // No device -> CPU.
        assert_eq!(
            select_backend(
                BackendPreference::Auto,
                &none,
                Workload::MediaBatch { chunks: 100 },
                true
            )
            .reason,
            "no_gpu_detected"
        );
        // This build: device present, kernel absent -> CPU, said plainly.
        let c = choose(
            BackendPreference::Auto,
            &gpu,
            Workload::MediaBatch { chunks: 100 },
        );
        assert_eq!(c.backend, Backend::Cpu);
        assert_eq!(c.reason, "gpu_kernel_unavailable");
        // Future path is already representable.
        let c = select_backend(
            BackendPreference::Auto,
            &gpu,
            Workload::MediaBatch { chunks: 100 },
            true,
        );
        assert_eq!(c.backend, Backend::Gpu { device_index: 0 });
        assert_eq!(c.reason, "gpu_selected");
    }

    #[test]
    fn preference_parse() {
        assert_eq!(
            BackendPreference::parse("GPU"),
            Some(BackendPreference::Gpu)
        );
        assert_eq!(
            BackendPreference::parse(" cpu "),
            Some(BackendPreference::Cpu)
        );
        assert_eq!(BackendPreference::parse("tpu"), None);
    }

    #[test]
    fn parse_nvidia_smi_fixture() {
        let devices = parse_nvidia_smi("NVIDIA GeForce GTX 1050 Ti, 4096, 550.54.14\n");
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].name, "NVIDIA GeForce GTX 1050 Ti");
        assert_eq!(devices[0].vram_mb, Some(4096));
        assert_eq!(devices[0].driver.as_deref(), Some("550.54.14"));
        assert!(parse_nvidia_smi("").is_empty());
        assert!(parse_nvidia_smi("\n\n").is_empty());
    }

    #[test]
    fn parse_system_profiler_fixture() {
        let text = "Graphics/Displays:\n\n    Apple M1:\n\n      Chipset Model: Apple M1\n      Type: GPU\n";
        let devices = parse_system_profiler(text);
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].vendor, GpuVendor::Apple);
    }

    #[test]
    fn parse_win32_fixture() {
        let csv = "\"Name\",\"AdapterRAM\",\"DriverVersion\"\n\"NVIDIA GeForce GTX 1050 Ti\",\"4294967296\",\"31.0.15.3623\"\n";
        let devices = parse_win32_videocontroller(csv);
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].vendor, GpuVendor::Nvidia);
        assert_eq!(devices[0].vram_mb, Some(4096));
    }

    #[test]
    fn pci_vendor_ids() {
        assert_eq!(GpuVendor::from_pci_id(0x10de), GpuVendor::Nvidia);
        assert_eq!(GpuVendor::from_pci_id(0x1002), GpuVendor::Amd);
        assert_eq!(GpuVendor::from_pci_id(0x8086), GpuVendor::Intel);
        assert_eq!(GpuVendor::from_pci_id(0x1234), GpuVendor::Other);
    }

    /// Naive dequantize-then-multiply oracle, independent of the
    /// reference implementation's grouping loop.
    fn naive(
        act: &[f32],
        m: usize,
        k: usize,
        weights: &[f32], // dequantized n x k
        n: usize,
        bias: Option<&[f32]>,
    ) -> Vec<f32> {
        let mut out = vec![0.0; m * n];
        for r in 0..m {
            for j in 0..n {
                let mut acc = bias.map_or(0.0, |b| b[j]);
                for c in 0..k {
                    acc += act[r * k + c] * weights[j * k + c];
                }
                out[r * n + j] = acc;
            }
        }
        out
    }

    #[test]
    fn reference_matches_naive_int4_grouped() {
        // Deterministic pseudo-random fixture, no external data.
        let (m, k, n, group) = (7usize, 64usize, 13usize, 16usize);
        let mut state = 0x1234_5678u32;
        let mut next = move || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            state >> 16
        };
        let act: Vec<f32> = (0..m * k)
            .map(|_| (next() % 2000) as f32 / 1000.0 - 1.0)
            .collect();
        let codes_i: Vec<i32> = (0..n * k).map(|_| (next() % 16) as i32 - 8).collect();
        let scales: Vec<f32> = (0..n * (k / group))
            .map(|_| (next() % 100) as f32 / 500.0 + 0.001)
            .collect();
        let bias: Vec<f32> = (0..n)
            .map(|_| (next() % 100) as f32 / 100.0 - 0.5)
            .collect();
        // Pack int4: low nibble first, code + 8.
        let mut packed = vec![0u8; n * k / 2];
        for (i, pair) in codes_i.as_chunks::<2>().0.iter().enumerate() {
            packed[i] = ((pair[0] + 8) as u8) | (((pair[1] + 8) as u8) << 4);
        }
        let deq: Vec<f32> = codes_i
            .iter()
            .enumerate()
            .map(|(i, c)| *c as f32 * scales[(i / k) * (k / group) + (i % k) / group])
            .collect();
        let got = quantized_linear_reference(
            &act,
            m,
            k,
            &packed,
            n,
            group,
            QuantBits::Int4,
            &scales,
            Some(&bias),
        )
        .unwrap();
        let want = naive(&act, m, k, &deq, n, Some(&bias));
        for (g, w) in got.iter().zip(&want) {
            assert!((g - w).abs() <= 1e-4 * (1.0 + w.abs()), "got {g} want {w}");
        }
    }

    #[test]
    fn reference_matches_naive_int8_and_rejects_bad_shapes() {
        let (m, k, n, group) = (3usize, 32usize, 5usize, 32usize);
        let act = vec![0.5f32; m * k];
        let codes: Vec<u8> = (0..n * k).map(|i| (i % 7) as i8 as u8).collect();
        let scales = vec![0.25f32; n];
        let deq: Vec<f32> = codes.iter().map(|c| *c as i8 as f32 * 0.25).collect();
        let got = quantized_linear_reference(
            &act,
            m,
            k,
            &codes,
            n,
            group,
            QuantBits::Int8,
            &scales,
            None,
        )
        .unwrap();
        assert_eq!(got, naive(&act, m, k, &deq, n, None));
        // Shape mismatches are None, never panics.
        assert!(quantized_linear_reference(
            &act,
            m,
            k,
            &codes[..4],
            n,
            group,
            QuantBits::Int8,
            &scales,
            None
        )
        .is_none());
        assert!(quantized_linear_reference(
            &act,
            m,
            30,
            &codes,
            n,
            group,
            QuantBits::Int8,
            &scales,
            None
        )
        .is_none());
    }

    #[test]
    fn wgsl_shader_shape_is_the_specified_kernel() {
        // No GPU/WGSL validator in the build VM: this only pins the
        // specified interface (bindings, nibble order, entry point)
        // so accidental drift from the CPU reference is caught.
        for needle in [
            "@compute @workgroup_size(64)",
            "@binding(0)",
            "@binding(5)",
            "code = nibble - 8",
            "low nibble first",
        ] {
            assert!(QUANTIZED_LINEAR_WGSL.contains(needle), "missing {needle}");
        }
    }

    #[test]
    fn detect_never_fails_and_reports_probes() {
        let report = detect();
        assert!(!report.probes.is_empty());
        // Whatever this machine has, selection in this build is CPU.
        let choice = choose(
            BackendPreference::Auto,
            &report,
            Workload::MediaBatch { chunks: 100 },
        );
        assert_eq!(choice.backend, Backend::Cpu);
    }
}
