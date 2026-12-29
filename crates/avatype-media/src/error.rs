use std::fmt;

pub type Result<T> = std::result::Result<T, MediaError>;

/// Typed errors for the media/subtitle/job/service layer. Callers (CLI,
/// desktop, MCP) match on `kind()` for stable machine-readable codes.
#[derive(Debug)]
pub enum MediaError {
    InvalidArgument(String),
    /// Output path already exists and overwrite was not confirmed.
    /// Structured so shells can offer an explicit overwrite prompt
    /// instead of parsing message text.
    OutputExists(String),
    InvalidPath(String),
    PathNotAllowed(String),
    UnsupportedFormat(String),
    FfmpegMissing(String),
    FfmpegTooOld(String),
    CodecMissing(String),
    ProbeFailed(String),
    ProcessFailed(String),
    Timeout(String),
    Cancelled,
    NotFound(String),
    Translation(String),
    Core(avatype_core::Error),
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl MediaError {
    pub fn kind(&self) -> &'static str {
        match self {
            MediaError::InvalidArgument(_) => "invalid_argument",
            MediaError::OutputExists(_) => "output_exists",
            MediaError::InvalidPath(_) => "invalid_path",
            MediaError::PathNotAllowed(_) => "path_not_allowed",
            MediaError::UnsupportedFormat(_) => "unsupported_format",
            MediaError::FfmpegMissing(_) => "ffmpeg_missing",
            MediaError::FfmpegTooOld(_) => "ffmpeg_too_old",
            MediaError::CodecMissing(_) => "codec_missing",
            MediaError::ProbeFailed(_) => "probe_failed",
            MediaError::ProcessFailed(_) => "process_failed",
            MediaError::Timeout(_) => "timeout",
            MediaError::Cancelled => "cancelled",
            MediaError::NotFound(_) => "not_found",
            MediaError::Translation(_) => "translation_failed",
            MediaError::Core(_) => "core_error",
            MediaError::Io(_) => "io_error",
            MediaError::Json(_) => "json_error",
        }
    }
}

impl fmt::Display for MediaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MediaError::Cancelled => write!(f, "cancelled"),
            MediaError::Core(e) => write!(f, "{e}"),
            MediaError::Io(e) => write!(f, "io: {e}"),
            MediaError::Json(e) => write!(f, "json: {e}"),
            MediaError::InvalidArgument(m)
            | MediaError::OutputExists(m)
            | MediaError::InvalidPath(m)
            | MediaError::PathNotAllowed(m)
            | MediaError::UnsupportedFormat(m)
            | MediaError::FfmpegMissing(m)
            | MediaError::FfmpegTooOld(m)
            | MediaError::CodecMissing(m)
            | MediaError::ProbeFailed(m)
            | MediaError::ProcessFailed(m)
            | MediaError::Timeout(m)
            | MediaError::NotFound(m)
            | MediaError::Translation(m) => write!(f, "{m}"),
        }
    }
}
impl std::error::Error for MediaError {}
impl From<std::io::Error> for MediaError {
    fn from(e: std::io::Error) -> Self {
        MediaError::Io(e)
    }
}
impl From<serde_json::Error> for MediaError {
    fn from(e: serde_json::Error) -> Self {
        MediaError::Json(e)
    }
}
impl From<avatype_core::Error> for MediaError {
    fn from(e: avatype_core::Error) -> Self {
        match e {
            avatype_core::Error::Cancelled => MediaError::Cancelled,
            other => MediaError::Core(other),
        }
    }
}
impl From<String> for MediaError {
    fn from(m: String) -> Self {
        MediaError::InvalidArgument(m)
    }
}
impl From<&str> for MediaError {
    fn from(m: &str) -> Self {
        MediaError::InvalidArgument(m.to_string())
    }
}
