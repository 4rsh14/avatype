//! Local-only settings and transcription history (JSON files in the
//! app data directory). Recordings are never persisted by default.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::text::Dictionary;
use crate::Result;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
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
}

impl Default for Settings {
    fn default() -> Self {
        Self {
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
        }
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

impl Storage {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn read_json<T: serde::de::DeserializeOwned + Default>(&self, name: &str) -> T {
        std::fs::read_to_string(self.dir.join(name))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn write_json<T: Serialize>(&self, name: &str, value: &T) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!("{name}.tmp"));
        std::fs::write(&tmp, serde_json::to_string_pretty(value)?)?;
        std::fs::rename(&tmp, self.dir.join(name))?;
        Ok(())
    }

    pub fn settings(&self) -> Settings {
        self.read_json("settings.json")
    }
    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        self.write_json("settings.json", s)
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
        self.write_json("history.json", &Vec::<HistoryEntry>::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_and_history_roundtrip() {
        let dir = std::env::temp_dir().join(format!("avatype-storage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let st = Storage::new(dir.clone());
        assert_eq!(st.settings().dictation_language, "auto");
        let mut s = st.settings();
        s.ui_language = "en".into();
        st.save_settings(&s).unwrap();
        assert_eq!(st.settings().ui_language, "en");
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
}
