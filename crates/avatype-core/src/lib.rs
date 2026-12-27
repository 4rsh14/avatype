//! AvaType shared core.
//!
//! Everything platform shells (desktop, Android, iOS) share: the ASR
//! abstraction over TinyASR, the verified model manager, the audio pipeline
//! helpers, text post-processing and local storage. No cloud, no account,
//! no telemetry anywhere in this crate.

pub mod audio;
pub mod manifest;
pub mod model_manager;
pub mod storage;
pub mod text;

#[cfg(feature = "tinyasr")]
pub mod engine;
pub mod languages;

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

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Json(serde_json::Error),
    Msg(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => write!(f, "io: {e}"),
            Error::Json(e) => write!(f, "json: {e}"),
            Error::Msg(m) => write!(f, "{m}"),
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
