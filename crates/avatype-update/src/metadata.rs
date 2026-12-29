//! Update metadata format, parser/validator and the pure decision
//! logic (channel/platform/arch/min-OS matching, staged-rollout
//! bucketing, rollback/withdrawn handling).
//!
//! The metadata document is a small JSON file the release process
//! publishes next to the artifacts (see docs/en/updates.md for the
//! format example). It is *data*, never instructions: every field is
//! validated here before it can drive a download, artifact URLs must
//! be HTTPS, and a SHA-256 is mandatory for every downloadable
//! artifact. Nothing in this module performs I/O.

use std::cmp::Ordering;
use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::paths::validate_fetch_url;
use crate::version::{cmp_os_version, Version};

pub const METADATA_SCHEMA_VERSION: u32 = 1;
/// Sanity caps: reject nonsense/hostile metadata, never real releases.
pub const MAX_METADATA_BYTES: usize = 1024 * 1024;
pub const MAX_RELEASES: usize = 64;
pub const MAX_ARTIFACTS_PER_RELEASE: usize = 32;
pub const MAX_NOTES_CHARS: usize = 20_000;
pub const MAX_ARTIFACT_BYTES: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Stable,
    Beta,
    Nightly,
}

impl Channel {
    /// Channels a user on `self` may be offered: beta users also get
    /// stable, nightly users get everything, stable users only stable.
    pub fn accepts(self, release_channel: Channel) -> bool {
        match self {
            Channel::Stable => release_channel == Channel::Stable,
            Channel::Beta => matches!(release_channel, Channel::Stable | Channel::Beta),
            Channel::Nightly => true,
        }
    }

    pub fn parse(s: &str) -> Result<Channel> {
        match s {
            "stable" => Ok(Channel::Stable),
            "beta" => Ok(Channel::Beta),
            "nightly" => Ok(Channel::Nightly),
            other => Err(Error::InvalidArgument(format!(
                "unknown update channel {other:?}; use stable, beta or nightly"
            ))),
        }
    }
}

impl std::fmt::Display for Channel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Channel::Stable => "stable",
            Channel::Beta => "beta",
            Channel::Nightly => "nightly",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Linux,
    Windows,
    Macos,
    Android,
    Ios,
}

impl Platform {
    pub fn parse(s: &str) -> Result<Platform> {
        match s.to_ascii_lowercase().as_str() {
            "linux" => Ok(Platform::Linux),
            "windows" => Ok(Platform::Windows),
            "macos" | "darwin" => Ok(Platform::Macos),
            "android" => Ok(Platform::Android),
            "ios" => Ok(Platform::Ios),
            other => Err(Error::InvalidArgument(format!(
                "unknown platform {other:?}; use linux, windows, macos, android or ios"
            ))),
        }
    }

    /// Platform of the running binary, when known at compile time.
    pub fn current() -> Option<Platform> {
        if cfg!(target_os = "linux") {
            Some(Platform::Linux)
        } else if cfg!(target_os = "windows") {
            Some(Platform::Windows)
        } else if cfg!(target_os = "macos") {
            Some(Platform::Macos)
        } else if cfg!(target_os = "android") {
            Some(Platform::Android)
        } else if cfg!(target_os = "ios") {
            Some(Platform::Ios)
        } else {
            None
        }
    }

    /// Tauri updater `{{target}}` name for desktop platforms.
    pub fn tauri_target(self) -> Option<&'static str> {
        match self {
            Platform::Linux => Some("linux"),
            Platform::Windows => Some("windows"),
            Platform::Macos => Some("darwin"),
            Platform::Android | Platform::Ios => None,
        }
    }
}

impl std::fmt::Display for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Platform::Linux => "linux",
            Platform::Windows => "windows",
            Platform::Macos => "macos",
            Platform::Android => "android",
            Platform::Ios => "ios",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Arch {
    X86_64,
    Aarch64,
    Armv7,
    /// Fat/universal binary covering every arch of its platform.
    Universal,
}

impl Arch {
    pub fn parse(s: &str) -> Result<Arch> {
        match s.to_ascii_lowercase().as_str() {
            "x86_64" | "x64" | "amd64" => Ok(Arch::X86_64),
            "aarch64" | "arm64" => Ok(Arch::Aarch64),
            "armv7" | "armeabi-v7a" => Ok(Arch::Armv7),
            "universal" => Ok(Arch::Universal),
            other => Err(Error::InvalidArgument(format!(
                "unknown architecture {other:?}; use x86_64, aarch64, armv7 or universal"
            ))),
        }
    }

    pub fn current() -> Option<Arch> {
        if cfg!(target_arch = "x86_64") {
            Some(Arch::X86_64)
        } else if cfg!(target_arch = "aarch64") {
            Some(Arch::Aarch64)
        } else if cfg!(target_arch = "arm") {
            Some(Arch::Armv7)
        } else {
            None
        }
    }

    /// Does an artifact built for `self` run on a `device` arch?
    /// Exact match or universal; never cross-arch emulation guesses.
    pub fn runs_on(self, device: Arch) -> bool {
        self == device || self == Arch::Universal
    }

    /// Tauri updater `{{arch}}` name.
    pub fn tauri_arch(self) -> &'static str {
        match self {
            Arch::X86_64 => "x86_64",
            Arch::Aarch64 => "aarch64",
            Arch::Armv7 => "armv7",
            Arch::Universal => "universal",
        }
    }
}

impl std::fmt::Display for Arch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Arch::X86_64 => "x86_64",
            Arch::Aarch64 => "aarch64",
            Arch::Armv7 => "armv7",
            Arch::Universal => "universal",
        })
    }
}

/// How an artifact is installed. The shell decides which formats it
/// can hand off; the manager never executes an artifact itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactFormat {
    /// Tauri updater bundle (.tar.gz/.zip/.AppImage.tar.gz etc.),
    /// verified by the Tauri updater's minisign signature.
    TauriBundle,
    AppImage,
    Deb,
    Rpm,
    Msi,
    Nsis,
    Dmg,
    /// Direct-download Android APK (user-consented install intent).
    Apk,
    /// Not downloadable: `url` is the App Store page (iOS).
    AppStore,
    /// Plain archive/binary for manual install by the user.
    Archive,
    Binary,
}

impl ArtifactFormat {
    pub fn is_downloadable(self) -> bool {
        self != ArtifactFormat::AppStore
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Artifact {
    pub platform: Platform,
    pub arch: Arch,
    pub format: ArtifactFormat,
    /// HTTPS download URL (App Store page URL for `app_store`).
    pub url: String,
    /// Exact size of the download; required for downloadable formats.
    #[serde(default)]
    pub size_bytes: Option<u64>,
    /// SHA-256 (hex) of the download; required for downloadable
    /// formats, must be absent/ignored for `app_store`.
    #[serde(default)]
    pub sha256: Option<String>,
    /// Detached signature over the artifact bytes (e.g. the contents
    /// of a Tauri updater `.sig` file, or a base64 Ed25519/minisign
    /// signature). Optional in the format so unsigned development
    /// builds can be described honestly; install policy decides
    /// whether an unverified signature may proceed (default: no).
    #[serde(default)]
    pub signature: Option<String>,
    /// Signature scheme, required iff `signature` is present:
    /// "minisign" (Tauri updater), "ed25519", ...
    #[serde(default)]
    pub signature_algorithm: Option<String>,
    /// Minimum OS version, dotted numeric ("14.0", "10.0.19045", "26").
    #[serde(default)]
    pub min_os_version: Option<String>,
    /// Android package id; required for `apk` artifacts so the shell
    /// can verify package + signing certificate before install.
    #[serde(default)]
    pub package_id: Option<String>,
    /// Expected Android signing-certificate SHA-256 (hex, colons
    /// allowed in the document, normalized on parse).
    #[serde(default)]
    pub signing_cert_sha256: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rollback {
    /// Version users on this release should return to.
    pub to_version: Version,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Release {
    pub version: Version,
    pub channel: Channel,
    /// Human release notes (plain text / Markdown), shown before any
    /// download. Capped; never executed or rendered as HTML by us.
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub notes_url: Option<String>,
    /// Unix seconds; 0 = unknown.
    #[serde(default)]
    pub published_at_unix: u64,
    /// Staged rollout: percentage (0-100) of installs offered this
    /// release on automatic checks. Manual checks bypass staging.
    #[serde(default = "default_rollout")]
    pub rollout_percent: u32,
    /// Withdrawn releases are never offered as updates. If the user
    /// is already on a withdrawn release with a `rollback`, the
    /// decision is a rollback offer instead.
    #[serde(default)]
    pub withdrawn: bool,
    #[serde(default)]
    pub rollback: Option<Rollback>,
    /// Security fix: bypasses a user's "skip this version".
    #[serde(default)]
    pub critical: bool,
    pub artifacts: Vec<Artifact>,
}

fn default_rollout() -> u32 {
    100
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpdateMetadata {
    pub schema_version: u32,
    #[serde(default)]
    pub generated_at_unix: u64,
    pub releases: Vec<Release>,
}

fn bad(msg: String) -> Error {
    Error::InvalidMetadata(msg)
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

impl UpdateMetadata {
    /// Parse + fully validate. A document that fails here must never
    /// drive a check result, let alone a download.
    pub fn parse(bytes: &[u8]) -> Result<UpdateMetadata> {
        if bytes.len() > MAX_METADATA_BYTES {
            return Err(bad(format!(
                "metadata is {} bytes, over the {MAX_METADATA_BYTES}-byte limit",
                bytes.len()
            )));
        }
        let mut meta: UpdateMetadata = serde_json::from_slice(bytes)
            .map_err(|e| bad(format!("not valid update metadata JSON: {e}")))?;
        meta.validate_and_normalize()?;
        Ok(meta)
    }

    pub fn validate_and_normalize(&mut self) -> Result<()> {
        if self.schema_version != METADATA_SCHEMA_VERSION {
            return Err(bad(format!(
                "unsupported metadata schema_version {} (this build understands {})",
                self.schema_version, METADATA_SCHEMA_VERSION
            )));
        }
        if self.releases.is_empty() || self.releases.len() > MAX_RELEASES {
            return Err(bad(format!(
                "metadata must list 1..={MAX_RELEASES} releases, found {}",
                self.releases.len()
            )));
        }
        let mut seen_releases = HashSet::new();
        for release in &mut self.releases {
            if !seen_releases.insert((release.version.to_string(), release.channel)) {
                return Err(bad(format!(
                    "duplicate release {} on channel {}",
                    release.version, release.channel
                )));
            }
            if release.rollout_percent > 100 {
                return Err(bad(format!(
                    "release {} rollout_percent {} is over 100",
                    release.version, release.rollout_percent
                )));
            }
            if release.notes.chars().count() > MAX_NOTES_CHARS {
                return Err(bad(format!(
                    "release {} notes exceed {MAX_NOTES_CHARS} characters",
                    release.version
                )));
            }
            if release
                .notes
                .chars()
                .any(|c| c.is_control() && c != '\n' && c != '\t')
            {
                return Err(bad(format!(
                    "release {} notes contain control characters",
                    release.version
                )));
            }
            if let Some(url) = &release.notes_url {
                validate_fetch_url(url, false)
                    .map_err(|e| bad(format!("release {} notes_url: {e}", release.version)))?;
            }
            if let Some(rollback) = &release.rollback {
                if rollback.to_version >= release.version {
                    return Err(bad(format!(
                        "release {} rollback target {} is not older",
                        release.version, rollback.to_version
                    )));
                }
            }
            if release.artifacts.is_empty() || release.artifacts.len() > MAX_ARTIFACTS_PER_RELEASE {
                return Err(bad(format!(
                    "release {} must list 1..={MAX_ARTIFACTS_PER_RELEASE} artifacts",
                    release.version
                )));
            }
            let mut seen_artifacts = HashSet::new();
            for artifact in &mut release.artifacts {
                validate_artifact(&release.version, artifact)?;
                if !seen_artifacts.insert((artifact.platform, artifact.arch, artifact.format)) {
                    return Err(bad(format!(
                        "release {} repeats artifact {}/{}/{:?}",
                        release.version, artifact.platform, artifact.arch, artifact.format
                    )));
                }
            }
        }
        Ok(())
    }

    pub fn release(&self, version: &Version, channel: Channel) -> Option<&Release> {
        self.releases
            .iter()
            .find(|r| &r.version == version && r.channel == channel)
    }
}

fn validate_artifact(version: &Version, a: &mut Artifact) -> Result<()> {
    let ctx = format!("release {version} artifact {}/{}", a.platform, a.arch);
    validate_fetch_url(&a.url, false).map_err(|e| bad(format!("{ctx}: {e}")))?;
    match (a.platform, a.format) {
        (Platform::Ios, ArtifactFormat::AppStore) => {
            // iOS updates go through the App Store only; the URL must
            // actually be Apple's store, not an arbitrary download.
            let host = a
                .url
                .split("://")
                .nth(1)
                .unwrap_or("")
                .split(['/', ':', '?', '#'])
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if host != "apps.apple.com" && host != "itunes.apple.com" {
                return Err(bad(format!(
                    "{ctx}: iOS app_store URL must be on apps.apple.com"
                )));
            }
            if a.sha256.is_some() || a.size_bytes.is_some() {
                return Err(bad(format!(
                    "{ctx}: app_store artifacts are not downloaded; size/sha256 must be absent"
                )));
            }
        }
        (Platform::Ios, _) => {
            return Err(bad(format!(
                "{ctx}: iOS artifacts must use format app_store (no direct installs)"
            )));
        }
        (_, ArtifactFormat::AppStore) => {
            return Err(bad(format!(
                "{ctx}: app_store format is only valid for iOS"
            )));
        }
        (Platform::Android, ArtifactFormat::Apk) => {
            let pkg = a.package_id.as_deref().unwrap_or("");
            if pkg.is_empty()
                || pkg.len() > 255
                || !pkg
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_')
                || !pkg.contains('.')
            {
                return Err(bad(format!(
                    "{ctx}: apk artifacts require a valid package_id"
                )));
            }
            if let Some(cert) = &a.signing_cert_sha256 {
                let normalized: String = cert
                    .chars()
                    .filter(|c| *c != ':')
                    .collect::<String>()
                    .to_ascii_lowercase();
                if !is_hex64(&normalized) {
                    return Err(bad(format!(
                        "{ctx}: signing_cert_sha256 is not a SHA-256 fingerprint"
                    )));
                }
                a.signing_cert_sha256 = Some(normalized);
            }
        }
        (Platform::Android, _) => {
            return Err(bad(format!(
                "{ctx}: Android artifacts must use format apk (Play updates are store-managed)"
            )));
        }
        _ => {}
    }
    if a.format.is_downloadable() {
        match a.size_bytes {
            Some(n) if n > 0 && n <= MAX_ARTIFACT_BYTES => {}
            _ => {
                return Err(bad(format!(
                    "{ctx}: downloadable artifacts require size_bytes in 1..={MAX_ARTIFACT_BYTES}"
                )))
            }
        }
        match &a.sha256 {
            Some(sha) if is_hex64(sha) => {
                a.sha256 = Some(sha.to_ascii_lowercase());
            }
            _ => {
                return Err(bad(format!(
                    "{ctx}: downloadable artifacts require a SHA-256 checksum"
                )))
            }
        }
    }
    match (&a.signature, &a.signature_algorithm) {
        (Some(sig), Some(alg)) => {
            if sig.is_empty()
                || sig.len() > 8192
                || sig.chars().any(|c| c.is_control() && c != '\n')
            {
                return Err(bad(format!("{ctx}: implausible signature field")));
            }
            if alg.is_empty()
                || alg.len() > 64
                || !alg
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            {
                return Err(bad(format!("{ctx}: implausible signature_algorithm")));
            }
        }
        (Some(_), None) => {
            return Err(bad(format!(
                "{ctx}: signature present without signature_algorithm"
            )))
        }
        (None, Some(_)) => {
            return Err(bad(format!(
                "{ctx}: signature_algorithm present without signature"
            )))
        }
        (None, None) => {}
    }
    if let Some(min_os) = &a.min_os_version {
        // Parse-check now so a malformed floor can never pass later.
        cmp_os_version(min_os, min_os).map_err(|_| {
            bad(format!(
                "{ctx}: min_os_version {min_os:?} is not dotted numeric"
            ))
        })?;
    }
    Ok(())
}

/// Everything evaluation needs to know about this install. The
/// rollout seed is an opaque value generated and stored *locally* by
/// the shell; it is only ever hashed on-device for bucketing and is
/// never transmitted (there is no telemetry to transmit it to).
#[derive(Clone, Debug)]
pub struct CheckContext {
    pub current_version: Version,
    pub channel: Channel,
    pub platform: Platform,
    pub arch: Arch,
    /// Dotted numeric OS version when the shell knows it.
    pub os_version: Option<String>,
    pub rollout_seed: Option<String>,
    /// User pressed "check now": bypasses staged rollout (not
    /// withdrawn/min-OS/channel rules).
    pub manual: bool,
    /// Version the user asked to skip, if any.
    pub skipped_version: Option<Version>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Decision {
    UpToDate {
        current: Version,
    },
    UpdateAvailable {
        release: Release,
        artifact: Artifact,
    },
    /// Current release was withdrawn; offer the rollback target.
    RollbackAvailable {
        from: Version,
        to: Release,
        artifact: Artifact,
        reason: Option<String>,
    },
    /// A newer release exists but is not offered to this install yet
    /// (staged rollout, skipped, or min-OS). Distinct from UpToDate
    /// so shells can explain instead of nagging or lying.
    NotOffered {
        latest: Version,
        reason: NotOfferedReason,
    },
    /// No release in the metadata matches this platform/arch/channel.
    NoMatchingRelease,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotOfferedReason {
    StagedRollout {
        percent: u32,
    },
    SkippedByUser,
    MinOsVersion {
        required: String,
        current: Option<String>,
    },
}

impl Decision {
    pub fn is_update(&self) -> bool {
        matches!(
            self,
            Decision::UpdateAvailable { .. } | Decision::RollbackAvailable { .. }
        )
    }
}

/// Deterministic rollout bucket in `0..10000` for one install and
/// release. Same seed + version + channel always lands in the same
/// bucket, on every device and run; different releases re-bucket.
pub fn rollout_bucket(seed: &str, version: &Version, channel: Channel) -> u32 {
    let mut hasher = Sha256::new();
    hasher.update(b"avatype-rollout-v1\0");
    hasher.update(seed.as_bytes());
    hasher.update(b"\0");
    hasher.update(version.to_string().as_bytes());
    hasher.update(b"\0");
    hasher.update(channel.to_string().as_bytes());
    let digest = hasher.finalize();
    let n = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
    n % 10_000
}

/// Is this install inside a `percent`% staged rollout? Without a
/// local seed a partial rollout cannot bucket deterministically, so
/// it does not offer (manual checks bypass staging entirely).
pub fn in_rollout(seed: Option<&str>, version: &Version, channel: Channel, percent: u32) -> bool {
    if percent >= 100 {
        return true;
    }
    if percent == 0 {
        return false;
    }
    match seed {
        Some(seed) if !seed.is_empty() => rollout_bucket(seed, version, channel) < percent * 100,
        _ => false,
    }
}

fn artifact_for<'a>(release: &'a Release, ctx: &CheckContext) -> Option<&'a Artifact> {
    // Prefer an exact-arch artifact over a universal one.
    let mut universal = None;
    for artifact in &release.artifacts {
        if artifact.platform != ctx.platform || !artifact.arch.runs_on(ctx.arch) {
            continue;
        }
        if artifact.arch == ctx.arch {
            return Some(artifact);
        }
        universal = Some(artifact);
    }
    universal
}

fn min_os_ok(artifact: &Artifact, ctx: &CheckContext) -> std::result::Result<(), NotOfferedReason> {
    let Some(required) = &artifact.min_os_version else {
        return Ok(());
    };
    match &ctx.os_version {
        Some(current) => match cmp_os_version(current, required) {
            Ok(Ordering::Less) => Err(NotOfferedReason::MinOsVersion {
                required: required.clone(),
                current: Some(current.clone()),
            }),
            Ok(_) => Ok(()),
            // Unparseable local OS version: do not guess eligibility.
            Err(_) => Err(NotOfferedReason::MinOsVersion {
                required: required.clone(),
                current: Some(current.clone()),
            }),
        },
        None => Err(NotOfferedReason::MinOsVersion {
            required: required.clone(),
            current: None,
        }),
    }
}

/// Pure evaluation of validated metadata for one install. Picks the
/// newest eligible release for the channel/platform/arch; never
/// offers a downgrade except an explicit withdrawn-release rollback.
pub fn evaluate(meta: &UpdateMetadata, ctx: &CheckContext) -> Decision {
    // Rollback first: if the running version itself was withdrawn on
    // an accepted channel and names a target that exists for this
    // platform, that outranks any newer update.
    for release in &meta.releases {
        if release.version == ctx.current_version
            && release.withdrawn
            && ctx.channel.accepts(release.channel)
        {
            if let Some(rollback) = &release.rollback {
                let target = meta
                    .releases
                    .iter()
                    .filter(|r| {
                        r.version == rollback.to_version
                            && !r.withdrawn
                            && ctx.channel.accepts(r.channel)
                    })
                    .max_by(|a, b| a.version.cmp(&b.version));
                if let Some(target) = target {
                    if let Some(artifact) = artifact_for(target, ctx) {
                        if min_os_ok(artifact, ctx).is_ok() {
                            return Decision::RollbackAvailable {
                                from: ctx.current_version.clone(),
                                to: target.clone(),
                                artifact: artifact.clone(),
                                reason: rollback.reason.clone(),
                            };
                        }
                    }
                }
            }
        }
    }

    // Newest release (accepted channel, has an artifact for us) that
    // is newer than current. Withdrawn releases are invisible here.
    let mut candidates: Vec<(&Release, &Artifact)> = meta
        .releases
        .iter()
        .filter(|r| {
            !r.withdrawn
                && ctx.channel.accepts(r.channel)
                && r.version > ctx.current_version
                // Prereleases only ride beta/nightly channels; a
                // prerelease mislabelled stable is never offered.
                && !(r.version.is_prerelease() && r.channel == Channel::Stable)
        })
        .filter_map(|r| artifact_for(r, ctx).map(|a| (r, a)))
        .collect();
    candidates.sort_by(|a, b| a.0.version.cmp(&b.0.version));

    let Some((release, artifact)) = candidates.last().copied() else {
        // Distinguish "nothing for this platform/channel at all" from
        // "you are current": if any accepted release has our artifact
        // and none is newer, we are up to date.
        let any_matching = meta.releases.iter().any(|r| {
            !r.withdrawn && ctx.channel.accepts(r.channel) && artifact_for(r, ctx).is_some()
        });
        return if any_matching {
            Decision::UpToDate {
                current: ctx.current_version.clone(),
            }
        } else {
            Decision::NoMatchingRelease
        };
    };

    if let Err(reason) = min_os_ok(artifact, ctx) {
        return Decision::NotOffered {
            latest: release.version.clone(),
            reason,
        };
    }
    if !release.critical && ctx.skipped_version.as_ref() == Some(&release.version) {
        return Decision::NotOffered {
            latest: release.version.clone(),
            reason: NotOfferedReason::SkippedByUser,
        };
    }
    if !ctx.manual
        && !in_rollout(
            ctx.rollout_seed.as_deref(),
            &release.version,
            release.channel,
            release.rollout_percent,
        )
    {
        return Decision::NotOffered {
            latest: release.version.clone(),
            reason: NotOfferedReason::StagedRollout {
                percent: release.rollout_percent,
            },
        };
    }
    Decision::UpdateAvailable {
        release: release.clone(),
        artifact: artifact.clone(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn sha() -> String {
        "a".repeat(64)
    }

    pub(crate) fn artifact_json(platform: &str, arch: &str, format: &str) -> String {
        let extra = match format {
            "apk" => r#","package_id":"app.avatype""#.to_string(),
            "app_store" => String::new(),
            _ => format!(r#","size_bytes":123456,"sha256":"{}""#, sha()),
        };
        let url = if format == "app_store" {
            "https://apps.apple.com/app/avatype/id123456789".to_string()
        } else {
            format!("https://example.test/releases/avatype-{platform}-{arch}.bin")
        };
        // apk also needs size+sha.
        let extra = if format == "apk" {
            format!(
                r#","package_id":"app.avatype","size_bytes":123456,"sha256":"{}""#,
                sha()
            )
        } else {
            extra
        };
        format!(
            r#"{{"platform":"{platform}","arch":"{arch}","format":"{format}","url":"{url}"{extra}}}"#
        )
    }

    pub(crate) fn release_json(
        version: &str,
        channel: &str,
        artifacts: &str,
        extra: &str,
    ) -> String {
        format!(
            r#"{{"version":"{version}","channel":"{channel}","notes":"notes for {version}","published_at_unix":1767225600{extra},"artifacts":[{artifacts}]}}"#
        )
    }

    pub(crate) fn meta_json(releases: &[String]) -> Vec<u8> {
        format!(
            r#"{{"schema_version":1,"generated_at_unix":1767225600,"releases":[{}]}}"#,
            releases.join(",")
        )
        .into_bytes()
    }

    pub(crate) fn linux_ctx(current: &str) -> CheckContext {
        CheckContext {
            current_version: Version::parse(current).unwrap(),
            channel: Channel::Stable,
            platform: Platform::Linux,
            arch: Arch::X86_64,
            os_version: None,
            rollout_seed: Some("test-seed".into()),
            manual: false,
            skipped_version: None,
        }
    }

    fn linux_release(version: &str, channel: &str, extra: &str) -> String {
        release_json(
            version,
            channel,
            &artifact_json("linux", "x86_64", "app_image"),
            extra,
        )
    }

    #[test]
    fn parses_and_evaluates_basic_update() {
        let meta = UpdateMetadata::parse(&meta_json(&[
            linux_release("0.3.0", "stable", ""),
            linux_release("0.4.0", "stable", ""),
        ]))
        .unwrap();
        match evaluate(&meta, &linux_ctx("0.3.0")) {
            Decision::UpdateAvailable { release, artifact } => {
                assert_eq!(release.version.to_string(), "0.4.0");
                assert_eq!(artifact.platform, Platform::Linux);
            }
            other => panic!("expected update, got {other:?}"),
        }
        assert!(matches!(
            evaluate(&meta, &linux_ctx("0.4.0")),
            Decision::UpToDate { .. }
        ));
        // Newer than anything published: still up to date, no downgrade.
        assert!(matches!(
            evaluate(&meta, &linux_ctx("9.9.9")),
            Decision::UpToDate { .. }
        ));
    }

    #[test]
    fn channel_platform_arch_matching() {
        let meta = UpdateMetadata::parse(&meta_json(&[
            linux_release("0.4.0", "beta", ""),
            release_json(
                "0.5.0",
                "stable",
                &artifact_json("windows", "x86_64", "nsis"),
                "",
            ),
            release_json(
                "0.4.1",
                "stable",
                &artifact_json("linux", "aarch64", "app_image"),
                "",
            ),
        ]))
        .unwrap();
        // Stable linux/x86_64: beta invisible, windows invisible,
        // aarch64-only invisible -> nothing newer matches.
        assert!(matches!(
            evaluate(&meta, &linux_ctx("0.3.0")),
            Decision::NoMatchingRelease
        ));
        // Beta channel sees the beta.
        let mut ctx = linux_ctx("0.3.0");
        ctx.channel = Channel::Beta;
        match evaluate(&meta, &ctx) {
            Decision::UpdateAvailable { release, .. } => {
                assert_eq!(release.version.to_string(), "0.4.0")
            }
            other => panic!("{other:?}"),
        }
        // Universal artifact runs anywhere; exact arch preferred.
        let meta = UpdateMetadata::parse(&meta_json(&[release_json(
            "0.4.0",
            "stable",
            &format!(
                "{},{}",
                artifact_json("linux", "universal", "archive"),
                artifact_json("linux", "x86_64", "app_image")
            ),
            "",
        )]))
        .unwrap();
        match evaluate(&meta, &linux_ctx("0.3.0")) {
            Decision::UpdateAvailable { artifact, .. } => {
                assert_eq!(artifact.arch, Arch::X86_64)
            }
            other => panic!("{other:?}"),
        }
        let mut arm_ctx = linux_ctx("0.3.0");
        arm_ctx.arch = Arch::Aarch64;
        match evaluate(&meta, &arm_ctx) {
            Decision::UpdateAvailable { artifact, .. } => {
                assert_eq!(artifact.arch, Arch::Universal)
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn prerelease_only_on_beta_and_newer_prerelease_wins() {
        let meta = UpdateMetadata::parse(&meta_json(&[
            linux_release("0.4.0-beta.1", "beta", ""),
            linux_release("0.4.0", "stable", ""),
        ]))
        .unwrap();
        // On beta, 0.4.0 release outranks its own beta.
        let mut ctx = linux_ctx("0.3.0");
        ctx.channel = Channel::Beta;
        match evaluate(&meta, &ctx) {
            Decision::UpdateAvailable { release, .. } => {
                assert_eq!(release.version.to_string(), "0.4.0")
            }
            other => panic!("{other:?}"),
        }
        // Running the beta: the release is the update.
        ctx.current_version = Version::parse("0.4.0-beta.1").unwrap();
        assert!(evaluate(&meta, &ctx).is_update());
        // A prerelease mislabelled stable is never offered to stable.
        let meta = UpdateMetadata::parse(&meta_json(&[linux_release("0.4.0-rc.1", "stable", "")]))
            .unwrap();
        assert!(!evaluate(&meta, &linux_ctx("0.3.0")).is_update());
    }

    #[test]
    fn rollout_bucketing_is_deterministic() {
        let v = Version::parse("0.4.0").unwrap();
        let bucket = rollout_bucket("seed-1", &v, Channel::Stable);
        assert_eq!(bucket, rollout_bucket("seed-1", &v, Channel::Stable));
        assert!(bucket < 10_000);
        // 0% offers nobody, 100% offers everybody (even seedless).
        assert!(!in_rollout(Some("seed-1"), &v, Channel::Stable, 0));
        assert!(in_rollout(None, &v, Channel::Stable, 100));
        // Partial rollout without a seed cannot bucket: not offered.
        assert!(!in_rollout(None, &v, Channel::Stable, 50));
        // Distribution sanity over many seeds at 10%: roughly 10%.
        let inside = (0..2000)
            .filter(|i| in_rollout(Some(&format!("seed-{i}")), &v, Channel::Stable, 10))
            .count();
        assert!(
            (120..=280).contains(&inside),
            "10% bucket got {inside}/2000"
        );
        // Monotonic: inside 10% implies inside 50%.
        for i in 0..200 {
            let seed = format!("seed-{i}");
            if in_rollout(Some(&seed), &v, Channel::Stable, 10) {
                assert!(in_rollout(Some(&seed), &v, Channel::Stable, 50));
            }
        }
    }

    #[test]
    fn staged_rollout_and_manual_bypass() {
        let meta = UpdateMetadata::parse(&meta_json(&[linux_release(
            "0.4.0",
            "stable",
            r#","rollout_percent":0"#,
        )]))
        .unwrap();
        match evaluate(&meta, &linux_ctx("0.3.0")) {
            Decision::NotOffered {
                reason: NotOfferedReason::StagedRollout { percent: 0 },
                ..
            } => {}
            other => panic!("{other:?}"),
        }
        let mut manual = linux_ctx("0.3.0");
        manual.manual = true;
        assert!(evaluate(&meta, &manual).is_update());
    }

    #[test]
    fn min_os_and_skipped_and_critical() {
        let artifact = format!(
            r#"{{"platform":"linux","arch":"x86_64","format":"app_image","url":"https://example.test/a.AppImage","size_bytes":10,"sha256":"{}","min_os_version":"6.1"}}"#,
            sha()
        );
        let meta = UpdateMetadata::parse(&meta_json(&[release_json(
            "0.4.0", "stable", &artifact, "",
        )]))
        .unwrap();
        // Unknown OS version: not offered, reason explains.
        match evaluate(&meta, &linux_ctx("0.3.0")) {
            Decision::NotOffered {
                reason:
                    NotOfferedReason::MinOsVersion {
                        required,
                        current: None,
                    },
                ..
            } => assert_eq!(required, "6.1"),
            other => panic!("{other:?}"),
        }
        let mut ctx = linux_ctx("0.3.0");
        ctx.os_version = Some("5.15".into());
        assert!(!evaluate(&meta, &ctx).is_update());
        ctx.os_version = Some("6.8".into());
        assert!(evaluate(&meta, &ctx).is_update());

        // Skipped version suppresses; critical bypasses the skip.
        let meta =
            UpdateMetadata::parse(&meta_json(&[linux_release("0.4.0", "stable", "")])).unwrap();
        let mut ctx = linux_ctx("0.3.0");
        ctx.skipped_version = Some(Version::parse("0.4.0").unwrap());
        match evaluate(&meta, &ctx) {
            Decision::NotOffered {
                reason: NotOfferedReason::SkippedByUser,
                ..
            } => {}
            other => panic!("{other:?}"),
        }
        let meta = UpdateMetadata::parse(&meta_json(&[linux_release(
            "0.4.0",
            "stable",
            r#","critical":true"#,
        )]))
        .unwrap();
        assert!(evaluate(&meta, &ctx).is_update());
    }

    #[test]
    fn withdrawn_release_offers_rollback_not_update() {
        let meta = UpdateMetadata::parse(&meta_json(&[
            linux_release("0.3.0", "stable", ""),
            linux_release(
                "0.4.0",
                "stable",
                r#","withdrawn":true,"rollback":{"to_version":"0.3.0","reason":"crash on startup"}"#,
            ),
        ]))
        .unwrap();
        // On the withdrawn release: rollback offer.
        match evaluate(&meta, &linux_ctx("0.4.0")) {
            Decision::RollbackAvailable {
                from, to, reason, ..
            } => {
                assert_eq!(from.to_string(), "0.4.0");
                assert_eq!(to.version.to_string(), "0.3.0");
                assert_eq!(reason.as_deref(), Some("crash on startup"));
            }
            other => panic!("{other:?}"),
        }
        // On 0.3.0: withdrawn 0.4.0 is never offered.
        assert!(matches!(
            evaluate(&meta, &linux_ctx("0.3.0")),
            Decision::UpToDate { .. }
        ));
    }

    #[test]
    fn malformed_metadata_rejected() {
        let good = linux_release("0.4.0", "stable", "");
        let cases: Vec<Vec<u8>> = vec![
            b"not json".to_vec(),
            b"{}".to_vec(),
            // Wrong schema version.
            format!(r#"{{"schema_version":2,"releases":[{good}]}}"#).into_bytes(),
            // No releases.
            br#"{"schema_version":1,"releases":[]}"#.to_vec(),
            // Duplicate release+channel.
            meta_json(&[good.clone(), good.clone()]),
            // Rollout over 100.
            meta_json(&[linux_release(
                "0.4.0",
                "stable",
                r#","rollout_percent":101"#,
            )]),
            // Bad version.
            meta_json(&[linux_release("0.4", "stable", "")]),
            // Rollback to a newer version.
            meta_json(&[linux_release(
                "0.4.0",
                "stable",
                r#","rollback":{"to_version":"0.5.0"}"#,
            )]),
            // HTTP artifact URL.
            meta_json(&[release_json(
                "0.4.0",
                "stable",
                &artifact_json("linux", "x86_64", "app_image").replace("https://", "http://"),
                "",
            )]),
            // Missing checksum.
            meta_json(&[release_json(
                "0.4.0",
                "stable",
                r#"{"platform":"linux","arch":"x86_64","format":"app_image","url":"https://example.test/a","size_bytes":10}"#,
                "",
            )]),
            // Bad checksum.
            meta_json(&[release_json(
                "0.4.0",
                "stable",
                r#"{"platform":"linux","arch":"x86_64","format":"app_image","url":"https://example.test/a","size_bytes":10,"sha256":"xyz"}"#,
                "",
            )]),
            // Zero / absurd size.
            meta_json(&[release_json(
                "0.4.0",
                "stable",
                &format!(
                    r#"{{"platform":"linux","arch":"x86_64","format":"app_image","url":"https://example.test/a","size_bytes":0,"sha256":"{}"}}"#,
                    sha()
                ),
                "",
            )]),
            // Signature without algorithm.
            meta_json(&[release_json(
                "0.4.0",
                "stable",
                &artifact_json("linux", "x86_64", "app_image")
                    .replace('}', r#","signature":"abc"}"#),
                "",
            )]),
            // Duplicate artifact platform/arch/format.
            meta_json(&[release_json(
                "0.4.0",
                "stable",
                &format!(
                    "{},{}",
                    artifact_json("linux", "x86_64", "app_image"),
                    artifact_json("linux", "x86_64", "app_image")
                ),
                "",
            )]),
            // iOS with a downloadable format / non-Apple store URL.
            meta_json(&[release_json(
                "0.4.0",
                "stable",
                &artifact_json("ios", "aarch64", "archive"),
                "",
            )]),
            meta_json(&[release_json(
                "0.4.0",
                "stable",
                &artifact_json("ios", "aarch64", "app_store")
                    .replace("apps.apple.com", "evil.example.test"),
                "",
            )]),
            // Android apk without package id.
            meta_json(&[release_json(
                "0.4.0",
                "stable",
                &format!(
                    r#"{{"platform":"android","arch":"aarch64","format":"apk","url":"https://example.test/a.apk","size_bytes":10,"sha256":"{}"}}"#,
                    sha()
                ),
                "",
            )]),
            // Malformed min_os_version.
            meta_json(&[release_json(
                "0.4.0",
                "stable",
                &artifact_json("linux", "x86_64", "app_image")
                    .replace('}', r#","min_os_version":"6.x"}"#),
                "",
            )]),
        ];
        for (i, case) in cases.iter().enumerate() {
            assert!(
                UpdateMetadata::parse(case).is_err(),
                "case {i} must be rejected: {}",
                String::from_utf8_lossy(case)
            );
        }
        // Oversized document.
        assert!(UpdateMetadata::parse(&vec![b' '; MAX_METADATA_BYTES + 1]).is_err());
    }

    #[test]
    fn signature_and_cert_fields_normalized() {
        let artifact = format!(
            r#"{{"platform":"android","arch":"aarch64","format":"apk","url":"https://example.test/a.apk","size_bytes":10,"sha256":"{}","package_id":"app.avatype","signing_cert_sha256":"{}","signature":"c2ln","signature_algorithm":"ed25519"}}"#,
            "A".repeat(64),
            (0..32).map(|_| "AB").collect::<Vec<_>>().join(":")
        );
        let meta = UpdateMetadata::parse(&meta_json(&[release_json(
            "0.4.0", "stable", &artifact, "",
        )]))
        .unwrap();
        let a = &meta.releases[0].artifacts[0];
        assert_eq!(a.sha256.as_deref(), Some("a".repeat(64).as_str()));
        assert_eq!(
            a.signing_cert_sha256.as_deref(),
            Some("ab".repeat(32).as_str())
        );
    }
}
