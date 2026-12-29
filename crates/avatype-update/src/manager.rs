//! Update Manager core: check -> download -> verify -> install
//! handoff, as an explicit state machine.
//!
//! Privacy contract: this module performs network I/O only inside
//! `check`/`download`, which the caller invokes only when the user's
//! preferences allow it (opt-in automatic check) or the user pressed
//! "check now" / approved a download. There is no background thread,
//! no telemetry and no identifier in any request beyond what HTTP
//! itself carries; the rollout seed never leaves the device.
//!
//! Integrity contract: every downloadable artifact is verified
//! against its published SHA-256 before it can be handed off.
//! Signature verification goes through [`SignatureVerifier`]; with
//! no key configured the status is honestly `UnverifiedNoKey` and
//! the default policy refuses automatic install handoff. No private
//! signing key ever lives in this repo or in a shipped bundle: the
//! release process signs, the app only holds public keys (Tauri
//! updater) or delegates to the OS/store (Android/iOS).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::error::{Error, Result, Stage};
use crate::metadata::{
    evaluate, Arch, Artifact, ArtifactFormat, Channel, CheckContext, Decision, Platform, Release,
    UpdateMetadata, MAX_METADATA_BYTES,
};
use crate::paths::{redact_url, safe_file_name, safe_join, validate_fetch_url};
use crate::preferences::UpdatePreferences;
use crate::version::Version;

// ---------------------------------------------------------------------
// Traits the shells / tests implement
// ---------------------------------------------------------------------

/// Fetches the metadata document. Implementations must enforce a
/// size cap; the manager re-checks it regardless.
pub trait MetadataFetcher {
    fn fetch(&self, url: &str) -> Result<Vec<u8>>;
}

/// Downloads `url` to `part_path`, resuming from its current length
/// when the server supports Range. Must not write more than
/// `expected_bytes`, must honour `cancel`, and must leave the
/// partial file in place on failure/cancel so a retry can resume.
pub trait ArtifactDownloader {
    fn download(
        &self,
        url: &str,
        part_path: &Path,
        expected_bytes: u64,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(u64, u64),
    ) -> Result<()>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignatureStatus {
    /// Signature present and verified against a configured key.
    Verified { algorithm: String },
    /// No signature published for this artifact.
    UnverifiedNoSignature,
    /// Signature published but this build has no key/verifier for
    /// its algorithm, so it was NOT checked. Never report this as
    /// verified.
    UnverifiedNoKey { algorithm: String },
}

impl SignatureStatus {
    pub fn is_verified(&self) -> bool {
        matches!(self, SignatureStatus::Verified { .. })
    }
    pub fn describe(&self) -> String {
        match self {
            SignatureStatus::Verified { algorithm } => {
                format!("signature verified ({algorithm})")
            }
            SignatureStatus::UnverifiedNoSignature => {
                "no signature published for this artifact".into()
            }
            SignatureStatus::UnverifiedNoKey { algorithm } => format!(
                "signature present ({algorithm}) but not verified: no public key configured in this build"
            ),
        }
    }
}

/// Verifies a detached signature over the artifact file at `path`.
/// Returning `Err(Integrity)` means the signature was checked and
/// failed: the artifact must be discarded. Returning an
/// `Unverified*` status means it could not be checked; install
/// policy then decides. Implementations hold public keys only.
pub trait SignatureVerifier {
    fn verify(&self, path: &Path, artifact: &Artifact) -> Result<SignatureStatus>;
}

/// Default verifier: no keys configured. Honest by construction —
/// it can never claim verification it did not perform. Desktop
/// builds are expected to delegate to the Tauri updater's minisign
/// verification instead (see docs), Android to the OS package
/// manager's signing-certificate check.
pub struct NoKeyVerifier;

impl SignatureVerifier for NoKeyVerifier {
    fn verify(&self, _path: &Path, artifact: &Artifact) -> Result<SignatureStatus> {
        Ok(match (&artifact.signature, &artifact.signature_algorithm) {
            (Some(_), Some(alg)) => SignatureStatus::UnverifiedNoKey {
                algorithm: alg.clone(),
            },
            _ => SignatureStatus::UnverifiedNoSignature,
        })
    }
}

// ---------------------------------------------------------------------
// HTTP implementations (ureq, same stack as model downloads)
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct HttpConfig {
    pub connect_timeout: Duration,
    pub read_timeout: Duration,
    /// Allow plain HTTP to loopback only (local development/tests).
    /// Release metadata artifact URLs are HTTPS-only regardless.
    pub allow_loopback_http: bool,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(15),
            read_timeout: Duration::from_secs(60),
            allow_loopback_http: false,
        }
    }
}

fn http_agent(config: &HttpConfig) -> Result<ureq::Agent> {
    let builder = ureq::AgentBuilder::new()
        .try_proxy_from_env(true)
        .timeout_connect(config.connect_timeout)
        .timeout_read(config.read_timeout)
        .timeout_write(config.read_timeout)
        .redirects(5);
    #[cfg(feature = "native-tls")]
    let builder = builder.tls_connector(std::sync::Arc::new(
        native_tls::TlsConnector::new().map_err(|e| Error::Network {
            message: format!("TLS setup failed: {e}"),
            retryable: false,
        })?,
    ));
    Ok(builder.build())
}

fn http_error(url: &str, e: ureq::Error) -> Error {
    match e {
        ureq::Error::Status(code, _) => Error::Network {
            message: format!("update server answered HTTP {code} for {}", redact_url(url)),
            retryable: code == 408 || code == 429 || code >= 500,
        },
        other => Error::Network {
            message: format!("could not reach {}: {other}", redact_url(url)),
            retryable: true,
        },
    }
}

/// After redirects, the final URL must still satisfy the URL policy
/// (an HTTPS URL must never silently downgrade to HTTP).
fn check_final_url(requested: &str, final_url: &str, allow_loopback_http: bool) -> Result<()> {
    validate_fetch_url(final_url, allow_loopback_http).map_err(|_| Error::Network {
        message: format!(
            "update request to {} redirected to a disallowed URL {}",
            redact_url(requested),
            redact_url(final_url)
        ),
        retryable: false,
    })
}

pub struct HttpMetadataFetcher {
    pub config: HttpConfig,
}

impl MetadataFetcher for HttpMetadataFetcher {
    fn fetch(&self, url: &str) -> Result<Vec<u8>> {
        validate_fetch_url(url, self.config.allow_loopback_http)?;
        let agent = http_agent(&self.config)?;
        let resp = agent
            .get(url)
            .set("Accept", "application/json")
            .call()
            .map_err(|e| http_error(url, e))?;
        check_final_url(url, resp.get_url(), self.config.allow_loopback_http)?;
        let mut body = Vec::new();
        resp.into_reader()
            .take((MAX_METADATA_BYTES + 1) as u64)
            .read_to_end(&mut body)
            .map_err(|e| Error::Network {
                message: format!("reading update metadata from {}: {e}", redact_url(url)),
                retryable: true,
            })?;
        if body.len() > MAX_METADATA_BYTES {
            return Err(Error::InvalidMetadata(format!(
                "metadata from {} exceeds the {MAX_METADATA_BYTES}-byte limit",
                redact_url(url)
            )));
        }
        Ok(body)
    }
}

pub struct HttpArtifactDownloader {
    pub config: HttpConfig,
}

impl ArtifactDownloader for HttpArtifactDownloader {
    fn download(
        &self,
        url: &str,
        part_path: &Path,
        expected_bytes: u64,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(u64, u64),
    ) -> Result<()> {
        validate_fetch_url(url, self.config.allow_loopback_http)?;
        let mut have = std::fs::metadata(part_path).map(|m| m.len()).unwrap_or(0);
        if have > expected_bytes {
            // Poisoned/oversized partial: never resume into it.
            std::fs::remove_file(part_path)?;
            have = 0;
        }
        if have == expected_bytes && expected_bytes > 0 {
            on_progress(have, expected_bytes);
            return Ok(());
        }
        if let Some(parent) = part_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // Never append through a symlink out of the updates folder.
        if std::fs::symlink_metadata(part_path)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            std::fs::remove_file(part_path)?;
            have = 0;
        }
        let agent = http_agent(&self.config)?;
        let mut req = agent.get(url);
        if have > 0 {
            req = req.set("Range", &format!("bytes={have}-"));
        }
        let resp = req.call().map_err(|e| http_error(url, e))?;
        check_final_url(url, resp.get_url(), self.config.allow_loopback_http)?;
        let status = resp.status();
        let resumed = if have > 0 && status == 206 {
            // The returned range must start exactly where we asked.
            let ok = resp
                .header("Content-Range")
                .and_then(|v| v.trim().strip_prefix("bytes "))
                .and_then(|r| r.split_once('-'))
                .and_then(|(start, _)| start.trim().parse::<u64>().ok())
                == Some(have);
            if !ok {
                let _ = std::fs::remove_file(part_path);
                return Err(Error::Network {
                    message: "update server answered a different byte range; partial download discarded, retry to restart".into(),
                    retryable: true,
                });
            }
            true
        } else if status == 200 {
            false // fresh body (server may have ignored Range)
        } else {
            return Err(Error::Network {
                message: format!(
                    "update server answered HTTP {status} for {}",
                    redact_url(url)
                ),
                retryable: status >= 500,
            });
        };
        let mut out = if resumed {
            std::fs::OpenOptions::new().append(true).open(part_path)?
        } else {
            std::fs::File::create(part_path)?
        };
        let mut done = if resumed { have } else { 0 };
        on_progress(done, expected_bytes);
        let mut reader = resp.into_reader();
        let mut buf = [0u8; 64 * 1024];
        loop {
            if cancel.load(Ordering::Relaxed) {
                let _ = out.flush();
                return Err(Error::Cancelled);
            }
            let n = reader.read(&mut buf).map_err(|e| Error::Network {
                message: format!("downloading update from {}: {e}", redact_url(url)),
                retryable: true,
            })?;
            if n == 0 {
                break;
            }
            done = done.saturating_add(n as u64);
            if done > expected_bytes {
                drop(out);
                let _ = std::fs::remove_file(part_path);
                return Err(Error::Integrity(format!(
                    "download from {} exceeded the published size {expected_bytes}; discarded",
                    redact_url(url)
                )));
            }
            out.write_all(&buf[..n])?;
            on_progress(done, expected_bytes);
        }
        out.flush()?;
        out.sync_all()?;
        if done < expected_bytes {
            return Err(Error::Network {
                message: format!(
                    "update download incomplete ({done}/{expected_bytes} bytes); retry to resume"
                ),
                retryable: true,
            });
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------
// State machine + manager
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate {
        current: Version,
    },
    Available {
        release: Release,
        artifact: Artifact,
    },
    RollbackAvailable {
        from: Version,
        release: Release,
        artifact: Artifact,
        reason: Option<String>,
    },
    NotOffered {
        latest: Version,
        explanation: String,
    },
    NoMatchingRelease,
    Downloading {
        version: Version,
        done: u64,
        total: u64,
    },
    Verifying {
        version: Version,
    },
    ReadyToInstall {
        release: Release,
        artifact: Artifact,
        path: PathBuf,
        signature: SignatureStatus,
    },
    /// Handed to the platform installer/store; outcome is the
    /// platform's to report, not something we fabricate here.
    HandedOff {
        version: Version,
        handoff: String,
    },
    Failed {
        stage: Stage,
        message: String,
        retryable: bool,
    },
}

impl UpdateState {
    pub fn describe(&self) -> String {
        match self {
            UpdateState::Idle => "idle".into(),
            UpdateState::Checking => "checking for updates".into(),
            UpdateState::UpToDate { current } => format!("up to date ({current})"),
            UpdateState::Available { release, .. } => {
                format!("update {} available", release.version)
            }
            UpdateState::RollbackAvailable { from, release, .. } => {
                format!("rollback from {from} to {} available", release.version)
            }
            UpdateState::NotOffered {
                latest,
                explanation,
            } => {
                format!("{latest} exists but is not offered: {explanation}")
            }
            UpdateState::NoMatchingRelease => "no release matches this platform/channel".into(),
            UpdateState::Downloading {
                version,
                done,
                total,
            } => {
                format!("downloading {version}: {done}/{total} bytes")
            }
            UpdateState::Verifying { version } => format!("verifying {version}"),
            UpdateState::ReadyToInstall {
                release, signature, ..
            } => format!(
                "{} downloaded and checksum-verified; {}",
                release.version,
                signature.describe()
            ),
            UpdateState::HandedOff { version, handoff } => {
                format!("{version} handed off: {handoff}")
            }
            UpdateState::Failed { stage, message, .. } => {
                format!("{stage} failed: {message}")
            }
        }
    }
}

/// Consent the shell collected from the user for install handoff.
/// Both flags default false; nothing installs silently.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InstallConsent {
    /// User explicitly approved installing this update.
    pub user_approved_install: bool,
    /// User explicitly approved proceeding although the signature
    /// could not be verified (only meaningful when unverified).
    pub allow_unverified_signature: bool,
}

#[derive(Clone, Debug)]
pub struct UpdateManager {
    pub current_version: Version,
    pub platform: Platform,
    pub arch: Arch,
    pub os_version: Option<String>,
    state: UpdateState,
}

impl UpdateManager {
    pub fn new(current_version: Version, platform: Platform, arch: Arch) -> Self {
        Self {
            current_version,
            platform,
            arch,
            os_version: None,
            state: UpdateState::Idle,
        }
    }

    pub fn with_os_version(mut self, os_version: Option<String>) -> Self {
        self.os_version = os_version;
        self
    }

    pub fn state(&self) -> &UpdateState {
        &self.state
    }

    fn fail<T>(&mut self, stage: Stage, error: Error) -> Result<T> {
        self.state = UpdateState::Failed {
            stage,
            message: error.to_string(),
            retryable: error.retryable(),
        };
        Err(error)
    }

    fn context(&self, prefs: &UpdatePreferences, manual: bool) -> CheckContext {
        CheckContext {
            current_version: self.current_version.clone(),
            channel: prefs.channel,
            platform: self.platform,
            arch: self.arch,
            os_version: self.os_version.clone(),
            rollout_seed: prefs.rollout_seed.clone(),
            manual,
            skipped_version: prefs.skipped(),
        }
    }

    /// Evaluate already-fetched metadata (no I/O). Used by shells
    /// that fetch through their own stack and by tests.
    pub fn evaluate_metadata(
        &mut self,
        meta: &UpdateMetadata,
        prefs: &UpdatePreferences,
        manual: bool,
    ) -> Decision {
        let decision = evaluate(meta, &self.context(prefs, manual));
        self.apply_decision(&decision);
        decision
    }

    fn apply_decision(&mut self, decision: &Decision) {
        self.state = match decision {
            Decision::UpToDate { current } => UpdateState::UpToDate {
                current: current.clone(),
            },
            Decision::UpdateAvailable { release, artifact } => UpdateState::Available {
                release: release.clone(),
                artifact: artifact.clone(),
            },
            Decision::RollbackAvailable {
                from,
                to,
                artifact,
                reason,
            } => UpdateState::RollbackAvailable {
                from: from.clone(),
                release: to.clone(),
                artifact: artifact.clone(),
                reason: reason.clone(),
            },
            Decision::NotOffered { latest, reason } => UpdateState::NotOffered {
                latest: latest.clone(),
                explanation: match reason {
                    crate::metadata::NotOfferedReason::StagedRollout { percent } => {
                        format!("staged rollout at {percent}%")
                    }
                    crate::metadata::NotOfferedReason::SkippedByUser => "skipped by user".into(),
                    crate::metadata::NotOfferedReason::MinOsVersion { required, current } => {
                        format!(
                            "requires OS {required} or newer (current: {})",
                            current.as_deref().unwrap_or("unknown")
                        )
                    }
                },
            },
            Decision::NoMatchingRelease => UpdateState::NoMatchingRelease,
        };
    }

    /// Fetch + validate + evaluate. The caller must already have
    /// established that a check is allowed (manual, or auto-check
    /// opted in and due — see `UpdatePreferences::should_auto_check`);
    /// this function never decides to run on its own.
    pub fn check(
        &mut self,
        fetcher: &dyn MetadataFetcher,
        metadata_url: &str,
        prefs: &mut UpdatePreferences,
        manual: bool,
        now_unix: u64,
    ) -> Result<Decision> {
        if matches!(
            self.state,
            UpdateState::Checking | UpdateState::Downloading { .. } | UpdateState::Verifying { .. }
        ) {
            return Err(Error::InvalidState(
                "an update check or download is already in progress".into(),
            ));
        }
        self.state = UpdateState::Checking;
        let bytes = match fetcher.fetch(metadata_url) {
            Ok(b) => b,
            Err(e) => return self.fail(Stage::Check, e),
        };
        let meta = match UpdateMetadata::parse(&bytes) {
            Ok(m) => m,
            Err(e) => return self.fail(Stage::Check, e),
        };
        let decision = self.evaluate_metadata(&meta, prefs, manual);
        prefs.record_check(now_unix, &self.current_version, &decision);
        Ok(decision)
    }

    /// Download + verify the offered artifact into `dest_dir`.
    /// Only valid from Available/RollbackAvailable. The file lands
    /// as `<name>.part` (resumable), is SHA-256-verified, signature-
    /// checked through `verifier`, and only then renamed to its
    /// final name. A checksum/signature failure discards the bytes.
    pub fn download(
        &mut self,
        downloader: &dyn ArtifactDownloader,
        verifier: &dyn SignatureVerifier,
        dest_dir: &Path,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(u64, u64),
    ) -> Result<PathBuf> {
        let (release, artifact) = match &self.state {
            UpdateState::Available { release, artifact }
            | UpdateState::RollbackAvailable {
                release, artifact, ..
            } => (release.clone(), artifact.clone()),
            other => {
                return Err(Error::InvalidState(format!(
                    "cannot download from state '{}'; check for updates first",
                    other.describe()
                )))
            }
        };
        if !artifact.format.is_downloadable() {
            return Err(Error::InvalidState(
                "this update is installed through the App Store and has no download".into(),
            ));
        }
        let expected_bytes = artifact.size_bytes.unwrap_or(0);
        let expected_sha = artifact.sha256.clone().unwrap_or_default();
        let file_name = safe_file_name(&artifact.url).unwrap_or_else(|| {
            format!(
                "avatype-{}-{}-{}.bin",
                release.version, artifact.platform, artifact.arch
            )
        });
        let final_path = safe_join(dest_dir, &file_name)?;
        let part_path = safe_join(dest_dir, &format!("{file_name}.part"))?;
        std::fs::create_dir_all(dest_dir).map_err(Error::from)?;

        // Already-downloaded final file: re-verify before trusting.
        if final_path.is_file() {
            match sha256_file(&final_path) {
                Ok(actual) if actual.eq_ignore_ascii_case(&expected_sha) => {
                    return self.finish_verify(release, artifact, final_path, verifier);
                }
                _ => {
                    // Stale/corrupt leftover: remove so it can never
                    // be mistaken for the verified artifact.
                    let _ = std::fs::remove_file(&final_path);
                }
            }
        }

        self.state = UpdateState::Downloading {
            version: release.version.clone(),
            done: 0,
            total: expected_bytes,
        };
        let version_for_progress = release.version.clone();
        let mut progress = |done: u64, total: u64| {
            on_progress(done, total);
            let _ = &version_for_progress;
        };
        if let Err(e) = downloader.download(
            &artifact.url,
            &part_path,
            expected_bytes,
            cancel,
            &mut progress,
        ) {
            // Partial .part stays for resume (except integrity
            // failures, which the downloader already discarded).
            return self.fail(Stage::Download, e);
        }

        self.state = UpdateState::Verifying {
            version: release.version.clone(),
        };
        let actual = match sha256_file(&part_path) {
            Ok(a) => a,
            Err(e) => return self.fail(Stage::Verify, e),
        };
        if !actual.eq_ignore_ascii_case(&expected_sha) {
            let _ = std::fs::remove_file(&part_path);
            return self.fail(
                Stage::Verify,
                Error::Integrity(format!(
                    "SHA-256 mismatch for {} {}: published {}, downloaded {}; file discarded",
                    artifact.platform, release.version, expected_sha, actual
                )),
            );
        }
        // Signature check on the .part before it earns its final name.
        let signature = match verifier.verify(&part_path, &artifact) {
            Ok(s) => s,
            Err(e) => {
                let _ = std::fs::remove_file(&part_path);
                return self.fail(Stage::Verify, e);
            }
        };
        if let Err(e) = atomic_replace(&part_path, &final_path) {
            return self.fail(Stage::Verify, e);
        }
        self.state = UpdateState::ReadyToInstall {
            release,
            artifact,
            path: final_path.clone(),
            signature,
        };
        Ok(final_path)
    }

    fn finish_verify(
        &mut self,
        release: Release,
        artifact: Artifact,
        path: PathBuf,
        verifier: &dyn SignatureVerifier,
    ) -> Result<PathBuf> {
        self.state = UpdateState::Verifying {
            version: release.version.clone(),
        };
        let signature = match verifier.verify(&path, &artifact) {
            Ok(s) => s,
            Err(e) => {
                let _ = std::fs::remove_file(&path);
                return self.fail(Stage::Verify, e);
            }
        };
        self.state = UpdateState::ReadyToInstall {
            release,
            artifact,
            path: path.clone(),
            signature,
        };
        Ok(path)
    }

    /// Plan the platform install handoff. Pure: executes nothing.
    /// The shell performs the returned plan through the platform's
    /// own consent UI (Tauri updater, Android package installer,
    /// App Store). Refuses without explicit user approval, and
    /// refuses unverified signatures unless the user explicitly
    /// allowed that too.
    pub fn plan_handoff(&mut self, consent: InstallConsent) -> Result<InstallHandoff> {
        // iOS: no download state; plan straight from Available, and
        // likewise from RollbackAvailable (withdrawn release): the
        // only iOS route either way is the App Store page, never an
        // invalid-state error.
        if self.platform == Platform::Ios {
            let offered = match &self.state {
                UpdateState::Available { release, artifact }
                | UpdateState::RollbackAvailable {
                    release, artifact, ..
                } => Some((release, artifact)),
                _ => None,
            };
            if let Some((release, artifact)) = offered {
                if !consent.user_approved_install {
                    return Err(Error::ConsentRequired(
                        "opening the App Store update page requires user approval".into(),
                    ));
                }
                let handoff = InstallHandoff::IosAppStore {
                    version: release.version.clone(),
                    notes: release.notes.clone(),
                    store_url: artifact.url.clone(),
                };
                self.state = UpdateState::HandedOff {
                    version: release.version.clone(),
                    handoff: handoff.describe(),
                };
                return Ok(handoff);
            }
        }
        let (release, artifact, path, signature) = match &self.state {
            UpdateState::ReadyToInstall {
                release,
                artifact,
                path,
                signature,
            } => (
                release.clone(),
                artifact.clone(),
                path.clone(),
                signature.clone(),
            ),
            other => {
                return Err(Error::InvalidState(format!(
                    "cannot install from state '{}'; download and verify first",
                    other.describe()
                )))
            }
        };
        if !consent.user_approved_install {
            return Err(Error::ConsentRequired(
                "installing an update requires explicit user approval; silent install is never performed".into(),
            ));
        }
        if !signature.is_verified() && !consent.allow_unverified_signature {
            return Err(Error::SignatureUnverified(format!(
                "{}; automatic install refused. Configure the release public key, or let the user explicitly approve an unverified install",
                signature.describe()
            )));
        }
        let handoff = plan_install(&release, &artifact, &path, &signature)?;
        self.state = UpdateState::HandedOff {
            version: release.version.clone(),
            handoff: handoff.describe(),
        };
        Ok(handoff)
    }

    /// Remove a partial download. Requires explicit confirmation;
    /// a verified ready-to-install file is not touched here.
    pub fn cleanup_partial(&self, dest_dir: &Path, file_name: &str, confirm: bool) -> Result<bool> {
        if !confirm {
            return Err(Error::ConfirmationRequired(
                "deleting a partial update download requires confirmation".into(),
            ));
        }
        let safe = safe_file_name(file_name).ok_or_else(|| {
            Error::InvalidArgument(format!("unsafe update file name {file_name:?}"))
        })?;
        let part = safe_join(dest_dir, &format!("{safe}.part"))?;
        match std::fs::remove_file(&part) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(Error::from(e)),
        }
    }
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn atomic_replace(tmp: &Path, dest: &Path) -> Result<()> {
    let mut last = None;
    for attempt in 0..5 {
        match std::fs::rename(tmp, dest) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = Some(e);
                if attempt < 4 {
                    std::thread::sleep(Duration::from_millis(50 * (attempt + 1)));
                }
            }
        }
    }
    Err(Error::from(last.expect("at least one attempt")))
}

// ---------------------------------------------------------------------
// Install handoff plans per platform
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum InstallHandoff {
    /// Desktop: hand the verified bundle + signature to the Tauri
    /// updater plugin, which re-verifies minisign against the
    /// public key in tauri.conf.json before installing. The shell
    /// must have the plugin configured (see docs); this plan alone
    /// does not install anything.
    TauriUpdater {
        version: Version,
        bundle_path: PathBuf,
        signature: Option<String>,
        target: String,
    },
    /// Desktop package formats the OS/package manager installs with
    /// its own consent UI (deb/rpm/msi/nsis/dmg/AppImage/manual).
    SystemPackage {
        version: Version,
        path: PathBuf,
        format: ArtifactFormat,
        instructions: String,
    },
    /// Android direct APK: shell must verify package id and signing
    /// certificate (installed app vs APK vs metadata) and launch
    /// the system package installer; the user confirms there.
    /// Silent install is impossible for a normal app and is never
    /// attempted. Play-distributed builds use Play In-App Updates
    /// instead (documented, store-managed, not this path).
    AndroidApk {
        version: Version,
        apk_path: PathBuf,
        package_id: String,
        expected_signing_cert_sha256: Option<String>,
        checks: Vec<String>,
    },
    /// iOS: version/notes + App Store destination only.
    IosAppStore {
        version: Version,
        notes: String,
        store_url: String,
    },
}

impl InstallHandoff {
    pub fn describe(&self) -> String {
        match self {
            InstallHandoff::TauriUpdater {
                version, target, ..
            } => {
                format!("Tauri updater handoff for {version} ({target})")
            }
            InstallHandoff::SystemPackage {
                version, format, ..
            } => {
                format!("system package handoff for {version} ({format:?})")
            }
            InstallHandoff::AndroidApk {
                version,
                package_id,
                ..
            } => {
                format!("Android package-installer handoff for {package_id} {version} (user confirms in system UI)")
            }
            InstallHandoff::IosAppStore { version, .. } => {
                format!("App Store handoff for {version}")
            }
        }
    }
}

/// Build the handoff plan for a downloaded, checksum-verified
/// artifact. Pure and total over validated metadata.
pub fn plan_install(
    release: &Release,
    artifact: &Artifact,
    path: &Path,
    signature: &SignatureStatus,
) -> Result<InstallHandoff> {
    let _ = signature; // policy enforced by the manager before planning
    match artifact.format {
        ArtifactFormat::TauriBundle => {
            let target = artifact
                .platform
                .tauri_target()
                .ok_or_else(|| {
                    Error::InvalidArgument(
                        "Tauri updater bundles are desktop-only".into(),
                    )
                })?;
            Ok(InstallHandoff::TauriUpdater {
                version: release.version.clone(),
                bundle_path: path.to_path_buf(),
                signature: artifact.signature.clone(),
                target: format!("{target}-{}", artifact.arch.tauri_arch()),
            })
        }
        ArtifactFormat::Apk => {
            let package_id = artifact.package_id.clone().ok_or_else(|| {
                Error::InvalidMetadata("apk artifact without package_id".into())
            })?;
            Ok(InstallHandoff::AndroidApk {
                version: release.version.clone(),
                apk_path: path.to_path_buf(),
                package_id,
                expected_signing_cert_sha256: artifact.signing_cert_sha256.clone(),
                checks: vec![
                    "verify APK package id matches the installed app".into(),
                    "verify APK signing certificate matches the installed app (and metadata fingerprint when present)".into(),
                    "verify APK versionCode is greater than the installed versionCode".into(),
                    "launch the system package installer and let the user confirm; never install silently".into(),
                ],
            })
        }
        ArtifactFormat::AppStore => Ok(InstallHandoff::IosAppStore {
            version: release.version.clone(),
            notes: release.notes.clone(),
            store_url: artifact.url.clone(),
        }),
        format => Ok(InstallHandoff::SystemPackage {
            version: release.version.clone(),
            path: path.to_path_buf(),
            format,
            instructions: match format {
                ArtifactFormat::AppImage => {
                    "replace the current AppImage with the downloaded file (keep the old one until the new one launches)".into()
                }
                ArtifactFormat::Deb | ArtifactFormat::Rpm => {
                    "install with the system package manager, which shows its own confirmation".into()
                }
                ArtifactFormat::Msi | ArtifactFormat::Nsis => {
                    "run the installer; Windows shows its own confirmation/UAC prompt".into()
                }
                ArtifactFormat::Dmg => {
                    "open the disk image and replace the app in Applications; Gatekeeper verifies signing/notarization".into()
                }
                _ => "install manually from the downloaded file".into(),
            },
        }),
    }
}

// ---------------------------------------------------------------------
// Tauri updater compatibility
// ---------------------------------------------------------------------

/// Render one release as a Tauri v2 updater static-endpoint document
/// (`latest.json`): `{version, notes, pub_date, platforms:
/// {"linux-x86_64": {signature, url}, ...}}`. Only desktop
/// `tauri_bundle` artifacts are included, and every included
/// artifact must carry its minisign signature — Tauri refuses
/// unsigned bundles, and so does this generator. The release
/// process publishes this file; the desktop shell points the Tauri
/// updater plugin at it once the plugin + public key are configured
/// (release-side setup in docs/en/updates.md).
pub fn to_tauri_updater_json(release: &Release) -> Result<String> {
    let mut platforms = serde_json::Map::new();
    for artifact in &release.artifacts {
        if artifact.format != ArtifactFormat::TauriBundle {
            continue;
        }
        let Some(target) = artifact.platform.tauri_target() else {
            continue;
        };
        let signature = artifact.signature.as_deref().ok_or_else(|| {
            Error::SignatureUnverified(format!(
                "Tauri updater bundle for {}/{} has no minisign signature; sign it with the release key before publishing",
                artifact.platform, artifact.arch
            ))
        })?;
        if artifact.signature_algorithm.as_deref() != Some("minisign") {
            return Err(Error::SignatureUnverified(format!(
                "Tauri updater bundle for {}/{} signature_algorithm must be \"minisign\"",
                artifact.platform, artifact.arch
            )));
        }
        platforms.insert(
            format!("{target}-{}", artifact.arch.tauri_arch()),
            serde_json::json!({
                "signature": signature,
                "url": artifact.url,
            }),
        );
    }
    if platforms.is_empty() {
        return Err(Error::InvalidArgument(format!(
            "release {} has no desktop tauri_bundle artifacts",
            release.version
        )));
    }
    let doc = serde_json::json!({
        "version": release.version.to_string(),
        "notes": release.notes,
        "pub_date": rfc3339_utc(release.published_at_unix),
        "platforms": platforms,
    });
    serde_json::to_string_pretty(&doc)
        .map_err(|e| Error::Io(format!("serialize Tauri updater JSON: {e}")))
}

/// Unix seconds -> RFC 3339 UTC ("2026-01-01T00:00:00Z"), no chrono.
pub fn rfc3339_utc(unix: u64) -> String {
    let days = (unix / 86_400) as i64;
    let secs = unix % 86_400;
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

// Re-exported for shells that only need the channel type here.
pub type UpdateChannel = Channel;
pub type UpdateArch = Arch;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::tests::*;
    use std::sync::atomic::AtomicUsize;

    struct MockFetcher {
        body: Vec<u8>,
        calls: AtomicUsize,
    }
    impl MetadataFetcher for MockFetcher {
        fn fetch(&self, _url: &str) -> Result<Vec<u8>> {
            self.calls.fetch_add(1, Ordering::Relaxed);
            Ok(self.body.clone())
        }
    }

    struct MockDownloader {
        payload: Vec<u8>,
        calls: AtomicUsize,
    }
    impl ArtifactDownloader for MockDownloader {
        fn download(
            &self,
            _url: &str,
            part_path: &Path,
            expected_bytes: u64,
            cancel: &AtomicBool,
            on_progress: &mut dyn FnMut(u64, u64),
        ) -> Result<()> {
            self.calls.fetch_add(1, Ordering::Relaxed);
            if cancel.load(Ordering::Relaxed) {
                return Err(Error::Cancelled);
            }
            if let Some(parent) = part_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            // Resume-aware mock: append only the missing tail.
            let have = std::fs::metadata(part_path).map(|m| m.len()).unwrap_or(0) as usize;
            let mut out = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(part_path)?;
            out.write_all(&self.payload[have.min(self.payload.len())..])?;
            on_progress(self.payload.len() as u64, expected_bytes);
            Ok(())
        }
    }

    struct AcceptingVerifier;
    impl SignatureVerifier for AcceptingVerifier {
        fn verify(&self, _path: &Path, artifact: &Artifact) -> Result<SignatureStatus> {
            Ok(SignatureStatus::Verified {
                algorithm: artifact
                    .signature_algorithm
                    .clone()
                    .unwrap_or_else(|| "test".into()),
            })
        }
    }

    struct RejectingVerifier;
    impl SignatureVerifier for RejectingVerifier {
        fn verify(&self, _path: &Path, _artifact: &Artifact) -> Result<SignatureStatus> {
            Err(Error::Integrity("signature does not verify".into()))
        }
    }

    fn payload() -> Vec<u8> {
        b"fake avatype update payload".to_vec()
    }

    fn payload_sha() -> String {
        Sha256::digest(payload())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn meta_with_payload(extra_artifact: &str) -> Vec<u8> {
        let artifact = format!(
            r#"{{"platform":"linux","arch":"x86_64","format":"app_image","url":"https://example.test/AvaType.AppImage","size_bytes":{},"sha256":"{}"{extra_artifact}}}"#,
            payload().len(),
            payload_sha()
        );
        meta_json(&[release_json("0.4.0", "stable", &artifact, "")])
    }

    fn manager() -> UpdateManager {
        UpdateManager::new(
            Version::parse("0.3.0").unwrap(),
            Platform::Linux,
            Arch::X86_64,
        )
    }

    fn temp_dir(tag: &str) -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "avatype-update-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn check_download_verify_handoff_flow() {
        let dir = temp_dir("flow");
        let fetcher = MockFetcher {
            body: meta_with_payload(r#","signature":"c2ln","signature_algorithm":"minisign""#),
            calls: AtomicUsize::new(0),
        };
        let mut mgr = manager();
        let mut prefs = UpdatePreferences::default();
        // No check happens until the caller invokes it.
        assert_eq!(fetcher.calls.load(Ordering::Relaxed), 0);
        let decision = mgr
            .check(
                &fetcher,
                "https://example.test/updates.json",
                &mut prefs,
                true,
                100,
            )
            .unwrap();
        assert!(decision.is_update());
        assert_eq!(prefs.last_check_unix, Some(100));
        assert_eq!(prefs.last_seen_version.as_deref(), Some("0.4.0"));

        let downloader = MockDownloader {
            payload: payload(),
            calls: AtomicUsize::new(0),
        };
        let cancel = AtomicBool::new(false);
        let path = mgr
            .download(
                &downloader,
                &AcceptingVerifier,
                &dir,
                &cancel,
                &mut |_, _| {},
            )
            .unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), payload());
        assert!(matches!(mgr.state(), UpdateState::ReadyToInstall { .. }));

        // No consent -> no handoff. Consent -> plan, nothing executed.
        assert!(matches!(
            mgr.plan_handoff(InstallConsent::default()),
            Err(Error::ConsentRequired(_))
        ));
        let handoff = mgr
            .plan_handoff(InstallConsent {
                user_approved_install: true,
                allow_unverified_signature: false,
            })
            .unwrap();
        assert!(matches!(handoff, InstallHandoff::SystemPackage { .. }));
        assert!(matches!(mgr.state(), UpdateState::HandedOff { .. }));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unverified_signature_blocks_handoff_by_default() {
        let dir = temp_dir("unverified");
        let fetcher = MockFetcher {
            body: meta_with_payload(""), // unsigned artifact
            calls: AtomicUsize::new(0),
        };
        let mut mgr = manager();
        let mut prefs = UpdatePreferences::default();
        mgr.check(&fetcher, "https://example.test/u.json", &mut prefs, true, 1)
            .unwrap();
        let downloader = MockDownloader {
            payload: payload(),
            calls: AtomicUsize::new(0),
        };
        mgr.download(
            &downloader,
            &NoKeyVerifier,
            &dir,
            &AtomicBool::new(false),
            &mut |_, _| {},
        )
        .unwrap();
        // Honest status, blocked handoff.
        match mgr.state() {
            UpdateState::ReadyToInstall { signature, .. } => {
                assert_eq!(*signature, SignatureStatus::UnverifiedNoSignature);
                assert!(!signature.is_verified());
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            mgr.plan_handoff(InstallConsent {
                user_approved_install: true,
                allow_unverified_signature: false,
            }),
            Err(Error::SignatureUnverified(_))
        ));
        // Explicit user allowance unblocks (shell must ask clearly).
        assert!(mgr
            .plan_handoff(InstallConsent {
                user_approved_install: true,
                allow_unverified_signature: true,
            })
            .is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn checksum_and_signature_failures_discard_bytes() {
        let dir = temp_dir("integrity");
        // Wrong payload vs published sha.
        let fetcher = MockFetcher {
            body: meta_with_payload(""),
            calls: AtomicUsize::new(0),
        };
        let mut mgr = manager();
        let mut prefs = UpdatePreferences::default();
        mgr.check(&fetcher, "https://example.test/u.json", &mut prefs, true, 1)
            .unwrap();
        let bad = MockDownloader {
            payload: b"tampered payload of same-ish size".to_vec(),
            calls: AtomicUsize::new(0),
        };
        let err = mgr
            .download(
                &bad,
                &NoKeyVerifier,
                &dir,
                &AtomicBool::new(false),
                &mut |_, _| {},
            )
            .unwrap_err();
        assert!(matches!(err, Error::Integrity(_)));
        assert!(matches!(
            mgr.state(),
            UpdateState::Failed {
                stage: Stage::Verify,
                ..
            }
        ));
        assert!(!dir.join("AvaType.AppImage").exists());
        assert!(!dir.join("AvaType.AppImage.part").exists());

        // Good checksum, signature checked and invalid: also discarded.
        let mut mgr = manager();
        mgr.check(&fetcher, "https://example.test/u.json", &mut prefs, true, 2)
            .unwrap();
        let good = MockDownloader {
            payload: payload(),
            calls: AtomicUsize::new(0),
        };
        let err = mgr
            .download(
                &good,
                &RejectingVerifier,
                &dir,
                &AtomicBool::new(false),
                &mut |_, _| {},
            )
            .unwrap_err();
        assert!(matches!(err, Error::Integrity(_)));
        assert!(!dir.join("AvaType.AppImage").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn state_machine_rejects_illegal_transitions() {
        let dir = temp_dir("states");
        let mut mgr = manager();
        let downloader = MockDownloader {
            payload: payload(),
            calls: AtomicUsize::new(0),
        };
        // Download before check.
        assert!(matches!(
            mgr.download(
                &downloader,
                &NoKeyVerifier,
                &dir,
                &AtomicBool::new(false),
                &mut |_, _| {}
            ),
            Err(Error::InvalidState(_))
        ));
        // Handoff before download.
        assert!(matches!(
            mgr.plan_handoff(InstallConsent {
                user_approved_install: true,
                allow_unverified_signature: true,
            }),
            Err(Error::InvalidState(_))
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancelled_download_keeps_partial_for_resume() {
        let dir = temp_dir("resume");
        std::fs::write(dir.join("AvaType.AppImage.part"), &payload()[..10]).unwrap();
        let fetcher = MockFetcher {
            body: meta_with_payload(""),
            calls: AtomicUsize::new(0),
        };
        let mut mgr = manager();
        let mut prefs = UpdatePreferences::default();
        mgr.check(&fetcher, "https://example.test/u.json", &mut prefs, true, 1)
            .unwrap();
        let downloader = MockDownloader {
            payload: payload(),
            calls: AtomicUsize::new(0),
        };
        // Cancelled: partial remains, state reports failure honestly.
        let cancel = AtomicBool::new(true);
        assert!(matches!(
            mgr.download(&downloader, &NoKeyVerifier, &dir, &cancel, &mut |_, _| {}),
            Err(Error::Cancelled)
        ));
        assert_eq!(
            std::fs::read(dir.join("AvaType.AppImage.part")).unwrap(),
            &payload()[..10]
        );
        // Cleanup needs confirmation.
        assert!(matches!(
            mgr.cleanup_partial(&dir, "AvaType.AppImage", false),
            Err(Error::ConfirmationRequired(_))
        ));
        // Resume completes from the partial (mock appends the tail).
        let mut mgr = manager();
        mgr.check(&fetcher, "https://example.test/u.json", &mut prefs, true, 2)
            .unwrap();
        let path = mgr
            .download(
                &downloader,
                &NoKeyVerifier,
                &dir,
                &AtomicBool::new(false),
                &mut |_, _| {},
            )
            .unwrap();
        assert_eq!(std::fs::read(path).unwrap(), payload());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ios_handoff_is_store_only() {
        let meta = UpdateMetadata::parse(&meta_json(&[release_json(
            "0.4.0",
            "stable",
            &artifact_json("ios", "aarch64", "app_store"),
            "",
        )]))
        .unwrap();
        let mut mgr = UpdateManager::new(
            Version::parse("0.3.0").unwrap(),
            Platform::Ios,
            Arch::Aarch64,
        );
        let prefs = UpdatePreferences::default();
        assert!(mgr.evaluate_metadata(&meta, &prefs, true).is_update());
        // No download exists for iOS.
        let dir = temp_dir("ios");
        let downloader = MockDownloader {
            payload: payload(),
            calls: AtomicUsize::new(0),
        };
        assert!(mgr
            .download(
                &downloader,
                &NoKeyVerifier,
                &dir,
                &AtomicBool::new(false),
                &mut |_, _| {}
            )
            .is_err());
        assert_eq!(downloader.calls.load(Ordering::Relaxed), 0);
        match mgr
            .plan_handoff(InstallConsent {
                user_approved_install: true,
                allow_unverified_signature: false,
            })
            .unwrap()
        {
            InstallHandoff::IosAppStore { store_url, .. } => {
                assert!(store_url.starts_with("https://apps.apple.com/"));
            }
            other => panic!("{other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ios_rollback_handoff_is_app_store_not_invalid_state() {
        // Running the withdrawn 0.4.0; rollback to 0.3.0 is offered.
        // On iOS the handoff must still be the App Store page.
        let meta = UpdateMetadata::parse(&meta_json(&[
            release_json(
                "0.3.0",
                "stable",
                &artifact_json("ios", "aarch64", "app_store"),
                "",
            ),
            release_json(
                "0.4.0",
                "stable",
                &artifact_json("ios", "aarch64", "app_store"),
                r#","withdrawn":true,"rollback":{"to_version":"0.3.0","reason":"crash on startup"}"#,
            ),
        ]))
        .unwrap();
        let mut mgr = UpdateManager::new(
            Version::parse("0.4.0").unwrap(),
            Platform::Ios,
            Arch::Aarch64,
        );
        let prefs = UpdatePreferences::default();
        assert!(matches!(
            mgr.evaluate_metadata(&meta, &prefs, true),
            Decision::RollbackAvailable { .. }
        ));
        // Consent is still required first.
        assert!(mgr.plan_handoff(InstallConsent::default()).is_err());
        match mgr
            .plan_handoff(InstallConsent {
                user_approved_install: true,
                allow_unverified_signature: false,
            })
            .unwrap()
        {
            InstallHandoff::IosAppStore {
                version, store_url, ..
            } => {
                assert_eq!(version.to_string(), "0.3.0");
                assert!(store_url.starts_with("https://apps.apple.com/"));
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(mgr.state(), UpdateState::HandedOff { .. }));
    }

    #[test]
    fn android_handoff_carries_package_checks() {
        let artifact = format!(
            r#"{{"platform":"android","arch":"aarch64","format":"apk","url":"https://example.test/avatype.apk","size_bytes":{},"sha256":"{}","package_id":"app.avatype","signing_cert_sha256":"{}"}}"#,
            payload().len(),
            payload_sha(),
            "b".repeat(64)
        );
        let meta = UpdateMetadata::parse(&meta_json(&[release_json(
            "0.4.0", "stable", &artifact, "",
        )]))
        .unwrap();
        let mut mgr = UpdateManager::new(
            Version::parse("0.3.0").unwrap(),
            Platform::Android,
            Arch::Aarch64,
        );
        let prefs = UpdatePreferences::default();
        mgr.evaluate_metadata(&meta, &prefs, true);
        let dir = temp_dir("android");
        let downloader = MockDownloader {
            payload: payload(),
            calls: AtomicUsize::new(0),
        };
        mgr.download(
            &downloader,
            &NoKeyVerifier,
            &dir,
            &AtomicBool::new(false),
            &mut |_, _| {},
        )
        .unwrap();
        match mgr
            .plan_handoff(InstallConsent {
                user_approved_install: true,
                allow_unverified_signature: true,
            })
            .unwrap()
        {
            InstallHandoff::AndroidApk {
                package_id,
                expected_signing_cert_sha256,
                checks,
                ..
            } => {
                assert_eq!(package_id, "app.avatype");
                assert_eq!(
                    expected_signing_cert_sha256.as_deref(),
                    Some("b".repeat(64).as_str())
                );
                assert!(checks.iter().any(|c| c.contains("never install silently")));
            }
            other => panic!("{other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tauri_updater_json_generation() {
        let artifact = format!(
            r#"{{"platform":"linux","arch":"x86_64","format":"tauri_bundle","url":"https://example.test/AvaType.AppImage.tar.gz","size_bytes":10,"sha256":"{}","signature":"dW50cnVzdGVkIGNvbW1lbnQ6","signature_algorithm":"minisign"}}"#,
            sha()
        );
        let meta = UpdateMetadata::parse(&meta_json(&[release_json(
            "0.4.0", "stable", &artifact, "",
        )]))
        .unwrap();
        let json = to_tauri_updater_json(&meta.releases[0]).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["version"], "0.4.0");
        assert_eq!(value["pub_date"], "2026-01-01T00:00:00Z");
        assert_eq!(
            value["platforms"]["linux-x86_64"]["url"],
            "https://example.test/AvaType.AppImage.tar.gz"
        );
        assert!(value["platforms"]["linux-x86_64"]["signature"].is_string());

        // Unsigned Tauri bundle: generator refuses, like Tauri would.
        let unsigned = format!(
            r#"{{"platform":"linux","arch":"x86_64","format":"tauri_bundle","url":"https://example.test/a.tar.gz","size_bytes":10,"sha256":"{}"}}"#,
            sha()
        );
        let meta = UpdateMetadata::parse(&meta_json(&[release_json(
            "0.4.0", "stable", &unsigned, "",
        )]))
        .unwrap();
        assert!(matches!(
            to_tauri_updater_json(&meta.releases[0]),
            Err(Error::SignatureUnverified(_))
        ));
        assert_eq!(rfc3339_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339_utc(1767225600), "2026-01-01T00:00:00Z");
    }

    #[test]
    fn http_fetcher_rejects_plain_http_without_network() {
        let fetcher = HttpMetadataFetcher {
            config: HttpConfig::default(),
        };
        assert!(fetcher.fetch("http://example.test/u.json").is_err());
        assert!(fetcher.fetch("file:///etc/passwd").is_err());
    }
}
