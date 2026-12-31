//! Media engine: inspection, metadata, audio-track discovery/extraction,
//! normalization to TinyASR's verified input (16 kHz mono), and subtitle
//! muxing, via external FFmpeg/FFprobe processes.
//!
//! Safety rules:
//! - Processes are spawned with argument arrays only — never a shell,
//!   never string interpolation of user paths into a command line.
//! - Input paths are canonicalized and must be regular files; output
//!   paths must not traverse (`..` components are rejected before
//!   canonicalization of the parent) and parents must exist.
//! - Every invocation has a timeout and a cancellation flag; the child
//!   is killed on either. Stderr is captured with a size cap.
//! - FFmpeg is an external, user/system-provided tool. It is not
//!   bundled or linked (see LICENSE_COMPATIBILITY_REPORT.md). When it
//!   is absent the caller gets a typed `ffmpeg_missing` error, and the
//!   formats actually supported depend on the user's FFmpeg build.

use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::error::{MediaError, Result};

pub const AUDIO_EXTENSIONS: &[&str] = &["wav", "mp3", "flac", "m4a", "aac", "ogg", "opus"];
pub const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mkv", "mov", "webm", "avi"];
pub const MAX_MEDIA_BYTES: u64 = 8 * 1024 * 1024 * 1024;
/// Minimum supported FFmpeg version. FFmpeg is an optional *system*
/// dependency: AvaType never bundles it and never installs it. The user
/// (or their agent, with the user's permission) installs it beforehand;
/// AvaType only detects, probes and calls the system binaries.
pub const MIN_FFMPEG_VERSION: (u32, u32, u32) = (4, 4, 0);
const STDERR_CAP: usize = 64 * 1024;

#[derive(Clone, Debug)]
pub struct MediaTools {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}

impl MediaTools {
    /// Locate ffmpeg/ffprobe: explicit env override, next to the current
    /// executable, then PATH. Typed error when absent.
    pub fn discover() -> Result<MediaTools> {
        let ffmpeg = locate("AVATYPE_FFMPEG", "ffmpeg")?;
        let ffprobe = locate("AVATYPE_FFPROBE", "ffprobe")?;
        Ok(MediaTools { ffmpeg, ffprobe })
    }

    pub fn version(&self) -> Result<String> {
        let out = run_capture(
            &self.ffmpeg,
            &["-hide_banner", "-version"],
            Duration::from_secs(15),
            &AtomicBool::new(false),
        )?;
        Ok(out.lines().next().unwrap_or("").to_string())
    }

    /// Format/codec support of *this* build, for honest capability
    /// reporting instead of advertising the full target list blindly.
    pub fn supported_extensions(&self) -> Vec<String> {
        // Demuxer presence is the practical gate; probe a generated
        // capability list from `ffmpeg -formats` once.
        let formats = run_capture(
            &self.ffmpeg,
            &["-hide_banner", "-formats"],
            Duration::from_secs(15),
            &AtomicBool::new(false),
        )
        .unwrap_or_default();
        let has = |names: &[&str]| {
            formats.lines().any(|line| {
                let mut parts = line.split_whitespace();
                let flags = parts.next().unwrap_or("");
                let name = parts.next().unwrap_or("");
                flags.contains('D') && name.split(',').any(|n| names.contains(&n))
            })
        };
        let mut out = Vec::new();
        let checks: &[(&str, &[&str])] = &[
            ("wav", &["wav"]),
            ("mp3", &["mp3"]),
            ("flac", &["flac"]),
            ("m4a", &["mov", "mp4", "m4a"]),
            ("aac", &["aac"]),
            ("ogg", &["ogg"]),
            ("opus", &["ogg", "opus"]),
            ("mp4", &["mov", "mp4"]),
            ("mkv", &["matroska", "webm"]),
            ("mov", &["mov", "mp4"]),
            ("webm", &["matroska", "webm"]),
            ("avi", &["avi"]),
        ];
        for (ext, demuxers) in checks {
            if has(demuxers) {
                out.push(ext.to_string());
            }
        }
        out
    }
}

fn validate_executable(path: &Path) -> Option<PathBuf> {
    let canonical = std::fs::canonicalize(path).ok()?;
    if !canonical.is_file() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&canonical).ok()?.permissions().mode();
        if mode & 0o111 == 0 {
            return None;
        }
    }
    Some(canonical)
}

fn locate(env_var: &str, name: &str) -> Result<PathBuf> {
    if let Ok(p) = std::env::var(env_var) {
        if !p.trim().is_empty() {
            let path = PathBuf::from(&p);
            if !path.is_absolute() {
                return Err(MediaError::FfmpegMissing(format!(
                    "{env_var} must be an absolute path to the {name} executable, got {p:?}"
                )));
            }
            return validate_executable(&path).ok_or_else(|| {
                MediaError::FfmpegMissing(format!(
                    "{env_var}={p} does not point to an executable file"
                ))
            });
        }
    }
    // Next to the current executable (user-placed, explicit), then PATH.
    // Relative or empty PATH entries and world-writable directories are
    // skipped to avoid PATH-hijack surprises.
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.to_path_buf());
        }
    }
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path_var) {
        if dir.as_os_str().is_empty() || !dir.is_absolute() {
            continue;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(meta) = std::fs::metadata(&dir) {
                if meta.permissions().mode() & 0o002 != 0 {
                    continue;
                }
            }
        }
        dirs.push(dir);
    }
    for dir in dirs {
        for cand in [dir.join(name), dir.join(format!("{name}.exe"))] {
            if let Some(found) = validate_executable(&cand) {
                return Ok(found);
            }
        }
    }
    Err(MediaError::FfmpegMissing(format!(
        "{name} not found. AvaType does not bundle FFmpeg and never installs it automatically; \
         media features use your system FFmpeg. Install it yourself, then retry:\n{}",
        install_instructions_text()
    )))
}

/// Per-OS install instructions for the system FFmpeg dependency.
/// AvaType only ever *shows* these; it never runs a package manager.
pub fn install_instructions() -> serde_json::Value {
    serde_json::json!({
        "note": "FFmpeg is an optional system dependency. AvaType does not bundle it and never installs it automatically; install it yourself (or ask your agent to, with your permission), then retry. Core voice typing and WAV transcription work without FFmpeg.",
        "minimum_version": format!("{}.{}.{}", MIN_FFMPEG_VERSION.0, MIN_FFMPEG_VERSION.1, MIN_FFMPEG_VERSION.2),
        "arch_linux": "sudo pacman -S ffmpeg",
        "debian_ubuntu": "sudo apt install ffmpeg",
        "fedora": "sudo dnf install ffmpeg",
        "macos_homebrew": "brew install ffmpeg",
        "windows_winget": "winget install Gyan.FFmpeg",
        "windows_chocolatey": "choco install ffmpeg",
        "override_env": "AVATYPE_FFMPEG=/absolute/path/to/ffmpeg AVATYPE_FFPROBE=/absolute/path/to/ffprobe",
    })
}

pub fn install_instructions_text() -> String {
    let v = install_instructions();
    format!(
        "  Arch: {} | Debian/Ubuntu: {} | Fedora: {} | macOS: {} | Windows: {} (or {})",
        v["arch_linux"].as_str().unwrap_or(""),
        v["debian_ubuntu"].as_str().unwrap_or(""),
        v["fedora"].as_str().unwrap_or(""),
        v["macos_homebrew"].as_str().unwrap_or(""),
        v["windows_winget"].as_str().unwrap_or(""),
        v["windows_chocolatey"].as_str().unwrap_or(""),
    )
}

/// Parse `ffmpeg -version` first line: "ffmpeg version 6.1.1 ..." or
/// distro variants like "ffmpeg version n7.1" / "ffmpeg version 4.4.2-0ubuntu...".
pub fn parse_ffmpeg_version(output: &str) -> Option<(u32, u32, u32)> {
    let line = output.lines().next()?;
    let after = line.split("version").nth(1)?.trim();
    let token = after.split_whitespace().next()?;
    let token = token.trim_start_matches('n');
    let mut parts = token.split(|c: char| !c.is_ascii_digit());
    let major: u32 = parts.next()?.parse().ok()?;
    let minor: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    Some((major, minor, patch))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FfmpegStatus {
    pub present: bool,
    pub bundled: bool,
    pub ffmpeg_path: Option<String>,
    pub ffprobe_path: Option<String>,
    pub version: Option<String>,
    pub version_ok: bool,
    pub minimum_version: String,
    pub supported_extensions: Vec<String>,
    pub encoders: Vec<String>,
    pub error: Option<String>,
    pub install_instructions: serde_json::Value,
}

impl MediaTools {
    pub fn from_paths(ffmpeg: PathBuf, ffprobe: PathBuf) -> MediaTools {
        MediaTools { ffmpeg, ffprobe }
    }

    /// Structured preflight: never errors, reports exactly what was
    /// found (paths, version, probed formats/encoders) or what is
    /// missing, with install instructions. Used by CLI doctor, Media
    /// Studio and the MCP capabilities resource.
    pub fn preflight() -> FfmpegStatus {
        let minimum = format!(
            "{}.{}.{}",
            MIN_FFMPEG_VERSION.0, MIN_FFMPEG_VERSION.1, MIN_FFMPEG_VERSION.2
        );
        match MediaTools::discover() {
            Ok(tools) => {
                let version_out = run_capture(
                    &tools.ffmpeg,
                    &["-hide_banner", "-version"],
                    Duration::from_secs(15),
                    &AtomicBool::new(false),
                );
                match version_out {
                    Ok(out) => {
                        let parsed = parse_ffmpeg_version(&out);
                        let version_ok = parsed.map(|v| v >= MIN_FFMPEG_VERSION).unwrap_or(false);
                        FfmpegStatus {
                            present: true,
                            bundled: false,
                            ffmpeg_path: Some(tools.ffmpeg.to_string_lossy().to_string()),
                            ffprobe_path: Some(tools.ffprobe.to_string_lossy().to_string()),
                            version: out.lines().next().map(|s| s.to_string()),
                            version_ok,
                            minimum_version: minimum.clone(),
                            supported_extensions: tools.supported_extensions(),
                            encoders: tools.encoders(),
                            error: if version_ok {
                                None
                            } else {
                                Some(format!(
                                    "FFmpeg is older than the minimum supported {minimum}; please upgrade your system FFmpeg"
                                ))
                            },
                            install_instructions: install_instructions(),
                        }
                    }
                    Err(e) => FfmpegStatus {
                        present: false,
                        bundled: false,
                        ffmpeg_path: Some(tools.ffmpeg.to_string_lossy().to_string()),
                        ffprobe_path: Some(tools.ffprobe.to_string_lossy().to_string()),
                        version: None,
                        version_ok: false,
                        minimum_version: minimum.clone(),
                        supported_extensions: Vec::new(),
                        encoders: Vec::new(),
                        error: Some(format!("ffmpeg exists but failed to run: {e}")),
                        install_instructions: install_instructions(),
                    },
                }
            }
            Err(e) => FfmpegStatus {
                present: false,
                bundled: false,
                ffmpeg_path: None,
                ffprobe_path: None,
                version: None,
                version_ok: false,
                minimum_version: minimum.clone(),
                supported_extensions: vec!["wav".to_string()],
                encoders: Vec::new(),
                error: Some(e.to_string()),
                install_instructions: install_instructions(),
            },
        }
    }

    /// Relevant encoders present in this build (probed, not assumed).
    pub fn encoders(&self) -> Vec<String> {
        let out = run_capture(
            &self.ffmpeg,
            &["-hide_banner", "-encoders"],
            Duration::from_secs(15),
            &AtomicBool::new(false),
        )
        .unwrap_or_default();
        [
            "pcm_s16le",
            "pcm_f32le",
            "mov_text",
            "srt",
            "webvtt",
            "aac",
            "libmp3lame",
            "flac",
            "libopus",
            "libvorbis",
        ]
        .iter()
        .filter(|name| {
            out.lines()
                .any(|line| line.split_whitespace().nth(1) == Some(name))
        })
        .map(|s| s.to_string())
        .collect()
    }

    pub fn require_version(&self) -> Result<()> {
        let out = run_capture(
            &self.ffmpeg,
            &["-hide_banner", "-version"],
            Duration::from_secs(15),
            &AtomicBool::new(false),
        )?;
        match parse_ffmpeg_version(&out) {
            Some(v) if v >= MIN_FFMPEG_VERSION => Ok(()),
            Some(v) => Err(MediaError::FfmpegTooOld(format!(
                "system FFmpeg {}.{}.{} is older than the minimum supported {}.{}.{}; please upgrade it (AvaType never installs it for you):\n{}",
                v.0, v.1, v.2,
                MIN_FFMPEG_VERSION.0, MIN_FFMPEG_VERSION.1, MIN_FFMPEG_VERSION.2,
                install_instructions_text()
            ))),
            None => Err(MediaError::FfmpegTooOld(format!(
                "could not parse FFmpeg version from {:?}; minimum supported is {}.{}.{}",
                out.lines().next().unwrap_or(""),
                MIN_FFMPEG_VERSION.0, MIN_FFMPEG_VERSION.1, MIN_FFMPEG_VERSION.2
            ))),
        }
    }

    pub fn require_encoder(&self, encoder: &str) -> Result<()> {
        if self.encoders().iter().any(|e| e == encoder) {
            Ok(())
        } else {
            Err(MediaError::CodecMissing(format!(
                "your system FFmpeg build lacks the {encoder} encoder this operation needs; \
                 install a fuller FFmpeg build (format support depends on your build):\n{}",
                install_instructions_text()
            )))
        }
    }
}

/// Validate an input media path: must exist, be a regular file, within
/// size limits, and (when `roots` is non-empty) inside an allowed root.
pub fn validate_input_path(path: &Path, roots: &[PathBuf]) -> Result<PathBuf> {
    if path.as_os_str().is_empty() {
        return Err(MediaError::InvalidPath("empty path".into()));
    }
    let canonical = std::fs::canonicalize(path)
        .map_err(|e| MediaError::InvalidPath(format!("cannot open {}: {e}", path.display())))?;
    let meta = std::fs::metadata(&canonical)?;
    if !meta.is_file() {
        return Err(MediaError::InvalidPath(format!(
            "{} is not a regular file",
            path.display()
        )));
    }
    if meta.len() > MAX_MEDIA_BYTES {
        return Err(MediaError::InvalidArgument(format!(
            "media file is {} bytes, over the {} byte safety limit",
            meta.len(),
            MAX_MEDIA_BYTES
        )));
    }
    check_roots(&canonical, roots)?;
    Ok(canonical)
}

/// Validate an output path: no `..` traversal components, parent must
/// exist, and (when roots are configured) the canonical parent must be
/// inside an allowed root. Refuses to overwrite unless `overwrite`.
/// Under root restriction a symlink at the output leaf itself is
/// refused outright: canonicalizing only the parent would let a
/// symlink inside the root redirect the write outside it. (A local
/// caller with no roots may still export through their own symlink.)
pub fn validate_output_path(path: &Path, roots: &[PathBuf], overwrite: bool) -> Result<PathBuf> {
    if path.as_os_str().is_empty() {
        return Err(MediaError::InvalidPath("empty output path".into()));
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(MediaError::InvalidPath(format!(
            "output path {} contains '..' traversal",
            path.display()
        )));
    }
    let file_name = path
        .file_name()
        .ok_or_else(|| MediaError::InvalidPath(format!("{} has no file name", path.display())))?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let canonical_parent = std::fs::canonicalize(parent).map_err(|e| {
        MediaError::InvalidPath(format!(
            "output directory {} does not exist: {e}",
            parent.display()
        ))
    })?;
    check_roots(&canonical_parent, roots)?;
    let out = canonical_parent.join(file_name);
    // symlink_metadata (not exists/metadata): a dangling symlink is
    // still a leaf that a write would follow to its target.
    let leaf = std::fs::symlink_metadata(&out).ok();
    if !roots.is_empty() && leaf.as_ref().is_some_and(|m| m.file_type().is_symlink()) {
        return Err(MediaError::PathNotAllowed(format!(
            "output {} is a symlink; refusing to write through it under root restriction",
            out.display()
        )));
    }
    if leaf.is_some() && !overwrite {
        return Err(MediaError::OutputExists(format!(
            "output {} already exists; pass overwrite/confirm to replace it",
            out.display()
        )));
    }
    Ok(out)
}

fn check_roots(canonical: &Path, roots: &[PathBuf]) -> Result<()> {
    if roots.is_empty() {
        return Ok(());
    }
    for root in roots {
        if let Ok(root) = std::fs::canonicalize(root) {
            if canonical == root || canonical.starts_with(&root) {
                return Ok(());
            }
        }
    }
    Err(MediaError::PathNotAllowed(format!(
        "{} is outside the allowed roots configured for this server",
        canonical.display()
    )))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamKind {
    Audio,
    Video,
    Subtitle,
    Other,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StreamInfo {
    pub index: u32,
    pub kind: StreamKind,
    pub codec: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    pub is_default: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MediaInfo {
    pub path: String,
    pub format_name: String,
    pub duration_ms: Option<u64>,
    pub size_bytes: u64,
    pub bit_rate: Option<u64>,
    pub streams: Vec<StreamInfo>,
    pub metadata: std::collections::HashMap<String, String>,
}

impl MediaInfo {
    pub fn audio_tracks(&self) -> Vec<&StreamInfo> {
        self.streams
            .iter()
            .filter(|s| s.kind == StreamKind::Audio)
            .collect()
    }
    pub fn has_video(&self) -> bool {
        self.streams.iter().any(|s| s.kind == StreamKind::Video)
    }
    /// Default audio track: disposition default, else first audio.
    pub fn default_audio_track(&self) -> Option<u32> {
        let tracks = self.audio_tracks();
        tracks
            .iter()
            .find(|s| s.is_default)
            .or_else(|| tracks.first())
            .map(|s| s.index)
    }
}

pub fn extension_of(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

pub fn is_supported_extension(ext: &str) -> bool {
    AUDIO_EXTENSIONS.contains(&ext) || VIDEO_EXTENSIONS.contains(&ext)
}

/// Inspect a media file with ffprobe (JSON output, argument array).
pub fn inspect(tools: &MediaTools, path: &Path, cancel: &AtomicBool) -> Result<MediaInfo> {
    tools.require_version()?;
    let path_str = path.to_string_lossy().to_string();
    let out = run_capture(
        &tools.ffprobe,
        &[
            "-hide_banner",
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
            "--",
            &path_str,
        ],
        Duration::from_secs(60),
        cancel,
    )
    .map_err(|e| match e {
        MediaError::ProcessFailed(m) => {
            MediaError::ProbeFailed(format!("ffprobe could not read {}: {m}", path.display()))
        }
        other => other,
    })?;
    parse_probe_json(&out, path)
}

pub fn parse_probe_json(json: &str, path: &Path) -> Result<MediaInfo> {
    let v: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| MediaError::ProbeFailed(format!("ffprobe returned invalid JSON: {e}")))?;
    let format = &v["format"];
    let duration_ms = format["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .map(|s| (s * 1000.0).round() as u64);
    let mut streams = Vec::new();
    if let Some(arr) = v["streams"].as_array() {
        for s in arr {
            let kind = match s["codec_type"].as_str().unwrap_or("") {
                "audio" => StreamKind::Audio,
                "video" => StreamKind::Video,
                "subtitle" => StreamKind::Subtitle,
                _ => StreamKind::Other,
            };
            streams.push(StreamInfo {
                index: s["index"].as_u64().unwrap_or(0) as u32,
                kind,
                codec: s["codec_name"].as_str().unwrap_or("unknown").to_string(),
                language: s["tags"]["language"].as_str().map(|x| x.to_string()),
                title: s["tags"]["title"].as_str().map(|x| x.to_string()),
                channels: s["channels"].as_u64().map(|x| x as u32),
                sample_rate: s["sample_rate"]
                    .as_str()
                    .and_then(|x| x.parse::<u32>().ok()),
                width: s["width"].as_u64().map(|x| x as u32),
                height: s["height"].as_u64().map(|x| x as u32),
                is_default: s["disposition"]["default"].as_u64().unwrap_or(0) == 1,
            });
        }
    }
    if streams.is_empty() {
        return Err(MediaError::ProbeFailed(format!(
            "no media streams found in {} (malformed or unsupported file)",
            path.display()
        )));
    }
    let mut metadata = std::collections::HashMap::new();
    if let Some(tags) = format["tags"].as_object() {
        for (k, val) in tags {
            if let Some(s) = val.as_str() {
                metadata.insert(k.clone(), s.to_string());
            }
        }
    }
    Ok(MediaInfo {
        path: path.to_string_lossy().to_string(),
        format_name: format["format_name"].as_str().unwrap_or("").to_string(),
        duration_ms,
        size_bytes: format["size"]
            .as_str()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0),
        bit_rate: format["bit_rate"]
            .as_str()
            .and_then(|s| s.parse::<u64>().ok()),
        streams,
        metadata,
    })
}

/// Extract one audio track to 16 kHz mono PCM16 WAV (TinyASR input),
/// streaming through ffmpeg with resample + channel downmix.
pub fn extract_audio_16k(
    tools: &MediaTools,
    input: &Path,
    audio_track: Option<u32>,
    output_wav: &Path,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<()> {
    tools.require_version()?;
    tools.require_encoder("pcm_s16le")?;
    let map = match audio_track {
        Some(idx) => format!("0:{idx}"),
        None => "0:a:0".to_string(),
    };
    let input_s = input.to_string_lossy().to_string();
    let output_s = output_wav.to_string_lossy().to_string();
    run_capture(
        &tools.ffmpeg,
        &[
            "-hide_banner",
            "-nostdin",
            "-v",
            "error",
            "-y",
            "-i",
            &input_s,
            "-map",
            &map,
            "-vn",
            "-ac",
            "1",
            "-ar",
            "16000",
            "-c:a",
            "pcm_s16le",
            "-f",
            "wav",
            "--",
            &output_s,
        ],
        timeout,
        cancel,
    )?;
    if !output_wav.is_file() {
        return Err(MediaError::ProcessFailed(
            "ffmpeg finished but produced no audio file".into(),
        ));
    }
    Ok(())
}

/// Stream one audio track decoded to 16 kHz mono f32 through an
/// FFmpeg pipe, invoking `on_audio` with bounded chunks (about a
/// second each) as they arrive. The whole recording is never held
/// in RAM or written to a temp file, whatever its duration.
/// Returns the total samples delivered. Cancellation, timeout and
/// callback errors kill the child; FFmpeg failure surfaces its
/// stderr tail as a typed `process_failed`.
pub fn stream_audio_16k(
    tools: &MediaTools,
    input: &Path,
    audio_track: Option<u32>,
    timeout: Duration,
    cancel: &AtomicBool,
    on_audio: &mut dyn FnMut(&[f32]) -> Result<()>,
) -> Result<u64> {
    tools.require_version()?;
    tools.require_encoder("pcm_f32le")?;
    let map = match audio_track {
        Some(idx) => format!("0:{idx}"),
        None => "0:a:0".to_string(),
    };
    let input_s = input.to_string_lossy().to_string();
    let mut child: Child = Command::new(&tools.ffmpeg)
        .args([
            "-hide_banner",
            "-nostdin",
            "-v",
            "error",
            "-i",
            &input_s,
            "-map",
            &map,
            "-vn",
            "-ac",
            "1",
            "-ar",
            "16000",
            "-c:a",
            "pcm_f32le",
            "-f",
            "f32le",
            "--",
            "pipe:1",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                MediaError::FfmpegMissing(format!(
                    "{} not found; AvaType does not bundle or auto-install FFmpeg. Install it yourself or set AVATYPE_FFMPEG/AVATYPE_FFPROBE:\n{}",
                    tools.ffmpeg.display(),
                    install_instructions_text()
                ))
            } else {
                MediaError::Io(e)
            }
        })?;
    let mut stdout_pipe = child.stdout.take().expect("stdout piped");
    let mut stderr_pipe = child.stderr.take().expect("stderr piped");
    let stderr_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let mut limited = stderr_pipe.by_ref().take(STDERR_CAP as u64);
        let _ = limited.read_to_end(&mut buf);
        buf
    });
    // Reader thread -> bounded channel, so the main loop can enforce
    // cancellation/timeout even while FFmpeg produces nothing.
    let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(4);
    let reader_thread = std::thread::spawn(move || {
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            match stdout_pipe.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
    });

    let deadline = Instant::now() + timeout;
    let mut carry: Vec<u8> = Vec::new();
    let mut total_samples: u64 = 0;
    let mut failure: Option<MediaError> = None;
    'receive: loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(bytes) => {
                carry.extend_from_slice(&bytes);
                let whole = carry.len() / 4 * 4;
                if whole == 0 {
                    continue;
                }
                let samples: Vec<f32> = carry[..whole]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|b| {
                        let v = f32::from_le_bytes(*b);
                        if v.is_finite() {
                            v.clamp(-1.0, 1.0)
                        } else {
                            0.0
                        }
                    })
                    .collect();
                carry.drain(..whole);
                total_samples += samples.len() as u64;
                if let Err(error) = on_audio(&samples) {
                    failure = Some(error);
                    break 'receive;
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if cancel.load(Ordering::Relaxed) {
                    failure = Some(MediaError::Cancelled);
                    break 'receive;
                }
                if Instant::now() > deadline {
                    failure = Some(MediaError::Timeout(format!(
                        "ffmpeg decode exceeded {}s timeout and was stopped",
                        timeout.as_secs()
                    )));
                    break 'receive;
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break 'receive,
        }
    }
    if failure.is_some() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    drop(rx);
    let _ = reader_thread.join();
    let stderr = stderr_thread.join().unwrap_or_default();
    if let Some(error) = failure {
        return Err(error);
    }
    if !status.success() {
        let tail = String::from_utf8_lossy(&stderr);
        let tail = tail.trim();
        let tail = if tail.len() > 2000 {
            &tail[tail.len() - 2000..]
        } else {
            tail
        };
        return Err(MediaError::ProcessFailed(format!(
            "ffmpeg decode exited with {status}: {tail}"
        )));
    }
    Ok(total_samples)
}

/// Subtitle encoder for an output container extension. WebM's
/// muxer accepts only WebVTT subtitles (an `srt` stream fails at
/// mux time); Matroska takes SRT; MP4-family takes mov_text.
pub fn subtitle_encoder_for_container(ext: &str) -> Result<&'static str> {
    match ext {
        "mp4" | "mov" | "m4a" => Ok("mov_text"),
        "mkv" => Ok("srt"),
        "webm" => Ok("webvtt"),
        other => Err(MediaError::UnsupportedFormat(format!(
            "subtitle muxing into .{other} is not supported (use mp4/mov/mkv/webm)"
        ))),
    }
}

/// Mux a subtitle file into a video container without re-encoding
/// audio/video. Subtitle codec chosen by output container.
pub fn mux_subtitles(
    tools: &MediaTools,
    input: &Path,
    subtitle_file: &Path,
    output: &Path,
    language: &str,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<()> {
    tools.require_version()?;
    let ext = extension_of(output);
    let sub_codec = subtitle_encoder_for_container(&ext)?;
    tools.require_encoder(sub_codec)?;
    if language.is_empty()
        || language.len() > 16
        || !language
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(MediaError::InvalidArgument(format!(
            "invalid subtitle language tag {language:?}"
        )));
    }
    let input_s = input.to_string_lossy().to_string();
    let sub_s = subtitle_file.to_string_lossy().to_string();
    let output_s = output.to_string_lossy().to_string();
    let lang_meta = format!("language={language}");
    run_capture(
        &tools.ffmpeg,
        &[
            "-hide_banner",
            "-nostdin",
            "-v",
            "error",
            "-y",
            "-i",
            &input_s,
            "-i",
            &sub_s,
            "-map",
            "0",
            "-map",
            "1:0",
            "-c",
            "copy",
            "-c:s",
            sub_codec,
            "-metadata:s:s:0",
            &lang_meta,
            "--",
            &output_s,
        ],
        timeout,
        cancel,
    )?;
    if !output.is_file() {
        return Err(MediaError::ProcessFailed(
            "ffmpeg finished but produced no muxed file".into(),
        ));
    }
    Ok(())
}

/// Run a process with an argument array, capturing stdout, capping
/// stderr, enforcing timeout + cancellation by killing the child.
pub fn run_capture(
    program: &Path,
    args: &[&str],
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<String> {
    let mut child: Child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                MediaError::FfmpegMissing(format!(
                    "{} not found; AvaType does not bundle or auto-install FFmpeg. Install it yourself or set AVATYPE_FFMPEG/AVATYPE_FFPROBE:\n{}",
                    program.display(),
                    install_instructions_text()
                ))
            } else {
                MediaError::Io(e)
            }
        })?;
    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();
    let stdout_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(p) = stdout_pipe.as_mut() {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });
    let stderr_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(p) = stderr_pipe.as_mut() {
            let mut limited = p.take(STDERR_CAP as u64);
            let _ = limited.read_to_end(&mut buf);
        }
        buf
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait()? {
            Some(status) => break status,
            None => {
                if cancel.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(MediaError::Cancelled);
                }
                if Instant::now() > deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(MediaError::Timeout(format!(
                        "{} exceeded {}s timeout and was stopped",
                        program.display(),
                        timeout.as_secs()
                    )));
                }
                std::thread::sleep(Duration::from_millis(25));
            }
        }
    };
    let stdout = stdout_thread.join().unwrap_or_default();
    let stderr = stderr_thread.join().unwrap_or_default();
    if !status.success() {
        let tail = String::from_utf8_lossy(&stderr);
        let tail = tail.trim();
        let tail = if tail.len() > 2000 {
            &tail[tail.len() - 2000..]
        } else {
            tail
        };
        return Err(MediaError::ProcessFailed(format!(
            "{} exited with {status}: {tail}",
            program.display()
        )));
    }
    Ok(String::from_utf8_lossy(&stdout).to_string())
}

/// RAII temp file that deletes itself on drop (cleanup on success,
/// failure and cancellation alike).
pub struct TempFile {
    pub path: PathBuf,
}

impl TempFile {
    pub fn new(dir: &Path, suffix: &str) -> Result<TempFile> {
        std::fs::create_dir_all(dir)?;
        let name = format!(
            "avatype-{}-{}-{}.{}",
            std::process::id(),
            crate::jobs::now_ms(),
            COUNTER.fetch_add(1, Ordering::Relaxed),
            suffix.trim_start_matches('.')
        );
        Ok(TempFile {
            path: dir.join(name),
        })
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_path_rejects_traversal() {
        let dir = std::env::temp_dir();
        assert!(validate_output_path(&dir.join("../evil.srt"), &[], true).is_err());
        assert!(validate_output_path(&dir.join("ok.srt"), &[], true).is_ok());
    }

    #[test]
    fn roots_restrict_paths() {
        let dir = std::env::temp_dir().join(format!("avatype-roots-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let inside = dir.join("a.wav");
        std::fs::write(&inside, b"RIFF").unwrap();
        assert!(validate_input_path(&inside, std::slice::from_ref(&dir)).is_ok());
        let outside_root = std::env::temp_dir().join("definitely-not-the-root-xyz");
        assert_eq!(
            validate_input_path(&inside, &[outside_root])
                .unwrap_err()
                .kind(),
            "path_not_allowed"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn probe_json_parsing() {
        let json = r#"{"streams":[
          {"index":0,"codec_name":"h264","codec_type":"video","width":1280,"height":720,"disposition":{"default":1}},
          {"index":1,"codec_name":"aac","codec_type":"audio","channels":2,"sample_rate":"48000","tags":{"language":"fa","title":"Main"},"disposition":{"default":1}},
          {"index":2,"codec_name":"aac","codec_type":"audio","channels":1,"sample_rate":"44100","tags":{"language":"en"},"disposition":{"default":0}}
        ],"format":{"format_name":"mov,mp4","duration":"12.5","size":"12345","bit_rate":"800000","tags":{"title":"Test"}}}"#;
        let info = parse_probe_json(json, Path::new("/tmp/x.mp4")).unwrap();
        assert_eq!(info.duration_ms, Some(12_500));
        assert_eq!(info.audio_tracks().len(), 2);
        assert_eq!(info.default_audio_track(), Some(1));
        assert!(info.has_video());
    }

    #[test]
    fn ffmpeg_version_parsing() {
        assert_eq!(
            parse_ffmpeg_version("ffmpeg version 6.1.1 Copyright"),
            Some((6, 1, 1))
        );
        assert_eq!(
            parse_ffmpeg_version("ffmpeg version n7.1 Copyright"),
            Some((7, 1, 0))
        );
        assert_eq!(
            parse_ffmpeg_version("ffmpeg version 4.4.2-0ubuntu0.22.04.1"),
            Some((4, 4, 2))
        );
        assert_eq!(parse_ffmpeg_version("not ffmpeg"), None);
        assert!((4, 4, 0) >= MIN_FFMPEG_VERSION);
        assert!((4, 2, 0) < MIN_FFMPEG_VERSION);
    }

    #[cfg(unix)]
    #[test]
    fn fake_old_ffmpeg_is_typed_too_old() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("avatype-fake-ffmpeg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = dir.join("ffmpeg");
        std::fs::write(&fake, "#!/bin/sh\necho 'ffmpeg version 3.4.0 Copyright'\n").unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let tools = MediaTools::from_paths(fake.clone(), fake);
        let err = tools.require_version().unwrap_err();
        assert_eq!(err.kind(), "ffmpeg_too_old");
        assert!(err.to_string().contains("pacman"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn fake_failing_ffmpeg_and_missing_codec() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("avatype-fake-ffmpeg2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = dir.join("ffmpeg");
        // New enough, but no encoders listed.
        std::fs::write(&fake, "#!/bin/sh\nif echo \"$@\" | grep -q version; then echo 'ffmpeg version 6.1.1'; else echo 'Encoders:'; fi\n").unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let tools = MediaTools::from_paths(fake.clone(), fake);
        assert!(tools.require_version().is_ok());
        let err = tools.require_encoder("mov_text").unwrap_err();
        assert_eq!(err.kind(), "codec_missing");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn subtitle_encoder_matches_container() {
        assert_eq!(subtitle_encoder_for_container("webm").unwrap(), "webvtt");
        assert_eq!(subtitle_encoder_for_container("mkv").unwrap(), "srt");
        assert_eq!(subtitle_encoder_for_container("mp4").unwrap(), "mov_text");
        assert_eq!(subtitle_encoder_for_container("mov").unwrap(), "mov_text");
        assert_eq!(
            subtitle_encoder_for_container("avi").unwrap_err().kind(),
            "unsupported_format"
        );
    }

    #[cfg(unix)]
    #[test]
    fn root_restricted_output_symlink_leaf_rejected() {
        let base = std::env::temp_dir().join(format!("avatype-symlink-{}", std::process::id()));
        let root = base.join("root");
        let outside = base.join("outside");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        let victim = outside.join("victim.srt");
        std::fs::write(&victim, "original").unwrap();
        let link = root.join("out.srt");
        std::os::unix::fs::symlink(&victim, &link).unwrap();
        // Root-restricted + overwrite: must refuse, not follow.
        let err = validate_output_path(&link, std::slice::from_ref(&root), true).unwrap_err();
        assert_eq!(err.kind(), "path_not_allowed");
        // Also without overwrite, and for a dangling symlink.
        assert!(validate_output_path(&link, std::slice::from_ref(&root), false).is_err());
        let dangling = root.join("dangling.srt");
        std::os::unix::fs::symlink(outside.join("nope.srt"), &dangling).unwrap();
        assert_eq!(
            validate_output_path(&dangling, std::slice::from_ref(&root), true)
                .unwrap_err()
                .kind(),
            "path_not_allowed"
        );
        // A plain file inside the root still validates, and an
        // existing plain file without overwrite is output_exists.
        let plain = root.join("plain.srt");
        std::fs::write(&plain, "x").unwrap();
        assert!(validate_output_path(&plain, std::slice::from_ref(&root), true).is_ok());
        assert_eq!(
            validate_output_path(&plain, std::slice::from_ref(&root), false)
                .unwrap_err()
                .kind(),
            "output_exists"
        );
        // Unrestricted local caller: their own symlink is their choice.
        assert!(validate_output_path(&link, &[], true).is_ok());
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "original");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Real mux against the system FFmpeg when present (labelled
    /// integration evidence); skips gracefully when FFmpeg or the
    /// needed encoders are absent, e.g. minimal CI images.
    #[test]
    fn webm_mux_uses_webvtt_with_real_ffmpeg() {
        let Ok(tools) = MediaTools::discover() else {
            eprintln!("skipping webm mux test: ffmpeg not found");
            return;
        };
        let encoders = tools.encoders();
        if !encoders.iter().any(|e| e == "webvtt") || !encoders.iter().any(|e| e == "libopus") {
            eprintln!("skipping webm mux test: webvtt/libopus encoder missing");
            return;
        }
        let dir = std::env::temp_dir().join(format!("avatype-webm-mux-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("in.webm");
        let subs = dir.join("subs.srt");
        let output = dir.join("out.webm");
        std::fs::write(&subs, "1\n00:00:00,000 --> 00:00:00,800\nسلام AvaType\n").unwrap();
        let made = Command::new(&tools.ffmpeg)
            .args([
                "-hide_banner",
                "-nostdin",
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1",
                "-c:a",
                "libopus",
                "--",
            ])
            .arg(&input)
            .status()
            .unwrap();
        assert!(made.success(), "fixture webm creation failed");
        mux_subtitles(
            &tools,
            &input,
            &subs,
            &output,
            "fa",
            Duration::from_secs(60),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(output.is_file() && std::fs::metadata(&output).unwrap().len() > 0);
        let info = inspect(&tools, &output, &AtomicBool::new(false)).unwrap();
        assert!(
            info.streams
                .iter()
                .any(|s| s.kind == StreamKind::Subtitle && s.codec == "webvtt"),
            "expected a webvtt subtitle stream, got {:?}",
            info.streams.iter().map(|s| &s.codec).collect::<Vec<_>>()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn malformed_probe_is_typed_error() {
        let err = parse_probe_json("{\"streams\":[]}", Path::new("/tmp/x.mp4")).unwrap_err();
        assert_eq!(err.kind(), "probe_failed");
    }
    /// Real streaming decode against the system FFmpeg when present
    /// (integration evidence): samples arrive in bounded chunks and
    /// total the file's duration; a pre-set cancel stops it typed.
    #[test]
    fn stream_decode_16k_with_real_ffmpeg() {
        let Ok(tools) = MediaTools::discover() else {
            eprintln!("skipping stream decode test: ffmpeg not found");
            return;
        };
        if !tools.encoders().iter().any(|e| e == "pcm_f32le") {
            eprintln!("skipping stream decode test: pcm_f32le missing");
            return;
        }
        let dir = std::env::temp_dir().join(format!("avatype-stream-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("tone.wav");
        let made = Command::new(&tools.ffmpeg)
            .args([
                "-hide_banner",
                "-nostdin",
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=2:sample_rate=48000",
                "-ac",
                "2",
                "--",
            ])
            .arg(&input)
            .status()
            .unwrap();
        assert!(made.success());
        let mut chunks = 0usize;
        let mut peak = 0.0f32;
        let total = stream_audio_16k(
            &tools,
            &input,
            None,
            Duration::from_secs(60),
            &AtomicBool::new(false),
            &mut |samples| {
                chunks += 1;
                assert!(samples.len() <= 64 * 1024 / 4 + 4);
                peak = peak.max(samples.iter().fold(0.0f32, |m, v| m.max(v.abs())));
                Ok(())
            },
        )
        .unwrap();
        assert!((31_000..=33_000).contains(&total), "total {total}");
        assert!(chunks >= 1 && peak > 0.1, "chunks {chunks} peak {peak}");
        // Callback error propagates and kills the child.
        let err = stream_audio_16k(
            &tools,
            &input,
            None,
            Duration::from_secs(60),
            &AtomicBool::new(false),
            &mut |_| Err(MediaError::Cancelled),
        )
        .unwrap_err();
        assert_eq!(err.kind(), "cancelled");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
