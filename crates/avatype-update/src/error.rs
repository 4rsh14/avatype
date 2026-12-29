//! Actionable update errors. Every variant tells the caller (and, via
//! the shell, the user) what happened and what to do next; nothing is
//! swallowed. Messages never contain URLs with query strings, rollout
//! seeds, credentials or filesystem paths from the user's home.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Check,
    Download,
    Verify,
    Install,
    Model,
    Preferences,
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Stage::Check => "update check",
            Stage::Download => "update download",
            Stage::Verify => "update verification",
            Stage::Install => "update install",
            Stage::Model => "model update",
            Stage::Preferences => "update preferences",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Metadata/preferences JSON is malformed or fails validation.
    InvalidMetadata(String),
    /// Caller supplied a bad argument (URL, version, consent, ...).
    InvalidArgument(String),
    /// Network/HTTP failure during a check or download the caller
    /// explicitly started. `retryable` distinguishes transient
    /// failures (5xx, timeout, short read) from permanent ones (404).
    Network {
        message: String,
        retryable: bool,
    },
    /// Downloaded bytes do not match the published SHA-256/size, or a
    /// signature was present and invalid. Never install after this.
    Integrity(String),
    /// Signature could not be verified (no key configured or no
    /// signature published) and policy requires verification.
    SignatureUnverified(String),
    /// Destructive action attempted without explicit confirmation.
    ConfirmationRequired(String),
    /// Download/model consent missing or smaller than the plan.
    ConsentRequired(String),
    /// State-machine transition that is not allowed from here.
    InvalidState(String),
    /// Local filesystem failure, described without private paths.
    Io(String),
    Cancelled,
}

impl Error {
    pub fn retryable(&self) -> bool {
        matches!(
            self,
            Error::Network {
                retryable: true,
                ..
            }
        )
    }

    /// Short user-facing next step, safe to show verbatim.
    pub fn action_hint(&self) -> &'static str {
        match self {
            Error::InvalidMetadata(_) => {
                "the update information was invalid; try checking again later"
            }
            Error::InvalidArgument(_) => "check the update settings and try again",
            Error::Network { retryable: true, .. } => {
                "check the connection and try again; partial downloads resume"
            }
            Error::Network { .. } => "the update could not be fetched; try again later",
            Error::Integrity(_) => {
                "the download did not match its published checksum and was discarded; download it again"
            }
            Error::SignatureUnverified(_) => {
                "this build cannot verify the update signature, so it will not install it automatically"
            }
            Error::ConfirmationRequired(_) => "confirm the action explicitly to continue",
            Error::ConsentRequired(_) => "approve the download size explicitly to continue",
            Error::InvalidState(_) => "finish or cancel the current update step first",
            Error::Io(_) => "check free disk space and folder permissions, then try again",
            Error::Cancelled => "cancelled; partial downloads can be resumed or cleaned up",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidMetadata(m) => write!(f, "invalid update metadata: {m}"),
            Error::InvalidArgument(m) => write!(f, "{m}"),
            Error::Network { message, .. } => write!(f, "{message}"),
            Error::Integrity(m) => write!(f, "integrity check failed: {m}"),
            Error::SignatureUnverified(m) => write!(f, "signature unverified: {m}"),
            Error::ConfirmationRequired(m) | Error::ConsentRequired(m) => write!(f, "{m}"),
            Error::InvalidState(m) => write!(f, "{m}"),
            Error::Io(m) => write!(f, "local file error: {m}"),
            Error::Cancelled => write!(f, "cancelled"),
        }
    }
}
impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        // Kind + OS message only; io::Error Display does not embed paths.
        Error::Io(e.to_string())
    }
}

impl From<avatype_core::Error> for Error {
    fn from(e: avatype_core::Error) -> Self {
        use avatype_core::Error as C;
        match e {
            C::Cancelled => Error::Cancelled,
            C::ModelCorrupt(m) => Error::Integrity(m),
            C::Download(m) => Error::Network {
                message: m,
                retryable: true,
            },
            C::InvalidArgument(m) | C::UnknownPack(m) => Error::InvalidArgument(m),
            other => Error::Io(other.to_string()),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
