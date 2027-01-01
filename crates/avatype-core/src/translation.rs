//! Offline speech translation: speak language A, type language B.
//!
//! Two local engines (0.6.0):
//! - **TinyTranslate** (primary): vendored zero-dependency Rust
//!   engine (`crates/tinytranslate`, Apache-2.0 code and models)
//!   with modular packs — one shared core plus per-language
//!   embedding/encoder/decoder files — translating *directly*
//!   any-to-any among its 82 languages, which include all 73
//!   AvaType speech languages. Pinned in
//!   `models/tinytranslate-manifest.json`.
//! - **Bergamot** (light/fast fallback): Mozilla's paired Marian
//!   models (Firefox Translations, MPL-2.0) via `fxtranslate`,
//!   English-axis upstream; AvaType pins `fa -> en` and `en -> fa`
//!   (~15 MB per direction) in `models/translation-manifest.json`.
//!   Measured on the same FLORES sample it is ~5x faster than
//!   TinyTranslate at comparable fa<->en quality, so it stays as
//!   the low-latency option for that pair.
//!
//! Engine selection is [`TranslationEngine`]: `auto` (default)
//! prefers TinyTranslate when its packs for the direction are
//! installed and falls back to an installed Bergamot pair;
//! explicit choices never silently switch engines. The full
//! upstream Bergamot direction list is kept here as data so the
//! UI/docs can show the honest coverage matrix (speech coverage
//! is 73 languages; TinyTranslate covers any-to-any among them).
//!
//! Pipeline contract (dictation):
//! - Streaming partials are provisional *source-language* text. They
//!   are shown as-is and never translated, because a partial can
//!   still change under the speaker.
//! - Only a finalized segment is translated, exactly once, before
//!   it is committed/inserted. Committed text is never rewritten by
//!   translation afterwards.
//! - Translation only runs when the recognized language matches the
//!   configured source language. A mismatch (auto-detect heard a
//!   different language) commits the original text untouched — the
//!   pipeline never guesses.
//! - Any failure (model not downloaded, engine error, empty output)
//!   falls back to committing the original finalized text and
//!   reports the reason. Translation can therefore never silently
//!   corrupt or swallow dictated text.
//!
//! No cloud, no account, no API key: after the optional model
//! download everything runs locally. The optional user-configured
//! provider abstraction for media subtitles lives in
//! `avatype-media` and reuses this module's local engine through
//! the [`TextTranslator`] trait.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::manifest::{Manifest, Pack, PackFile};
use crate::model_manager::{ModelManager, Progress};
use crate::{Error, Result};

/// Pinned Bergamot translation packs (embedded so first launch
/// works without fetching anything but the model files themselves).
pub const EMBEDDED_TRANSLATION_MANIFEST: &str =
    include_str!("../../../models/translation-manifest.json");

/// Every direction Mozilla's Firefox Translations registry published
/// at pin time (2027-01-01): 118 directions, all to or from English,
/// covering 61 languages. This is *upstream* coverage, shown in the
/// UI/docs matrix as "available upstream, not yet pinned in
/// AvaType" — only [`pinned_pairs`] can actually be downloaded and
/// used in this release. Sorted; `zh_hant` is Traditional Chinese.
pub const UPSTREAM_DIRECTIONS: &[&str] = &[
    "af-en",
    "ar-en",
    "az-en",
    "be-en",
    "bg-en",
    "bn-en",
    "bs-en",
    "ca-en",
    "cs-en",
    "da-en",
    "de-en",
    "el-en",
    "en-af",
    "en-ar",
    "en-az",
    "en-be",
    "en-bg",
    "en-bn",
    "en-bs",
    "en-ca",
    "en-cs",
    "en-da",
    "en-de",
    "en-el",
    "en-es",
    "en-et",
    "en-eu",
    "en-fa",
    "en-fi",
    "en-fr",
    "en-gl",
    "en-gu",
    "en-he",
    "en-hi",
    "en-hr",
    "en-hu",
    "en-id",
    "en-is",
    "en-it",
    "en-ja",
    "en-kn",
    "en-ko",
    "en-lt",
    "en-lv",
    "en-ml",
    "en-mr",
    "en-ms",
    "en-nb",
    "en-nl",
    "en-no",
    "en-pl",
    "en-pt",
    "en-ro",
    "en-ru",
    "en-sk",
    "en-sl",
    "en-sq",
    "en-sr",
    "en-sv",
    "en-ta",
    "en-te",
    "en-th",
    "en-tl",
    "en-tr",
    "en-ug",
    "en-uk",
    "en-ur",
    "en-vi",
    "en-zh",
    "en-zh_hant",
    "es-en",
    "et-en",
    "eu-en",
    "fa-en",
    "fi-en",
    "fr-en",
    "gl-en",
    "gu-en",
    "hbs-en",
    "he-en",
    "hi-en",
    "hr-en",
    "hu-en",
    "id-en",
    "is-en",
    "it-en",
    "ja-en",
    "kn-en",
    "ko-en",
    "lt-en",
    "lv-en",
    "ml-en",
    "mr-en",
    "ms-en",
    "nb-en",
    "nl-en",
    "nn-en",
    "no-en",
    "pl-en",
    "pt-en",
    "ro-en",
    "ru-en",
    "sk-en",
    "sl-en",
    "sq-en",
    "sr-en",
    "sv-en",
    "ta-en",
    "te-en",
    "th-en",
    "tl-en",
    "tr-en",
    "ug-en",
    "uk-en",
    "ur-en",
    "vi-en",
    "zh-en",
    "zh_hant-en",
];

/// Which local engine translates. `Auto` is the 0.6.0 default:
/// TinyTranslate when its packs for the direction are installed,
/// otherwise an installed Bergamot pair. Explicit choices are
/// honoured exactly — a missing model is an error (and the
/// pipeline falls back to the original text with the reason),
/// never a silent engine switch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TranslationEngine {
    #[default]
    Auto,
    TinyTranslate,
    Bergamot,
}

impl TranslationEngine {
    pub fn as_str(&self) -> &'static str {
        match self {
            TranslationEngine::Auto => "auto",
            TranslationEngine::TinyTranslate => "tinytranslate",
            TranslationEngine::Bergamot => "bergamot",
        }
    }

    /// Parse a shell/CLI value; unknown values are `None`, never a
    /// guessed engine.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(TranslationEngine::Auto),
            "tinytranslate" | "tiny-translate" | "tt" => Some(TranslationEngine::TinyTranslate),
            "bergamot" => Some(TranslationEngine::Bergamot),
            _ => None,
        }
    }
}

/// Default TinyTranslate beam width. 1 (greedy) is the dictation
/// default: on the 100-sentence FLORES sample beam 2/4 gained
/// ~0.2-0.4 chrF++ for ~25-95% more latency, so quality-first
/// users can raise it in settings / `--beam`.
pub const DEFAULT_BEAM: u8 = 1;

/// User translation preference, stored in core `Settings` (serde
/// defaults keep pre-0.5.9 settings files loading unchanged;
/// pre-0.6.0 files gain `engine: auto, beam: 1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TranslationConfig {
    /// Master switch. Off by default: dictation behaves exactly as
    /// before until the user opts in and downloads a model.
    pub enabled: bool,
    /// Spoken (recognized) language code, e.g. "fa".
    pub source: String,
    /// Typed (output) language code, e.g. "en".
    pub target: String,
    /// Engine selection (0.6.0); `auto` prefers TinyTranslate.
    pub engine: TranslationEngine,
    /// TinyTranslate beam width, 1..=4 (1 = greedy, fastest).
    pub beam: u8,
}

impl Default for TranslationConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            source: "fa".into(),
            target: "en".into(),
            engine: TranslationEngine::Auto,
            beam: DEFAULT_BEAM,
        }
    }
}

impl TranslationConfig {
    /// Normalize hand-edited/future values instead of failing
    /// dictation: codes are trimmed/lowercased, empty codes fall
    /// back to the fa->en default pair.
    pub fn sanitized(mut self) -> Self {
        let clean = |s: &str, fallback: &str| {
            let s = s.trim().to_ascii_lowercase();
            if s.is_empty() || s.len() > 16 {
                fallback.to_string()
            } else {
                s
            }
        };
        self.source = clean(&self.source, "fa");
        self.target = clean(&self.target, "en");
        self.beam = self.beam.clamp(1, 4);
        self
    }

    /// True when translation would actually run for a segment
    /// recognized as `recognized_language`.
    pub fn applies_to(&self, recognized_language: &str) -> bool {
        self.enabled
            && self.source != self.target
            && recognized_language.eq_ignore_ascii_case(&self.source)
    }
}

/// One pinned, downloadable translation direction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PairInfo {
    /// Manifest pack id, e.g. "translate-fa-en".
    pub id: String,
    pub source: String,
    pub target: String,
    /// Compressed bytes the optional download fetches.
    pub download_bytes: u64,
    /// Bytes the installed (extracted) files occupy on disk.
    pub installed_bytes: u64,
}

fn pair_info(pack: &Pack) -> Option<PairInfo> {
    if pack.languages.len() != 2 {
        return None;
    }
    Some(PairInfo {
        id: pack.id.clone(),
        source: pack.languages[0].clone(),
        target: pack.languages[1].clone(),
        download_bytes: pack.download_bytes(false),
        installed_bytes: pack
            .files
            .iter()
            .filter(|f| !f.optional)
            .map(|f| f.extracted_bytes.unwrap_or(f.bytes))
            .sum(),
    })
}

/// The embedded, validated translation manifest.
pub fn translation_manifest() -> Result<Manifest> {
    Manifest::parse(EMBEDDED_TRANSLATION_MANIFEST)
}

/// Directions AvaType has pinned and can download/use in this
/// release (P0: fa->en, en->fa).
pub fn pinned_pairs() -> Result<Vec<PairInfo>> {
    Ok(translation_manifest()?
        .packs
        .iter()
        .filter_map(pair_info)
        .collect())
}

/// The pinned pair for one direction, if it exists in this release.
pub fn pinned_pair(source: &str, target: &str) -> Result<Option<PairInfo>> {
    Ok(pinned_pairs()?
        .into_iter()
        .find(|p| p.source == source && p.target == target))
}

/// True when Mozilla publishes this direction upstream (English
/// axis), whether or not AvaType has pinned it yet.
pub fn upstream_has_direction(source: &str, target: &str) -> bool {
    let key = format!("{source}-{target}");
    UPSTREAM_DIRECTIONS.contains(&key.as_str())
}

/// Number of upstream Bergamot directions (English axis).
pub fn upstream_directions_count() -> usize {
    UPSTREAM_DIRECTIONS.len()
}

/// Languages with at least one upstream Bergamot direction.
pub fn upstream_languages() -> Vec<&'static str> {
    let mut langs: Vec<&str> = Vec::new();
    for dir in UPSTREAM_DIRECTIONS {
        // Direction keys are "<src>-<trg>"; codes themselves may
        // contain '_' (zh_hant) but never '-'.
        if let Some((src, trg)) = dir.split_once('-') {
            for lang in [src, trg] {
                if !langs.contains(&lang) {
                    langs.push(lang);
                }
            }
        }
    }
    langs.sort_unstable();
    langs
}

/// Text translation backend. The local Bergamot engine implements
/// this; `avatype-media` adapts it to the subtitle provider trait,
/// and tests substitute fakes. Implementations must return an
/// error — never the input dressed up as a translation — when they
/// cannot translate.
pub trait TextTranslator: Send + Sync {
    fn translate(&self, text: &str, source: &str, target: &str) -> Result<String>;
}

/// What the dictation pipeline decided for one finalized segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TranslationOutcome {
    /// Translation off, same-language, empty segment, or the
    /// recognized language is not the configured source: commit
    /// the original text exactly as recognized.
    Original(String),
    /// Commit this translated text instead of the original.
    Translated(String),
    /// Translation was attempted and failed; commit the original
    /// text and surface `reason` to the user (never silent).
    Fallback { original: String, reason: String },
}

impl TranslationOutcome {
    /// The text to commit/insert.
    pub fn text(&self) -> &str {
        match self {
            TranslationOutcome::Original(t) | TranslationOutcome::Translated(t) => t,
            TranslationOutcome::Fallback { original, .. } => original,
        }
    }

    pub fn was_translated(&self) -> bool {
        matches!(self, TranslationOutcome::Translated(_))
    }
}

/// Translate one finalized dictation segment under `config`.
///
/// `recognized_language` is the language ASR actually ran in (the
/// explicit selection, or the auto-detected result). Partials must
/// never be passed here — see the module contract.
pub fn translate_finalized(
    translator: &dyn TextTranslator,
    config: &TranslationConfig,
    recognized_language: &str,
    segment: &str,
) -> TranslationOutcome {
    if segment.trim().is_empty() || !config.applies_to(recognized_language) {
        return TranslationOutcome::Original(segment.to_string());
    }
    match translator.translate(segment, &config.source, &config.target) {
        Ok(translated) if !translated.trim().is_empty() => {
            TranslationOutcome::Translated(translated)
        }
        Ok(_) => TranslationOutcome::Fallback {
            original: segment.to_string(),
            reason: "translation produced empty output".into(),
        },
        Err(e) => TranslationOutcome::Fallback {
            original: segment.to_string(),
            reason: e.to_string(),
        },
    }
}

/// Installed/download state of one pinned pair, for UI storage
/// visibility (same pattern as ASR packs).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PairStatus {
    pub pair: PairInfo,
    pub installed: bool,
    /// Bytes currently on disk for this pair (0 when not installed).
    pub on_disk_bytes: u64,
}

/// One loaded Bergamot engine, shared behind a mutex (inference
/// is serialized per direction; dictation segments are short).
#[cfg(feature = "translation")]
type SharedEngine = Arc<Mutex<fxtranslate::engine::Engine>>;

/// Local Bergamot translator over the pinned packs.
///
/// Models live in `<model_dir>/translation/` so storage accounting
/// and deletion stay separate from ASR packs. Engines are loaded
/// lazily on first use per direction and cached; the model file is
/// memory-mapped, so resident cost stays close to the pages
/// actually touched.
pub struct BergamotTranslator {
    dir: PathBuf,
    manifest: Manifest,
    #[cfg(feature = "translation")]
    engines: Mutex<HashMap<(String, String), SharedEngine>>,
    /// Verified-file cache, same rationale as TinyTranslate's:
    /// no per-segment rehashing of installed packs.
    verified_files: Mutex<HashMap<String, (u64, std::time::SystemTime)>>,
}

impl BergamotTranslator {
    /// `model_dir` is the same directory ASR packs install into;
    /// translation files go in its `translation/` subdirectory.
    pub fn new(model_dir: &Path) -> Result<Self> {
        Ok(Self {
            dir: model_dir.join("translation"),
            manifest: translation_manifest()?,
            #[cfg(feature = "translation")]
            engines: Mutex::new(HashMap::new()),
            verified_files: Mutex::new(HashMap::new()),
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn manager(&self) -> ModelManager {
        ModelManager::new(self.dir.clone(), self.manifest.clone())
    }

    /// Installed check with the verified-file cache: full SHA-256
    /// verification the first time (and whenever size/mtime
    /// changed), metadata-only afterwards.
    fn file_installed(&self, mm: &ModelManager, file: &crate::manifest::PackFile) -> bool {
        let path = mm.installed_path(file);
        if let Ok(meta) = std::fs::metadata(&path) {
            if let Ok(mtime) = meta.modified() {
                let cache = self
                    .verified_files
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if cache.get(&file.install_as) == Some(&(meta.len(), mtime)) {
                    return true;
                }
            }
        }
        if !mm.verify_file(file).is_installed() {
            self.verified_files
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&file.install_as);
            return false;
        }
        if let Ok(meta) = std::fs::metadata(&path) {
            if let Ok(mtime) = meta.modified() {
                self.verified_files
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(file.install_as.clone(), (meta.len(), mtime));
            }
        }
        true
    }

    fn pack(&self, source: &str, target: &str) -> Result<&Pack> {
        self.manifest
            .packs
            .iter()
            .find(|p| {
                p.languages.len() == 2 && p.languages[0] == source && p.languages[1] == target
            })
            .ok_or_else(|| {
                Error::UnsupportedLanguage(format!(
                    "no pinned offline translation model for {source} -> {target} \
                     in this release (pinned: fa -> en, en -> fa)"
                ))
            })
    }

    /// Status of every pinned pair (installed = present *and*
    /// hash-verified, same rule as ASR packs).
    pub fn status(&self) -> Vec<PairStatus> {
        let mm = self.manager();
        self.manifest
            .packs
            .iter()
            .filter_map(|pack| {
                let pair = pair_info(pack)?;
                let installed = pack
                    .files
                    .iter()
                    .filter(|f| !f.optional)
                    .all(|f| self.file_installed(&mm, f));
                let on_disk_bytes = if installed {
                    pack.files
                        .iter()
                        .filter(|f| !f.optional)
                        .map(|f| {
                            std::fs::metadata(mm.installed_path(f))
                                .map(|m| m.len())
                                .unwrap_or(0)
                        })
                        .sum()
                } else {
                    0
                };
                Some(PairStatus {
                    pair,
                    installed,
                    on_disk_bytes,
                })
            })
            .collect()
    }

    pub fn is_installed(&self, source: &str, target: &str) -> bool {
        match self.pack(source, target) {
            Ok(pack) => {
                let mm = self.manager();
                pack.files
                    .iter()
                    .filter(|f| !f.optional)
                    .all(|f| self.file_installed(&mm, f))
            }
            Err(_) => false,
        }
    }

    /// Download + verify + atomically install one pinned pair.
    /// Only ever called after explicit user consent in the shells;
    /// progress and cancellation follow the ASR pack pattern.
    pub fn ensure_downloaded(
        &self,
        source: &str,
        target: &str,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<()> {
        let pack = self.pack(source, target)?.clone();
        let result = self.manager().ensure_pack(&pack, cancel, on_progress);
        self.verified_files
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        result
    }

    /// Remove one pair's installed files (and drop its cached
    /// engine). Returns bytes freed. Missing files are not an
    /// error: deletion is idempotent like ASR pack deletion.
    pub fn delete(&self, source: &str, target: &str) -> Result<u64> {
        let pack = self.pack(source, target)?.clone();
        // Serialize with installs (same per-directory + cross-process
        // locks as ensure_pack): a concurrent download in another
        // process must not have its files removed mid-install or
        // after verification.
        std::fs::create_dir_all(&self.dir)?;
        let lock = crate::model_manager::dir_lock(&self.dir);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let _file_lock =
            crate::model_manager::acquire_install_lock(&self.dir, &AtomicBool::new(false))?;
        #[cfg(feature = "translation")]
        {
            let mut engines = self.engines.lock().unwrap_or_else(|e| e.into_inner());
            engines.remove(&(source.to_string(), target.to_string()));
        }
        self.verified_files
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        let mm = self.manager();
        let mut freed = 0u64;
        for file in &pack.files {
            let path = mm.installed_path(file);
            if let Ok(meta) = std::fs::metadata(&path) {
                freed += meta.len();
                std::fs::remove_file(&path)?;
            }
            // Install sidecar recorded by the model manager.
            let sidecar = self.dir.join(format!("{}.avatype.json", file.install_as));
            let _ = std::fs::remove_file(sidecar);
        }
        Ok(freed)
    }

    #[cfg(feature = "translation")]
    fn engine(&self, source: &str, target: &str) -> Result<SharedEngine> {
        let key = (source.to_string(), target.to_string());
        {
            let engines = self.engines.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(engine) = engines.get(&key) {
                return Ok(engine.clone());
            }
        }
        let pack = self.pack(source, target)?.clone();
        let mm = self.manager();
        if !pack
            .files
            .iter()
            .filter(|f| !f.optional)
            .all(|f| self.file_installed(&mm, f))
        {
            return Err(Error::ModelMissing(format!(
                "translation model {source} -> {target} is not downloaded; \
                 download it first ({} bytes)",
                pack.download_bytes(false)
            )));
        }
        let by_suffix = |suffix: &str| -> Result<PathBuf> {
            pack.file_by_suffix(suffix)
                .map(|f| mm.installed_path(f))
                .ok_or_else(|| {
                    Error::ModelCorrupt(format!(
                        "translation pack {} has no {suffix} file",
                        pack.id
                    ))
                })
        };
        let model = by_suffix("-model.bin")?;
        let vocab = by_suffix("-vocab.spm")?;
        let lex = by_suffix("-lex.bin")?;
        // Shared source/target SentencePiece vocabulary for the
        // pinned pairs (only CJK upstream pairs split vocabularies;
        // a future pinned CJK pair must extend the manifest roles).
        let engine = fxtranslate::engine::Engine::load_mmapped(&model, &vocab, &vocab)
            .map_err(|e| Error::EngineInit(format!("translation engine load failed: {e}")))?;
        let lex_bytes = std::fs::read(&lex)?;
        let engine = engine.with_shortlist_bytes(&lex_bytes);
        let engine = Arc::new(Mutex::new(engine));
        let mut engines = self.engines.lock().unwrap_or_else(|e| e.into_inner());
        Ok(engines.entry(key).or_insert(engine).clone())
    }
}

impl TextTranslator for BergamotTranslator {
    fn translate(&self, text: &str, source: &str, target: &str) -> Result<String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }
        if source == target {
            return Err(Error::InvalidArgument(
                "translation source and target are the same language".into(),
            ));
        }
        #[cfg(feature = "translation")]
        {
            let engine = self.engine(source, target)?;
            let engine = engine.lock().unwrap_or_else(|e| e.into_inner());
            // Marian models are sentence models: translate sentence
            // by sentence and reassemble, so long finalized segments
            // do not truncate at the model's length window.
            let mut out = String::new();
            for sentence in split_sentences(text) {
                let translated = engine.translate(sentence.trim());
                let translated = postprocess(&translated, target);
                if !out.is_empty() && !translated.is_empty() {
                    out.push(' ');
                }
                out.push_str(&translated);
            }
            Ok(out.trim().to_string())
        }
        #[cfg(not(feature = "translation"))]
        {
            let _ = (source, target);
            Err(Error::EngineInit(
                "this build was compiled without the translation engine \
                 (avatype-core feature \"translation\" is off)"
                    .into(),
            ))
        }
    }
}

// ------------------------------------------------------ TinyTranslate
//
// Primary any-to-any engine (0.6.0). Modular packs: one shared
// `core` file plus, per language, an embedding file (reused as
// source and target), an `_in` encoder file and an `_out` decoder
// file. A direction src->tgt needs exactly five files: core,
// src emb, src_in, tgt emb, tgt_out. Files are shared between
// directions, so installs/deletes are reference-counted over the
// set of directions the user explicitly downloaded (persisted in
// `tinytranslate-directions.json` next to the packs): deleting a
// direction or a language only removes files no remaining
// downloaded direction needs, and every delete runs under the
// same install locks as downloads.

/// Pinned TinyTranslate packs (embedded; see
/// `models/tinytranslate-manifest.json`).
pub const EMBEDDED_TINYTRANSLATE_MANIFEST: &str =
    include_str!("../../../models/tinytranslate-manifest.json");

/// Upstream TinyTranslate commit the vendored engine and every
/// pinned pack file come from.
pub const TINYTRANSLATE_PINNED_COMMIT: &str = "7a5531ca12c0712394664dd7dc9f94d888c9a6c5";

/// Every language TinyTranslate ships packs for (82), sorted.
/// Includes all 73 AvaType speech languages plus ca, cy, gl, jv,
/// mt, ne, ps, so, tl (translation-only in AvaType: no speech
/// pack, but usable as a translation target/source for text).
pub const TINYTRANSLATE_LANGUAGES: &[&str] = &[
    "af", "am", "ar", "as", "az", "ba", "be", "bg", "bn", "bs", "ca", "cs", "cy", "da", "de", "el",
    "en", "es", "et", "fa", "fi", "fr", "gl", "gu", "he", "hi", "hr", "hu", "hy", "id", "is", "it",
    "ja", "jv", "ka", "kk", "km", "kn", "ko", "ku", "ky", "lo", "lt", "lv", "mk", "ml", "mn", "mr",
    "ms", "mt", "my", "ne", "nl", "no", "or", "pa", "pl", "ps", "pt", "ro", "ru", "si", "sk", "sl",
    "so", "sq", "sr", "sv", "ta", "te", "tg", "th", "tk", "tl", "tr", "tt", "uk", "ur", "uz", "vi",
    "yue", "zh",
];

/// True when TinyTranslate has packs for `code` (any-to-any among
/// these, direct, no English pivot).
pub fn tinytranslate_supports(code: &str) -> bool {
    TINYTRANSLATE_LANGUAGES.contains(&code.to_ascii_lowercase().as_str())
}

/// The embedded, validated TinyTranslate manifest.
pub fn tinytranslate_manifest() -> Result<Manifest> {
    Manifest::parse(EMBEDDED_TINYTRANSLATE_MANIFEST)
}

/// Install filename for one TinyTranslate role file, e.g.
/// `tt-fa-in.ttpack`. The manifest is the source of truth; this
/// is only the naming convention the manifest follows.
fn tt_install_as(lang: &str, role: &str) -> String {
    match role {
        "core" => "tt-core.ttpack".to_string(),
        "emb" => format!("tt-{lang}.ttpack"),
        other => format!("tt-{lang}-{other}.ttpack"),
    }
}

/// The five manifest files one direction needs, in load order
/// (core, src emb, src_in, tgt emb, tgt_out).
fn tt_direction_files(manifest: &Manifest, source: &str, target: &str) -> Result<Vec<PackFile>> {
    let want = [
        tt_install_as("core", "core"),
        tt_install_as(source, "emb"),
        tt_install_as(source, "in"),
        tt_install_as(target, "emb"),
        tt_install_as(target, "out"),
    ];
    let mut files = Vec::with_capacity(want.len());
    for name in &want {
        let file = manifest
            .packs
            .iter()
            .flat_map(|p| p.files.iter())
            .find(|f| &f.install_as == name)
            .ok_or_else(|| {
                Error::UnsupportedLanguage(format!(
                    "no TinyTranslate pack file {name} for {source} -> {target}"
                ))
            })?;
        files.push(file.clone());
    }
    Ok(files)
}

/// Synthetic pack for one direction, so the shared model manager
/// (resumable download, SHA-256, atomic install, locks) installs
/// exactly the five shared files — already-installed shared files
/// are verified and skipped, never re-downloaded.
fn tt_direction_pack(manifest: &Manifest, source: &str, target: &str) -> Result<Pack> {
    Ok(Pack {
        id: format!("tinytranslate-{source}-{target}"),
        languages: vec![source.to_string(), target.to_string()],
        default: false,
        files: tt_direction_files(manifest, source, target)?,
    })
}

/// Install filenames still needed by a set of downloaded
/// directions — the reference count behind deletion. Pure and
/// unit-tested: deleting fa->en while en->fa remains keeps core,
/// both embeddings, en_in and fa_out; only fa_in is freed.
pub fn tinytranslate_needed_files(directions: &[(String, String)]) -> Vec<String> {
    let mut needed: Vec<String> = Vec::new();
    let mut push = |name: String| {
        if !needed.contains(&name) {
            needed.push(name);
        }
    };
    for (source, target) in directions {
        push(tt_install_as("core", "core"));
        push(tt_install_as(source, "emb"));
        push(tt_install_as(source, "in"));
        push(tt_install_as(target, "emb"));
        push(tt_install_as(target, "out"));
    }
    needed.sort();
    needed
}

/// Thread budget for TinyTranslate inference: dictation latency
/// matters more than squeezing every core, and the benchmark
/// numbers in the docs were measured at 4 threads. Desktop and
/// Android both cap at 4 (Android big-core pinning is a shell
/// concern; spawning past the big cluster only adds heat).
pub fn tinytranslate_threads() -> usize {
    let available = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    available.clamp(1, 4)
}

/// Install state of one TinyTranslate direction, for UI storage
/// visibility. `download_bytes` counts only files not yet
/// installed (shared files already on disk are free), so the
/// consent prompt shows what will actually be fetched.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TinyTranslateDirectionStatus {
    pub source: String,
    pub target: String,
    pub installed: bool,
    /// Bytes still to download for this direction.
    pub download_bytes: u64,
    /// Full download size if nothing were installed.
    pub total_download_bytes: u64,
    /// Installed (extracted) size of the five files.
    pub installed_bytes: u64,
    /// Bytes currently on disk for this direction's files
    /// (shared files counted in full; see language status for
    /// per-language accounting without double-counting core).
    pub on_disk_bytes: u64,
}

/// Per-language TinyTranslate pack state (emb/in/out), so the UI
/// can show storage per language and delete a language without
/// touching shared files other directions still need.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TinyTranslateLanguageStatus {
    pub language: String,
    /// True when this is one of AvaType's 73 speech languages.
    pub speech_language: bool,
    pub emb_installed: bool,
    pub in_installed: bool,
    pub out_installed: bool,
    pub on_disk_bytes: u64,
    /// Download size of all three files for this language.
    pub download_bytes: u64,
    /// Per-role download sizes, so shells can price one direction
    /// (src emb+in, tgt emb+out, plus core when missing) exactly.
    pub emb_download_bytes: u64,
    pub in_download_bytes: u64,
    pub out_download_bytes: u64,
}

/// One loaded TinyTranslate engine, shared behind a mutex
/// (inference is serialized per direction).
#[cfg(feature = "translation")]
type SharedTtEngine = Arc<Mutex<tinytranslate::Translator>>;

/// Local TinyTranslate translator over the pinned modular packs.
/// Shares `<model_dir>/translation/` with Bergamot (distinct
/// `tt-*.ttpack` filenames). Engines are loaded lazily per
/// direction and cached; the shared core is loaded once and
/// reference-counted across directions by the engine itself.
pub struct TinyTranslateTranslator {
    dir: PathBuf,
    manifest: Manifest,
    beam: u8,
    threads: usize,
    #[cfg(feature = "translation")]
    core: Mutex<Option<Arc<tinytranslate::SharedCore>>>,
    #[cfg(feature = "translation")]
    engines: Mutex<HashMap<(String, String), SharedTtEngine>>,
    /// Files already SHA-256-verified by this translator, keyed by
    /// install name with (size, mtime) at verification time, so
    /// steady-state dictation/status does not rehash ~50 MB of
    /// packs per finalized segment. Any size/mtime change (or a
    /// delete/GC through this translator) forces re-verification.
    verified_files: Mutex<HashMap<String, (u64, std::time::SystemTime)>>,
}

impl TinyTranslateTranslator {
    pub fn new(model_dir: &Path) -> Result<Self> {
        Self::with_options(model_dir, DEFAULT_BEAM, tinytranslate_threads())
    }

    pub fn with_options(model_dir: &Path, beam: u8, threads: usize) -> Result<Self> {
        Ok(Self {
            dir: model_dir.join("translation"),
            manifest: tinytranslate_manifest()?,
            beam: beam.clamp(1, 4),
            threads: threads.clamp(1, 16),
            #[cfg(feature = "translation")]
            core: Mutex::new(None),
            #[cfg(feature = "translation")]
            engines: Mutex::new(HashMap::new()),
            verified_files: Mutex::new(HashMap::new()),
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn manager(&self) -> ModelManager {
        ModelManager::new(self.dir.clone(), self.manifest.clone())
    }

    /// Installed check with the verified-file cache: full SHA-256
    /// verification the first time (and whenever size/mtime
    /// changed), metadata-only afterwards.
    fn file_installed(&self, mm: &ModelManager, file: &crate::manifest::PackFile) -> bool {
        let path = mm.installed_path(file);
        if let Ok(meta) = std::fs::metadata(&path) {
            if let Ok(mtime) = meta.modified() {
                let cache = self
                    .verified_files
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if cache.get(&file.install_as) == Some(&(meta.len(), mtime)) {
                    return true;
                }
            }
        }
        if !mm.verify_file(file).is_installed() {
            self.verified_files
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&file.install_as);
            return false;
        }
        if let Ok(meta) = std::fs::metadata(&path) {
            if let Ok(mtime) = meta.modified() {
                self.verified_files
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(file.install_as.clone(), (meta.len(), mtime));
            }
        }
        true
    }

    fn validate_direction(source: &str, target: &str) -> Result<()> {
        if source == target {
            return Err(Error::InvalidArgument(
                "translation source and target are the same language".into(),
            ));
        }
        for code in [source, target] {
            if !tinytranslate_supports(code) {
                return Err(Error::UnsupportedLanguage(format!(
                    "TinyTranslate has no packs for {code:?} \
                     (82 languages, including all 73 AvaType speech languages)"
                )));
            }
        }
        Ok(())
    }

    /// Status of one direction (installed = all five files
    /// present *and* hash-verified, same rule as ASR packs).
    pub fn direction_status(
        &self,
        source: &str,
        target: &str,
    ) -> Result<TinyTranslateDirectionStatus> {
        Self::validate_direction(source, target)?;
        let pack = tt_direction_pack(&self.manifest, source, target)?;
        let mm = self.manager();
        let mut download_bytes = 0u64;
        let mut on_disk_bytes = 0u64;
        let mut installed = true;
        for file in &pack.files {
            if self.file_installed(&mm, file) {
                on_disk_bytes += std::fs::metadata(mm.installed_path(file))
                    .map(|m| m.len())
                    .unwrap_or(0);
            } else {
                installed = false;
                download_bytes += file.bytes;
            }
        }
        Ok(TinyTranslateDirectionStatus {
            source: source.to_string(),
            target: target.to_string(),
            installed,
            download_bytes,
            total_download_bytes: pack.download_bytes(false),
            installed_bytes: pack
                .files
                .iter()
                .map(|f| f.extracted_bytes.unwrap_or(f.bytes))
                .sum(),
            on_disk_bytes,
        })
    }

    pub fn is_installed(&self, source: &str, target: &str) -> bool {
        self.direction_status(source, target)
            .map(|s| s.installed)
            .unwrap_or(false)
    }

    /// Shared-core install state + sizes, for storage visibility.
    pub fn core_status(&self) -> (bool, u64, u64) {
        let mm = self.manager();
        match tt_direction_files(&self.manifest, "en", "fa") {
            Ok(files) => {
                let core = &files[0];
                (
                    self.file_installed(&mm, core),
                    core.bytes,
                    std::fs::metadata(mm.installed_path(core))
                        .map(|m| m.len())
                        .unwrap_or(0),
                )
            }
            Err(_) => (false, 0, 0),
        }
    }

    /// Per-language pack state for all 82 TinyTranslate languages.
    pub fn language_status(&self) -> Vec<TinyTranslateLanguageStatus> {
        let mm = self.manager();
        let file_for = |install_as: &str| {
            self.manifest
                .packs
                .iter()
                .flat_map(|p| p.files.iter())
                .find(|f| f.install_as == install_as)
        };
        TINYTRANSLATE_LANGUAGES
            .iter()
            .map(|lang| {
                let mut flags = [false; 3];
                let mut role_bytes = [0u64; 3];
                let mut on_disk_bytes = 0u64;
                let mut download_bytes = 0u64;
                for (i, role) in ["emb", "in", "out"].iter().enumerate() {
                    if let Some(file) = file_for(&tt_install_as(lang, role)) {
                        download_bytes += file.bytes;
                        role_bytes[i] = file.bytes;
                        flags[i] = self.file_installed(&mm, file);
                        if flags[i] {
                            on_disk_bytes += std::fs::metadata(mm.installed_path(file))
                                .map(|m| m.len())
                                .unwrap_or(0);
                        }
                    }
                }
                TinyTranslateLanguageStatus {
                    language: lang.to_string(),
                    speech_language: crate::languages::language(lang).is_some(),
                    emb_installed: flags[0],
                    in_installed: flags[1],
                    out_installed: flags[2],
                    on_disk_bytes,
                    download_bytes,
                    emb_download_bytes: role_bytes[0],
                    in_download_bytes: role_bytes[1],
                    out_download_bytes: role_bytes[2],
                }
            })
            .collect()
    }

    /// Directions the user explicitly downloaded (the refcount
    /// registry). Missing/corrupt registry reads as empty: file
    /// presence still drives `is_installed`, and the next download
    /// rewrites the registry.
    pub fn downloaded_directions(&self) -> Vec<(String, String)> {
        let path = self.dir.join("tinytranslate-directions.json");
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return Vec::new();
        };
        let parsed: Vec<(String, String)> = serde_json::from_str(&raw).unwrap_or_default();
        parsed
            .into_iter()
            .filter(|(s, t)| s != t && tinytranslate_supports(s) && tinytranslate_supports(t))
            .collect()
    }

    fn write_directions(&self, directions: &[(String, String)]) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let path = self.dir.join("tinytranslate-directions.json");
        let tmp = self.dir.join(format!(
            ".tinytranslate-directions.json.tmp-{}",
            std::process::id()
        ));
        std::fs::write(&tmp, serde_json::to_string(directions)?)?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }

    /// Download + verify + atomically install one direction's five
    /// shared files. Only after explicit user consent in the
    /// shells; already-installed shared files are skipped.
    pub fn ensure_downloaded(
        &self,
        source: &str,
        target: &str,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<()> {
        Self::validate_direction(source, target)?;
        let pack = tt_direction_pack(&self.manifest, source, target)?;
        // Register while the install locks are still held, so a
        // concurrent delete in another process cannot GC the
        // newly installed shared files before this direction is
        // registered (leaving a registry entry without packs).
        self.manager()
            .ensure_pack_then(&pack, cancel, on_progress, &mut || {
                let mut directions = self.downloaded_directions();
                let entry = (source.to_string(), target.to_string());
                if !directions.contains(&entry) {
                    directions.push(entry);
                    directions.sort();
                    self.write_directions(&directions)?;
                }
                Ok(())
            })?;
        // Files may have been (re)installed; force re-verification
        // on next status instead of trusting a stale cache entry
        // with a recycled size/mtime.
        self.verified_files
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        Ok(())
    }

    /// Remove files no remaining downloaded direction needs.
    /// Caller holds the install locks and has already updated the
    /// registry. Returns bytes freed.
    fn gc_unneeded(&self, remaining: &[(String, String)]) -> Result<u64> {
        self.verified_files
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        let needed = tinytranslate_needed_files(remaining);
        let mm = self.manager();
        let mut freed = 0u64;
        let mut dropped_core = false;
        for pack in &self.manifest.packs {
            for file in &pack.files {
                if needed.contains(&file.install_as) {
                    continue;
                }
                let path = mm.installed_path(file);
                if let Ok(meta) = std::fs::metadata(&path) {
                    freed += meta.len();
                    std::fs::remove_file(&path)?;
                    if file.install_as == tt_install_as("core", "core") {
                        dropped_core = true;
                    }
                }
                let sidecar = self.dir.join(format!("{}.avatype.json", file.install_as));
                let _ = std::fs::remove_file(sidecar);
            }
        }
        #[cfg(feature = "translation")]
        {
            // Cached engines may hold deleted files' weights in
            // memory; drop any direction no longer registered so
            // a later translate reloads (or errors) honestly.
            let mut engines = self.engines.lock().unwrap_or_else(|e| e.into_inner());
            engines.retain(|dir, _| remaining.contains(dir));
            if dropped_core {
                *self.core.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
        }
        #[cfg(not(feature = "translation"))]
        let _ = dropped_core;
        Ok(freed)
    }

    /// Delete one downloaded direction, freeing only files no
    /// other downloaded direction still needs (shared core and
    /// language files survive). Idempotent.
    pub fn delete_direction(&self, source: &str, target: &str) -> Result<u64> {
        Self::validate_direction(source, target)?;
        std::fs::create_dir_all(&self.dir)?;
        let lock = crate::model_manager::dir_lock(&self.dir);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let _file_lock =
            crate::model_manager::acquire_install_lock(&self.dir, &AtomicBool::new(false))?;
        let remaining: Vec<(String, String)> = self
            .downloaded_directions()
            .into_iter()
            .filter(|(s, t)| !(s == source && t == target))
            .collect();
        self.write_directions(&remaining)?;
        self.gc_unneeded(&remaining)
    }

    /// Delete every downloaded direction involving `language`,
    /// freeing files no remaining direction needs. The shared
    /// core survives while any direction remains. Idempotent.
    pub fn delete_language(&self, language: &str) -> Result<u64> {
        if !tinytranslate_supports(language) {
            return Err(Error::UnsupportedLanguage(format!(
                "TinyTranslate has no packs for {language:?}"
            )));
        }
        std::fs::create_dir_all(&self.dir)?;
        let lock = crate::model_manager::dir_lock(&self.dir);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let _file_lock =
            crate::model_manager::acquire_install_lock(&self.dir, &AtomicBool::new(false))?;
        let remaining: Vec<(String, String)> = self
            .downloaded_directions()
            .into_iter()
            .filter(|(s, t)| s != language && t != language)
            .collect();
        self.write_directions(&remaining)?;
        self.gc_unneeded(&remaining)
    }

    #[cfg(feature = "translation")]
    fn engine(&self, source: &str, target: &str) -> Result<Arc<Mutex<tinytranslate::Translator>>> {
        let key = (source.to_string(), target.to_string());
        {
            let engines = self.engines.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(engine) = engines.get(&key) {
                return Ok(engine.clone());
            }
        }
        let status = self.direction_status(source, target)?;
        if !status.installed {
            return Err(Error::ModelMissing(format!(
                "TinyTranslate model {source} -> {target} is not downloaded; \
                 download it first ({} bytes still needed)",
                status.download_bytes
            )));
        }
        let files = tt_direction_files(&self.manifest, source, target)?;
        let mm = self.manager();
        let paths: Vec<PathBuf> = files.iter().map(|f| mm.installed_path(f)).collect();
        // Shared core: loaded once, Arc-refcounted by every
        // direction engine built from it.
        let core = {
            let mut guard = self.core.lock().unwrap_or_else(|e| e.into_inner());
            match guard.as_ref() {
                Some(core) => core.clone(),
                None => {
                    let core = Arc::new(tinytranslate::SharedCore::from_file(&paths[0]).map_err(
                        |e| Error::EngineInit(format!("TinyTranslate core load failed: {e}")),
                    )?);
                    *guard = Some(core.clone());
                    core
                }
            }
        };
        let mut translator = tinytranslate::Translator::load_with_core(
            core, &paths[1], &paths[2], &paths[3], &paths[4],
        )
        .map_err(|e| {
            Error::EngineInit(format!(
                "TinyTranslate load failed for {source} -> {target}: {e}"
            ))
        })?;
        if translator.src_lang() != source || translator.tgt_lang() != target {
            return Err(Error::ModelCorrupt(format!(
                "TinyTranslate packs declare {} -> {}, expected {source} -> {target}",
                translator.src_lang(),
                translator.tgt_lang()
            )));
        }
        translator.set_threads(self.threads);
        let engine = Arc::new(Mutex::new(translator));
        let mut engines = self.engines.lock().unwrap_or_else(|e| e.into_inner());
        Ok(engines.entry(key).or_insert(engine).clone())
    }
}

impl TextTranslator for TinyTranslateTranslator {
    fn translate(&self, text: &str, source: &str, target: &str) -> Result<String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }
        Self::validate_direction(source, target)?;
        #[cfg(feature = "translation")]
        {
            let engine = self.engine(source, target)?;
            let engine = engine.lock().unwrap_or_else(|e| e.into_inner());
            // Same sentence-wise contract as Bergamot: long
            // finalized segments never truncate at a length window.
            let options = tinytranslate::TranslateOptions {
                is_html: false,
                beam: self.beam as usize,
                ..Default::default()
            };
            let mut out = String::new();
            for sentence in split_sentences(text) {
                let translated = engine.translate_with_options(sentence.trim(), options);
                let translated = postprocess(&translated, target);
                if !out.is_empty() && !translated.is_empty() {
                    out.push(' ');
                }
                out.push_str(&translated);
            }
            Ok(out.trim().to_string())
        }
        #[cfg(not(feature = "translation"))]
        {
            Err(Error::EngineInit(
                "this build was compiled without the translation engine \
                 (avatype-core feature \"translation\" is off)"
                    .into(),
            ))
        }
    }
}

// ------------------------------------------------------- LocalTranslator

/// Both local engines behind one [`TextTranslator`], applying the
/// [`TranslationEngine`] selection. This is what shells use for
/// dictation, CLI text translation and the media local provider.
pub struct LocalTranslator {
    bergamot: BergamotTranslator,
    tinytranslate: TinyTranslateTranslator,
    engine: TranslationEngine,
}

impl LocalTranslator {
    pub fn new(model_dir: &Path) -> Result<Self> {
        Self::with_config(model_dir, TranslationEngine::Auto, DEFAULT_BEAM)
    }

    pub fn with_config(model_dir: &Path, engine: TranslationEngine, beam: u8) -> Result<Self> {
        Ok(Self {
            bergamot: BergamotTranslator::new(model_dir)?,
            tinytranslate: TinyTranslateTranslator::with_options(
                model_dir,
                beam,
                tinytranslate_threads(),
            )?,
            engine,
        })
    }

    pub fn from_translation_config(model_dir: &Path, config: &TranslationConfig) -> Result<Self> {
        Self::with_config(model_dir, config.engine, config.beam)
    }

    pub fn bergamot(&self) -> &BergamotTranslator {
        &self.bergamot
    }

    pub fn tinytranslate(&self) -> &TinyTranslateTranslator {
        &self.tinytranslate
    }

    pub fn engine(&self) -> TranslationEngine {
        self.engine
    }

    /// Which concrete engine `auto`/explicit selection resolves to
    /// for a direction right now, based on installed packs.
    /// `None` when nothing usable is installed (or the direction
    /// is unsupported by the chosen engine).
    pub fn resolved_engine(&self, source: &str, target: &str) -> Option<TranslationEngine> {
        match self.engine {
            TranslationEngine::TinyTranslate => self
                .tinytranslate
                .is_installed(source, target)
                .then_some(TranslationEngine::TinyTranslate),
            TranslationEngine::Bergamot => self
                .bergamot
                .is_installed(source, target)
                .then_some(TranslationEngine::Bergamot),
            TranslationEngine::Auto => {
                if self.tinytranslate.is_installed(source, target) {
                    Some(TranslationEngine::TinyTranslate)
                } else if self.bergamot.is_installed(source, target) {
                    Some(TranslationEngine::Bergamot)
                } else {
                    None
                }
            }
        }
    }

    /// Download one direction with an explicit engine choice.
    /// `auto` downloads TinyTranslate (the primary, any-to-any)
    /// when it supports the direction, else Bergamot.
    pub fn ensure_downloaded(
        &self,
        engine: TranslationEngine,
        source: &str,
        target: &str,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<TranslationEngine> {
        let concrete = match engine {
            TranslationEngine::TinyTranslate => TranslationEngine::TinyTranslate,
            TranslationEngine::Bergamot => TranslationEngine::Bergamot,
            TranslationEngine::Auto => {
                if tinytranslate_supports(source) && tinytranslate_supports(target) {
                    TranslationEngine::TinyTranslate
                } else {
                    TranslationEngine::Bergamot
                }
            }
        };
        match concrete {
            TranslationEngine::TinyTranslate => {
                self.tinytranslate
                    .ensure_downloaded(source, target, cancel, on_progress)?
            }
            TranslationEngine::Bergamot => {
                self.bergamot
                    .ensure_downloaded(source, target, cancel, on_progress)?
            }
            TranslationEngine::Auto => unreachable!("auto resolved above"),
        }
        Ok(concrete)
    }

    /// Delete one direction from an explicit engine. `auto`
    /// deletes from both engines (each idempotent), so storage is
    /// actually reclaimed whichever engine held the files.
    pub fn delete(&self, engine: TranslationEngine, source: &str, target: &str) -> Result<u64> {
        match engine {
            TranslationEngine::TinyTranslate => self.tinytranslate.delete_direction(source, target),
            TranslationEngine::Bergamot => self.bergamot.delete(source, target),
            TranslationEngine::Auto => {
                let mut freed = 0u64;
                if tinytranslate_supports(source) && tinytranslate_supports(target) {
                    freed += self.tinytranslate.delete_direction(source, target)?;
                }
                if pinned_pair(source, target)?.is_some() {
                    freed += self.bergamot.delete(source, target)?;
                }
                Ok(freed)
            }
        }
    }
}

impl TextTranslator for LocalTranslator {
    fn translate(&self, text: &str, source: &str, target: &str) -> Result<String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }
        if source == target {
            return Err(Error::InvalidArgument(
                "translation source and target are the same language".into(),
            ));
        }
        match self.engine {
            TranslationEngine::TinyTranslate => self.tinytranslate.translate(text, source, target),
            TranslationEngine::Bergamot => self.bergamot.translate(text, source, target),
            TranslationEngine::Auto => {
                // Primary first; Bergamot only when TinyTranslate
                // packs for this direction are not installed. A
                // TinyTranslate *runtime* failure is reported, not
                // masked by silently switching engines mid-flight.
                if self.tinytranslate.is_installed(source, target) {
                    self.tinytranslate.translate(text, source, target)
                } else if self.bergamot.is_installed(source, target) {
                    self.bergamot.translate(text, source, target)
                } else {
                    let tt_hint =
                        if tinytranslate_supports(source) && tinytranslate_supports(target) {
                            match self.tinytranslate.direction_status(source, target) {
                                Ok(st) => format!(
                                    "TinyTranslate {source} -> {target} needs a {}-byte download",
                                    st.download_bytes
                                ),
                                Err(e) => e.to_string(),
                            }
                        } else {
                            format!("TinyTranslate has no packs for {source} -> {target}")
                        };
                    let bergamot_hint = match pinned_pair(source, target) {
                        Ok(Some(pair)) => format!(
                            "Bergamot {source} -> {target} needs a {}-byte download",
                            pair.download_bytes
                        ),
                        _ => "no pinned Bergamot pair for this direction".to_string(),
                    };
                    Err(Error::ModelMissing(format!(
                        "no offline translation model installed for {source} -> {target} \
                         ({tt_hint}; {bergamot_hint})"
                    )))
                }
            }
        }
    }
}

/// Full translation status as JSON for shells (desktop, Android,
/// iOS): Bergamot pinned pairs, TinyTranslate core/language/
/// downloaded-direction state, and honest coverage numbers.
/// Speech coverage is 73 languages; TinyTranslate translates
/// direct any-to-any among its 82 (including all 73); Bergamot
/// pinned pairs are the light/fast fa<->en fallback.
pub fn translation_status_json(local: &LocalTranslator) -> serde_json::Value {
    let pairs: Vec<serde_json::Value> = local
        .bergamot()
        .status()
        .iter()
        .map(|st| {
            serde_json::json!({
                "id": st.pair.id,
                "source": st.pair.source,
                "target": st.pair.target,
                "download_bytes": st.pair.download_bytes,
                "installed_bytes": st.pair.installed_bytes,
                "installed": st.installed,
                "on_disk_bytes": st.on_disk_bytes,
            })
        })
        .collect();
    let tt = local.tinytranslate();
    let (core_installed, core_download_bytes, core_on_disk_bytes) = tt.core_status();
    let languages: Vec<serde_json::Value> = tt
        .language_status()
        .iter()
        .map(|st| {
            serde_json::json!({
                "language": st.language,
                "speech_language": st.speech_language,
                "emb_installed": st.emb_installed,
                "in_installed": st.in_installed,
                "out_installed": st.out_installed,
                "on_disk_bytes": st.on_disk_bytes,
                "download_bytes": st.download_bytes,
                "emb_download_bytes": st.emb_download_bytes,
                "in_download_bytes": st.in_download_bytes,
                "out_download_bytes": st.out_download_bytes,
            })
        })
        .collect();
    let downloaded: Vec<serde_json::Value> = tt
        .downloaded_directions()
        .iter()
        .map(|(s, t)| serde_json::json!({"source": s, "target": t}))
        .collect();
    serde_json::json!({
        "pairs": pairs,
        "upstream_directions": upstream_directions_count(),
        "upstream_languages": upstream_languages().len(),
        "speech_languages": crate::languages::LANGUAGES.len(),
        "tinytranslate": {
            "languages": languages,
            "language_count": TINYTRANSLATE_LANGUAGES.len(),
            "core_installed": core_installed,
            "core_download_bytes": core_download_bytes,
            "core_on_disk_bytes": core_on_disk_bytes,
            "downloaded_directions": downloaded,
            "pinned_commit": TINYTRANSLATE_PINNED_COMMIT,
        },
    })
}

/// Split into sentences on terminal punctuation (Latin + Persian),
/// keeping the delimiter with its sentence. Deliberately simple
/// and deterministic: abbreviations may split early, which costs a
/// little context but never loses text — every input character
/// lands in exactly one sentence.
pub fn split_sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        current.push(c);
        if matches!(c, '.' | '!' | '?' | '؟' | '…' | '\n') {
            // Decimal numbers (3.14) are not sentence breaks.
            if c == '.' {
                let prev_is_digit = current
                    .chars()
                    .rev()
                    .nth(1)
                    .map(|p| p.is_ascii_digit())
                    .unwrap_or(false);
                let next_is_digit = chars.peek().map(|n| n.is_ascii_digit()).unwrap_or(false);
                if prev_is_digit && next_is_digit {
                    continue;
                }
            }
            // Absorb closing quotes/brackets into the sentence.
            while let Some(&next) = chars.peek() {
                if matches!(next, '"' | '\'' | '»' | ')' | ']') {
                    current.push(next);
                    chars.next();
                } else {
                    break;
                }
            }
            if !current.trim().is_empty() {
                sentences.push(std::mem::take(&mut current));
            } else {
                current.clear();
            }
        }
    }
    if !current.trim().is_empty() {
        sentences.push(current);
    }
    sentences
}

/// Repair SentencePiece byte-fallback pieces the engine leaves in
/// the output for characters outside its vocabulary (observed with
/// Persian digits: `<0xDB><0xB9>` for «۹»). Contiguous `<0xXX>`
/// pieces are collected into bytes and decoded as UTF-8; anything
/// that does not decode is left visible rather than dropped.
pub fn fix_byte_pieces(text: &str) -> String {
    if !text.contains("<0x") {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut bytes: Vec<u8> = Vec::new();
    let mut rest = text;
    let flush = |bytes: &mut Vec<u8>, out: &mut String| {
        if !bytes.is_empty() {
            out.push_str(&String::from_utf8_lossy(bytes));
            bytes.clear();
        }
    };
    while let Some(start) = rest.find("<0x") {
        let (before, tail) = rest.split_at(start);
        // A byte piece is exactly `<0xHH>`.
        let piece = tail
            .get(..6)
            .filter(|p| p.ends_with('>') && u8::from_str_radix(&p[3..5], 16).is_ok());
        match piece {
            Some(p) => {
                if !before.is_empty() {
                    flush(&mut bytes, &mut out);
                    out.push_str(before);
                }
                bytes.push(u8::from_str_radix(&p[3..5], 16).unwrap());
                rest = &tail[6..];
            }
            None => {
                flush(&mut bytes, &mut out);
                out.push_str(before);
                out.push_str("<0x");
                rest = &tail[3..];
            }
        }
    }
    flush(&mut bytes, &mut out);
    out.push_str(rest);
    out
}

/// Target-language cleanup of raw model output: byte-piece repair,
/// then the same spacing normalization dictation already applies.
/// Persian additionally rejoins the present-tense prefixes «می» /
/// «نمی» with ZWNJ («می روم» -> «می‌روم»), the one systematic
/// orthography miss of the en->fa model; broader rewriting is
/// deliberately not attempted.
pub fn postprocess(text: &str, target: &str) -> String {
    let fixed = fix_byte_pieces(text);
    if target == "fa" {
        let joined = fixed
            .replace("نمی ", "نمی\u{200c}")
            .replace("می ", "می\u{200c}");
        crate::text::normalize_spacing(&joined)
    } else {
        crate::text::normalize_spacing_with(&fixed, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_translation_manifest_is_valid_and_pinned() {
        let pairs = pinned_pairs().unwrap();
        assert_eq!(pairs.len(), 2);
        let fa_en = pinned_pair("fa", "en").unwrap().unwrap();
        assert_eq!(fa_en.id, "translate-fa-en");
        // ~15 MB download / ~22 MB installed per direction: the
        // lightweight budget the feature was approved under.
        assert!(fa_en.download_bytes < 17_000_000, "{fa_en:?}");
        assert!(fa_en.installed_bytes < 24_000_000, "{fa_en:?}");
        let en_fa = pinned_pair("en", "fa").unwrap().unwrap();
        assert!(en_fa.download_bytes < 17_000_000, "{en_fa:?}");
        // No any-to-any claim: unpinned directions stay unpinned.
        assert!(pinned_pair("fa", "de").unwrap().is_none());
        assert!(pinned_pair("fa", "fa").unwrap().is_none());
    }

    #[test]
    fn upstream_coverage_is_english_axis_only() {
        assert_eq!(UPSTREAM_DIRECTIONS.len(), 118);
        assert_eq!(upstream_languages().len(), 61);
        assert!(upstream_has_direction("fa", "en"));
        assert!(upstream_has_direction("en", "fa"));
        assert!(upstream_has_direction("de", "en"));
        // No direct non-English pair exists upstream.
        assert!(!upstream_has_direction("fa", "de"));
        assert!(!upstream_has_direction("fa", "ar"));
        for dir in UPSTREAM_DIRECTIONS {
            let (src, trg) = dir.split_once('-').unwrap();
            assert!(src == "en" || trg == "en", "{dir} is not English-axis");
        }
    }

    struct FakeTranslator;
    impl TextTranslator for FakeTranslator {
        fn translate(&self, text: &str, _s: &str, target: &str) -> Result<String> {
            Ok(format!("[{target}] {text}"))
        }
    }

    struct FailingTranslator;
    impl TextTranslator for FailingTranslator {
        fn translate(&self, _t: &str, _s: &str, _tg: &str) -> Result<String> {
            Err(Error::ModelMissing("not downloaded".into()))
        }
    }

    #[test]
    fn pipeline_translates_only_matching_finalized_segments() {
        let config = TranslationConfig {
            enabled: true,
            source: "fa".into(),
            target: "en".into(),
            ..Default::default()
        };
        let out = translate_finalized(&FakeTranslator, &config, "fa", "سلام دنیا");
        assert_eq!(out, TranslationOutcome::Translated("[en] سلام دنیا".into()));
        // Recognized language != configured source: never guess.
        let out = translate_finalized(&FakeTranslator, &config, "ar", "مرحبا");
        assert_eq!(out, TranslationOutcome::Original("مرحبا".into()));
        // Disabled: byte-identical original.
        let off = TranslationConfig::default();
        let out = translate_finalized(&FakeTranslator, &off, "fa", "سلام");
        assert_eq!(out, TranslationOutcome::Original("سلام".into()));
        // Same-language config is a no-op, not an error.
        let same = TranslationConfig {
            enabled: true,
            source: "fa".into(),
            target: "fa".into(),
            ..Default::default()
        };
        let out = translate_finalized(&FakeTranslator, &same, "fa", "سلام");
        assert_eq!(out, TranslationOutcome::Original("سلام".into()));
    }

    #[test]
    fn pipeline_failure_falls_back_to_original_with_reason() {
        let config = TranslationConfig {
            enabled: true,
            source: "fa".into(),
            target: "en".into(),
            ..Default::default()
        };
        let out = translate_finalized(&FailingTranslator, &config, "fa", "سلام دنیا");
        match out {
            TranslationOutcome::Fallback { original, reason } => {
                assert_eq!(original, "سلام دنیا");
                assert!(reason.contains("not downloaded"), "{reason}");
            }
            other => panic!("expected fallback, got {other:?}"),
        }
    }

    #[test]
    fn byte_pieces_are_recombined() {
        // Observed en->fa output for «ساعت ۹ صبح».
        assert_eq!(
            fix_byte_pieces("فردا ساعت <0xDB><0xB9> صبح"),
            "فردا ساعت ۹ صبح"
        );
        assert_eq!(fix_byte_pieces("plain text"), "plain text");
        // Not a byte piece: left visible, never dropped.
        assert_eq!(fix_byte_pieces("a <0xZZ> b"), "a <0xZZ> b");
        assert_eq!(fix_byte_pieces("a <0x1> b"), "a <0x1> b");
    }

    #[test]
    fn persian_postprocess_joins_present_tense_prefix() {
        assert_eq!(postprocess("فردا می روم.", "fa"), "فردا می‌روم.");
        assert_eq!(postprocess("نمی شود", "fa"), "نمی‌شود");
        assert_eq!(postprocess("Hello , world .", "en"), "Hello, world.");
    }

    #[test]
    fn sentence_splitting_keeps_every_character() {
        let text = "سلام. امروز هوا خوب است؟ قیمت 3.14 دلار است! تمام";
        let parts = split_sentences(text);
        assert_eq!(parts.len(), 4, "{parts:?}");
        assert!(parts[2].contains("3.14"), "{parts:?}");
        let rejoined: String = parts.concat();
        assert_eq!(rejoined, text);
        assert!(split_sentences("").is_empty());
        assert_eq!(split_sentences("یک جمله"), vec!["یک جمله"]);
    }

    #[test]
    fn config_sanitizes_hand_edited_values() {
        let config = TranslationConfig {
            enabled: true,
            source: " FA ".into(),
            target: "".into(),
            beam: 99,
            ..Default::default()
        }
        .sanitized();
        assert_eq!(config.beam, 4);
        assert_eq!(config.engine, TranslationEngine::Auto);
        assert_eq!(config.source, "fa");
        assert_eq!(config.target, "en");
    }

    #[test]
    fn tinytranslate_manifest_covers_all_speech_languages() {
        let manifest = tinytranslate_manifest().unwrap();
        assert_eq!(manifest.source.provider, "github-raw");
        assert_eq!(manifest.source.repo, "dkaraush/tinytranslate");
        assert_eq!(manifest.source.revision, TINYTRANSLATE_PINNED_COMMIT);
        // core + 82 languages x (emb, in, out) = 247 pinned files.
        let files: Vec<_> = manifest.packs.iter().flat_map(|p| &p.files).collect();
        assert_eq!(files.len(), 247);
        assert_eq!(TINYTRANSLATE_LANGUAGES.len(), 82);
        // Every AvaType speech language is translatable any-to-any.
        for lang in crate::languages::LANGUAGES {
            assert!(
                tinytranslate_supports(lang.code),
                "speech language {} missing from TinyTranslate",
                lang.code
            );
        }
        // Download URLs are pinned to the commit on the fixed host.
        let url = manifest.file_url(files[0]).unwrap();
        assert!(
            url.starts_with(&format!(
                "https://raw.githubusercontent.com/dkaraush/tinytranslate/{TINYTRANSLATE_PINNED_COMMIT}/models/"
            )),
            "{url}"
        );
        // Every file pins both hashes and sizes.
        for f in &files {
            assert!(f.bytes > 0 && f.extracted_bytes.unwrap_or(0) > 0, "{f:?}");
            assert_eq!(f.sha256.len(), 64);
            assert_eq!(f.extracted_sha256.as_ref().map(|h| h.len()), Some(64));
        }
        // A direction is exactly five shared files.
        let dir = tt_direction_files(&manifest, "fa", "de").unwrap();
        let names: Vec<_> = dir.iter().map(|f| f.install_as.as_str()).collect();
        assert_eq!(
            names,
            [
                "tt-core.ttpack",
                "tt-fa.ttpack",
                "tt-fa-in.ttpack",
                "tt-de.ttpack",
                "tt-de-out.ttpack"
            ]
        );
        assert!(tt_direction_files(&manifest, "fa", "xx").is_err());
    }

    #[test]
    fn tinytranslate_refcount_keeps_shared_files() {
        let both = vec![
            ("fa".to_string(), "en".to_string()),
            ("en".to_string(), "fa".to_string()),
        ];
        let needed = tinytranslate_needed_files(&both);
        // Deleting fa->en keeps everything en->fa needs; only
        // fa_in (and en_out) become unneeded.
        let remaining = vec![("en".to_string(), "fa".to_string())];
        let kept = tinytranslate_needed_files(&remaining);
        assert_eq!(
            kept,
            [
                "tt-core.ttpack",
                "tt-en-in.ttpack",
                "tt-en.ttpack",
                "tt-fa-out.ttpack",
                "tt-fa.ttpack"
            ]
        );
        let freed: Vec<_> = needed.iter().filter(|f| !kept.contains(f)).collect();
        assert_eq!(freed, ["tt-en-out.ttpack", "tt-fa-in.ttpack"]);
        // No directions left: nothing is needed, core included.
        assert!(tinytranslate_needed_files(&[]).is_empty());
        // A third direction sharing the target keeps its files.
        let remaining = vec![
            ("en".to_string(), "fa".to_string()),
            ("de".to_string(), "fa".to_string()),
        ];
        let kept = tinytranslate_needed_files(&remaining);
        assert!(kept.contains(&"tt-fa.ttpack".to_string()));
        assert!(kept.contains(&"tt-fa-out.ttpack".to_string()));
        assert!(!kept.contains(&"tt-fa-in.ttpack".to_string()));
    }

    #[test]
    fn engine_selection_parses_and_defaults_to_auto() {
        assert_eq!(TranslationEngine::default(), TranslationEngine::Auto);
        assert_eq!(
            TranslationEngine::parse("tinytranslate"),
            Some(TranslationEngine::TinyTranslate)
        );
        assert_eq!(
            TranslationEngine::parse(" Bergamot "),
            Some(TranslationEngine::Bergamot)
        );
        assert_eq!(TranslationEngine::parse("cloud"), None);
        // Pre-0.6.0 settings JSON loads with auto + beam 1.
        let config: TranslationConfig =
            serde_json::from_str(r#"{"enabled":true,"source":"fa","target":"en"}"#).unwrap();
        assert_eq!(config.engine, TranslationEngine::Auto);
        assert_eq!(config.beam, DEFAULT_BEAM);
        let config: TranslationConfig = serde_json::from_str(
            r#"{"enabled":true,"source":"fa","target":"de","engine":"tinytranslate","beam":2}"#,
        )
        .unwrap();
        assert_eq!(config.engine, TranslationEngine::TinyTranslate);
        assert_eq!(config.beam, 2);
    }

    #[test]
    fn local_translator_without_models_errors_with_download_hint() {
        let dir = std::env::temp_dir().join(format!("avatype-tt-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let local = LocalTranslator::new(&dir).unwrap();
        // Any-to-any direction: auto reports the TinyTranslate
        // download size instead of claiming no such direction.
        let err = local.translate("سلام", "fa", "de").unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("TinyTranslate fa -> de"), "{msg}");
        assert!(msg.contains("-byte download"), "{msg}");
        assert_eq!(local.resolved_engine("fa", "de"), None);
        // Explicit Bergamot for an unpinned direction stays an
        // honest unsupported error, never a silent TT switch.
        let bergamot = LocalTranslator::with_config(&dir, TranslationEngine::Bergamot, 1).unwrap();
        assert!(bergamot.translate("سلام", "fa", "de").is_err());
        // Direction status: nothing installed, full download due,
        // shared core counted once in the five-file total.
        let status = local.tinytranslate().direction_status("fa", "en").unwrap();
        assert!(!status.installed);
        assert_eq!(status.download_bytes, status.total_download_bytes);
        assert!(status.total_download_bytes > 40_000_000, "{status:?}");
        assert!(status.total_download_bytes < 50_000_000, "{status:?}");
        // Deleting with nothing downloaded is idempotent.
        assert_eq!(
            local.delete(TranslationEngine::Auto, "fa", "en").unwrap(),
            0
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn verified_file_cache_avoids_rehash_and_clears_on_delete() {
        let dir = std::env::temp_dir().join(format!("avatype-tt-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let tt = TinyTranslateTranslator::new(&dir).unwrap();
        std::fs::create_dir_all(tt.dir()).unwrap();
        // A pack file whose extracted hash matches planted content.
        let content = b"tinytranslate-cache-test";
        std::fs::write(tt.dir().join("tt-fa.ttpack"), content).unwrap();
        let file = crate::manifest::PackFile {
            path: "models/fa.ttpack.gz".into(),
            bytes: 1,
            sha256: "0".repeat(64),
            install_as: "tt-fa.ttpack".into(),
            optional: false,
            extracted_bytes: Some(content.len() as u64),
            extracted_sha256: Some(
                "f2a4841e6a902f7c7cf42d56ff78aabf1107dcd4d53091aa809aa6cce126ac01".into(),
            ), // sha256 of content above
        };
        let mm = tt.manager();
        assert!(tt.file_installed(&mm, &file));
        assert_eq!(tt.verified_files.lock().unwrap().len(), 1);
        // Second check is metadata-only (cache hit).
        assert!(tt.file_installed(&mm, &file));
        // Delete/GC clears the cache so stale entries never vouch
        // for files that were removed or replaced.
        tt.delete_language("fa").unwrap();
        assert!(tt.verified_files.lock().unwrap().is_empty());
        assert!(!tt.file_installed(&mm, &file));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tinytranslate_delete_direction_gc_keeps_shared_files_on_disk() {
        let dir = std::env::temp_dir().join(format!("avatype-tt-gc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let tt = TinyTranslateTranslator::new(&dir).unwrap();
        std::fs::create_dir_all(tt.dir()).unwrap();
        // Plant dummy files for both fa<->en directions and
        // register both as downloaded.
        let both = vec![
            ("fa".to_string(), "en".to_string()),
            ("en".to_string(), "fa".to_string()),
        ];
        for name in tinytranslate_needed_files(&both) {
            std::fs::write(tt.dir().join(&name), b"dummy").unwrap();
        }
        tt.write_directions(&both).unwrap();
        let freed = tt.delete_direction("fa", "en").unwrap();
        assert_eq!(freed, 10); // fa-in + en-out, 5 bytes each
        for kept in [
            "tt-core.ttpack",
            "tt-fa.ttpack",
            "tt-fa-out.ttpack",
            "tt-en.ttpack",
            "tt-en-in.ttpack",
        ] {
            assert!(tt.dir().join(kept).exists(), "{kept} must survive");
        }
        assert!(!tt.dir().join("tt-fa-in.ttpack").exists());
        assert_eq!(
            tt.downloaded_directions(),
            vec![("en".to_string(), "fa".to_string())]
        );
        // Deleting the language removes the rest, core included.
        tt.delete_language("fa").unwrap();
        assert!(!tt.dir().join("tt-core.ttpack").exists());
        assert!(tt.downloaded_directions().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Real TinyTranslate model check, opt-in like the Bergamot
    /// one: AVATYPE_TINYTRANSLATE_TEST_DIR points at a model dir
    /// whose translation/ holds the installed tt-*.ttpack files.
    #[test]
    fn real_tinytranslate_translates_when_provided() {
        let Ok(dir) = std::env::var("AVATYPE_TINYTRANSLATE_TEST_DIR") else {
            return;
        };
        let translator = TinyTranslateTranslator::new(Path::new(&dir)).unwrap();
        let en = translator
            .translate("سلام، امروز هوا خیلی خوب است.", "fa", "en")
            .unwrap();
        assert!(en.to_lowercase().contains("weather"), "{en}");
        // Direct any-to-any, no English pivot.
        let de = translator
            .translate("لطفاً این فایل را برای من بفرست.", "fa", "de")
            .unwrap();
        assert!(!de.is_empty(), "{de}");
    }

    /// Real-model integration check, opt-in because CI must not
    /// download 15 MB models: point AVATYPE_TRANSLATION_TEST_DIR at
    /// a model dir whose translation/ holds the installed packs.
    #[test]
    fn real_model_translates_when_provided() {
        let Ok(dir) = std::env::var("AVATYPE_TRANSLATION_TEST_DIR") else {
            return;
        };
        let translator = BergamotTranslator::new(Path::new(&dir)).unwrap();
        let en = translator
            .translate("سلام، امروز هوا خیلی خوب است.", "fa", "en")
            .unwrap();
        assert!(en.to_lowercase().contains("weather"), "{en}");
        let fa = translator
            .translate("Please send me this file.", "en", "fa")
            .unwrap();
        assert!(fa.contains("فایل"), "{fa}");
    }
}
