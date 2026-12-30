//! Multilingual model registry (0.5.0): one model pack = one record.
//!
//! A pack such as `en-fa` is a single model serving many languages.
//! Before 0.5.0 core had no registry at all: the manifest and the
//! download engine were already pack-centric and idempotent per file,
//! but every surface re-derived "is language X available, via which
//! pack?" on its own, language-first shells pinned exactly one pack
//! per language, and pack removal was implemented twice outside core.
//! That is how a user with `en-es-it-pt` installed could still be
//! offered a second download for English.
//!
//! This module is the single core implementation surfaces should use:
//!
//! - [`ModelManager::registry_snapshot`] — one [`PackRecord`] per
//!   manifest pack (never one per language), with installed state
//!   derived from verified files on disk.
//! - [`ModelManager::language_availability`] /
//!   [`ModelManager::installed_languages`] — language availability
//!   **derived** from installed packs; there is no per-language
//!   installed flag anywhere to drift out of sync.
//! - [`ModelManager::ensure_language`] — reuse any installed pack
//!   covering the language before downloading anything; only when no
//!   installed pack covers it is the smallest covering pack ensured.
//! - [`ModelManager::remove_pack`] — core-owned removal (shared
//!   assets kept while another installed pack needs them) reporting
//!   exactly which languages lose availability.
//! - A persisted index (`.avatype-registry.json`, schema v2, one
//!   record per pack) maintained by ensure/remove. It is an index,
//!   never the source of truth: availability always comes from
//!   verified files + sidecars, a missing/corrupt index is rebuilt
//!   from disk, and legacy per-language records (schema v1) are
//!   migrated by grouping them under their pack — existing installs
//!   are recognized with no re-download.

use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use serde::{Deserialize, Serialize};

use crate::manifest::Pack;
use crate::model_manager::{
    acquire_install_lock, atomic_replace, dir_lock, unique_tmp_path, FileStatus, ModelManager,
    Progress,
};
use crate::{Error, Result};

/// Persisted registry index filename inside the model directory.
pub const REGISTRY_FILE: &str = ".avatype-registry.json";
/// Current persisted registry schema (one record per pack).
pub const REGISTRY_SCHEMA_VERSION: u32 = 2;

/// One registry record: a single model pack and every language it
/// serves. There is exactly one of these per pack, however many
/// languages the pack covers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackRecord {
    pub pack_id: String,
    /// All languages this one model serves (manifest order).
    pub languages: Vec<String>,
    pub default: bool,
    /// True only when every required file is present and verified.
    pub installed: bool,
    /// Required files not currently verified-installed.
    pub missing_files: Vec<String>,
    /// Compressed bytes a fresh install would download (required
    /// files only).
    pub download_bytes: u64,
}

/// Availability of one language, derived from installed packs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageAvailability {
    pub code: String,
    /// True when at least one installed pack covers this language.
    pub available: bool,
    /// Installed packs covering the language, smallest first.
    pub installed_packs: Vec<String>,
    /// Every manifest pack covering the language, smallest first.
    pub covering_packs: Vec<String>,
}

/// Result of [`ModelManager::ensure_language`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnsureLanguageReport {
    pub language: String,
    /// The pack that now serves the language.
    pub pack_id: String,
    /// Every language the pack serves (the download, if any, bought
    /// all of them at once).
    pub pack_languages: Vec<String>,
    /// True when an already-installed covering pack was reused and
    /// nothing was downloaded or re-registered.
    pub reused_installed_pack: bool,
}

/// Result of [`ModelManager::remove_pack`]: the language-sync report
/// surfaces render instead of guessing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemovalReport {
    pub pack_id: String,
    /// Languages the removed pack served.
    pub pack_languages: Vec<String>,
    pub removed_files: Vec<String>,
    /// Files kept because another installed pack still needs them.
    pub kept_shared_files: Vec<String>,
    /// Pack languages still available via another installed pack.
    pub languages_still_available: Vec<String>,
    /// Pack languages no longer available after removal.
    pub languages_now_unavailable: Vec<String>,
}

/// The persisted registry index (schema v2). Keyed by pack id, so a
/// duplicate record for one pack is structurally impossible.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryFile {
    pub schema_version: u32,
    pub packs: BTreeMap<String, RegisteredPack>,
}

/// One persisted pack registration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisteredPack {
    pub languages: Vec<String>,
    pub files: Vec<String>,
}

/// Outcome of loading/syncing the persisted registry index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistrySyncReport {
    pub registry: RegistryFile,
    /// Set when a legacy schema was migrated (e.g. `Some(1)`).
    pub migrated_from: Option<u32>,
    /// True when the index was missing/corrupt and rebuilt from
    /// verified on-disk state.
    pub rebuilt: bool,
}

impl ModelManager {
    pub fn registry_path(&self) -> PathBuf {
        self.dir.join(REGISTRY_FILE)
    }

    /// Verify a pack's required files with a per-call cache, so
    /// shared assets (VAD/TinyLID) are hashed once per snapshot, not
    /// once per pack that references them.
    fn pack_installed_cached(&self, pack: &Pack, cache: &mut HashMap<String, bool>) -> bool {
        pack.files
            .iter()
            .filter(|f| !f.optional)
            .all(|f| self.file_installed_cached(f, cache))
    }

    fn file_installed_cached(
        &self,
        file: &crate::manifest::PackFile,
        cache: &mut HashMap<String, bool>,
    ) -> bool {
        *cache
            .entry(file.install_as.clone())
            .or_insert_with(|| self.verify_file(file).is_installed())
    }

    /// One record per manifest pack, installed state derived from
    /// verified files. Pure read: writes nothing.
    pub fn registry_snapshot(&self) -> Vec<PackRecord> {
        let mut cache = HashMap::new();
        self.manifest
            .packs
            .iter()
            .map(|pack| {
                let missing_files: Vec<String> = pack
                    .files
                    .iter()
                    .filter(|f| !f.optional)
                    .filter(|f| !self.file_installed_cached(f, &mut cache))
                    .map(|f| f.install_as.clone())
                    .collect();
                PackRecord {
                    pack_id: pack.id.clone(),
                    languages: pack.languages.clone(),
                    default: pack.default,
                    installed: missing_files.is_empty(),
                    missing_files,
                    download_bytes: pack.download_bytes(false),
                }
            })
            .collect()
    }

    /// Availability of one language, derived from installed packs.
    /// Unknown codes report `available: false` with no covering packs
    /// (use [`Self::ensure_language`] for the typed error).
    pub fn language_availability(&self, code: &str) -> LanguageAvailability {
        let mut cache = HashMap::new();
        let covering = crate::languages::packs_for_language(&self.manifest, code);
        let installed_packs: Vec<String> = covering
            .iter()
            .filter(|p| self.pack_installed_cached(p, &mut cache))
            .map(|p| p.id.clone())
            .collect();
        LanguageAvailability {
            code: code.to_string(),
            available: !installed_packs.is_empty(),
            installed_packs,
            covering_packs: covering.iter().map(|p| p.id.clone()).collect(),
        }
    }

    /// Availability for every language any manifest pack covers,
    /// sorted by code.
    pub fn all_language_availability(&self) -> Vec<LanguageAvailability> {
        let snapshot = self.registry_snapshot();
        let mut by_code: BTreeMap<String, LanguageAvailability> = BTreeMap::new();
        // Covering packs smallest-first, matching packs_for_language.
        let mut packs: Vec<&Pack> = self.manifest.packs.iter().collect();
        packs.sort_by_key(|p| p.total_bytes());
        let installed: std::collections::HashSet<&str> = snapshot
            .iter()
            .filter(|r| r.installed)
            .map(|r| r.pack_id.as_str())
            .collect();
        for pack in packs {
            for code in &pack.languages {
                let entry = by_code
                    .entry(code.clone())
                    .or_insert_with(|| LanguageAvailability {
                        code: code.clone(),
                        available: false,
                        installed_packs: Vec::new(),
                        covering_packs: Vec::new(),
                    });
                entry.covering_packs.push(pack.id.clone());
                if installed.contains(pack.id.as_str()) {
                    entry.installed_packs.push(pack.id.clone());
                    entry.available = true;
                }
            }
        }
        by_code.into_values().collect()
    }

    /// Every language currently usable offline: the union of the
    /// languages of all installed packs, sorted.
    pub fn installed_languages(&self) -> Vec<String> {
        self.all_language_availability()
            .into_iter()
            .filter(|a| a.available)
            .map(|a| a.code)
            .collect()
    }

    /// The pack that should serve `code`: the smallest **installed**
    /// covering pack if one exists, else the smallest covering pack
    /// (the one a download would fetch). `None` for unknown codes.
    pub fn pack_for_language(&self, code: &str) -> Option<&Pack> {
        let covering = crate::languages::packs_for_language(&self.manifest, code);
        let mut cache = HashMap::new();
        covering
            .iter()
            .find(|p| self.pack_installed_cached(p, &mut cache))
            .copied()
            .or_else(|| covering.first().copied())
    }

    /// Ensure `code` is usable offline, reusing an installed covering
    /// pack before downloading anything. This is the operation
    /// language-first surfaces must call: ensuring a second language
    /// of an installed multilingual pack downloads nothing and
    /// registers nothing new. When a download is needed, the smallest
    /// covering pack is ensured once and every language it serves
    /// becomes available together.
    pub fn ensure_language(
        &self,
        code: &str,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<EnsureLanguageReport> {
        let availability = self.language_availability(code);
        if availability.covering_packs.is_empty() {
            return Err(Error::UnsupportedLanguage(format!(
                "no model pack covers language {code:?}"
            )));
        }
        if let Some(pack_id) = availability.installed_packs.first() {
            let pack = self
                .manifest
                .pack(pack_id)
                .expect("covering pack from own manifest");
            return Ok(EnsureLanguageReport {
                language: code.to_string(),
                pack_id: pack.id.clone(),
                pack_languages: pack.languages.clone(),
                reused_installed_pack: true,
            });
        }
        let pack = self
            .manifest
            .pack(&availability.covering_packs[0])
            .expect("covering pack from own manifest")
            .clone();
        self.ensure_pack(&pack, cancel, on_progress)?;
        Ok(EnsureLanguageReport {
            language: code.to_string(),
            pack_id: pack.id.clone(),
            pack_languages: pack.languages.clone(),
            reused_installed_pack: false,
        })
    }

    /// Remove a pack's files and its registry record. Files shared
    /// with another **installed** pack (VAD/TinyLID/tinypar) are kept.
    /// The report states exactly which of the pack's languages remain
    /// available via other packs and which do not, so every dependent
    /// language state syncs from this one result. Removing a pack
    /// that is not installed still clears its partial downloads,
    /// sidecars and registry record.
    pub fn remove_pack(&self, pack_id: &str) -> Result<RemovalReport> {
        let pack = self
            .manifest
            .pack(pack_id)
            .cloned()
            .ok_or_else(|| Error::UnknownPack(format!("unknown model pack {pack_id:?}")))?;
        std::fs::create_dir_all(&self.dir)?;
        let lock = dir_lock(&self.dir);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let _file_lock = acquire_install_lock(&self.dir, &AtomicBool::new(false))?;

        // Which other packs are installed (only those sharing a file
        // with this pack can keep a file alive).
        let mut cache = HashMap::new();
        let sharing_installed: Vec<&Pack> = self
            .manifest
            .packs
            .iter()
            .filter(|other| {
                other.id != pack.id
                    && other
                        .files
                        .iter()
                        .any(|of| pack.files.iter().any(|f| f.install_as == of.install_as))
            })
            .filter(|other| self.pack_installed_cached(other, &mut cache))
            .collect();

        let mut removed_files = Vec::new();
        let mut kept_shared_files = Vec::new();
        for file in &pack.files {
            let shared = sharing_installed
                .iter()
                .any(|other| other.files.iter().any(|f| f.install_as == file.install_as));
            if shared {
                kept_shared_files.push(file.install_as.clone());
                continue;
            }
            for name in [
                file.install_as.clone(),
                format!("{}.avatype.json", file.install_as),
                format!("{}.gz.part", file.install_as),
            ] {
                let path = self.dir.join(&name);
                // Unlink symlinks themselves, never follow them.
                if std::fs::symlink_metadata(&path).is_ok() {
                    std::fs::remove_file(&path)?;
                    if name == file.install_as {
                        removed_files.push(name);
                    }
                }
            }
        }
        self.unregister_pack_unlocked(pack_id)?;
        drop(_file_lock);
        drop(_guard);

        let mut languages_still_available = Vec::new();
        let mut languages_now_unavailable = Vec::new();
        for code in &pack.languages {
            if self.language_availability(code).available {
                languages_still_available.push(code.clone());
            } else {
                languages_now_unavailable.push(code.clone());
            }
        }
        Ok(RemovalReport {
            pack_id: pack.id.clone(),
            pack_languages: pack.languages.clone(),
            removed_files,
            kept_shared_files,
            languages_still_available,
            languages_now_unavailable,
        })
    }

    // ---- persisted index ---------------------------------------------

    /// Load the persisted registry, migrating legacy per-language
    /// records (schema v1) and rebuilding from verified on-disk state
    /// when the index is missing or corrupt. The result is persisted
    /// atomically whenever it changed. Existing installs are never
    /// distrusted or re-downloaded because of the index.
    pub fn sync_registry_file(&self) -> Result<RegistrySyncReport> {
        std::fs::create_dir_all(&self.dir)?;
        let lock = dir_lock(&self.dir);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let _file_lock = acquire_install_lock(&self.dir, &AtomicBool::new(false))?;
        self.sync_registry_unlocked()
    }

    fn sync_registry_unlocked(&self) -> Result<RegistrySyncReport> {
        let path = self.registry_path();
        let raw = match std::fs::read_to_string(&path) {
            Ok(r) => r,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let registry = self.rebuild_registry();
                self.write_registry(&registry)?;
                return Ok(RegistrySyncReport {
                    registry,
                    migrated_from: None,
                    rebuilt: true,
                });
            }
            Err(e) => return Err(Error::Io(e)),
        };
        match parse_registry(&raw, &self.manifest) {
            Ok((registry, migrated_from)) => {
                if migrated_from.is_some() {
                    self.write_registry(&registry)?;
                }
                Ok(RegistrySyncReport {
                    registry,
                    migrated_from,
                    rebuilt: false,
                })
            }
            Err(_) => {
                // Corrupt index: rebuild from verified disk state.
                // Installed model files are untouched.
                let registry = self.rebuild_registry();
                self.write_registry(&registry)?;
                Ok(RegistrySyncReport {
                    registry,
                    migrated_from: None,
                    rebuilt: true,
                })
            }
        }
    }

    /// Registry rebuilt from what is actually installed and verified
    /// on disk right now (pre-0.5.0 installs included).
    fn rebuild_registry(&self) -> RegistryFile {
        let mut packs = BTreeMap::new();
        for record in self.registry_snapshot() {
            if record.installed {
                if let Some(pack) = self.manifest.pack(&record.pack_id) {
                    packs.insert(
                        pack.id.clone(),
                        RegisteredPack {
                            languages: pack.languages.clone(),
                            files: pack.files.iter().map(|f| f.install_as.clone()).collect(),
                        },
                    );
                }
            }
        }
        RegistryFile {
            schema_version: REGISTRY_SCHEMA_VERSION,
            packs,
        }
    }

    fn write_registry(&self, registry: &RegistryFile) -> Result<()> {
        let tmp = unique_tmp_path(&self.dir, REGISTRY_FILE);
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        let json = serde_json::to_string_pretty(registry)?;
        if let Err(e) = f.write_all(json.as_bytes()).and_then(|()| f.sync_all()) {
            let _ = std::fs::remove_file(&tmp);
            return Err(Error::Io(e));
        }
        drop(f);
        atomic_replace(&tmp, &self.registry_path())
    }

    /// Register (or refresh) one pack's single registry record.
    /// Idempotent: registering the same pack again replaces its one
    /// record with current manifest languages/files — this is also
    /// how a pack update syncs every dependent language at once.
    /// Caller must hold the install locks.
    pub(crate) fn register_pack_unlocked(&self, pack: &Pack) -> Result<()> {
        let mut report = self.sync_registry_unlocked()?;
        report.registry.packs.insert(
            pack.id.clone(),
            RegisteredPack {
                languages: pack.languages.clone(),
                files: pack.files.iter().map(|f| f.install_as.clone()).collect(),
            },
        );
        report.registry.schema_version = REGISTRY_SCHEMA_VERSION;
        self.write_registry(&report.registry)
    }

    fn unregister_pack_unlocked(&self, pack_id: &str) -> Result<()> {
        let mut report = self.sync_registry_unlocked()?;
        if report.registry.packs.remove(pack_id).is_some() {
            self.write_registry(&report.registry)?;
        }
        Ok(())
    }
}

/// Parse a persisted registry of any known schema. Returns the v2
/// registry plus the schema it was migrated from, if any.
///
/// Legacy v1 was per-language — `{"schema_version":1,"languages":
/// {"fa":{"pack":"en-fa"},"en":"en-fa"}}` (both value shapes are
/// accepted). Migration groups language entries under their pack, so
/// `en` + `fa` pointing at `en-fa` become **one** `en-fa` record;
/// manifest languages win for known packs, unknown packs keep their
/// legacy language list so nothing is silently dropped.
fn parse_registry(
    raw: &str,
    manifest: &crate::manifest::Manifest,
) -> Result<(RegistryFile, Option<u32>)> {
    let value: serde_json::Value = serde_json::from_str(raw)?;
    let version = value
        .get("schema_version")
        .and_then(|v| v.as_u64())
        .unwrap_or(1) as u32;
    match version {
        REGISTRY_SCHEMA_VERSION => {
            let registry: RegistryFile = serde_json::from_value(value)?;
            Ok((registry, None))
        }
        1 => {
            let languages = value
                .get("languages")
                .and_then(|v| v.as_object())
                .ok_or_else(|| Error::Msg("legacy registry has no languages object".into()))?;
            let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for (code, entry) in languages {
                let pack_id = entry
                    .as_str()
                    .map(|s| s.to_string())
                    .or_else(|| {
                        entry
                            .get("pack")
                            .and_then(|p| p.as_str())
                            .map(|s| s.to_string())
                    })
                    .ok_or_else(|| {
                        Error::Msg(format!("legacy registry entry for {code:?} has no pack"))
                    })?;
                grouped.entry(pack_id).or_default().push(code.clone());
            }
            let mut packs = BTreeMap::new();
            for (pack_id, mut legacy_languages) in grouped {
                legacy_languages.sort();
                legacy_languages.dedup();
                let registered = match manifest.pack(&pack_id) {
                    Some(pack) => RegisteredPack {
                        languages: pack.languages.clone(),
                        files: pack.files.iter().map(|f| f.install_as.clone()).collect(),
                    },
                    None => RegisteredPack {
                        languages: legacy_languages,
                        files: Vec::new(),
                    },
                };
                packs.insert(pack_id, registered);
            }
            Ok((
                RegistryFile {
                    schema_version: REGISTRY_SCHEMA_VERSION,
                    packs,
                },
                Some(1),
            ))
        }
        other => Err(Error::Msg(format!(
            "unsupported registry schema_version {other}"
        ))),
    }
}

/// File status label helper for surfaces rendering a snapshot.
pub fn file_status_label(status: &FileStatus) -> &'static str {
    match status {
        FileStatus::Installed => "installed",
        FileStatus::Missing => "missing",
        FileStatus::Corrupt(_) => "corrupt",
        FileStatus::Unverified(_) => "unverified",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{Manifest, PackFile, Source};
    use crate::model_manager::DownloadConfig;
    use sha2::{Digest, Sha256};
    use std::collections::HashMap as Map;
    use std::io::Read;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    fn gz_bytes(data: &[u8]) -> Vec<u8> {
        // Stored-block gzip by hand (no flate2 dev-dependency needed).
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
        let mut crc = 0xFFFF_FFFFu32;
        for &b in data {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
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

    fn pack_file(install_as: &str, payload: &[u8]) -> (PackFile, Vec<u8>) {
        let gz = gz_bytes(payload);
        (
            PackFile {
                path: format!("models/{install_as}.gz"),
                bytes: gz.len() as u64,
                sha256: sha_of(&gz),
                install_as: install_as.into(),
                optional: false,
                extracted_bytes: None,
                extracted_sha256: None,
            },
            gz,
        )
    }

    /// A pack plus the gz payloads a server/local install needs.
    struct Fixture {
        pack: Pack,
        payloads: Map<String, Vec<u8>>, // path -> gz bytes
    }

    fn fixture(id: &str, languages: &[&str], recognizer_payload: &[u8]) -> Fixture {
        let (rec, rec_gz) = pack_file(&format!("{id}.tzf"), recognizer_payload);
        let (vad, vad_gz) = pack_file("silero_vad.onnx", b"shared vad bytes");
        let mut payloads = Map::new();
        payloads.insert(rec.path.clone(), rec_gz);
        payloads.insert(vad.path.clone(), vad_gz);
        Fixture {
            pack: Pack {
                id: id.into(),
                languages: languages.iter().map(|s| s.to_string()).collect(),
                default: false,
                files: vec![rec, vad],
            },
            payloads,
        }
    }

    fn manifest(packs: Vec<Pack>) -> Manifest {
        Manifest {
            manifest_version: 1,
            source: Source {
                provider: "huggingface".into(),
                repo: "TelegramMessenger/TinyASR".into(),
                revision: "7a22af6ecb5b28aab96afb92be6b528b079a4d7d".into(),
            },
            packs,
        }
    }

    fn test_dir(tag: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "avatype-registry-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Counting HTTP server (Range not needed: fresh downloads only).
    struct Server {
        addr: std::net::SocketAddr,
        counts: Arc<Mutex<Map<String, usize>>>,
        stop: Arc<AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl Server {
        fn start(files: Map<String, Vec<u8>>) -> Self {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.set_nonblocking(true).unwrap();
            let addr = listener.local_addr().unwrap();
            let counts = Arc::new(Mutex::new(Map::new()));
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
                                match files.get(&path) {
                                    Some(body) => {
                                        let _ = write!(
                                            sock,
                                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                            body.len()
                                        );
                                        let _ = sock.write_all(body);
                                    }
                                    None => {
                                        let _ = write!(
                                            sock,
                                            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                                        );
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
        fn total_requests(&self) -> usize {
            self.counts.lock().unwrap().values().sum()
        }
        fn count(&self, path: &str) -> usize {
            self.counts.lock().unwrap().get(path).copied().unwrap_or(0)
        }
    }

    impl Drop for Server {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(h) = self.handle.take() {
                let _ = h.join();
            }
        }
    }

    fn manager(dir: &std::path::Path, packs: Vec<Pack>, server: Option<&Server>) -> ModelManager {
        let mut mm = ModelManager::new(dir.to_path_buf(), manifest(packs)).with_download_config(
            DownloadConfig {
                max_attempts: 2,
                connect_timeout: Duration::from_secs(5),
                read_timeout: Duration::from_secs(5),
                backoff_base: Duration::from_millis(1),
            },
        );
        if let Some(s) = server {
            mm = mm.with_base_url(s.base_url());
        }
        mm
    }

    #[test]
    fn multilingual_pack_registers_once_second_language_no_download() {
        let dir = test_dir("once");
        let en_fa = fixture("en-fa", &["en", "fa"], b"en-fa recognizer v1");
        let server = Server::start(en_fa.payloads.clone());
        let mm = manager(&dir, vec![en_fa.pack.clone()], Some(&server));
        let cancel = AtomicBool::new(false);

        // Ensure Persian first: one pack download buys both languages.
        let report = mm.ensure_language("fa", &cancel, &mut |_| {}).unwrap();
        assert_eq!(report.pack_id, "en-fa");
        assert_eq!(report.pack_languages, vec!["en", "fa"]);
        assert!(!report.reused_installed_pack);
        let requests_after_first = server.total_requests();
        assert_eq!(requests_after_first, 2, "recognizer + shared VAD");

        // Ensure English second: reuse, zero new requests.
        let report = mm.ensure_language("en", &cancel, &mut |_| {}).unwrap();
        assert_eq!(report.pack_id, "en-fa");
        assert!(report.reused_installed_pack);
        assert_eq!(server.total_requests(), requests_after_first);

        // Exactly one registry record, serving both languages.
        let sync = mm.sync_registry_file().unwrap();
        assert_eq!(sync.registry.packs.len(), 1);
        assert_eq!(
            sync.registry.packs["en-fa"].languages,
            vec!["en".to_string(), "fa".to_string()]
        );
        // Availability derived for both languages from that one pack.
        assert!(mm.language_availability("fa").available);
        assert!(mm.language_availability("en").available);
        assert_eq!(mm.installed_languages(), vec!["en", "fa"]);
        let snapshot = mm.registry_snapshot();
        assert_eq!(snapshot.len(), 1);
        assert!(snapshot[0].installed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ensure_language_reuses_other_installed_covering_pack() {
        // The root-cause case: en-es-it-pt installed, then English is
        // requested. No en-fa download may happen.
        let dir = test_dir("reuse");
        let romance = fixture("en-es-it-pt", &["en", "es", "it", "pt"], b"romance rec");
        let en_fa = fixture("en-fa", &["en", "fa"], b"en-fa rec");
        let mut payloads = romance.payloads.clone();
        payloads.extend(en_fa.payloads.clone());
        let server = Server::start(payloads);
        let mm = manager(
            &dir,
            vec![en_fa.pack.clone(), romance.pack.clone()],
            Some(&server),
        );
        let cancel = AtomicBool::new(false);
        mm.ensure_pack(&romance.pack, &cancel, &mut |_| {}).unwrap();
        let before = server.total_requests();
        let report = mm.ensure_language("en", &cancel, &mut |_| {}).unwrap();
        assert_eq!(report.pack_id, "en-es-it-pt");
        assert!(report.reused_installed_pack);
        assert_eq!(server.total_requests(), before, "no redundant download");
        assert_eq!(mm.pack_for_language("en").unwrap().id, "en-es-it-pt");
        // Persian is not covered by the installed pack: smallest
        // covering pack (en-fa) is fetched, once.
        let report = mm.ensure_language("fa", &cancel, &mut |_| {}).unwrap();
        assert_eq!(report.pack_id, "en-fa");
        assert!(!report.reused_installed_pack);
        assert_eq!(server.count("models/en-fa.tzf.gz"), 1);
        // Unknown language: typed error, no download.
        let err = mm.ensure_language("xx", &cancel, &mut |_| {}).unwrap_err();
        assert_eq!(err.code(), 5);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ensure_language_generic_fr_de_and_tr_az_no_redownload() {
        // Genericity beyond en-fa: ensuring the second language of
        // fr-de / tr-az reuses the installed pack, zero downloads.
        let dir = test_dir("frde-traz");
        let fr_de = fixture("fr-de", &["fr", "de"], b"fr-de rec");
        let tr_az = fixture("tr-az", &["tr", "az"], b"tr-az rec");
        let mut payloads = fr_de.payloads.clone();
        payloads.extend(tr_az.payloads.clone());
        let server = Server::start(payloads);
        let mm = manager(
            &dir,
            vec![fr_de.pack.clone(), tr_az.pack.clone()],
            Some(&server),
        );
        let cancel = AtomicBool::new(false);
        let report = mm.ensure_language("fr", &cancel, &mut |_| {}).unwrap();
        assert_eq!(report.pack_id, "fr-de");
        assert!(!report.reused_installed_pack);
        let report = mm.ensure_language("az", &cancel, &mut |_| {}).unwrap();
        assert_eq!(report.pack_id, "tr-az");
        assert!(!report.reused_installed_pack);
        let before = server.total_requests();
        for (code, pack_id) in [("de", "fr-de"), ("tr", "tr-az")] {
            let report = mm.ensure_language(code, &cancel, &mut |_| {}).unwrap();
            assert_eq!(report.pack_id, pack_id, "{code}");
            assert!(report.reused_installed_pack, "{code}");
            assert!(mm.language_availability(code).available, "{code}");
        }
        assert_eq!(server.total_requests(), before, "no redundant download");
        assert_eq!(mm.installed_languages(), vec!["az", "de", "fr", "tr"]);
        assert_eq!(mm.sync_registry_file().unwrap().registry.packs.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn delete_one_overlap_pack_keeps_english_via_the_other() {
        // en is covered by both en-fa and en-km: deleting one must
        // keep English available (and reusable, zero download)
        // while the deleted pack's other language goes away.
        let dir = test_dir("overlap-delete");
        let en_fa = fixture("en-fa", &["en", "fa"], b"en-fa rec");
        let en_km = fixture("en-km", &["en", "km"], b"en-km rec");
        let mut payloads = en_fa.payloads.clone();
        payloads.extend(en_km.payloads.clone());
        let server = Server::start(payloads);
        let mm = manager(
            &dir,
            vec![en_fa.pack.clone(), en_km.pack.clone()],
            Some(&server),
        );
        let cancel = AtomicBool::new(false);
        mm.ensure_pack(&en_fa.pack, &cancel, &mut |_| {}).unwrap();
        mm.ensure_pack(&en_km.pack, &cancel, &mut |_| {}).unwrap();
        assert_eq!(mm.installed_languages(), vec!["en", "fa", "km"]);

        let removal = mm.remove_pack("en-fa").unwrap();
        assert_eq!(removal.languages_still_available, vec!["en"]);
        assert_eq!(removal.languages_now_unavailable, vec!["fa"]);
        assert!(mm.language_availability("en").available);
        assert_eq!(
            mm.language_availability("en").installed_packs,
            vec!["en-km".to_string()]
        );
        assert!(!mm.language_availability("fa").available);
        assert_eq!(mm.pack_for_language("en").unwrap().id, "en-km");
        // Ensuring English after the deletion reuses en-km.
        let before = server.total_requests();
        let report = mm.ensure_language("en", &cancel, &mut |_| {}).unwrap();
        assert_eq!(report.pack_id, "en-km");
        assert!(report.reused_installed_pack);
        assert_eq!(server.total_requests(), before, "no redundant download");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn more_than_two_languages_one_record_delete_syncs_all() {
        let dir = test_dir("six");
        let balkan = fixture(
            "bg-sr-hr-bs-sl-mk",
            &["bg", "sr", "hr", "bs", "sl", "mk"],
            b"balkan rec",
        );
        let server = Server::start(balkan.payloads.clone());
        let mm = manager(&dir, vec![balkan.pack.clone()], Some(&server));
        let cancel = AtomicBool::new(false);
        mm.ensure_language("hr", &cancel, &mut |_| {}).unwrap();
        assert_eq!(
            mm.installed_languages(),
            vec!["bg", "bs", "hr", "mk", "sl", "sr"]
        );
        assert_eq!(mm.sync_registry_file().unwrap().registry.packs.len(), 1);

        let removal = mm.remove_pack("bg-sr-hr-bs-sl-mk").unwrap();
        assert_eq!(removal.pack_languages.len(), 6);
        assert_eq!(removal.languages_now_unavailable.len(), 6);
        assert!(removal.languages_still_available.is_empty());
        assert!(mm.installed_languages().is_empty());
        for code in ["bg", "sr", "hr", "bs", "sl", "mk"] {
            assert!(!mm.language_availability(code).available, "{code}");
        }
        assert!(mm.sync_registry_file().unwrap().registry.packs.is_empty());
        assert!(!dir.join("bg-sr-hr-bs-sl-mk.tzf").exists());
        // Unknown pack: typed error.
        assert_eq!(mm.remove_pack("nope").unwrap_err().code(), 11);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn delete_keeps_shared_assets_and_languages_covered_elsewhere() {
        let dir = test_dir("shared");
        let en_fa = fixture("en-fa", &["en", "fa"], b"en-fa rec");
        let fa = fixture("fa", &["fa"], b"fa rec");
        let mut payloads = en_fa.payloads.clone();
        payloads.extend(fa.payloads.clone());
        let server = Server::start(payloads);
        let mm = manager(
            &dir,
            vec![en_fa.pack.clone(), fa.pack.clone()],
            Some(&server),
        );
        let cancel = AtomicBool::new(false);
        mm.ensure_pack(&en_fa.pack, &cancel, &mut |_| {}).unwrap();
        mm.ensure_pack(&fa.pack, &cancel, &mut |_| {}).unwrap();
        assert_eq!(mm.installed_languages(), vec!["en", "fa"]);

        let removal = mm.remove_pack("en-fa").unwrap();
        // VAD shared with the still-installed fa pack: kept.
        assert_eq!(removal.kept_shared_files, vec!["silero_vad.onnx"]);
        assert!(dir.join("silero_vad.onnx").exists());
        assert!(!dir.join("en-fa.tzf").exists());
        // fa survives via its own pack; en does not.
        assert_eq!(removal.languages_still_available, vec!["fa"]);
        assert_eq!(removal.languages_now_unavailable, vec!["en"]);
        assert!(mm.language_availability("fa").available);
        assert!(!mm.language_availability("en").available);
        let sync = mm.sync_registry_file().unwrap();
        assert_eq!(sync.registry.packs.len(), 1);
        assert!(sync.registry.packs.contains_key("fa"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn update_syncs_languages_and_downloads_only_changed_files() {
        let dir = test_dir("update");
        let v1 = fixture("en-fa", &["en", "fa"], b"recognizer v1");
        let server = Server::start(v1.payloads.clone());
        let mm = manager(&dir, vec![v1.pack.clone()], Some(&server));
        let cancel = AtomicBool::new(false);
        mm.ensure_language("fa", &cancel, &mut |_| {}).unwrap();

        // Manifest update: same pack id, recognizer bytes changed and
        // the pack now also serves Arabic.
        let v2 = fixture("en-fa", &["en", "fa", "ar"], b"recognizer v2 changed");
        let server2 = Server::start(v2.payloads.clone());
        let mm2 = manager(&dir, vec![v2.pack.clone()], Some(&server2));
        // Before update, ar is covered but not available (files stale).
        assert!(!mm2.language_availability("ar").available);
        mm2.ensure_pack(&v2.pack, &cancel, &mut |_| {}).unwrap();
        // Only the changed recognizer was fetched; shared VAD reused.
        assert_eq!(server2.count("models/en-fa.tzf.gz"), 1);
        assert_eq!(server2.count("models/silero_vad.onnx.gz"), 0);
        // All three languages sync from the one updated record.
        assert_eq!(mm2.installed_languages(), vec!["ar", "en", "fa"]);
        let sync = mm2.sync_registry_file().unwrap();
        assert_eq!(sync.registry.packs.len(), 1);
        assert_eq!(
            sync.registry.packs["en-fa"].languages,
            vec!["en".to_string(), "fa".to_string(), "ar".to_string()]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_per_language_registry_migrates_to_one_pack_record() {
        let dir = test_dir("migrate");
        let en_fa = fixture("en-fa", &["en", "fa"], b"en-fa rec");
        let server = Server::start(en_fa.payloads.clone());
        let mm = manager(&dir, vec![en_fa.pack.clone()], Some(&server));
        let cancel = AtomicBool::new(false);
        mm.ensure_pack(&en_fa.pack, &cancel, &mut |_| {}).unwrap();
        let requests = server.total_requests();

        // Simulate a legacy per-language registry file (both shapes).
        std::fs::write(
            mm.registry_path(),
            r#"{"schema_version":1,"languages":{"fa":{"pack":"en-fa"},"en":"en-fa"}}"#,
        )
        .unwrap();
        let sync = mm.sync_registry_file().unwrap();
        assert_eq!(sync.migrated_from, Some(1));
        assert!(!sync.rebuilt);
        assert_eq!(sync.registry.schema_version, REGISTRY_SCHEMA_VERSION);
        assert_eq!(
            sync.registry.packs.len(),
            1,
            "en+fa grouped into one record"
        );
        assert_eq!(
            sync.registry.packs["en-fa"].languages,
            vec!["en".to_string(), "fa".to_string()]
        );
        // Migration persisted v2 and triggered no download.
        let raw = std::fs::read_to_string(mm.registry_path()).unwrap();
        assert!(raw.contains("\"schema_version\": 2"), "{raw}");
        assert_eq!(server.total_requests(), requests);
        assert_eq!(mm.installed_languages(), vec!["en", "fa"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_or_corrupt_registry_rebuilds_from_disk_without_redownload() {
        let dir = test_dir("rebuild");
        let en_fa = fixture("en-fa", &["en", "fa"], b"en-fa rec");
        let server = Server::start(en_fa.payloads.clone());
        let mm = manager(&dir, vec![en_fa.pack.clone()], Some(&server));
        let cancel = AtomicBool::new(false);
        mm.ensure_pack(&en_fa.pack, &cancel, &mut |_| {}).unwrap();
        let requests = server.total_requests();

        // Pre-0.5.0 install simulation: no registry file at all.
        std::fs::remove_file(mm.registry_path()).unwrap();
        let sync = mm.sync_registry_file().unwrap();
        assert!(sync.rebuilt);
        assert_eq!(sync.registry.packs.len(), 1);
        assert_eq!(mm.installed_languages(), vec!["en", "fa"]);

        // Corrupt registry: rebuilt, models untouched, no download.
        std::fs::write(mm.registry_path(), "{not json").unwrap();
        let sync = mm.sync_registry_file().unwrap();
        assert!(sync.rebuilt);
        assert_eq!(sync.registry.packs.len(), 1);
        assert!(dir.join("en-fa.tzf").exists());
        assert_eq!(server.total_requests(), requests);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn embedded_manifest_snapshot_is_one_record_per_pack() {
        let dir = test_dir("embedded");
        let mm = ModelManager::new(dir.clone(), Manifest::embedded().unwrap());
        let snapshot = mm.registry_snapshot();
        assert_eq!(snapshot.len(), 38, "one record per pack, not per language");
        let en_fa = snapshot.iter().find(|r| r.pack_id == "en-fa").unwrap();
        assert_eq!(en_fa.languages, vec!["en", "fa"]);
        assert!(!en_fa.installed);
        let six = snapshot
            .iter()
            .find(|r| r.pack_id == "nl-sv-no-da-is-af")
            .unwrap();
        assert_eq!(six.languages.len(), 6);
        let all = mm.all_language_availability();
        assert_eq!(all.len(), 73);
        assert!(all.iter().all(|a| !a.available));
        let en = mm.language_availability("en");
        assert_eq!(en.covering_packs.len(), 4);
        assert_eq!(en.covering_packs[0], "en-fa", "smallest covering first");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
