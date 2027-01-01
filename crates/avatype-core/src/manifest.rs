use std::collections::HashSet;

use serde::Deserialize;

use crate::{Error, Result};

/// Versioned model manifest (models/manifest.json in the repo, embedded
/// into the binary so first launch works without fetching anything but
/// the model files themselves).
pub const EMBEDDED_MANIFEST: &str = include_str!("../../../models/manifest.json");

/// Sanity bounds for manifest validation. Real packs are ~30-40 MiB
/// compressed; these only reject nonsense/hostile manifests.
pub const MAX_PACK_FILE_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_EXTRACTED_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Decompression cap relative to the compressed size (zip-bomb guard),
/// in addition to [`MAX_EXTRACTED_BYTES`].
pub const MAX_DECOMPRESSION_RATIO: u64 = 32;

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
    /// Size of the *compressed* (.gz) download, in bytes.
    pub bytes: u64,
    /// SHA-256 of the *compressed* (.gz) download. This does NOT hash
    /// the installed (decompressed) file; see `extracted_sha256`.
    pub sha256: String,
    /// Local filename after decompression, e.g. "en-fa.tzf".
    pub install_as: String,
    #[serde(default)]
    pub optional: bool,
    /// Size of the decompressed file, when the manifest provides it.
    #[serde(default)]
    pub extracted_bytes: Option<u64>,
    /// SHA-256 of the decompressed file, when the manifest provides it.
    /// Distinct from `sha256` (the compressed download). When absent,
    /// installed-file integrity relies on the install sidecar recorded
    /// by the model manager at install time.
    #[serde(default)]
    pub extracted_sha256: Option<String>,
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// A safe relative path: no absolute prefix, no `..`/`.` components, no
/// backslashes, no empty components, no NUL/control characters.
fn is_safe_relative_path(p: &str) -> bool {
    !p.is_empty()
        && !p.starts_with('/')
        && !p.contains('\\')
        && !p.chars().any(|c| c.is_control())
        && p.split('/').all(|c| !c.is_empty() && c != "." && c != "..")
}

fn bad(msg: String) -> Error {
    Error::InvalidArgument(format!("invalid manifest: {msg}"))
}

impl Manifest {
    pub fn embedded() -> Result<Manifest> {
        Self::parse(EMBEDDED_MANIFEST)
    }

    pub fn parse(json: &str) -> Result<Manifest> {
        let m: Manifest = serde_json::from_str(json)?;
        m.validate()?;
        Ok(m)
    }

    /// Structural validation, run on every parse (including embedded).
    /// A manifest that fails here must never drive a download.
    pub fn validate(&self) -> Result<()> {
        if self.manifest_version != 1 {
            return Err(bad(format!(
                "unsupported manifest_version {}",
                self.manifest_version
            )));
        }
        // Pinned sources: TinyASR packs on Hugging Face, Bergamot
        // translation packs in Mozilla's public Firefox Translations
        // registry bucket, and TinyTranslate packs in its GitHub repo
        // at a pinned commit. The download host is fixed in code per
        // provider (see `file_url`); a manifest can never point
        // downloads at an arbitrary host.
        match self.source.provider.as_str() {
            "huggingface" => {
                // Repo must look like "owner/name" with safe characters only.
                let repo_parts: Vec<&str> = self.source.repo.split('/').collect();
                if repo_parts.len() != 2
                    || repo_parts.iter().any(|p| {
                        p.is_empty()
                            || !p.bytes().all(|b| {
                                b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')
                            })
                            || *p == "."
                            || *p == ".."
                    })
                {
                    return Err(bad(format!("unsafe repo {:?}", self.source.repo)));
                }
                // Pinned revision: a full 40-hex commit SHA, never a
                // branch/tag that could move under us.
                if self.source.revision.len() != 40
                    || !self.source.revision.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err(bad(format!(
                        "revision {:?} is not a pinned 40-hex commit",
                        self.source.revision
                    )));
                }
            }
            "github-raw" => {
                // TinyTranslate packs (0.6.0): raw files from the
                // upstream GitHub repo at a pinned 40-hex commit,
                // never a moving branch. Host is fixed in file_url.
                if self.source.repo != "dkaraush/tinytranslate" {
                    return Err(bad(format!(
                        "unsafe github-raw repo {:?}",
                        self.source.repo
                    )));
                }
                if self.source.revision.len() != 40
                    || !self.source.revision.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err(bad(format!(
                        "revision {:?} is not a pinned 40-hex commit",
                        self.source.revision
                    )));
                }
            }
            "mozilla-translations" => {
                // The registry bucket paths are content-addressed
                // export directories and every file additionally
                // carries pinned compressed+extracted SHA-256, so
                // the "revision" is the pin date of the registry
                // snapshot the hashes were taken from.
                if self.source.repo != "mozilla/translations" {
                    return Err(bad(format!(
                        "unsafe mozilla-translations repo {:?}",
                        self.source.repo
                    )));
                }
                let rev = &self.source.revision;
                if rev.len() != 10
                    || !rev.bytes().all(|b| b.is_ascii_digit() || b == b'-')
                    || rev.as_bytes()[4] != b'-'
                    || rev.as_bytes()[7] != b'-'
                {
                    return Err(bad(format!(
                        "revision {rev:?} is not a pinned registry date (YYYY-MM-DD)"
                    )));
                }
            }
            other => {
                return Err(bad(format!("unknown provider {other:?}")));
            }
        }
        if self.packs.is_empty() {
            return Err(bad("no packs".into()));
        }
        let mut pack_ids = HashSet::new();
        let mut defaults = 0usize;
        // install_as -> (path, sha256): shared assets (VAD/TinyLID) appear
        // in every pack and must agree exactly, or packs would fight over
        // one filename with different contents.
        let mut installed: std::collections::HashMap<&str, (&str, &str, u64)> =
            std::collections::HashMap::new();
        for pack in &self.packs {
            if pack.id.is_empty()
                || !pack
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            {
                return Err(bad(format!("unsafe pack id {:?}", pack.id)));
            }
            if !pack_ids.insert(pack.id.as_str()) {
                return Err(bad(format!("duplicate pack id {:?}", pack.id)));
            }
            if pack.default {
                defaults += 1;
            }
            if pack.languages.is_empty() {
                return Err(bad(format!("pack {:?} declares no languages", pack.id)));
            }
            let mut langs = HashSet::new();
            for lang in &pack.languages {
                if lang.is_empty()
                    || lang.len() > 16
                    || !lang.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
                {
                    return Err(bad(format!(
                        "pack {:?} has unsafe language code {lang:?}",
                        pack.id
                    )));
                }
                if !langs.insert(lang.as_str()) {
                    return Err(bad(format!("pack {:?} repeats language {lang:?}", pack.id)));
                }
            }
            if pack.files.is_empty() {
                return Err(bad(format!("pack {:?} has no files", pack.id)));
            }
            let mut filenames = HashSet::new();
            for f in &pack.files {
                if !is_safe_relative_path(&f.path) {
                    return Err(bad(format!("unsafe path {:?}", f.path)));
                }
                // Only runtime .gz packs; never training checkpoints.
                if !f.path.ends_with(".gz")
                    || f.path.contains("checkpoint")
                    || f.path.contains("float32")
                {
                    return Err(bad(format!("refusing non-runtime model path {:?}", f.path)));
                }
                if !is_safe_relative_path(&f.install_as) || f.install_as.contains('/') {
                    return Err(bad(format!("unsafe install_as {:?}", f.install_as)));
                }
                if !filenames.insert(f.install_as.as_str()) {
                    return Err(bad(format!(
                        "pack {:?} repeats filename {:?}",
                        pack.id, f.install_as
                    )));
                }
                if f.bytes == 0 || f.bytes > MAX_PACK_FILE_BYTES {
                    return Err(bad(format!(
                        "implausible compressed size {} for {}",
                        f.bytes, f.path
                    )));
                }
                if !is_hex64(&f.sha256) {
                    return Err(bad(format!("bad compressed sha256 for {}", f.path)));
                }
                if let Some(sha) = &f.extracted_sha256 {
                    if !is_hex64(sha) {
                        return Err(bad(format!("bad extracted sha256 for {}", f.path)));
                    }
                    if sha.eq_ignore_ascii_case(&f.sha256) {
                        return Err(bad(format!(
                            "extracted sha256 equals compressed sha256 for {} \
                             (hashes must describe different byte streams)",
                            f.path
                        )));
                    }
                }
                if let Some(n) = f.extracted_bytes {
                    if n == 0 || n > MAX_EXTRACTED_BYTES {
                        return Err(bad(format!(
                            "implausible extracted size {n} for {}",
                            f.path
                        )));
                    }
                }
                match installed.get(f.install_as.as_str()) {
                    Some(&(path, sha, bytes)) => {
                        if path != f.path || sha != f.sha256 || bytes != f.bytes {
                            return Err(bad(format!(
                                "filename {:?} is shared with conflicting contents",
                                f.install_as
                            )));
                        }
                    }
                    None => {
                        installed.insert(
                            f.install_as.as_str(),
                            (f.path.as_str(), f.sha256.as_str(), f.bytes),
                        );
                    }
                }
            }
            if !pack.files.iter().any(|f| !f.optional) {
                return Err(bad(format!("pack {:?} has only optional files", pack.id)));
            }
        }
        if defaults > 1 {
            return Err(bad("more than one default pack".into()));
        }
        Ok(())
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

    /// Download URL for a pack file. The host is fixed per provider
    /// in code; the manifest only supplies the pinned path (and, for
    /// Hugging Face, the pinned revision).
    pub fn file_url(&self, file: &PackFile) -> Result<String> {
        match self.source.provider.as_str() {
            "huggingface" => Ok(format!(
                "https://huggingface.co/{}/resolve/{}/{}",
                self.source.repo, self.source.revision, file.path
            )),
            // Mozilla's public Firefox Translations model registry
            // bucket (mozilla/translations). Model files are
            // MPL-2.0; see models/translation-manifest.json.
            "mozilla-translations" => Ok(format!(
                "https://storage.googleapis.com/\
                 moz-fx-translations-data--303e-prod-translations-data/{}",
                file.path
            )),
            "github-raw" => Ok(format!(
                "https://raw.githubusercontent.com/{}/{}/{}",
                self.source.repo, self.source.revision, file.path
            )),
            other => Err(bad(format!("unknown provider {other:?}"))),
        }
    }
}

impl Pack {
    /// Compressed bytes of every file, optional included.
    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(|f| f.bytes).sum()
    }

    /// Compressed bytes an install will actually download: required
    /// files only, unless `include_optional` is set. Progress totals
    /// must use this, not `total_bytes`, or they never reach 100%.
    pub fn download_bytes(&self, include_optional: bool) -> u64 {
        self.files
            .iter()
            .filter(|f| include_optional || !f.optional)
            .map(|f| f.bytes)
            .sum()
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
        // Optional tinypar is excluded from the default download total.
        assert!(pack.download_bytes(false) < pack.total_bytes());
        assert_eq!(pack.download_bytes(true), pack.total_bytes());
    }

    fn manifest_json(packs: &str) -> String {
        format!(
            r#"{{"manifest_version":1,"source":{{"provider":"huggingface",
            "repo":"TelegramMessenger/TinyASR",
            "revision":"7a22af6ecb5b28aab96afb92be6b528b079a4d7d"}},
            "packs":[{packs}]}}"#
        )
    }

    fn pack_json(id: &str, files: &str) -> String {
        format!(r#"{{"id":"{id}","languages":["en"],"files":[{files}]}}"#)
    }

    fn file_json(path: &str, install_as: &str, sha: &str) -> String {
        format!(r#"{{"path":"{path}","bytes":1000,"sha256":"{sha}","install_as":"{install_as}"}}"#)
    }

    #[test]
    fn validation_rejects_bad_manifests() {
        let sha = "a".repeat(64);
        let good_file = file_json("models/en.tzf.gz", "en.tzf", &sha);
        assert!(Manifest::parse(&manifest_json(&pack_json("en", &good_file))).is_ok());

        // Duplicate pack id.
        let dup = format!(
            "{},{}",
            pack_json("en", &good_file),
            pack_json("en", &good_file)
        );
        assert!(Manifest::parse(&manifest_json(&dup)).is_err());
        // Duplicate filename inside a pack.
        let dupf = pack_json("en", &format!("{good_file},{good_file}"));
        assert!(Manifest::parse(&manifest_json(&dupf)).is_err());
        // Shared filename with conflicting hash across packs.
        let other = file_json("models/en.tzf.gz", "en.tzf", &"b".repeat(64));
        let conflict = format!(
            "{},{}",
            pack_json("en", &good_file),
            pack_json("fa", &other)
        );
        assert!(Manifest::parse(&manifest_json(&conflict)).is_err());
        // Bad hash / traversal / checkpoint / unsafe install_as.
        for f in [
            file_json("models/en.tzf.gz", "en.tzf", "xyz"),
            file_json("../en.tzf.gz", "en.tzf", &sha),
            file_json("/models/en.tzf.gz", "en.tzf", &sha),
            file_json("checkpoints/float32/en.tzf.gz", "en.tzf", &sha),
            file_json("models/en.tzf", "en.tzf", &sha),
            file_json("models/en.tzf.gz", "../en.tzf", &sha),
            file_json("models/en.tzf.gz", "sub/en.tzf", &sha),
        ] {
            assert!(
                Manifest::parse(&manifest_json(&pack_json("en", &f))).is_err(),
                "must reject {f}"
            );
        }
        // Zero / absurd sizes.
        let zero = good_file.replace("\"bytes\":1000", "\"bytes\":0");
        assert!(Manifest::parse(&manifest_json(&pack_json("en", &zero))).is_err());
        let huge = good_file.replace("\"bytes\":1000", "\"bytes\":99999999999");
        assert!(Manifest::parse(&manifest_json(&pack_json("en", &huge))).is_err());
        // Unpinned revision (branch name).
        let unpinned = manifest_json(&pack_json("en", &good_file))
            .replace("7a22af6ecb5b28aab96afb92be6b528b079a4d7d", "main");
        assert!(Manifest::parse(&unpinned).is_err());
        // Extracted hash must be valid hex and differ from compressed.
        let same = good_file.replace(
            "\"install_as\":\"en.tzf\"",
            &format!("\"install_as\":\"en.tzf\",\"extracted_sha256\":\"{sha}\""),
        );
        assert!(Manifest::parse(&manifest_json(&pack_json("en", &same))).is_err());
        let extracted = good_file.replace(
            "\"install_as\":\"en.tzf\"",
            &format!(
                "\"install_as\":\"en.tzf\",\"extracted_bytes\":5000,\"extracted_sha256\":\"{}\"",
                "c".repeat(64)
            ),
        );
        let m = Manifest::parse(&manifest_json(&pack_json("en", &extracted))).unwrap();
        assert_eq!(m.packs[0].files[0].extracted_bytes, Some(5000));
    }
}
