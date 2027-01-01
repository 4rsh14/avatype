//! Local-only settings and transcription history (JSON files in the
//! app data directory). Recordings are never persisted by default.
//!
//! Data-loss contract (A04/A20): a corrupt JSON file is never
//! silently replaced by defaults and then overwritten. Reads fall
//! back to the `.bak` copy of the last good write; if that is also
//! unreadable the corrupt file is quarantined to
//! `<name>.corrupt-<unix-seconds>` (preserved for manual recovery)
//! before defaults are returned. Writes go to a unique temp file,
//! are fsynced, keep the previous good file as `.bak`, then rename
//! over the target and fsync the directory — a crash mid-write
//! leaves either the old or the new complete file, never a torn one.
//! Files are created 0600 on Unix (history is private text).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::session_config::SessionConfig;
use crate::text::Dictionary;
use crate::translation::TranslationConfig;
use crate::Result;

/// Current settings schema. 0 = pre-versioning files (migrated on
/// read, persisted on next save); bump + migrate here when fields
/// change meaning, never silently reinterpret old files.
pub const SETTINGS_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Schema version of this file; 0 in files written before
    /// versioning existed. See [`SETTINGS_SCHEMA_VERSION`].
    pub schema_version: u32,
    /// UI language: "fa" or "en".
    pub ui_language: String,
    /// Dictation language: "auto" (tinylid), "fa" or "en".
    pub dictation_language: String,
    pub model_pack: String,
    pub hotkey: String,
    pub push_to_talk: bool,
    pub insert_text: bool,
    pub clipboard_fallback: bool,
    pub start_on_login: bool,
    pub keep_history: bool,
    pub dictionary: Dictionary,
    /// Voice-session config (VAD timings, beam, paragraphs; 0.5.5).
    /// Added with a serde default: pre-0.5.5 settings files load
    /// unchanged, so the schema version does not move.
    pub voice: SessionConfig,
    /// Offline speech translation (0.5.9): speak source, type
    /// target. Added with a serde default (off, fa->en), so
    /// pre-0.5.9 settings files load unchanged.
    pub translation: TranslationConfig,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            ui_language: "fa".into(),
            dictation_language: "auto".into(),
            model_pack: "en-fa".into(),
            hotkey: "Alt+Space".into(),
            push_to_talk: false,
            insert_text: true,
            clipboard_fallback: true,
            start_on_login: false,
            keep_history: true,
            dictionary: Dictionary::default(),
            voice: SessionConfig::default(),
            translation: TranslationConfig::default(),
        }
    }
}

impl Settings {
    /// Migrate a settings value read from disk to the current schema.
    /// Unknown *future* versions are returned untouched (best-effort
    /// forward read; unknown fields are dropped by serde, known ones
    /// keep their meaning) rather than reset to defaults.
    fn migrated(mut self) -> Self {
        self.voice = self.voice.sanitized();
        self.translation = self.translation.sanitized();
        if self.schema_version == 0 {
            // v0 -> v1: versioning introduced, no field changes.
            self.schema_version = SETTINGS_SCHEMA_VERSION;
        }
        self
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Unix seconds.
    pub at: u64,
    pub language: String,
    pub text: String,
    pub duration_s: f32,
}

pub struct Storage {
    pub dir: PathBuf,
}

fn unique_tmp(dir: &std::path::Path, name: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    dir.join(format!(".{name}.tmp-{}-{n}", std::process::id()))
}

#[cfg(unix)]
fn restrict_permissions(path: &std::path::Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
}
#[cfg(not(unix))]
fn restrict_permissions(_path: &std::path::Path, _mode: u32) {}

impl Storage {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Read + parse one JSON file with backup fallback and corrupt
    /// quarantine. Missing file = defaults (first run). Corrupt file
    /// with a good `.bak` = backup contents. Corrupt with no usable
    /// backup = quarantine the corrupt bytes, then defaults — the
    /// user's data is preserved on disk either way, never silently
    /// destroyed by the next save.
    fn read_json<T: serde::de::DeserializeOwned + Default>(&self, name: &str) -> T {
        let path = self.dir.join(name);
        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return T::default(),
            Err(_) => {
                // Unreadable (permissions etc.): try the backup, else
                // defaults without touching the original file.
                return self.read_backup(name).unwrap_or_default();
            }
        };
        match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(_) => {
                if let Some(v) = self.read_backup(name) {
                    return v;
                }
                self.quarantine(&path, name);
                T::default()
            }
        }
    }

    fn read_backup<T: serde::de::DeserializeOwned>(&self, name: &str) -> Option<T> {
        let raw = std::fs::read_to_string(self.dir.join(format!("{name}.bak"))).ok()?;
        serde_json::from_str(&raw).ok()
    }

    fn quarantine(&self, path: &std::path::Path, name: &str) {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        // Never overwrite an earlier quarantined file.
        for n in 0..100 {
            let dest = if n == 0 {
                self.dir.join(format!("{name}.corrupt-{stamp}"))
            } else {
                self.dir.join(format!("{name}.corrupt-{stamp}-{n}"))
            };
            if !dest.exists() && std::fs::rename(path, &dest).is_ok() {
                restrict_permissions(&dest, 0o600);
                return;
            }
        }
    }

    fn write_json<T: Serialize>(&self, name: &str, value: &T) -> Result<()> {
        use std::io::Write;
        std::fs::create_dir_all(&self.dir)?;
        restrict_permissions(&self.dir, 0o700);
        let target = self.dir.join(name);
        let tmp = unique_tmp(&self.dir, name);
        let write_tmp = (|| -> Result<()> {
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)?;
            f.write_all(serde_json::to_string_pretty(value)?.as_bytes())?;
            f.sync_all()?;
            Ok(())
        })();
        if let Err(e) = write_tmp {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
        restrict_permissions(&tmp, 0o600);
        // Keep the previous complete file as .bak before replacing.
        // Only back up a file that still parses as JSON, so a corrupt
        // target never evicts the last good backup.
        if let Ok(prev) = std::fs::read_to_string(&target) {
            if serde_json::from_str::<serde_json::Value>(&prev).is_ok() {
                let bak_tmp = unique_tmp(&self.dir, &format!("{name}.bak"));
                if std::fs::write(&bak_tmp, &prev).is_ok() {
                    restrict_permissions(&bak_tmp, 0o600);
                    let _ = std::fs::rename(&bak_tmp, self.dir.join(format!("{name}.bak")));
                }
            }
        }
        // Atomic replace. std::fs::rename replaces on Unix and on
        // Windows (MoveFileEx with REPLACE_EXISTING) in current Rust.
        if let Err(e) = std::fs::rename(&tmp, &target) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e.into());
        }
        restrict_permissions(&target, 0o600);
        // Make the rename itself durable.
        #[cfg(unix)]
        if let Ok(dir) = std::fs::File::open(&self.dir) {
            let _ = dir.sync_all();
        }
        Ok(())
    }

    pub fn settings(&self) -> Settings {
        self.read_json::<Settings>("settings.json").migrated()
    }
    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        let mut s = s.clone();
        s.schema_version = SETTINGS_SCHEMA_VERSION;
        self.write_json("settings.json", &s)
    }

    pub fn history(&self) -> Vec<HistoryEntry> {
        self.read_json("history.json")
    }

    pub fn add_history(&self, entry: HistoryEntry, keep: bool) -> Result<()> {
        if !keep {
            return Ok(());
        }
        let mut h = self.history();
        h.push(entry);
        // Bound growth: keep the newest 500 entries.
        if h.len() > 500 {
            h.drain(..h.len() - 500);
        }
        self.write_json("history.json", &h)
    }

    pub fn clear_history(&self) -> Result<()> {
        // Clearing is explicit user intent: also drop the backup and
        // any quarantined copies so "clear" really deletes the text.
        self.write_json("history.json", &Vec::<HistoryEntry>::new())?;
        let _ = std::fs::remove_file(self.dir.join("history.json.bak"));
        if let Ok(entries) = std::fs::read_dir(&self.dir) {
            for entry in entries.flatten() {
                if entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("history.json.corrupt-")
                {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir(tag: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "avatype-storage-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn settings_and_history_roundtrip() {
        let dir = test_dir("roundtrip");
        let st = Storage::new(dir.clone());
        assert_eq!(st.settings().dictation_language, "auto");
        let mut s = st.settings();
        s.ui_language = "en".into();
        st.save_settings(&s).unwrap();
        assert_eq!(st.settings().ui_language, "en");
        assert_eq!(st.settings().schema_version, SETTINGS_SCHEMA_VERSION);
        st.add_history(
            HistoryEntry {
                at: 1,
                language: "fa".into(),
                text: "سلام".into(),
                duration_s: 1.0,
            },
            true,
        )
        .unwrap();
        assert_eq!(st.history().len(), 1);
        st.add_history(
            HistoryEntry {
                at: 2,
                language: "fa".into(),
                text: "x".into(),
                duration_s: 1.0,
            },
            false,
        )
        .unwrap();
        assert_eq!(st.history().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_settings_recover_from_backup_not_defaults() {
        let dir = test_dir("corrupt");
        let st = Storage::new(dir.clone());
        let mut s = st.settings();
        s.ui_language = "en".into();
        s.model_pack = "de".into();
        st.save_settings(&s).unwrap();
        // Second save creates .bak holding the first good state.
        s.ui_language = "fa".into();
        st.save_settings(&s).unwrap();
        // Simulate a torn write / disk corruption of the main file.
        std::fs::write(dir.join("settings.json"), "{not json").unwrap();
        let recovered = st.settings();
        assert_eq!(recovered.model_pack, "de", "must recover, not reset");
        assert_eq!(recovered.ui_language, "en", "backup holds previous save");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_without_backup_is_quarantined_not_destroyed() {
        let dir = test_dir("quarantine");
        let st = Storage::new(dir.clone());
        std::fs::write(dir.join("history.json"), "[{\"at\":1,\"text\":\"مهم\"").unwrap();
        assert!(st.history().is_empty());
        // Original bytes preserved under a .corrupt-* name...
        let quarantined: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("history.json.corrupt-")
            })
            .collect();
        assert_eq!(quarantined.len(), 1);
        assert!(std::fs::read_to_string(quarantined[0].path())
            .unwrap()
            .contains("مهم"));
        // ...and a later save does not touch the quarantined copy.
        st.add_history(
            HistoryEntry {
                at: 2,
                language: "fa".into(),
                text: "new".into(),
                duration_s: 1.0,
            },
            true,
        )
        .unwrap();
        assert_eq!(st.history().len(), 1);
        assert!(quarantined[0].path().exists());
        // Explicit clear removes quarantined history too (privacy).
        st.clear_history().unwrap();
        assert!(!quarantined[0].path().exists());
        assert!(st.history().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_settings_without_version_migrate() {
        let dir = test_dir("legacy");
        let st = Storage::new(dir.clone());
        std::fs::write(
            dir.join("settings.json"),
            r#"{"ui_language":"en","model_pack":"fa","dictionary":{"replacements":[]}}"#,
        )
        .unwrap();
        let s = st.settings();
        assert_eq!(s.ui_language, "en");
        assert_eq!(s.model_pack, "fa");
        assert_eq!(s.schema_version, SETTINGS_SCHEMA_VERSION);
        assert_eq!(s.dictation_language, "auto", "missing fields default");
        // Pre-0.5.5 file has no voice config: defaults, sanitized.
        assert_eq!(s.voice, crate::session_config::SessionConfig::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn history_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = test_dir("perms");
        let st = Storage::new(dir.clone());
        st.add_history(
            HistoryEntry {
                at: 1,
                language: "fa".into(),
                text: "secret".into(),
                duration_s: 1.0,
            },
            true,
        )
        .unwrap();
        let mode = std::fs::metadata(dir.join("history.json"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
