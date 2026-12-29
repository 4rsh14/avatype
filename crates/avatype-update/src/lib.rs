//! AvaType app + model update systems (0.4.0 phase D).
//!
//! Offline-first, privacy-preserving updates:
//! - No telemetry, no account, no hidden network. Checks/downloads
//!   happen only when the caller invokes them under the user's
//!   preferences (automatic checks are opt-in, default off).
//! - Update metadata is validated data (HTTPS URLs, mandatory
//!   SHA-256, channel/platform/arch/min-OS matching, staged rollout
//!   bucketed locally, withdrawn/rollback handling).
//! - Downloads are resumable, size-capped and checksum-verified;
//!   signature verification is an interface with an honest
//!   unverified status when no public key is configured. Private
//!   signing keys never live in this repo or in shipped bundles.
//! - Install is a per-platform handoff plan (Tauri updater, system
//!   package, Android package installer with package/certificate
//!   checks and user consent, iOS App Store only). Nothing installs
//!   silently; this crate executes no installer itself.
//! - Model updates reuse `avatype-core`'s verified model manager:
//!   installed/available catalog, consent-gated downloads, atomic
//!   replacement that never deletes a working model first, and
//!   confirmation-gated cleanup that keeps shared assets.
//!
//! See docs/en/updates.md (and docs/fa/updates.md) for the metadata
//! format, per-platform flows and the release signing checklist.

pub mod error;
pub mod manager;
pub mod metadata;
pub mod model_updates;
pub mod paths;
pub mod preferences;
pub mod version;

pub use error::{Error, Result, Stage};
pub use manager::{
    plan_install, rfc3339_utc, sha256_file, to_tauri_updater_json, ArtifactDownloader,
    HttpArtifactDownloader, HttpConfig, HttpMetadataFetcher, InstallConsent, InstallHandoff,
    MetadataFetcher, NoKeyVerifier, SignatureStatus, SignatureVerifier, UpdateManager, UpdateState,
};
pub use metadata::{
    evaluate, in_rollout, rollout_bucket, Arch, Artifact, ArtifactFormat, Channel, CheckContext,
    Decision, NotOfferedReason, Platform, Release, Rollback, UpdateMetadata,
};
pub use model_updates::{
    apply_model_update, apply_model_update_with_manager, cleanup_pack, cleanup_partials,
    cleanup_plan, model_catalog, pack_update_status, partial_downloads, CleanupPlan,
    ModelDownloadConsent, ModelPackStatus, PackState, PartialDownload,
};
pub use paths::{
    redact_url, safe_file_name, safe_join, validate_archive_entries, validate_entry_name,
    validate_fetch_url, ArchiveEntry, EntryKind,
};
pub use preferences::UpdatePreferences;
pub use version::{cmp_os_version, Version};
