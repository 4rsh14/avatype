//! AvaType shared core.
//!
//! Everything platform shells (desktop, Android, iOS) share: the ASR
//! abstraction over TinyASR, the verified model manager, the audio pipeline
//! helpers, text post-processing and local storage. No cloud, no account,
//! no telemetry anywhere in this crate.

pub mod audio;
pub mod codeswitch;
pub mod dictation;
pub mod format;
#[cfg(feature = "gpu-probe")]
pub mod gpu;
pub mod manifest;
pub mod model_manager;
pub mod paragraph;
pub mod perf;
pub mod registry;
pub mod session_config;
pub mod storage;
pub mod text;
pub mod text_sync;
pub mod theme;
pub mod translation;

#[cfg(feature = "tinyasr")]
pub mod engine;
pub mod languages;
pub mod long_recording;

use serde::{Deserialize, Serialize};

/// One recognized word with timestamps (seconds from audio start).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub text: String,
    pub start: f32,
    pub end: f32,
    /// Written without a space before it.
    pub join: bool,
}

/// Streaming recognition events, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Final words; they never change.
    Commit(Vec<Word>),
    /// Replaces all committed words (final formatted pass).
    Replace(Vec<Word>),
    /// Not-final words, replacing the previous Partial.
    Partial { open: Vec<Word>, tail: Vec<Word> },
    /// End-of-turn probability at a pause (diagnostics).
    Eou { at: f32, p: f32 },
}

/// Join words into display text honouring `join` and punctuation.
pub fn words_to_text(words: &[Word]) -> String {
    let mut out = String::new();
    for w in words {
        if !out.is_empty() && !w.join {
            out.push(' ');
        }
        out.push_str(&w.text);
    }
    out
}

/// ASR engine abstraction so a second engine can be added without
/// rewriting the shells. Implementations are CPU-first and offline.
pub trait AsrEngine {
    /// Language codes this loaded model can recognize.
    fn languages(&self) -> Vec<String>;
    /// Detect the spoken language among the model's languages.
    fn detect_language(&mut self, audio_16k_mono: &[f32]) -> Option<(String, f32)>;
    /// Transcribe a finished recording in exactly one language.
    fn transcribe(
        &self,
        audio_16k_mono: &[f32],
        lang: &str,
    ) -> std::result::Result<Vec<Word>, String>;
}

/// Transcribe a finished recording, resolving the language pack-aware
/// (see [`languages::resolve_language`]): an explicit language wins and is
/// validated against the loaded pack, a single-language pack needs no
/// detection, and a multilingual pack with failed detection is an error —
/// never a silent fallback to some default language.
pub fn transcribe_resolved<E: AsrEngine + ?Sized>(
    engine: &mut E,
    audio_16k_mono: &[f32],
    explicit: Option<&str>,
) -> Result<Vec<Word>> {
    validate_audio(audio_16k_mono)?;
    let pack_languages = engine.languages();
    let explicit = explicit.filter(|l| !l.is_empty() && *l != "auto");
    // Only run detection when it can change the outcome.
    let detected = if explicit.is_none() && pack_languages.len() > 1 {
        engine.detect_language(audio_16k_mono)
    } else {
        None
    };
    let lang = languages::resolve_language_confident(
        &pack_languages,
        explicit,
        detected.as_ref().map(|(l, p)| (l.as_str(), *p)),
        languages::DEFAULT_MIN_LID_CONFIDENCE,
    )?;
    engine
        .transcribe(audio_16k_mono, &lang)
        .map_err(Error::Transcription)
}

/// Reject audio the engine cannot meaningfully process.
pub fn validate_audio(audio_16k_mono: &[f32]) -> Result<()> {
    if audio_16k_mono.is_empty() {
        return Err(Error::InvalidAudio("empty audio".into()));
    }
    if audio_16k_mono.iter().any(|s| !s.is_finite()) {
        return Err(Error::InvalidAudio(
            "audio contains non-finite samples".into(),
        ));
    }
    Ok(())
}

/// Core error type. The typed variants carry stable numeric codes
/// ([`Error::code`]) shared verbatim with the C/JNI FFI error contract:
/// 0 ok, 1 invalid argument, 2 model missing, 3 model corrupt/integrity,
/// 4 download failure, 5 unsupported language, 6 engine init failure,
/// 7 invalid audio, 8 transcription failure, 9 cancelled,
/// 10 language detection failed, 11 unknown pack, 12 internal.
#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Json(serde_json::Error),
    Msg(String),
    InvalidArgument(String),
    ModelMissing(String),
    ModelCorrupt(String),
    Download(String),
    UnsupportedLanguage(String),
    EngineInit(String),
    InvalidAudio(String),
    Transcription(String),
    Cancelled,
    LanguageDetectionFailed(String),
    UnknownPack(String),
}

impl Error {
    /// Stable numeric code for the FFI error contract (see enum docs).
    pub fn code(&self) -> i32 {
        match self {
            Error::InvalidArgument(_) => 1,
            Error::ModelMissing(_) => 2,
            Error::ModelCorrupt(_) => 3,
            Error::Download(_) => 4,
            Error::UnsupportedLanguage(_) => 5,
            Error::EngineInit(_) => 6,
            Error::InvalidAudio(_) => 7,
            Error::Transcription(_) => 8,
            Error::Cancelled => 9,
            Error::LanguageDetectionFailed(_) => 10,
            Error::UnknownPack(_) => 11,
            Error::Io(e) if e.kind() == std::io::ErrorKind::NotFound => 2,
            Error::Io(_) | Error::Json(_) | Error::Msg(_) => 12,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => write!(f, "io: {e}"),
            Error::Json(e) => write!(f, "json: {e}"),
            Error::Msg(m)
            | Error::InvalidArgument(m)
            | Error::ModelMissing(m)
            | Error::ModelCorrupt(m)
            | Error::Download(m)
            | Error::UnsupportedLanguage(m)
            | Error::EngineInit(m)
            | Error::InvalidAudio(m)
            | Error::Transcription(m)
            | Error::LanguageDetectionFailed(m)
            | Error::UnknownPack(m) => write!(f, "{m}"),
            Error::Cancelled => write!(f, "cancelled"),
        }
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Json(e)
    }
}
impl From<String> for Error {
    fn from(m: String) -> Self {
        Error::Msg(m)
    }
}
impl From<&str> for Error {
    fn from(m: &str) -> Self {
        Error::Msg(m.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeEngine {
        langs: Vec<String>,
        detected: Option<String>,
    }

    impl AsrEngine for FakeEngine {
        fn languages(&self) -> Vec<String> {
            self.langs.clone()
        }
        fn detect_language(&mut self, _audio: &[f32]) -> Option<(String, f32)> {
            self.detected.clone().map(|l| (l, 0.9))
        }
        fn transcribe(&self, _audio: &[f32], lang: &str) -> std::result::Result<Vec<Word>, String> {
            Ok(vec![Word {
                text: lang.to_string(),
                start: 0.0,
                end: 1.0,
                join: false,
            }])
        }
    }

    fn fake(langs: &[&str], detected: Option<&str>) -> FakeEngine {
        FakeEngine {
            langs: langs.iter().map(|s| s.to_string()).collect(),
            detected: detected.map(|s| s.to_string()),
        }
    }

    #[test]
    fn transcribe_resolved_language_paths() {
        let audio = [0.1f32; 1600];
        // Explicit fa / en.
        let mut e = fake(&["en", "fa"], None);
        assert_eq!(
            transcribe_resolved(&mut e, &audio, Some("fa")).unwrap()[0].text,
            "fa"
        );
        assert_eq!(
            transcribe_resolved(&mut e, &audio, Some("en")).unwrap()[0].text,
            "en"
        );
        // Auto-detect success.
        let mut e = fake(&["en", "fa"], Some("en"));
        assert_eq!(
            transcribe_resolved(&mut e, &audio, Some("auto")).unwrap()[0].text,
            "en"
        );
        assert_eq!(
            transcribe_resolved(&mut e, &audio, None).unwrap()[0].text,
            "en"
        );
        // Auto-detect failure on multilingual pack: error, no fa fallback.
        let mut e = fake(&["en", "fa"], None);
        assert_eq!(
            transcribe_resolved(&mut e, &audio, None)
                .unwrap_err()
                .code(),
            10
        );
        // Single-language pack: no detection needed.
        let mut e = fake(&["de"], None);
        assert_eq!(
            transcribe_resolved(&mut e, &audio, None).unwrap()[0].text,
            "de"
        );
        // Invalid explicit language.
        let mut e = fake(&["en", "fa"], None);
        assert_eq!(
            transcribe_resolved(&mut e, &audio, Some("de"))
                .unwrap_err()
                .code(),
            5
        );
        // Invalid audio.
        let mut e = fake(&["en"], None);
        assert_eq!(
            transcribe_resolved(&mut e, &[], None).unwrap_err().code(),
            7
        );
        assert_eq!(
            transcribe_resolved(&mut e, &[f32::NAN], None)
                .unwrap_err()
                .code(),
            7
        );
    }

    #[test]
    fn error_codes_match_ffi_contract() {
        assert_eq!(Error::InvalidArgument("x".into()).code(), 1);
        assert_eq!(Error::ModelMissing("x".into()).code(), 2);
        assert_eq!(Error::ModelCorrupt("x".into()).code(), 3);
        assert_eq!(Error::Download("x".into()).code(), 4);
        assert_eq!(Error::UnsupportedLanguage("x".into()).code(), 5);
        assert_eq!(Error::EngineInit("x".into()).code(), 6);
        assert_eq!(Error::InvalidAudio("x".into()).code(), 7);
        assert_eq!(Error::Transcription("x".into()).code(), 8);
        assert_eq!(Error::Cancelled.code(), 9);
        assert_eq!(Error::LanguageDetectionFailed("x".into()).code(), 10);
        assert_eq!(Error::UnknownPack("x".into()).code(), 11);
        assert_eq!(Error::Msg("x".into()).code(), 12);
    }
}
