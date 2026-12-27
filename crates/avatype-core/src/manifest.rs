use serde::Deserialize;

use crate::{Error, Result};

/// Versioned model manifest (models/manifest.json in the repo, embedded
/// into the binary so first launch works without fetching anything but
/// the model files themselves).
pub const EMBEDDED_MANIFEST: &str = include_str!("../../../models/manifest.json");

#[derive(Clone, Debug, Deserialize)]
pub struct Manifest {
    pub manifest_version: u32,
    pub source: Source,
    pub packs: Vec<Pack>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Source {
    pub provider: String,
    pub repo: String,
    pub revision: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Pack {
    pub id: String,
    pub languages: Vec<String>,
    #[serde(default)]
    pub default: bool,
    pub files: Vec<PackFile>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PackFile {
    /// Path inside the source repo, e.g. "models/en-fa.tzf.gz".
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
    /// Local filename after decompression, e.g. "en-fa.tzf".
    pub install_as: String,
    #[serde(default)]
    pub optional: bool,
}

impl Manifest {
    pub fn embedded() -> Result<Manifest> {
        Ok(serde_json::from_str(EMBEDDED_MANIFEST)?)
    }

    pub fn parse(json: &str) -> Result<Manifest> {
        let m: Manifest = serde_json::from_str(json)?;
        if m.manifest_version != 1 {
            return Err(Error::Msg(format!(
                "unsupported manifest_version {}",
                m.manifest_version
            )));
        }
        for pack in &m.packs {
            for f in &pack.files {
                if f.sha256.len() != 64 || !f.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(Error::Msg(format!("bad sha256 for {}", f.path)));
                }
                if f.install_as.contains('/')
                    || f.install_as.contains('\\')
                    || f.install_as.contains("..")
                {
                    return Err(Error::Msg(format!("unsafe install_as {}", f.install_as)));
                }
            }
        }
        Ok(m)
    }

    pub fn pack(&self, id: &str) -> Option<&Pack> {
        self.packs.iter().find(|p| p.id == id)
    }

    pub fn default_pack(&self) -> Option<&Pack> {
        self.packs
            .iter()
            .find(|p| p.default)
            .or_else(|| self.packs.first())
    }

    /// Download URL for a pack file. Only Hugging Face is supported;
    /// the revision is pinned in the manifest.
    pub fn file_url(&self, file: &PackFile) -> Result<String> {
        if self.source.provider != "huggingface" {
            return Err(Error::Msg(format!(
                "unknown provider {}",
                self.source.provider
            )));
        }
        Ok(format!(
            "https://huggingface.co/{}/resolve/{}/{}",
            self.source.repo, self.source.revision, file.path
        ))
    }
}

impl Pack {
    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(|f| f.bytes).sum()
    }
    /// The recognizer file (first .tzf), VAD, LID and paragraph files by role.
    pub fn file_by_suffix(&self, suffix: &str) -> Option<&PackFile> {
        self.files.iter().find(|f| f.install_as.ends_with(suffix))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_manifest_is_valid() {
        let m = Manifest::embedded().unwrap();
        let pack = m.default_pack().unwrap();
        assert_eq!(pack.id, "en-fa");
        assert!(pack.languages.contains(&"fa".to_string()));
        assert!(pack.languages.contains(&"en".to_string()));
        assert!(pack.total_bytes() < 40_000_000, "fa+en must stay tiny");
        assert!(pack.file_by_suffix(".tzf").is_some());
    }
}
