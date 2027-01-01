//! Verified, resumable, atomic model downloads.
//!
//! A pack file is downloaded to `<install_as>.gz.part`, resumed with an
//! HTTP Range request when possible, verified against the manifest
//! SHA-256 (which hashes the *compressed* download), decompressed under
//! a size cap to a unique temp file and atomically renamed into place.
//! A sidecar (`<install_as>.avatype.json`) records the extracted size
//! and SHA-256 so later integrity checks can verify the installed file
//! itself, not just its existence. A corrupt or partial file is never
//! reported as installed; `ensure_pack` repairs it by re-downloading.
//!
//! Concurrency: installs into one directory are serialized by an
//! in-process per-directory lock plus a cross-process advisory file
//! lock (`.avatype-install.lock`, OS flock semantics — released
//! automatically if a process dies), so two AvaType processes (app +
//! CLI) cannot collide on shared `.part`/temp files. Temp files are
//! created with `create_new` and a symlinked `.part` is discarded
//! rather than followed.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::manifest::{Manifest, Pack, PackFile, MAX_DECOMPRESSION_RATIO, MAX_EXTRACTED_BYTES};
use crate::{Error, Result};

#[derive(Clone, Debug)]
pub enum Progress {
    Downloading { file: String, done: u64, total: u64 },
    Verifying { file: String },
    Installing { file: String },
    Done { file: String },
    AlreadyInstalled { file: String },
}

/// Aggregates per-file [`Progress`] events into one monotonic
/// `(done_bytes, total_bytes)` pair for a whole pack install.
///
/// Handles the cases that used to break percentage math: files already
/// installed, optional files skipped (excluded from the total), a
/// download restarting from zero on retry (never moves backwards), and
/// per-file counts overshooting their size (clamped, so the result is
/// always `done <= total`, i.e. at most 100%).
#[derive(Clone, Debug)]
pub struct ProgressAggregator {
    sizes: HashMap<String, u64>,
    total: u64,
    completed: HashSet<String>,
    in_flight: HashMap<String, u64>,
    high_water: u64,
}

impl ProgressAggregator {
    pub fn new(pack: &Pack, include_optional: bool) -> Self {
        let sizes: HashMap<String, u64> = pack
            .files
            .iter()
            .filter(|f| include_optional || !f.optional)
            .map(|f| (f.install_as.clone(), f.bytes))
            .collect();
        let total = sizes.values().sum();
        Self {
            sizes,
            total,
            completed: HashSet::new(),
            in_flight: HashMap::new(),
            high_water: 0,
        }
    }

    pub fn total(&self) -> u64 {
        self.total
    }

    /// Feed one event; returns the current monotonic `(done, total)`.
    pub fn observe(&mut self, progress: &Progress) -> (u64, u64) {
        match progress {
            Progress::Downloading { file, done, .. } => {
                if !self.completed.contains(file) {
                    let size = self.sizes.get(file).copied().unwrap_or(*done);
                    self.in_flight.insert(file.clone(), (*done).min(size));
                }
            }
            Progress::Verifying { file } | Progress::Installing { file } => {
                // Download finished; count the file's full size.
                if !self.completed.contains(file) {
                    if let Some(size) = self.sizes.get(file) {
                        self.in_flight.insert(file.clone(), *size);
                    }
                }
            }
            Progress::Done { file } | Progress::AlreadyInstalled { file } => {
                if self.sizes.contains_key(file) {
                    self.completed.insert(file.clone());
                    self.in_flight.remove(file);
                }
            }
        }
        let completed: u64 = self
            .completed
            .iter()
            .filter_map(|f| self.sizes.get(f))
            .sum();
        let in_flight: u64 = self.in_flight.values().sum();
        let done = completed
            .saturating_add(in_flight)
            .min(self.total)
            .max(self.high_water);
        self.high_water = done;
        (done, self.total)
    }

    /// Current percentage in `0.0..=100.0` (100 when total is 0).
    pub fn percent(&self) -> f64 {
        if self.total == 0 {
            100.0
        } else {
            (self.high_water as f64 / self.total as f64 * 100.0).min(100.0)
        }
    }
}

/// Integrity state of one installed (or not) pack file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileStatus {
    /// Present and verified against manifest/sidecar hashes.
    Installed,
    Missing,
    /// Present but fails size/hash verification; `ensure_pack` repairs.
    Corrupt(String),
    /// Present but unverifiable (installed before sidecars existed and
    /// the manifest carries no extracted hash). Treated as not
    /// installed; `ensure_pack` re-downloads once to establish trust.
    Unverified(String),
}

impl FileStatus {
    pub fn is_installed(&self) -> bool {
        matches!(self, FileStatus::Installed)
    }
}

/// Recorded at install time next to each installed file.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Sidecar {
    version: u32,
    install_as: String,
    /// SHA-256 of the compressed download this file came from; must
    /// still match the manifest or the install is stale/corrupt.
    compressed_sha256: String,
    compressed_bytes: u64,
    extracted_sha256: String,
    extracted_bytes: u64,
}

/// Download retry/timeout policy. Defaults suit ~40 MiB packs on slow
/// links: generous stall timeout, no tight overall deadline.
#[derive(Clone, Debug)]
pub struct DownloadConfig {
    pub max_attempts: u32,
    pub connect_timeout: Duration,
    /// Per-read stall timeout (not an overall deadline).
    pub read_timeout: Duration,
    /// First retry delay; doubles each attempt (with small jitter).
    pub backoff_base: Duration,
}

impl Default for DownloadConfig {
    fn default() -> Self {
        Self {
            max_attempts: 4,
            connect_timeout: Duration::from_secs(15),
            read_timeout: Duration::from_secs(60),
            backoff_base: Duration::from_secs(1),
        }
    }
}

pub struct ModelManager {
    pub dir: PathBuf,
    pub manifest: Manifest,
    download: DownloadConfig,
    /// Test/mirror override: `{base}/{file.path}` instead of the
    /// pinned Hugging Face URL. Never set by the shells.
    base_url_override: Option<String>,
}

/// Platform-conventional model directory.
/// Linux: ~/.local/share/avatype/models, Windows: %LOCALAPPDATA%/AvaType/models,
/// macOS: ~/Library/Application Support/AvaType/models.
/// Mobile shells pass their app-private directory explicitly.
pub fn default_model_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("AvaType").join("models");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join("Library/Application Support/AvaType/models");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("avatype").join("models");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/avatype/models")
}

/// In-process registry of per-directory install locks.
pub(crate) fn dir_lock(dir: &Path) -> Arc<Mutex<()>> {
    static REGISTRY: OnceLock<Mutex<HashMap<PathBuf, Weak<Mutex<()>>>>> = OnceLock::new();
    let key = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let mut registry = REGISTRY
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(lock) = registry.get(&key).and_then(Weak::upgrade) {
        return lock;
    }
    let lock = Arc::new(Mutex::new(()));
    registry.insert(key, Arc::downgrade(&lock));
    lock
}

pub(crate) fn unique_tmp_path(dir: &Path, install_as: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    dir.join(format!(".{install_as}.tmp-{}-{n}", std::process::id()))
}

/// Rename `tmp` onto `dest`, replacing an existing file.
/// `std::fs::rename` replaces atomically on Unix and via
/// MoveFileEx(REPLACE_EXISTING) on Windows. A transient failure
/// (Windows: destination briefly held by antivirus/indexer or a
/// running engine mapping the model) is retried with backoff before
/// giving up — the old remove-then-rename fallback is gone because
/// its crash window left *no* file at `dest` (A11).
pub(crate) fn atomic_replace(tmp: &Path, dest: &Path) -> Result<()> {
    let mut last_err = None;
    for attempt in 0..5 {
        match std::fs::rename(tmp, dest) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                if attempt < 4 {
                    std::thread::sleep(Duration::from_millis(50 * (attempt + 1)));
                }
            }
        }
    }
    Err(Error::Io(last_err.expect("at least one attempt")))
}

/// Cross-process install lock: an OS advisory lock on
/// `<dir>/.avatype-install.lock`, held for the whole install.
/// Waits (polling `cancel`) while another process installs; the OS
/// releases it if the holder dies, so no stale-lock cleanup exists.
pub(crate) fn acquire_install_lock(dir: &Path, cancel: &AtomicBool) -> Result<std::fs::File> {
    let path = dir.join(".avatype-install.lock");
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(&path)?;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(std::fs::TryLockError::WouldBlock) => {
                if cancel.load(Ordering::Relaxed) {
                    return Err(Error::Cancelled);
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(std::fs::TryLockError::Error(e)) => return Err(Error::Io(e)),
        }
    }
}

impl ModelManager {
    pub fn new(dir: PathBuf, manifest: Manifest) -> Self {
        Self {
            dir,
            manifest,
            download: DownloadConfig::default(),
            base_url_override: None,
        }
    }

    pub fn with_default_dir() -> Result<Self> {
        Ok(Self::new(default_model_dir(), Manifest::embedded()?))
    }

    pub fn with_download_config(mut self, config: DownloadConfig) -> Self {
        self.download = config;
        self
    }

    /// Point downloads at a local mirror/test server instead of the
    /// pinned manifest URL. Checksums still apply.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url_override = Some(base_url.into().trim_end_matches('/').to_string());
        self
    }

    fn file_url(&self, file: &PackFile) -> Result<String> {
        match &self.base_url_override {
            Some(base) => Ok(format!("{base}/{}", file.path)),
            None => self.manifest.file_url(file),
        }
    }

    pub fn installed_path(&self, file: &PackFile) -> PathBuf {
        self.dir.join(&file.install_as)
    }

    fn sidecar_path(&self, file: &PackFile) -> PathBuf {
        self.dir.join(format!("{}.avatype.json", file.install_as))
    }

    /// Verify one file's installed state (existence is not enough).
    pub fn verify_file(&self, file: &PackFile) -> FileStatus {
        let dest = self.installed_path(file);
        let meta = match std::fs::metadata(&dest) {
            Ok(m) if m.is_file() => m,
            _ => return FileStatus::Missing,
        };
        if meta.len() == 0 {
            return FileStatus::Corrupt(format!("{} is empty", file.install_as));
        }
        if let Some(expected) = file.extracted_bytes {
            if meta.len() != expected {
                return FileStatus::Corrupt(format!(
                    "{} size {} != manifest extracted size {expected}",
                    file.install_as,
                    meta.len()
                ));
            }
        }
        if let Some(expected) = &file.extracted_sha256 {
            return match sha256_file(&dest) {
                Ok(actual) if actual.eq_ignore_ascii_case(expected) => FileStatus::Installed,
                Ok(actual) => FileStatus::Corrupt(format!(
                    "{} extracted sha256 {actual} != manifest {expected}",
                    file.install_as
                )),
                Err(e) => FileStatus::Corrupt(format!("{} unreadable: {e}", file.install_as)),
            };
        }
        // No extracted hash in the manifest: trust only a sidecar whose
        // compressed hash still matches the manifest and whose extracted
        // size+hash match the file on disk.
        let sidecar_raw = match std::fs::read_to_string(self.sidecar_path(file)) {
            Ok(s) => s,
            Err(_) => {
                return FileStatus::Unverified(format!(
                    "{} has no install sidecar (pre-0.2 install?)",
                    file.install_as
                ))
            }
        };
        let sidecar: Sidecar = match serde_json::from_str(&sidecar_raw) {
            Ok(s) => s,
            Err(e) => {
                return FileStatus::Corrupt(format!(
                    "{} sidecar is unreadable: {e}",
                    file.install_as
                ))
            }
        };
        if sidecar.install_as != file.install_as
            || !sidecar.compressed_sha256.eq_ignore_ascii_case(&file.sha256)
            || sidecar.compressed_bytes != file.bytes
        {
            return FileStatus::Corrupt(format!(
                "{} sidecar does not match the manifest (stale install)",
                file.install_as
            ));
        }
        if meta.len() != sidecar.extracted_bytes {
            return FileStatus::Corrupt(format!(
                "{} size {} != sidecar extracted size {}",
                file.install_as,
                meta.len(),
                sidecar.extracted_bytes
            ));
        }
        match sha256_file(&dest) {
            Ok(actual) if actual.eq_ignore_ascii_case(&sidecar.extracted_sha256) => {
                FileStatus::Installed
            }
            Ok(actual) => FileStatus::Corrupt(format!(
                "{} sha256 {actual} != sidecar {}",
                file.install_as, sidecar.extracted_sha256
            )),
            Err(e) => FileStatus::Corrupt(format!("{} unreadable: {e}", file.install_as)),
        }
    }

    /// Per-file status for a pack, optional files included.
    pub fn verify_pack(&self, pack: &Pack) -> Vec<(String, FileStatus)> {
        pack.files
            .iter()
            .map(|f| (f.install_as.clone(), self.verify_file(f)))
            .collect()
    }

    /// True only when every required file is present *and* verified.
    pub fn is_installed(&self, pack: &Pack) -> bool {
        pack.files
            .iter()
            .filter(|f| !f.optional)
            .all(|f| self.verify_file(f).is_installed())
    }

    /// Install every missing/corrupt required file of a pack.
    /// Optional files are skipped; see [`Self::ensure_pack_with_optional`].
    /// `cancel` is polled during download and backoff; partial
    /// downloads stay as `.part` for later resume.
    pub fn ensure_pack(
        &self,
        pack: &Pack,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<()> {
        self.ensure_pack_inner(pack, false, cancel, on_progress, None)
    }

    /// Like [`Self::ensure_pack`], then run `after_install` while
    /// the install locks are still held, so registration that must
    /// be atomic with the install (TinyTranslate direction
    /// registry vs. a concurrent delete's GC) cannot race another
    /// process sharing the model directory.
    pub fn ensure_pack_then(
        &self,
        pack: &Pack,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
        after_install: &mut dyn FnMut() -> Result<()>,
    ) -> Result<()> {
        self.ensure_pack_inner(pack, false, cancel, on_progress, Some(after_install))
    }

    /// Like [`Self::ensure_pack`], optionally including optional files
    /// (e.g. tinypar paragraph model).
    pub fn ensure_pack_with_optional(
        &self,
        pack: &Pack,
        include_optional: bool,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<()> {
        self.ensure_pack_inner(pack, include_optional, cancel, on_progress, None)
    }

    fn ensure_pack_inner(
        &self,
        pack: &Pack,
        include_optional: bool,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
        after_install: Option<&mut dyn FnMut() -> Result<()>>,
    ) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        // Serialize installs into this directory (shared VAD/TinyLID
        // assets, shared .part files) across threads in this process.
        let lock = dir_lock(&self.dir);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let _file_lock = acquire_install_lock(&self.dir, cancel)?;
        for file in &pack.files {
            if file.optional && !include_optional {
                continue;
            }
            if cancel.load(Ordering::Relaxed) {
                return Err(Error::Cancelled);
            }
            if self.verify_file(file).is_installed() {
                on_progress(Progress::AlreadyInstalled {
                    file: file.install_as.clone(),
                });
                continue;
            }
            // Missing, corrupt or unverified: (re)download and repair.
            self.install_file(file, cancel, on_progress)?;
        }
        // One registry record per pack (0.5.0): registering is
        // idempotent and keyed by pack id, so ensuring a second
        // language of the same pack never creates a duplicate record.
        // Best-effort: availability is always derived from verified
        // files on disk, so a registry-write failure must not fail an
        // otherwise verified install; it is logged, and the next
        // sync_registry_file() rebuilds the index.
        if let Err(e) = self.register_pack_unlocked(pack) {
            eprintln!("avatype: could not update model registry: {e}");
        }
        if let Some(hook) = after_install {
            hook()?;
        }
        Ok(())
    }

    fn install_file(
        &self,
        file: &PackFile,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<()> {
        let part = self.dir.join(format!("{}.gz.part", file.install_as));
        // Never append through a symlink: a planted link could point
        // the download at a file outside the model directory.
        if std::fs::symlink_metadata(&part)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            std::fs::remove_file(&part)?;
        }
        let url = self.file_url(file)?;
        // One fresh re-download if the bytes fail checksum (e.g. a
        // poisoned .part resumed from another process); then give up
        // with an integrity error rather than looping forever.
        for checksum_attempt in 0..2 {
            download_resumable(
                &url,
                &part,
                file.bytes,
                cancel,
                &self.download,
                &mut |done| {
                    on_progress(Progress::Downloading {
                        file: file.install_as.clone(),
                        done,
                        total: file.bytes,
                    })
                },
            )?;
            on_progress(Progress::Verifying {
                file: file.install_as.clone(),
            });
            let actual = sha256_file(&part)?;
            if actual.eq_ignore_ascii_case(&file.sha256) {
                break;
            }
            // Never keep a corrupt download around to be resumed into.
            let _ = std::fs::remove_file(&part);
            if checksum_attempt == 1 {
                return Err(Error::ModelCorrupt(format!(
                    "checksum mismatch for {}: expected {}, got {}",
                    file.path, file.sha256, actual
                )));
            }
        }

        on_progress(Progress::Installing {
            file: file.install_as.clone(),
        });
        let sidecar = install_gz_atomically(&part, &self.installed_path(file), file)?;
        self.write_sidecar(file, &sidecar)?;
        let _ = std::fs::remove_file(&part);
        on_progress(Progress::Done {
            file: file.install_as.clone(),
        });
        Ok(())
    }

    /// Manual/offline install: verify and install a .gz the user already
    /// has (e.g. copied from another machine), without any network.
    pub fn install_local_gz(&self, file: &PackFile, gz_path: &Path) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let lock = dir_lock(&self.dir);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let _file_lock = acquire_install_lock(&self.dir, &AtomicBool::new(false))?;
        let size = std::fs::metadata(gz_path)
            .map_err(|_| Error::ModelMissing(format!("{} not found", gz_path.display())))?
            .len();
        if size != file.bytes {
            return Err(Error::ModelCorrupt(format!(
                "{} size {size} != manifest compressed size {}",
                gz_path.display(),
                file.bytes
            )));
        }
        let actual = sha256_file(gz_path)?;
        if !actual.eq_ignore_ascii_case(&file.sha256) {
            return Err(Error::ModelCorrupt(format!(
                "checksum mismatch for {}: expected {}, got {}",
                file.path, file.sha256, actual
            )));
        }
        let sidecar = install_gz_atomically(gz_path, &self.installed_path(file), file)?;
        self.write_sidecar(file, &sidecar)
    }

    fn write_sidecar(&self, file: &PackFile, sidecar: &Sidecar) -> Result<()> {
        let tmp = unique_tmp_path(&self.dir, &format!("{}.avatype.json", file.install_as));
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        f.write_all(serde_json::to_string(sidecar)?.as_bytes())?;
        drop(f);
        atomic_replace(&tmp, &self.sidecar_path(file))
    }
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex(&hasher.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Decompress `gz_path` onto `dest` atomically, enforcing extracted
/// size limits (manifest size when given, else a decompression-ratio
/// cap — the zip-bomb guard). Gzip has no archive entries, and the
/// destination name comes from the validated manifest, so there is no
/// path-traversal surface here. Returns the sidecar to record.
fn install_gz_atomically(gz_path: &Path, dest: &Path, file: &PackFile) -> Result<Sidecar> {
    let dir = dest.parent().unwrap_or_else(|| Path::new("."));
    let tmp = unique_tmp_path(dir, &file.install_as);
    let limit = file
        .extracted_bytes
        .unwrap_or_else(|| {
            file.bytes
                .saturating_mul(MAX_DECOMPRESSION_RATIO)
                .min(MAX_EXTRACTED_BYTES)
        })
        .min(MAX_EXTRACTED_BYTES);
    let result = (|| -> Result<(u64, String)> {
        let input = std::fs::File::open(gz_path)?;
        let mut decoder = flate2::read::GzDecoder::new(input);
        let mut out = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        let mut hasher = Sha256::new();
        let mut written: u64 = 0;
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = decoder
                .read(&mut buf)
                .map_err(|e| Error::ModelCorrupt(format!("decompress {}: {e}", file.path)))?;
            if n == 0 {
                break;
            }
            written = written.saturating_add(n as u64);
            if written > limit {
                return Err(Error::ModelCorrupt(format!(
                    "{} decompresses past the {limit}-byte limit; refusing",
                    file.path
                )));
            }
            hasher.update(&buf[..n]);
            out.write_all(&buf[..n])?;
        }
        out.flush()?;
        out.sync_all()?;
        if written == 0 {
            return Err(Error::ModelCorrupt(format!(
                "{} decompresses to an empty file",
                file.path
            )));
        }
        if let Some(expected) = file.extracted_bytes {
            if written != expected {
                return Err(Error::ModelCorrupt(format!(
                    "{} extracted size {written} != manifest {expected}",
                    file.path
                )));
            }
        }
        let extracted_sha256 = hex(&hasher.finalize());
        if let Some(expected) = &file.extracted_sha256 {
            if !extracted_sha256.eq_ignore_ascii_case(expected) {
                return Err(Error::ModelCorrupt(format!(
                    "{} extracted sha256 {extracted_sha256} != manifest {expected}",
                    file.path
                )));
            }
        }
        Ok((written, extracted_sha256))
    })();
    let (extracted_bytes, extracted_sha256) = match result {
        Ok(v) => v,
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
    };
    atomic_replace(&tmp, dest)?;
    Ok(Sidecar {
        version: 1,
        install_as: file.install_as.clone(),
        compressed_sha256: file.sha256.to_lowercase(),
        compressed_bytes: file.bytes,
        extracted_sha256,
        extracted_bytes,
    })
}

fn sleep_cancellable(duration: Duration, cancel: &AtomicBool) -> Result<()> {
    let step = Duration::from_millis(25);
    let mut left = duration;
    while !left.is_zero() {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        let nap = step.min(left);
        std::thread::sleep(nap);
        left -= nap;
    }
    Ok(())
}

fn download_resumable(
    url: &str,
    part: &Path,
    expected_bytes: u64,
    cancel: &AtomicBool,
    config: &DownloadConfig,
    on_done: &mut dyn FnMut(u64),
) -> Result<()> {
    let mut have = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    if have > expected_bytes {
        std::fs::remove_file(part)?;
        have = 0;
    }
    if have == expected_bytes && expected_bytes > 0 {
        on_done(have);
        return Ok(());
    }

    let mut last_err = String::new();
    for attempt in 0..config.max_attempts.max(1) {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        match download_once(url, part, have, expected_bytes, cancel, config, on_done) {
            Ok(()) => {
                let got = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
                if got == expected_bytes {
                    return Ok(());
                }
                // Short read (connection dropped): resume on next attempt.
                last_err = format!("short download: {got}/{expected_bytes} bytes");
                have = got;
            }
            Err(AttemptError::Cancelled) => return Err(Error::Cancelled),
            Err(AttemptError::Fatal(msg)) => return Err(Error::Download(msg)),
            Err(AttemptError::Retryable(msg)) => {
                last_err = msg;
                have = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
                if have > expected_bytes {
                    let _ = std::fs::remove_file(part);
                    have = 0;
                }
            }
        }
        if attempt + 1 < config.max_attempts.max(1) {
            // Exponential backoff with a little deterministic jitter.
            let jitter_ms = (std::process::id() as u64 * 31 + attempt as u64 * 17) % 250;
            let jitter = if config.backoff_base >= Duration::from_millis(100) {
                Duration::from_millis(jitter_ms)
            } else {
                Duration::ZERO
            };
            let backoff = config.backoff_base * (1u32 << attempt.min(5)) + jitter;
            sleep_cancellable(backoff, cancel)?;
        }
    }
    Err(Error::Download(format!(
        "download failed after {} attempts: {last_err}",
        config.max_attempts.max(1)
    )))
}

enum AttemptError {
    Cancelled,
    /// Retrying cannot help (e.g. 404, wrong content served).
    Fatal(String),
    Retryable(String),
}

fn host_in_no_proxy(url: &str) -> bool {
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or("")
        .split(['/', ':'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    if host == "localhost" || host == "127.0.0.1" || host == "::1" {
        return true;
    }
    let no_proxy = std::env::var("NO_PROXY")
        .or_else(|_| std::env::var("no_proxy"))
        .unwrap_or_default();
    no_proxy.split(',').any(|entry| {
        let entry = entry.trim().trim_start_matches('.').to_lowercase();
        !entry.is_empty() && (host == entry || host.ends_with(&format!(".{entry}")))
    })
}

/// Parse `Content-Range: bytes <start>-<end>/<total|*>`.
fn parse_content_range(value: &str) -> Option<(u64, u64, Option<u64>)> {
    let rest = value.trim().strip_prefix("bytes ")?;
    let (range, total) = rest.split_once('/')?;
    let (start, end) = range.split_once('-')?;
    Some((
        start.trim().parse().ok()?,
        end.trim().parse().ok()?,
        if total.trim() == "*" {
            None
        } else {
            Some(total.trim().parse().ok()?)
        },
    ))
}

fn download_once(
    url: &str,
    part: &Path,
    have: u64,
    expected_bytes: u64,
    cancel: &AtomicBool,
    config: &DownloadConfig,
    on_done: &mut dyn FnMut(u64),
) -> std::result::Result<(), AttemptError> {
    // Honour HTTPS_PROXY etc. (corporate / filtered networks, Iran included).
    // Honour NO_PROXY ourselves: ureq's env proxy ignores it, which would
    // send localhost / LAN model mirrors through a corporate proxy.
    let use_proxy = !host_in_no_proxy(url);
    let builder = ureq::AgentBuilder::new()
        .try_proxy_from_env(use_proxy)
        .timeout_connect(config.connect_timeout)
        .timeout_read(config.read_timeout)
        .timeout_write(config.read_timeout);
    #[cfg(feature = "native-tls")]
    let builder = builder.tls_connector(std::sync::Arc::new(
        native_tls::TlsConnector::new().map_err(|e| AttemptError::Fatal(format!("tls: {e}")))?,
    ));
    let agent = builder.build();
    let mut req = agent.get(url);
    if have > 0 {
        req = req.set("Range", &format!("bytes={have}-"));
    }
    let resp = req.call().map_err(|e| match e {
        ureq::Error::Status(code, _) if code == 408 || code == 429 || code >= 500 => {
            AttemptError::Retryable(format!("http status {code}"))
        }
        ureq::Error::Status(code, _) => AttemptError::Fatal(format!("http status {code}")),
        other => AttemptError::Retryable(format!("http: {other}")),
    })?;

    let status = resp.status();
    let content_length: Option<u64> = resp
        .header("Content-Length")
        .and_then(|v| v.trim().parse().ok());
    let resumed = if have > 0 && status == 206 {
        // Validate the range we actually got before appending anything.
        match resp.header("Content-Range").and_then(parse_content_range) {
            Some((start, end, total))
                if start == have
                    && end >= start
                    && end < expected_bytes
                    && total.is_none_or(|t| t == expected_bytes) =>
            {
                if let Some(cl) = content_length {
                    if cl != end - start + 1 {
                        return Err(AttemptError::Retryable(format!(
                            "content-length {cl} disagrees with content-range"
                        )));
                    }
                }
                true
            }
            other => {
                // Server answered a different range than asked: discard
                // the partial and restart cleanly on the next attempt.
                let _ = std::fs::remove_file(part);
                return Err(AttemptError::Retryable(format!(
                    "bad content-range {other:?} for resume at {have}"
                )));
            }
        }
    } else if status == 200 {
        // Fresh download, or the server ignored our Range request:
        // either way the body starts at byte 0.
        if let Some(cl) = content_length {
            if cl != expected_bytes {
                return Err(AttemptError::Retryable(format!(
                    "content-length {cl} != manifest size {expected_bytes}"
                )));
            }
        }
        false
    } else {
        return Err(AttemptError::Retryable(format!(
            "unexpected http status {status}"
        )));
    };

    let mut out = if resumed {
        std::fs::OpenOptions::new()
            .append(true)
            .open(part)
            .map_err(|e| AttemptError::Fatal(format!("open part: {e}")))?
    } else {
        std::fs::File::create(part).map_err(|e| AttemptError::Fatal(format!("create part: {e}")))?
    };
    let mut done = if resumed { have } else { 0 };
    on_done(done);
    let mut reader = resp.into_reader();
    let mut buf = [0u8; 64 * 1024];
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = out.flush();
            return Err(AttemptError::Cancelled);
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| AttemptError::Retryable(format!("read: {e}")))?;
        if n == 0 {
            break;
        }
        done = done.saturating_add(n as u64);
        if done > expected_bytes {
            // More bytes than the manifest allows: wrong content.
            // Discard so a retry cannot resume into it.
            drop(out);
            let _ = std::fs::remove_file(part);
            return Err(AttemptError::Retryable(format!(
                "download exceeded manifest size {expected_bytes}"
            )));
        }
        out.write_all(&buf[..n])
            .map_err(|e| AttemptError::Fatal(format!("write part: {e}")))?;
        on_done(done);
    }
    out.flush()
        .map_err(|e| AttemptError::Fatal(format!("flush part: {e}")))?;
    out.sync_all()
        .map_err(|e| AttemptError::Fatal(format!("sync part: {e}")))?;
    if done < expected_bytes {
        return Err(AttemptError::Retryable(format!(
            "short download: {done}/{expected_bytes} bytes"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn gz_bytes(data: &[u8]) -> Vec<u8> {
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(data).unwrap();
        enc.finish().unwrap()
    }

    /// Incompressible-ish payload, like a real quantized model file
    /// (repetitive test data would trip the decompression-ratio cap).
    fn noise(n: usize, seed: u64) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 32) as u8
            })
            .collect()
    }

    fn sha_of(data: &[u8]) -> String {
        hex(&Sha256::digest(data))
    }

    fn pack_file(path: &str, install_as: &str, gz: &[u8], optional: bool) -> PackFile {
        PackFile {
            path: path.into(),
            bytes: gz.len() as u64,
            sha256: sha_of(gz),
            install_as: install_as.into(),
            optional,
            extracted_bytes: None,
            extracted_sha256: None,
        }
    }

    fn test_dir(tag: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "avatype-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn fast_config() -> DownloadConfig {
        DownloadConfig {
            max_attempts: 4,
            connect_timeout: Duration::from_secs(5),
            read_timeout: Duration::from_secs(5),
            backoff_base: Duration::from_millis(1),
        }
    }

    /// Minimal std-only HTTP server: serves `files` by path, honours
    /// Range, counts requests per path. Runs until the test drops it
    /// (listener is non-blocking-polled via a stop flag).
    struct TestServer {
        addr: std::net::SocketAddr,
        counts: Arc<Mutex<HashMap<String, usize>>>,
        stop: Arc<AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl TestServer {
        fn start(files: HashMap<String, Vec<u8>>) -> Self {
            Self::start_with_delay(files, Duration::ZERO)
        }

        fn start_with_delay(files: HashMap<String, Vec<u8>>, chunk_delay: Duration) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            listener.set_nonblocking(true).unwrap();
            let addr = listener.local_addr().unwrap();
            let counts = Arc::new(Mutex::new(HashMap::new()));
            let stop = Arc::new(AtomicBool::new(false));
            let (counts2, stop2) = (counts.clone(), stop.clone());
            let files = Arc::new(files);
            let handle = std::thread::spawn(move || {
                while !stop2.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((mut sock, _)) => {
                            let (files, counts) = (files.clone(), counts2.clone());
                            std::thread::spawn(move || {
                                let _ = sock.set_read_timeout(Some(Duration::from_secs(5)));
                                let mut req = Vec::new();
                                let mut buf = [0u8; 2048];
                                loop {
                                    match sock.read(&mut buf) {
                                        Ok(0) => break,
                                        Ok(n) => {
                                            req.extend_from_slice(&buf[..n]);
                                            if req.windows(4).any(|w| w == b"\r\n\r\n") {
                                                break;
                                            }
                                        }
                                        Err(_) => break,
                                    }
                                }
                                let req = String::from_utf8_lossy(&req).to_string();
                                let path = req
                                    .lines()
                                    .next()
                                    .and_then(|l| l.split_whitespace().nth(1))
                                    .unwrap_or("/")
                                    .trim_start_matches('/')
                                    .to_string();
                                *counts.lock().unwrap().entry(path.clone()).or_default() += 1;
                                let Some(payload) = files.get(&path) else {
                                    let _ = write!(
                                        sock,
                                        "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                                    );
                                    return;
                                };
                                let range_start = req
                                    .lines()
                                    .find(|l| l.to_lowercase().starts_with("range:"))
                                    .and_then(|l| {
                                        l.trim_start_matches(|c: char| !c.is_ascii_digit())
                                            .trim_end_matches('-')
                                            .parse::<usize>()
                                            .ok()
                                    });
                                match range_start {
                                    Some(start) if start < payload.len() => {
                                        let body = &payload[start..];
                                        let _ = write!(
                                            sock,
                                            "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nConnection: close\r\n\r\n",
                                            body.len(),
                                            start,
                                            payload.len() - 1,
                                            payload.len()
                                        );
                                        write_chunked(&mut sock, body, chunk_delay);
                                    }
                                    _ => {
                                        let _ = write!(
                                            sock,
                                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                            payload.len()
                                        );
                                        write_chunked(&mut sock, payload, chunk_delay);
                                    }
                                }
                            });
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                        Err(_) => break,
                    }
                }
            });
            Self {
                addr,
                counts,
                stop,
                handle: Some(handle),
            }
        }

        fn base_url(&self) -> String {
            format!("http://{}", self.addr)
        }

        fn count(&self, path: &str) -> usize {
            self.counts.lock().unwrap().get(path).copied().unwrap_or(0)
        }
    }

    fn write_chunked(sock: &mut std::net::TcpStream, body: &[u8], delay: Duration) {
        for chunk in body.chunks(8192) {
            if sock.write_all(chunk).is_err() {
                return;
            }
            let _ = sock.flush();
            if !delay.is_zero() {
                std::thread::sleep(delay);
            }
        }
    }

    impl Drop for TestServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(h) = self.handle.take() {
                let _ = h.join();
            }
        }
    }

    fn manifest_with(packs: Vec<Pack>) -> Manifest {
        Manifest {
            manifest_version: 1,
            source: crate::manifest::Source {
                provider: "huggingface".into(),
                repo: "TelegramMessenger/TinyASR".into(),
                revision: "7a22af6ecb5b28aab96afb92be6b528b079a4d7d".into(),
            },
            packs,
        }
    }

    #[test]
    fn local_install_verifies_and_decompresses() {
        let dir = test_dir("local");
        let gz = gz_bytes(b"hello model");
        let gz_path = dir.join("m.tzf.gz");
        std::fs::write(&gz_path, &gz).unwrap();
        let file = pack_file("models/m.tzf.gz", "m.tzf", &gz, false);
        let mm = ModelManager::new(dir.join("models"), Manifest::embedded().unwrap());
        assert_eq!(mm.verify_file(&file), FileStatus::Missing);
        mm.install_local_gz(&file, &gz_path).unwrap();
        assert_eq!(
            std::fs::read(mm.installed_path(&file)).unwrap(),
            b"hello model"
        );
        assert_eq!(mm.verify_file(&file), FileStatus::Installed);

        // Corrupt download must be rejected and not installed.
        let bad = PackFile {
            sha256: "0".repeat(64),
            install_as: "bad.tzf".into(),
            ..file.clone()
        };
        let err = mm.install_local_gz(&bad, &gz_path).unwrap_err();
        assert_eq!(err.code(), 3);
        assert!(!mm.installed_path(&bad).exists());
        // Missing local file is a model-missing error, not a panic.
        let err = mm
            .install_local_gz(&file, &dir.join("nope.gz"))
            .unwrap_err();
        assert_eq!(err.code(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_installed_file_detected_and_repaired() {
        let dir = test_dir("repair");
        let payload = noise(20_000, 42);
        let gz = gz_bytes(&payload);
        let file = pack_file("models/m.tzf.gz", "m.tzf", &gz, false);
        let pack = Pack {
            id: "en".into(),
            languages: vec!["en".into()],
            default: true,
            files: vec![file.clone()],
        };
        let server = TestServer::start(HashMap::from([("models/m.tzf.gz".into(), gz.clone())]));
        let mm = ModelManager::new(dir.clone(), manifest_with(vec![pack.clone()]))
            .with_base_url(server.base_url())
            .with_download_config(fast_config());
        let cancel = AtomicBool::new(false);
        mm.ensure_pack(&pack, &cancel, &mut |_| {}).unwrap();
        assert!(mm.is_installed(&pack));

        // Flip bytes in the installed file: existence is not integrity.
        let dest = mm.installed_path(&file);
        let mut bytes = std::fs::read(&dest).unwrap();
        bytes[0] ^= 0xff;
        std::fs::write(&dest, &bytes).unwrap();
        assert!(matches!(mm.verify_file(&file), FileStatus::Corrupt(_)));
        assert!(!mm.is_installed(&pack));

        // ensure_pack repairs it.
        mm.ensure_pack(&pack, &cancel, &mut |_| {}).unwrap();
        assert!(mm.is_installed(&pack));
        assert_eq!(std::fs::read(&dest).unwrap(), payload);

        // Legacy install without sidecar is unverified, not installed.
        std::fs::remove_file(mm.sidecar_path(&file)).unwrap();
        assert!(matches!(mm.verify_file(&file), FileStatus::Unverified(_)));
        assert!(!mm.is_installed(&pack));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn optional_files_skipped_unless_requested() {
        let dir = test_dir("optional");
        let main_gz = gz_bytes(b"main model");
        let opt_gz = gz_bytes(b"paragraph model");
        let main = pack_file("models/m.tzf.gz", "m.tzf", &main_gz, false);
        let opt = pack_file("models/tinypar.tpar.gz", "tinypar.tpar", &opt_gz, true);
        let pack = Pack {
            id: "en".into(),
            languages: vec!["en".into()],
            default: true,
            files: vec![main, opt.clone()],
        };
        let server = TestServer::start(HashMap::from([
            ("models/m.tzf.gz".into(), main_gz),
            ("models/tinypar.tpar.gz".into(), opt_gz),
        ]));
        let mm = ModelManager::new(dir.clone(), manifest_with(vec![pack.clone()]))
            .with_base_url(server.base_url())
            .with_download_config(fast_config());
        let cancel = AtomicBool::new(false);
        mm.ensure_pack(&pack, &cancel, &mut |_| {}).unwrap();
        assert!(mm.is_installed(&pack));
        assert!(!mm.installed_path(&opt).exists());
        assert_eq!(server.count("models/tinypar.tpar.gz"), 0);

        mm.ensure_pack_with_optional(&pack, true, &cancel, &mut |_| {})
            .unwrap();
        assert!(mm.installed_path(&opt).exists());
        assert_eq!(server.count("models/tinypar.tpar.gz"), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn concurrent_installs_of_packs_sharing_assets() {
        let dir = test_dir("concurrent");
        let vad_gz = gz_bytes(&noise(15_000, 1));
        let lid_gz = gz_bytes(&noise(15_000, 2));
        let en_gz = gz_bytes(&noise(35_000, 3));
        let fa_gz = gz_bytes(&noise(35_000, 4));
        let shared = |gz: &[u8], path: &str, name: &str| pack_file(path, name, gz, false);
        let pack_en = Pack {
            id: "en".into(),
            languages: vec!["en".into()],
            default: true,
            files: vec![
                pack_file("models/en.tzf.gz", "en.tzf", &en_gz, false),
                shared(&vad_gz, "models/silero_vad.onnx.gz", "silero_vad.onnx"),
                shared(&lid_gz, "models/tinylid.bin.gz", "tinylid.bin"),
            ],
        };
        let pack_fa = Pack {
            id: "fa".into(),
            languages: vec!["fa".into()],
            default: false,
            files: vec![
                pack_file("models/fa.tzf.gz", "fa.tzf", &fa_gz, false),
                shared(&vad_gz, "models/silero_vad.onnx.gz", "silero_vad.onnx"),
                shared(&lid_gz, "models/tinylid.bin.gz", "tinylid.bin"),
            ],
        };
        let server = TestServer::start_with_delay(
            HashMap::from([
                ("models/en.tzf.gz".into(), en_gz),
                ("models/fa.tzf.gz".into(), fa_gz),
                ("models/silero_vad.onnx.gz".into(), vad_gz),
                ("models/tinylid.bin.gz".into(), lid_gz),
            ]),
            Duration::from_millis(2),
        );
        let manifest = manifest_with(vec![pack_en.clone(), pack_fa.clone()]);
        let mk = |dir: &PathBuf| {
            ModelManager::new(dir.clone(), manifest.clone())
                .with_base_url(server.base_url())
                .with_download_config(fast_config())
        };
        let (mm1, mm2) = (mk(&dir), mk(&dir));
        let (p1, p2) = (pack_en.clone(), pack_fa.clone());
        let t1 =
            std::thread::spawn(move || mm1.ensure_pack(&p1, &AtomicBool::new(false), &mut |_| {}));
        let t2 =
            std::thread::spawn(move || mm2.ensure_pack(&p2, &AtomicBool::new(false), &mut |_| {}));
        t1.join().unwrap().unwrap();
        t2.join().unwrap().unwrap();
        let mm = mk(&dir);
        assert!(mm.is_installed(&pack_en));
        assert!(mm.is_installed(&pack_fa));
        // Shared assets downloaded exactly once despite the race.
        assert_eq!(server.count("models/silero_vad.onnx.gz"), 1);
        assert_eq!(server.count("models/tinylid.bin.gz"), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn decompression_limit_refuses_zip_bomb() {
        let dir = test_dir("bomb");
        // 4 MiB of zeros compresses to a few KiB: ratio far past the cap.
        let gz = gz_bytes(&vec![0u8; 4 * 1024 * 1024]);
        let gz_path = dir.join("bomb.tzf.gz");
        std::fs::write(&gz_path, &gz).unwrap();
        let file = pack_file("models/bomb.tzf.gz", "bomb.tzf", &gz, false);
        let mm = ModelManager::new(dir.join("models"), Manifest::embedded().unwrap());
        let err = mm.install_local_gz(&file, &gz_path).unwrap_err();
        assert_eq!(err.code(), 3);
        assert!(!mm.installed_path(&file).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn download_resumes_with_range() {
        let payload = vec![7u8; 100_000];
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server_payload = payload.clone();
        let server = std::thread::spawn(move || {
            for _ in 0..2 {
                let (mut sock, _) = listener.accept().unwrap();
                let mut req = [0u8; 2048];
                let n = sock.read(&mut req).unwrap();
                let req = String::from_utf8_lossy(&req[..n]).to_string();
                if let Some(range) = req.lines().find(|l| l.to_lowercase().starts_with("range:")) {
                    let start: usize = range
                        .trim_start_matches(|c: char| !c.is_ascii_digit())
                        .trim_end_matches('-')
                        .parse()
                        .unwrap();
                    let body = &server_payload[start..];
                    write!(sock, "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nConnection: close\r\n\r\n", body.len(), start, server_payload.len() - 1, server_payload.len()).unwrap();
                    sock.write_all(body).unwrap();
                } else {
                    // First attempt: send half, then drop (simulated failure).
                    write!(
                        sock,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        server_payload.len()
                    )
                    .unwrap();
                    sock.write_all(&server_payload[..50_000]).unwrap();
                }
            }
        });
        let dir = test_dir("dl");
        let part = dir.join("f.part");
        let cancel = AtomicBool::new(false);
        download_resumable(
            &format!("http://{addr}/f.gz"),
            &part,
            payload.len() as u64,
            &cancel,
            &fast_config(),
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(std::fs::read(&part).unwrap(), payload);
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bad_content_range_restarts_cleanly() {
        // Server first answers a resume with the wrong range, then
        // serves the full body; the client must discard and recover.
        let payload = vec![9u8; 40_000];
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server_payload = payload.clone();
        let server = std::thread::spawn(move || {
            for attempt in 0..3 {
                let (mut sock, _) = listener.accept().unwrap();
                let mut req = [0u8; 2048];
                let n = sock.read(&mut req).unwrap();
                let req = String::from_utf8_lossy(&req[..n]).to_string();
                let has_range = req.to_lowercase().contains("range:");
                if attempt == 0 {
                    // Partial body, then drop, forcing a resume.
                    write!(
                        sock,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        server_payload.len()
                    )
                    .unwrap();
                    sock.write_all(&server_payload[..10_000]).unwrap();
                } else if attempt == 1 && has_range {
                    // Wrong range start (0 instead of 10000).
                    write!(sock, "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes 0-{}/{}\r\nConnection: close\r\n\r\n", server_payload.len(), server_payload.len() - 1, server_payload.len()).unwrap();
                    sock.write_all(&server_payload).unwrap();
                } else {
                    write!(
                        sock,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        server_payload.len()
                    )
                    .unwrap();
                    sock.write_all(&server_payload).unwrap();
                }
            }
        });
        let dir = test_dir("range");
        let part = dir.join("f.part");
        download_resumable(
            &format!("http://{addr}/f.gz"),
            &part,
            payload.len() as u64,
            &AtomicBool::new(false),
            &fast_config(),
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(std::fs::read(&part).unwrap(), payload);
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn oversized_and_404_downloads_fail_with_download_code() {
        let dir = test_dir("oversize");
        let gz = gz_bytes(b"small");
        let file = pack_file("models/m.tzf.gz", "m.tzf", &gz, false);
        let pack = Pack {
            id: "en".into(),
            languages: vec!["en".into()],
            default: true,
            files: vec![file],
        };
        // Server sends more bytes than the manifest size.
        let mut too_big = gz.clone();
        too_big.extend_from_slice(&[0u8; 1000]);
        let server = TestServer::start(HashMap::from([("models/m.tzf.gz".into(), too_big)]));
        let mm = ModelManager::new(dir.clone(), manifest_with(vec![pack.clone()]))
            .with_base_url(server.base_url())
            .with_download_config(DownloadConfig {
                max_attempts: 2,
                ..fast_config()
            });
        let err = mm
            .ensure_pack(&pack, &AtomicBool::new(false), &mut |_| {})
            .unwrap_err();
        assert_eq!(err.code(), 4);
        assert!(!mm.is_installed(&pack));
        drop(server);

        // 404 is fatal, not retried forever.
        let server = TestServer::start(HashMap::new());
        let mm = ModelManager::new(dir.clone(), manifest_with(vec![pack.clone()]))
            .with_base_url(server.base_url())
            .with_download_config(fast_config());
        let err = mm
            .ensure_pack(&pack, &AtomicBool::new(false), &mut |_| {})
            .unwrap_err();
        assert_eq!(err.code(), 4);
        assert_eq!(server.count("models/m.tzf.gz"), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancellation_stops_download() {
        let dir = test_dir("cancel");
        let gz = gz_bytes(&noise(300_000, 7));
        let file = pack_file("models/m.tzf.gz", "m.tzf", &gz, false);
        let pack = Pack {
            id: "en".into(),
            languages: vec!["en".into()],
            default: true,
            files: vec![file],
        };
        let server = TestServer::start_with_delay(
            HashMap::from([("models/m.tzf.gz".into(), gz)]),
            Duration::from_millis(20),
        );
        let mm = ModelManager::new(dir.clone(), manifest_with(vec![pack.clone()]))
            .with_base_url(server.base_url())
            .with_download_config(fast_config());
        // Pre-cancelled.
        let err = mm
            .ensure_pack(&pack, &AtomicBool::new(true), &mut |_| {})
            .unwrap_err();
        assert_eq!(err.code(), 9);
        // Cancel from the progress callback mid-download.
        let cancel = AtomicBool::new(false);
        let err = mm
            .ensure_pack(&pack, &cancel, &mut |p| {
                if matches!(p, Progress::Downloading { .. }) {
                    cancel.store(true, Ordering::Relaxed);
                }
            })
            .unwrap_err();
        assert_eq!(err.code(), 9);
        assert!(!mm.is_installed(&pack));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn progress_aggregator_is_monotonic_and_capped() {
        let pack = Pack {
            id: "en-fa".into(),
            languages: vec!["en".into(), "fa".into()],
            default: true,
            files: vec![
                PackFile {
                    path: "models/en-fa.tzf.gz".into(),
                    bytes: 100,
                    sha256: "a".repeat(64),
                    install_as: "en-fa.tzf".into(),
                    optional: false,
                    extracted_bytes: None,
                    extracted_sha256: None,
                },
                PackFile {
                    path: "models/silero_vad.onnx.gz".into(),
                    bytes: 50,
                    sha256: "b".repeat(64),
                    install_as: "silero_vad.onnx".into(),
                    optional: false,
                    extracted_bytes: None,
                    extracted_sha256: None,
                },
                PackFile {
                    path: "models/tinypar.tpar.gz".into(),
                    bytes: 999,
                    sha256: "c".repeat(64),
                    install_as: "tinypar.tpar".into(),
                    optional: true,
                    extracted_bytes: None,
                    extracted_sha256: None,
                },
            ],
        };
        // Optional excluded from total.
        let mut agg = ProgressAggregator::new(&pack, false);
        assert_eq!(agg.total(), 150);
        let dl = |file: &str, done: u64| Progress::Downloading {
            file: file.into(),
            done,
            total: 0,
        };
        assert_eq!(agg.observe(&dl("en-fa.tzf", 80)), (80, 150));
        // Retry restarts the file at 0: must not move backwards.
        assert_eq!(agg.observe(&dl("en-fa.tzf", 0)), (80, 150));
        assert_eq!(agg.observe(&dl("en-fa.tzf", 100)), (100, 150));
        // Overshoot is clamped to the file size.
        assert_eq!(agg.observe(&dl("en-fa.tzf", 10_000)), (100, 150));
        assert_eq!(
            agg.observe(&Progress::Done {
                file: "en-fa.tzf".into()
            }),
            (100, 150)
        );
        // Duplicate Done must not double-count.
        assert_eq!(
            agg.observe(&Progress::Done {
                file: "en-fa.tzf".into()
            }),
            (100, 150)
        );
        assert_eq!(
            agg.observe(&Progress::AlreadyInstalled {
                file: "silero_vad.onnx".into()
            }),
            (150, 150)
        );
        assert_eq!(agg.percent(), 100.0);

        // Everything already installed: straight to 100%, no double count.
        let mut agg = ProgressAggregator::new(&pack, false);
        assert_eq!(
            agg.observe(&Progress::AlreadyInstalled {
                file: "en-fa.tzf".into()
            }),
            (100, 150)
        );
        assert_eq!(
            agg.observe(&Progress::AlreadyInstalled {
                file: "silero_vad.onnx".into()
            }),
            (150, 150)
        );
        assert!(agg.percent() <= 100.0);
    }

    #[test]
    fn install_lock_blocks_second_holder_until_cancel() {
        let dir = test_dir("xlock");
        let cancel = AtomicBool::new(false);
        let _held = acquire_install_lock(&dir, &cancel).unwrap();
        // Second acquisition (separate open, like another process)
        // must wait; cancelling unblocks it with Error::Cancelled.
        let cancel2 = Arc::new(AtomicBool::new(false));
        let (dir2, cancel3) = (dir.clone(), cancel2.clone());
        let waiter = std::thread::spawn(move || acquire_install_lock(&dir2, &cancel3));
        std::thread::sleep(Duration::from_millis(250));
        cancel2.store(true, Ordering::Relaxed);
        let err = waiter.join().unwrap().unwrap_err();
        assert_eq!(err.code(), 9);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_part_is_discarded_not_followed() {
        let dir = test_dir("partlink");
        let payload = noise(20_000, 7);
        let gz = gz_bytes(&payload);
        let file = pack_file("models/m.tzf.gz", "m.tzf", &gz, false);
        let pack = Pack {
            id: "en".into(),
            languages: vec!["en".into()],
            default: true,
            files: vec![file.clone()],
        };
        let server = TestServer::start(HashMap::from([("models/m.tzf.gz".into(), gz)]));
        let mm = ModelManager::new(dir.clone(), manifest_with(vec![pack.clone()]))
            .with_base_url(server.base_url())
            .with_download_config(fast_config());
        // Plant a .part symlink pointing outside the model dir.
        let victim = dir.join("victim.txt");
        std::fs::write(&victim, b"precious").unwrap();
        std::os::unix::fs::symlink(&victim, dir.join("m.tzf.gz.part")).unwrap();
        mm.ensure_pack(&pack, &AtomicBool::new(false), &mut |_| {})
            .unwrap();
        assert!(mm.is_installed(&pack));
        assert_eq!(std::fs::read(&victim).unwrap(), b"precious");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
