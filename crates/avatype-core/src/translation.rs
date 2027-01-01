//! Offline speech translation (0.5.9): speak language A, type
//! language B.
//!
//! Engine: Mozilla's Bergamot/Marian paired models (the Firefox
//! Translations models, MPL-2.0), run on-device by the `fxtranslate`
//! Rust reimplementation of the Firefox Translations inference
//! engine. Models are *paired* and English-axis upstream: a
//! direction exists only as `x -> en` or `en -> x`, never arbitrary
//! any-to-any. AvaType pins, hashes and offers for optional download
//! only the directions listed in `models/translation-manifest.json`
//! (P0: `fa -> en` and `en -> fa`, ~15 MB download each); the full
//! upstream direction list is kept here as data so the UI/docs can
//! show the honest coverage matrix (speech coverage != translation
//! coverage). English-pivot two-leg translation and more pinned
//! pairs are follow-ups, not silently implied.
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

use crate::manifest::{Manifest, Pack};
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

/// User translation preference, stored in core `Settings` (serde
/// defaults keep pre-0.5.9 settings files loading unchanged).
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
}

impl Default for TranslationConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            source: "fa".into(),
            target: "en".into(),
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
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn manager(&self) -> ModelManager {
        ModelManager::new(self.dir.clone(), self.manifest.clone())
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
                let installed = mm.is_installed(pack);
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
            Ok(pack) => self.manager().is_installed(pack),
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
        self.manager().ensure_pack(&pack, cancel, on_progress)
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
        if !mm.is_installed(&pack) {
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
        }
        .sanitized();
        assert_eq!(config.source, "fa");
        assert_eq!(config.target, "en");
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
