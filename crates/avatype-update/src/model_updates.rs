//! Model update management over `avatype-core`'s verified model
//! manager. This module adds the *update* view (installed vs
//! available, plan, consent, cleanup) and reuses core for every
//! byte that moves: resumable Range downloads, SHA-256 of the
//! compressed pack, decompression caps, atomic rename into place.
//! Nothing here duplicates that logic.
//!
//! Safety properties:
//! - A working model file is never deleted before its replacement
//!   has been downloaded, checksum-verified and decompressed to a
//!   temp file; core then atomically renames over it. A failed
//!   update leaves the old file intact (per file; a multi-file pack
//!   can be part-updated, which is reported honestly and repaired
//!   by re-running, resuming partial downloads).
//! - No automatic large downloads: applying a plan requires explicit
//!   consent covering the plan's byte size. Preferences default to
//!   no model auto-download at all.
//! - Cleanup (pack removal, partial-download removal) requires an
//!   explicit confirmation flag and never removes shared assets
//!   (VAD/TinyLID) another installed pack still needs.
//! - Extraction safety: packs are single gzip files installed under
//!   manifest-validated names by core (no archive entries). For
//!   archive-shaped payloads, [`crate::paths::validate_archive_entries`]
//!   is the guard and is traversal-tested.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use avatype_core::manifest::{Manifest, Pack};
use avatype_core::model_manager::{FileStatus, ModelManager, Progress};

use crate::error::{Error, Result};
use crate::paths::safe_join;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackState {
    /// Every required file present and verified.
    Installed,
    /// No required file present.
    NotInstalled,
    /// Some files present but missing/corrupt/unverified: repair by
    /// (re)downloading, which is also how an update applies.
    PartialOrCorrupt,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelFileUpdate {
    pub install_as: String,
    pub optional: bool,
    /// Compressed download size from the available manifest.
    pub download_bytes: u64,
    /// Verified against the available manifest already?
    pub up_to_date: bool,
    /// Hash differs between installed and available manifests.
    pub changed: bool,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelPackStatus {
    pub pack_id: String,
    pub languages: Vec<String>,
    pub state: PackState,
    /// Version identity of the installed manifest, when installed.
    /// Model packs are versioned by their pinned manifest revision;
    /// there is no separate per-pack version number to invent.
    pub installed_version: Option<String>,
    /// Version identity of the available manifest.
    pub available_version: String,
    /// Full compressed size of required files in the available pack.
    pub total_bytes: u64,
    /// Bytes an install/update would actually download (required
    /// files not already verified against the available manifest).
    pub download_bytes: u64,
    pub update_available: bool,
    pub install_available: bool,
    /// Files shared with other packs (e.g. VAD, TinyLID): updating
    /// or removing this pack affects them; cleanup keeps them while
    /// another installed pack needs them.
    pub shared_files: Vec<String>,
    pub files: Vec<ModelFileUpdate>,
}

fn manifest_version(manifest: &Manifest) -> String {
    let revision = &manifest.source.revision;
    let short = &revision[..revision.len().min(12)];
    format!("manifest-v{}@{short}", manifest.manifest_version)
}

fn status_label(status: &FileStatus) -> String {
    match status {
        FileStatus::Installed => "installed".into(),
        FileStatus::Missing => "missing".into(),
        FileStatus::Corrupt(why) => format!("corrupt: {why}"),
        FileStatus::Unverified(why) => format!("unverified: {why}"),
    }
}

/// Catalog view: every pack in the available manifest, with its
/// installed state (against the manager's current manifest) and
/// update availability (against the available manifest). Purely
/// local: reads and hashes files, performs no network I/O.
pub fn model_catalog(current: &ModelManager, available: &Manifest) -> Result<Vec<ModelPackStatus>> {
    available.validate().map_err(Error::from)?;
    let available_manager = ModelManager::new(current.dir.clone(), available.clone());
    let mut out = Vec::with_capacity(available.packs.len());
    for pack in &available.packs {
        out.push(pack_status(current, &available_manager, pack));
    }
    Ok(out)
}

fn pack_status(
    current: &ModelManager,
    available_manager: &ModelManager,
    pack: &Pack,
) -> ModelPackStatus {
    let shared_files: Vec<String> = pack
        .files
        .iter()
        .filter(|f| {
            available_manager.manifest.packs.iter().any(|other| {
                other.id != pack.id && other.files.iter().any(|of| of.install_as == f.install_as)
            })
        })
        .map(|f| f.install_as.clone())
        .collect();
    let current_pack = current.manifest.pack(&pack.id);
    let installed = current_pack
        .map(|p| current.is_installed(p))
        .unwrap_or(false);
    let mut any_present = false;
    let mut download_bytes: u64 = 0;
    let mut files = Vec::with_capacity(pack.files.len());
    for file in &pack.files {
        let status = available_manager.verify_file(file);
        let up_to_date = status.is_installed();
        // Shared assets alone do not make this pack "partial":
        // they may belong to another installed pack.
        if !matches!(status, FileStatus::Missing) && !shared_files.contains(&file.install_as) {
            any_present = true;
        }
        let changed = match current_pack
            .and_then(|p| p.files.iter().find(|f| f.install_as == file.install_as))
        {
            Some(old) => !old.sha256.eq_ignore_ascii_case(&file.sha256) || old.bytes != file.bytes,
            None => true,
        };
        if !file.optional && !up_to_date {
            download_bytes = download_bytes.saturating_add(file.bytes);
        }
        files.push(ModelFileUpdate {
            install_as: file.install_as.clone(),
            optional: file.optional,
            download_bytes: file.bytes,
            up_to_date,
            changed,
            status: status_label(&status),
        });
    }
    let state = if installed {
        PackState::Installed
    } else if any_present {
        PackState::PartialOrCorrupt
    } else {
        PackState::NotInstalled
    };
    ModelPackStatus {
        pack_id: pack.id.clone(),
        languages: pack.languages.clone(),
        state,
        installed_version: installed.then(|| manifest_version(&current.manifest)),
        available_version: manifest_version(&available_manager.manifest),
        total_bytes: pack.download_bytes(false),
        download_bytes,
        // An update exists only for an installed pack with bytes to
        // fetch; a missing pack is an install, not an update.
        update_available: installed && download_bytes > 0,
        install_available: !installed,
        shared_files,
        files,
    }
}

pub fn pack_update_status(
    current: &ModelManager,
    available: &Manifest,
    pack_id: &str,
) -> Result<ModelPackStatus> {
    model_catalog(current, available)?
        .into_iter()
        .find(|s| s.pack_id == pack_id)
        .ok_or_else(|| {
            Error::InvalidArgument(format!("unknown model pack {pack_id:?}; list packs first"))
        })
}

/// Explicit consent to download model bytes. `max_bytes` is what the
/// user approved seeing in the plan; a plan that grew beyond it is
/// refused instead of silently downloading more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModelDownloadConsent {
    pub confirmed: bool,
    pub max_bytes: u64,
}

fn require_consent(consent: ModelDownloadConsent, plan_bytes: u64, pack_id: &str) -> Result<()> {
    if plan_bytes == 0 {
        return Ok(()); // nothing to download: no consent needed
    }
    if !consent.confirmed {
        return Err(Error::ConsentRequired(format!(
            "downloading {plan_bytes} bytes for model pack {pack_id} requires explicit user consent; model packs are never downloaded automatically by default"
        )));
    }
    if consent.max_bytes < plan_bytes {
        return Err(Error::ConsentRequired(format!(
            "model pack {pack_id} needs {plan_bytes} bytes but consent covered only {} bytes; show the updated size and ask again",
            consent.max_bytes
        )));
    }
    Ok(())
}

/// Apply a model install/update using a manager already bound to the
/// available manifest (lets tests/mirrors inject a base URL; shells
/// use [`apply_model_update`]). Reuses core's resumable, SHA-256
/// verified, atomic install; interrupted downloads stay as `.part`
/// and resume on the next call.
pub fn apply_model_update_with_manager(
    current: &ModelManager,
    available_manager: &ModelManager,
    pack_id: &str,
    consent: ModelDownloadConsent,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(Progress),
) -> Result<ModelPackStatus> {
    let before = pack_update_status(current, &available_manager.manifest, pack_id)?;
    require_consent(consent, before.download_bytes, pack_id)?;
    let pack = available_manager
        .manifest
        .pack(pack_id)
        .cloned()
        .ok_or_else(|| Error::InvalidArgument(format!("unknown model pack {pack_id:?}")))?;
    available_manager.ensure_pack(&pack, cancel, on_progress)?;
    // Report the post-state against the available manifest as both
    // current and available: installed + nothing left to download.
    pack_update_status(available_manager, &available_manager.manifest, pack_id)
}

/// Convenience wrapper: available manifest + the current manager's
/// directory. Downloads come only from the manifest's pinned source
/// (core enforces this; there is no arbitrary-URL path).
pub fn apply_model_update(
    current: &ModelManager,
    available: &Manifest,
    pack_id: &str,
    consent: ModelDownloadConsent,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(Progress),
) -> Result<ModelPackStatus> {
    available.validate().map_err(Error::from)?;
    let available_manager = ModelManager::new(current.dir.clone(), available.clone());
    apply_model_update_with_manager(
        current,
        &available_manager,
        pack_id,
        consent,
        cancel,
        on_progress,
    )
}

// ---------------------------------------------------------------------
// Cleanup (confirmation-gated)
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct CleanupPlan {
    pub pack_id: String,
    /// Files (and sidecars/partials) that would be removed.
    pub remove: Vec<String>,
    /// Shared files kept because another installed pack needs them.
    pub keep_shared: Vec<String>,
    pub reclaim_bytes: u64,
}

/// What removing `pack_id` would do, without doing it. Shared assets
/// are kept while any *other installed* pack references them.
pub fn cleanup_plan(manager: &ModelManager, pack_id: &str) -> Result<CleanupPlan> {
    let pack = manager
        .manifest
        .pack(pack_id)
        .ok_or_else(|| Error::InvalidArgument(format!("unknown model pack {pack_id:?}")))?;
    let mut remove = Vec::new();
    let mut keep_shared = Vec::new();
    let mut reclaim: u64 = 0;
    for file in &pack.files {
        let needed_elsewhere = manager.manifest.packs.iter().any(|other| {
            other.id != pack_id
                && other
                    .files
                    .iter()
                    .any(|of| of.install_as == file.install_as)
                && manager.is_installed(other)
        });
        if needed_elsewhere {
            keep_shared.push(file.install_as.clone());
            continue;
        }
        for name in [
            file.install_as.clone(),
            format!("{}.avatype.json", file.install_as),
            format!("{}.gz.part", file.install_as),
        ] {
            if let Ok(path) = safe_join(&manager.dir, &name) {
                if let Ok(meta) = std::fs::symlink_metadata(&path) {
                    reclaim = reclaim.saturating_add(meta.len());
                    remove.push(name);
                }
            }
        }
    }
    Ok(CleanupPlan {
        pack_id: pack_id.to_string(),
        remove,
        keep_shared,
        reclaim_bytes: reclaim,
    })
}

/// Remove a pack's files. Requires `confirm = true` (the shell asks
/// the user, showing [`cleanup_plan`] first). Only manifest-named
/// files inside the model directory are touched; symlinks are
/// unlinked, never followed.
pub fn cleanup_pack(manager: &ModelManager, pack_id: &str, confirm: bool) -> Result<CleanupPlan> {
    if !confirm {
        return Err(Error::ConfirmationRequired(format!(
            "removing model pack {pack_id} requires explicit confirmation"
        )));
    }
    let plan = cleanup_plan(manager, pack_id)?;
    for name in &plan.remove {
        let path = safe_join(&manager.dir, name)?;
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(Error::from(e)),
        }
    }
    Ok(plan)
}

#[derive(Clone, Debug, PartialEq)]
pub struct PartialDownload {
    pub file_name: String,
    pub bytes: u64,
}

/// Interrupted model downloads (`.gz.part`) in the model directory.
/// They are resumable state, not garbage: listing is free, deleting
/// requires confirmation via [`cleanup_partials`].
pub fn partial_downloads(manager: &ModelManager) -> Result<Vec<PartialDownload>> {
    let mut out = Vec::new();
    let entries = match std::fs::read_dir(&manager.dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
        Err(e) => return Err(Error::from(e)),
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".gz.part") && !name.starts_with('.') {
            let bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
            out.push(PartialDownload {
                file_name: name,
                bytes,
            });
        }
    }
    out.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    Ok(out)
}

pub fn cleanup_partials(manager: &ModelManager, confirm: bool) -> Result<Vec<PartialDownload>> {
    if !confirm {
        return Err(Error::ConfirmationRequired(
            "deleting partial model downloads requires explicit confirmation; they can also be resumed".into(),
        ));
    }
    let partials = partial_downloads(manager)?;
    for partial in &partials {
        let path: PathBuf = safe_join(&manager.dir, &partial.file_name)?;
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(Error::from(e)),
        }
    }
    Ok(partials)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn gz_bytes(data: &[u8]) -> Vec<u8> {
        // flate2 is a core dependency, not ours; build gzip via core's
        // own test path instead: use a stored-block gzip by hand.
        // Simpler: shell-free minimal gzip with uncompressed DEFLATE.
        let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255];
        for chunk in data.chunks(65_535) {
            let last = chunk.len() == data.len().min(65_535) && data.len() <= 65_535;
            out.push(if last { 1 } else { 0 });
            let len = chunk.len() as u16;
            out.extend_from_slice(&len.to_le_bytes());
            out.extend_from_slice(&(!len).to_le_bytes());
            out.extend_from_slice(chunk);
        }
        if data.is_empty() {
            out.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
        }
        out.extend_from_slice(&crc32(data).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out
    }

    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xffff_ffffu32;
        for &b in data {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    fn sha_of(data: &[u8]) -> String {
        Sha256::digest(data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn temp_dir(tag: &str) -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "avatype-model-update-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Manifest JSON with one pack "en" (+ shared vad) at a revision.
    fn manifest_json(revision: &str, en_gz: &[u8], vad_gz: &[u8]) -> Manifest {
        let json = format!(
            r#"{{"manifest_version":1,"source":{{"provider":"huggingface","repo":"TelegramMessenger/TinyASR","revision":"{revision}"}},"packs":[
              {{"id":"en","languages":["en"],"default":true,"files":[
                {{"path":"models/en.tzf.gz","bytes":{},"sha256":"{}","install_as":"en.tzf"}},
                {{"path":"models/silero_vad.onnx.gz","bytes":{},"sha256":"{}","install_as":"silero_vad.onnx"}}]}},
              {{"id":"fa","languages":["fa"],"files":[
                {{"path":"models/fa.tzf.gz","bytes":{},"sha256":"{}","install_as":"fa.tzf"}},
                {{"path":"models/silero_vad.onnx.gz","bytes":{},"sha256":"{}","install_as":"silero_vad.onnx"}}]}}
            ]}}"#,
            en_gz.len(),
            sha_of(en_gz),
            vad_gz.len(),
            sha_of(vad_gz),
            en_gz.len(),
            sha_of(en_gz),
            vad_gz.len(),
            sha_of(vad_gz),
        );
        Manifest::parse(&json).unwrap()
    }

    const REV1: &str = "1111111111111111111111111111111111111111";
    const REV2: &str = "2222222222222222222222222222222222222222";

    fn installed_manager(dir: &std::path::Path) -> (ModelManager, Vec<u8>, Vec<u8>) {
        let en_gz = gz_bytes(b"english model v1 payload, long enough to matter");
        let vad_gz = gz_bytes(b"vad payload");
        let manifest = manifest_json(REV1, &en_gz, &vad_gz);
        let mm = ModelManager::new(dir.to_path_buf(), manifest);
        let pack = mm.manifest.pack("en").unwrap().clone();
        for file in &pack.files {
            let gz = if file.install_as == "en.tzf" {
                &en_gz
            } else {
                &vad_gz
            };
            let path = dir.join(format!("{}.gz", file.install_as));
            std::fs::write(&path, gz).unwrap();
            mm.install_local_gz(file, &path).unwrap();
            std::fs::remove_file(&path).unwrap();
        }
        (mm, en_gz, vad_gz)
    }

    #[test]
    fn catalog_reports_installed_available_and_update() {
        let dir = temp_dir("catalog");
        let (mm, _en_gz, vad_gz) = installed_manager(&dir);
        // Same manifest: installed, no update.
        let status = pack_update_status(&mm, &mm.manifest.clone(), "en").unwrap();
        assert_eq!(status.state, PackState::Installed);
        assert!(!status.update_available);
        assert_eq!(status.download_bytes, 0);
        assert_eq!(status.languages, vec!["en".to_string()]);
        assert!(status.installed_version.unwrap().contains("111111111111"));
        assert!(status.shared_files.contains(&"silero_vad.onnx".to_string()));

        // New revision with a changed en file: update available,
        // size = only the changed file (vad already verified).
        let en_v2 = gz_bytes(b"english model v2 payload, changed");
        let available = manifest_json(REV2, &en_v2, &vad_gz);
        let status = pack_update_status(&mm, &available, "en").unwrap();
        assert!(status.update_available);
        assert_eq!(status.download_bytes, en_v2.len() as u64);
        assert!(status.available_version.contains("222222222222"));
        let en_file = status
            .files
            .iter()
            .find(|f| f.install_as == "en.tzf")
            .unwrap();
        assert!(en_file.changed && !en_file.up_to_date);
        let vad_file = status
            .files
            .iter()
            .find(|f| f.install_as == "silero_vad.onnx")
            .unwrap();
        assert!(!vad_file.changed && vad_file.up_to_date);

        // fa not installed: install available, not an "update".
        let fa = pack_update_status(&mm, &available, "fa").unwrap();
        assert_eq!(fa.state, PackState::NotInstalled);
        assert!(fa.install_available && !fa.update_available);
        assert!(pack_update_status(&mm, &available, "xx").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn apply_requires_consent_covering_size() {
        let dir = temp_dir("consent");
        let (mm, _en, vad_gz) = installed_manager(&dir);
        let en_v2 = gz_bytes(b"english model v2 payload, changed");
        let available = manifest_json(REV2, &en_v2, &vad_gz);
        let cancel = AtomicBool::new(false);
        // No consent: refused before any network.
        assert!(matches!(
            apply_model_update(
                &mm,
                &available,
                "en",
                ModelDownloadConsent::default(),
                &cancel,
                &mut |_| {}
            ),
            Err(Error::ConsentRequired(_))
        ));
        // Consent smaller than the plan: refused.
        assert!(matches!(
            apply_model_update(
                &mm,
                &available,
                "en",
                ModelDownloadConsent {
                    confirmed: true,
                    max_bytes: 1
                },
                &cancel,
                &mut |_| {}
            ),
            Err(Error::ConsentRequired(_))
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// One-shot local HTTP server for the failed-update test.
    fn serve_once(body: Vec<u8>) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            // Serve up to 8 requests (core retries checksum once).
            for _ in 0..8 {
                let Ok((mut sock, _)) = listener.accept() else {
                    break;
                };
                let mut buf = [0u8; 2048];
                let _ = sock.read(&mut buf);
                let _ = write!(
                    sock,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(&body);
            }
        });
        format!("http://{addr}")
    }

    #[test]
    fn failed_update_never_deletes_working_model() {
        let dir = temp_dir("failed-update");
        let (mm, _en, vad_gz) = installed_manager(&dir);
        let working = std::fs::read(dir.join("en.tzf")).unwrap();
        // Available v2, but the server sends corrupt bytes of the
        // right length: checksum fails, old model must survive.
        let en_v2 = gz_bytes(b"english model v2 payload, changed!!");
        let available = manifest_json(REV2, &en_v2, &vad_gz);
        let corrupt = vec![0x55u8; en_v2.len()];
        let base = serve_once(corrupt);
        let available_mm = ModelManager::new(dir.clone(), available)
            .with_base_url(base)
            .with_download_config(avatype_core::model_manager::DownloadConfig {
                max_attempts: 1,
                connect_timeout: std::time::Duration::from_secs(5),
                read_timeout: std::time::Duration::from_secs(5),
                backoff_base: std::time::Duration::from_millis(1),
            });
        let err = apply_model_update_with_manager(
            &mm,
            &available_mm,
            "en",
            ModelDownloadConsent {
                confirmed: true,
                max_bytes: 1_000_000,
            },
            &AtomicBool::new(false),
            &mut |_| {},
        )
        .unwrap_err();
        assert!(matches!(err, Error::Integrity(_)), "{err:?}");
        assert_eq!(
            std::fs::read(dir.join("en.tzf")).unwrap(),
            working,
            "working model must survive a failed update"
        );
        assert!(mm.is_installed(mm.manifest.pack("en").unwrap()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cleanup_requires_confirmation_and_keeps_shared() {
        let dir = temp_dir("cleanup");
        let (mm, _en, _vad) = installed_manager(&dir);
        // Also install fa so the shared VAD is needed elsewhere.
        let fa_pack = mm.manifest.pack("fa").unwrap().clone();
        let en_gz = gz_bytes(b"english model v1 payload, long enough to matter");
        let fa_file = &fa_pack.files[0];
        let path = dir.join("fa.tzf.gz");
        std::fs::write(&path, &en_gz).unwrap();
        mm.install_local_gz(fa_file, &path).unwrap();
        assert!(mm.is_installed(&fa_pack));

        assert!(matches!(
            cleanup_pack(&mm, "en", false),
            Err(Error::ConfirmationRequired(_))
        ));
        let plan = cleanup_plan(&mm, "en").unwrap();
        assert!(plan.keep_shared.contains(&"silero_vad.onnx".to_string()));
        assert!(plan.remove.iter().any(|n| n == "en.tzf"));
        assert!(!plan.remove.iter().any(|n| n == "silero_vad.onnx"));
        cleanup_pack(&mm, "en", true).unwrap();
        assert!(!dir.join("en.tzf").exists());
        assert!(dir.join("silero_vad.onnx").exists(), "shared VAD kept");
        assert!(mm.is_installed(&fa_pack), "fa still works after en removal");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn partials_listed_and_cleanup_gated() {
        let dir = temp_dir("partials");
        let (mm, _en, _vad) = installed_manager(&dir);
        std::fs::write(dir.join("en.tzf.gz.part"), b"partial").unwrap();
        let partials = partial_downloads(&mm).unwrap();
        assert_eq!(partials.len(), 1);
        assert_eq!(partials[0].bytes, 7);
        assert!(matches!(
            cleanup_partials(&mm, false),
            Err(Error::ConfirmationRequired(_))
        ));
        assert!(dir.join("en.tzf.gz.part").exists());
        cleanup_partials(&mm, true).unwrap();
        assert!(!dir.join("en.tzf.gz.part").exists());
        // Installed model untouched by partial cleanup.
        assert!(mm.is_installed(mm.manifest.pack("en").unwrap()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
