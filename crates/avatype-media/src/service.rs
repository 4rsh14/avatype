//! Shared service layer: the single implementation behind the CLI,
//! desktop Media Studio and the MCP server. No shell duplicates
//! transcription, segmentation, translation or job logic.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use avatype_core::model_manager::{FileStatus, ModelManager, ProgressAggregator};
use avatype_core::{audio, languages, words_to_text};

use crate::error::{MediaError, Result};
use crate::jobs::{now_ms, Job, JobKind, JobManager};
use crate::media::{self, MediaInfo, MediaTools};
use crate::subtitles::{
    self, Cue, ExportOptions, Profile, SubtitleDocument, SubtitleFormat, TimedWord,
};
use crate::translation::{
    translate_document, LocalTranslationProvider, MockProvider, OpenAiCompatibleProvider,
    TranslateOptions, TranslationProvider,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transcript {
    pub id: String,
    pub source_name: String,
    pub language: String,
    pub pack_id: String,
    pub text: String,
    pub words: Vec<WordOut>,
    pub duration_ms: u64,
    pub created_at_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WordOut {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub join: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredSubtitles {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript_id: Option<String>,
    pub profile: String,
    pub document: SubtitleDocument,
    pub created_at_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PipelineRequest {
    pub path: String,
    #[serde(default)]
    pub audio_track: Option<u32>,
    /// Language code or "auto".
    #[serde(default = "default_auto")]
    pub language: String,
    #[serde(default)]
    pub pack_id: Option<String>,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default = "default_true")]
    pub create_subtitles: bool,
    #[serde(default)]
    pub target_language: Option<String>,
    /// none | mock | openai_compatible (disabled unless explicitly set)
    #[serde(default = "default_none")]
    pub translation_provider: String,
    #[serde(default)]
    pub translation_endpoint: Option<String>,
    #[serde(default)]
    pub translation_model: Option<String>,
    #[serde(default)]
    pub translation_api_key_env: Option<String>,
    /// Required acknowledgement before text leaves the device.
    #[serde(default)]
    pub confirm_external_translation: bool,
    #[serde(default)]
    pub terminology: HashMap<String, String>,
    /// Parallel transcription workers (segments decoded at once).
    /// None = thermal-friendly default from CPU count (see
    /// pipeline::ThreadBudget). 1..=32.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workers: Option<u32>,
    /// Threads each worker's engine may use for its bigger steps.
    /// None = derived from the same CPU budget. 1..=32, and
    /// workers x engine_threads <= 64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine_threads: Option<u32>,
    /// Skip silence with Silero VAD before decoding (default true).
    /// Disable to transcribe every sample (fixed 55 s segments).
    #[serde(default = "default_true")]
    pub vad_skip_silence: bool,
    /// Outer VAD threshold factor: speech when probability exceeds
    /// factor * pack vad_off (default 0.4). Lower = keep quieter
    /// speech, decode more silence/music.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vad_threshold_factor: Option<f32>,
    /// Silence padding kept on each side of a speech span, ms
    /// (default 1000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vad_pad_ms: Option<u32>,
    /// Speech spans separated by less silence than this merge, ms
    /// (default 1200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vad_merge_gap_ms: Option<u32>,
    /// Longest segment handed to one worker, seconds (default 55).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_segment_s: Option<u32>,
    /// Left-context overlap re-heard after a segment split, ms
    /// (default 2500).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_ms: Option<u32>,
    /// Inner (TinyASR) VAD threshold override. Default: match the
    /// outer threshold, so speech the segmenter kept is not
    /// re-filtered inside the engine (double filtering).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inner_vad_threshold: Option<f32>,
    /// Use the model's own inner VAD thresholds instead of matching
    /// the outer threshold (pre-recall-fix behaviour).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inner_vad_model: bool,
    /// Decode all segment audio instead of pause-compressing long
    /// unvoiced runs, which can delete quiet speech (default true).
    #[serde(default = "default_true")]
    pub keep_pauses: bool,
    /// Second pass over suspicious gaps: loud/uncertain audio the
    /// segmenter did not emit, re-decoded with a lower inner
    /// threshold and gain normalization (default true, cost-capped).
    #[serde(default = "default_true")]
    pub recovery: bool,
    /// RMS-normalize each segment before decoding (default true;
    /// measured to recover quiet-dialogue words on the synthetic
    /// eval set, no insertions on silence/music negatives).
    #[serde(default = "default_true")]
    pub normalize_gain: bool,
}

/// Matches the serde defaults, so `..Default::default()` in Rust
/// constructions means the same as omitting fields in JSON (the
/// derived Default silently meant language="", subtitles off).
impl Default for PipelineRequest {
    fn default() -> Self {
        PipelineRequest {
            path: String::new(),
            audio_track: None,
            language: default_auto(),
            pack_id: None,
            profile: default_profile(),
            create_subtitles: true,
            target_language: None,
            translation_provider: default_none(),
            translation_endpoint: None,
            translation_model: None,
            translation_api_key_env: None,
            confirm_external_translation: false,
            terminology: HashMap::new(),
            workers: None,
            engine_threads: None,
            vad_skip_silence: true,
            vad_threshold_factor: None,
            vad_pad_ms: None,
            vad_merge_gap_ms: None,
            max_segment_s: None,
            context_ms: None,
            inner_vad_threshold: None,
            inner_vad_model: false,
            keep_pauses: true,
            recovery: true,
            normalize_gain: true,
        }
    }
}

impl PipelineRequest {
    pub fn segmenter_config(&self) -> crate::pipeline::SegmenterConfig {
        let d = crate::pipeline::SegmenterConfig::default();
        let ms = |v: Option<u32>, default: usize| v.map(|v| v as usize * 16).unwrap_or(default);
        crate::pipeline::SegmenterConfig {
            threshold_factor: self.vad_threshold_factor.unwrap_or(d.threshold_factor),
            pad_samples: ms(self.vad_pad_ms, d.pad_samples),
            merge_gap_samples: ms(self.vad_merge_gap_ms, d.merge_gap_samples),
            max_segment_samples: self
                .max_segment_s
                .map(|v| v as usize * crate::pipeline::SAMPLE_RATE)
                .unwrap_or(d.max_segment_samples),
            context_samples: ms(self.context_ms, d.context_samples),
            uncertain_prob: d.uncertain_prob,
        }
        .sanitized()
    }
}

fn default_auto() -> String {
    "auto".into()
}
fn default_profile() -> String {
    "general".into()
}
fn default_none() -> String {
    "none".into()
}
fn default_true() -> bool {
    true
}

pub struct ServiceConfig {
    pub data_dir: PathBuf,
    pub model_dir: Option<PathBuf>,
    /// Empty = caller is the local user (CLI/desktop); non-empty
    /// restricts filesystem access (MCP server).
    pub allowed_roots: Vec<PathBuf>,
}

impl ServiceConfig {
    pub fn local_default() -> ServiceConfig {
        let data_dir = std::env::var("AVATYPE_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                avatype_core::model_manager::default_model_dir()
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| PathBuf::from(".avatype"))
            });
        ServiceConfig {
            data_dir,
            model_dir: None,
            allowed_roots: Vec::new(),
        }
    }
}

pub struct AvaTypeService {
    pub config: ServiceConfig,
    pub jobs: Arc<JobManager>,
    /// One shared engine (pack id, engine threads): parallel
    /// workers and concurrent jobs share its read-only weights.
    engine_cache: Mutex<Option<(String, usize, Arc<avatype_core::engine::TinyAsrEngine>)>>,
}

fn new_id(prefix: &str) -> String {
    format!("{prefix}-{:x}-{:x}", now_ms(), std::process::id())
}

impl AvaTypeService {
    pub fn new(config: ServiceConfig) -> Result<Arc<Self>> {
        std::fs::create_dir_all(config.data_dir.join("transcripts"))?;
        std::fs::create_dir_all(config.data_dir.join("subtitles"))?;
        std::fs::create_dir_all(config.data_dir.join("exports"))?;
        std::fs::create_dir_all(config.data_dir.join("tmp"))?;
        let jobs = JobManager::open(config.data_dir.clone())?;
        Ok(Arc::new(Self {
            config,
            jobs,
            engine_cache: Mutex::new(None),
        }))
    }

    pub fn model_manager(&self) -> Result<ModelManager> {
        match &self.config.model_dir {
            Some(dir) => Ok(ModelManager::new(
                dir.clone(),
                avatype_core::manifest::Manifest::embedded()?,
            )),
            None => Ok(ModelManager::with_default_dir()?),
        }
    }

    // ---- catalog / models -------------------------------------------------

    pub fn list_languages(&self) -> Result<serde_json::Value> {
        let mm = self.model_manager()?;
        let langs: Vec<serde_json::Value> = languages::LANGUAGES
            .iter()
            .map(|l| {
                serde_json::json!({
                    "code": l.code,
                    "english_name": l.english_name,
                    "native_name": l.native_name,
                    "rtl": l.rtl,
                    "packs": languages::packs_for_language(&mm.manifest, l.code)
                        .iter().map(|p| p.id.clone()).collect::<Vec<_>>(),
                })
            })
            .collect();
        Ok(serde_json::json!({"count": langs.len(), "languages": langs}))
    }

    pub fn list_models(&self) -> Result<serde_json::Value> {
        let mm = self.model_manager()?;
        let packs: Vec<serde_json::Value> = mm
            .manifest
            .packs
            .iter()
            .map(|p| {
                serde_json::json!({
                    "id": p.id,
                    "languages": p.languages,
                    "default": p.default,
                    "installed": mm.is_installed(p),
                    "download_bytes": p.download_bytes(false),
                    "license": "Apache-2.0",
                })
            })
            .collect();
        Ok(serde_json::json!({
            "count": packs.len(),
            "source": {
                "provider": mm.manifest.source.provider,
                "repo": mm.manifest.source.repo,
                "revision": mm.manifest.source.revision,
            },
            "packs": packs,
        }))
    }

    pub fn model_status(&self, pack_id: &str) -> Result<serde_json::Value> {
        let mm = self.model_manager()?;
        let pack = mm
            .manifest
            .pack(pack_id)
            .ok_or_else(|| MediaError::NotFound(format!("unknown model pack {pack_id}")))?;
        let files: Vec<serde_json::Value> = pack
            .files
            .iter()
            .zip(mm.verify_pack(pack))
            .map(|(f, (_, status))| {
                serde_json::json!({
                    "file": f.install_as,
                    "optional": f.optional,
                    "status": match &status {
                        FileStatus::Installed => "installed".to_string(),
                        FileStatus::Missing => "missing".to_string(),
                        FileStatus::Corrupt(w) => format!("corrupt: {w}"),
                        FileStatus::Unverified(w) => format!("unverified: {w}"),
                    },
                })
            })
            .collect();
        Ok(serde_json::json!({
            "id": pack.id,
            "languages": pack.languages,
            "installed": mm.is_installed(pack),
            "files": files,
        }))
    }

    pub fn submit_download_model(self: &Arc<Self>, pack_id: &str) -> Result<Job> {
        let mm = self.model_manager()?;
        if mm.manifest.pack(pack_id).is_none() {
            return Err(MediaError::NotFound(format!(
                "unknown model pack {pack_id}; downloads only come from the pinned manifest"
            )));
        }
        let service = self.clone();
        let pack_id = pack_id.to_string();
        let request = serde_json::json!({"pack_id": pack_id});
        self.jobs
            .submit(JobKind::ModelInstall, request, move |ctx| {
                let mm = service.model_manager()?;
                let pack = mm
                    .manifest
                    .pack(&pack_id)
                    .cloned()
                    .ok_or_else(|| MediaError::NotFound(format!("unknown pack {pack_id}")))?;
                ctx.report("downloading_model", Some(0.0));
                let mut aggregator = ProgressAggregator::new(&pack, false);
                let cancel = ctx.cancel_flag();
                mm.ensure_pack(&pack, &cancel, &mut |p| {
                    let _ = aggregator.observe(&p);
                    ctx.report("downloading_model", Some(aggregator.percent() / 100.0));
                })?;
                ctx.report("verifying_model", None);
                if !mm.is_installed(&pack) {
                    return Err(MediaError::ProcessFailed(format!(
                        "pack {pack_id} downloaded but failed integrity verification"
                    )));
                }
                Ok(serde_json::json!({"pack_id": pack_id, "installed": true}))
            })
    }

    /// Remove a pack's files. Files shared with another installed pack
    /// (VAD/LID/paragraph assets) are kept and reported.
    pub fn remove_model(&self, pack_id: &str) -> Result<serde_json::Value> {
        let mm = self.model_manager()?;
        let pack = mm
            .manifest
            .pack(pack_id)
            .cloned()
            .ok_or_else(|| MediaError::NotFound(format!("unknown model pack {pack_id}")))?;
        // Drop cached engine if it uses this pack.
        {
            let mut cache = self.engine_cache.lock().unwrap_or_else(|e| e.into_inner());
            if matches!(&*cache, Some((id, _, _)) if id == pack_id) {
                *cache = None;
            }
        }
        let mut removed = Vec::new();
        let mut kept_shared = Vec::new();
        for file in &pack.files {
            let shared = mm.manifest.packs.iter().any(|other| {
                other.id != pack.id
                    && other.files.iter().any(|f| f.install_as == file.install_as)
                    && mm.is_installed(other)
            });
            if shared {
                kept_shared.push(file.install_as.clone());
                continue;
            }
            let path = mm.installed_path(file);
            if path.is_file() {
                std::fs::remove_file(&path)?;
                removed.push(file.install_as.clone());
            }
            let sidecar = mm.dir.join(format!("{}.avatype.json", file.install_as));
            let _ = std::fs::remove_file(sidecar);
        }
        Ok(serde_json::json!({
            "pack_id": pack_id,
            "removed_files": removed,
            "kept_shared_files": kept_shared,
            "installed": mm.is_installed(&pack),
        }))
    }

    // ---- media ------------------------------------------------------------

    pub fn inspect_media(&self, path: &str) -> Result<MediaInfo> {
        let canonical = media::validate_input_path(Path::new(path), &self.config.allowed_roots)?;
        let ext = media::extension_of(&canonical);
        if !media::is_supported_extension(&ext) {
            return Err(MediaError::UnsupportedFormat(format!(
                "unsupported media extension .{ext}; supported: {}",
                media::AUDIO_EXTENSIONS
                    .iter()
                    .chain(media::VIDEO_EXTENSIONS)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        let tools = MediaTools::discover()?;
        media::inspect(&tools, &canonical, &AtomicBool::new(false))
    }

    pub fn capabilities(&self) -> serde_json::Value {
        let ffmpeg = MediaTools::preflight();
        serde_json::json!({
            "name": "AvaType",
            "version": env!("CARGO_PKG_VERSION"),
            "offline_asr": true,
            "core_voice_typing_requires_ffmpeg": false,
            "languages": languages::LANGUAGES.len(),
            "model_packs": 38,
            "ffmpeg": serde_json::to_value(&ffmpeg).unwrap_or_default(),
            "supported_media_extensions": ffmpeg.supported_extensions,
            "subtitle_formats": ["srt", "vtt", "txt", "json"],
            "subtitle_profiles": ["general", "movie", "education", "short_form"],
            "translation": {
                "enabled_by_default": false,
                "providers": ["none", "mock", "openai_compatible"],
                "note": "external translation only with explicit user configuration and confirmation",
            },
            "media_pipeline": {
                "streaming_decode": true,
                "vad_silence_skipping": true,
                "default_workers": crate::pipeline::ThreadBudget::current_default().workers,
                "default_engine_threads": crate::pipeline::ThreadBudget::current_default().engine_threads,
                "options": ["workers", "engine_threads", "vad_skip_silence"],
            },
            "mcp": {"transport": "stdio", "daemon": false, "listener": false},
            "mobile_media_studio": false,
        })
    }

    // ---- transcription pipeline ------------------------------------------

    pub fn submit_pipeline(self: &Arc<Self>, request: PipelineRequest) -> Result<Job> {
        // Validate synchronously so callers get immediate typed errors.
        let canonical =
            media::validate_input_path(Path::new(&request.path), &self.config.allowed_roots)?;
        let ext = media::extension_of(&canonical);
        if !media::is_supported_extension(&ext) {
            return Err(MediaError::UnsupportedFormat(format!(
                "unsupported media extension .{ext}"
            )));
        }
        Profile::parse(&request.profile)?;
        crate::pipeline::ThreadBudget::resolve(
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
            request.workers,
            request.engine_threads,
        )?;
        self.translation_provider(&request)?; // validates provider config early
        let kind = if request.create_subtitles {
            JobKind::Pipeline
        } else {
            JobKind::Transcribe
        };
        let service = self.clone();
        let request_json = serde_json::to_value(&request)?;
        self.jobs.submit(kind, request_json, move |ctx| {
            service.run_pipeline(&request, ctx)
        })
    }

    fn translation_provider(
        &self,
        request: &PipelineRequest,
    ) -> Result<Option<Box<dyn TranslationProvider>>> {
        match request.translation_provider.as_str() {
            "none" | "" => {
                if request.target_language.is_some() {
                    return Err(MediaError::InvalidArgument(
                        "target_language set but translation_provider is none (translation is disabled by default)".into(),
                    ));
                }
                Ok(None)
            }
            "mock" => Ok(Some(Box::new(MockProvider))),
            // Local offline engines (0.6.0): TinyTranslate primary
            // any-to-any, Bergamot fa<->en light/fast fallback,
            // "local" = auto. Models are downloaded only with
            // explicit user consent; no text leaves the device.
            "local" | "tinytranslate" | "bergamot" => {
                use avatype_core::translation::TranslationEngine;
                let engine = match request.translation_provider.as_str() {
                    "tinytranslate" => TranslationEngine::TinyTranslate,
                    "bergamot" => TranslationEngine::Bergamot,
                    _ => TranslationEngine::Auto,
                };
                let model_dir = self
                    .config
                    .model_dir
                    .clone()
                    .unwrap_or_else(avatype_core::model_manager::default_model_dir);
                Ok(Some(Box::new(LocalTranslationProvider::new(
                    &model_dir, engine,
                )?)))
            }
            "openai_compatible" => {
                let endpoint = request.translation_endpoint.as_deref().ok_or_else(|| {
                    MediaError::InvalidArgument(
                        "openai_compatible provider needs translation_endpoint (explicit user configuration)".into(),
                    )
                })?;
                let model = request.translation_model.as_deref().ok_or_else(|| {
                    MediaError::InvalidArgument(
                        "openai_compatible provider needs translation_model".into(),
                    )
                })?;
                let provider = OpenAiCompatibleProvider::new(
                    endpoint,
                    model,
                    request.translation_api_key_env.clone(),
                )?;
                if provider.is_external() && !request.confirm_external_translation {
                    return Err(MediaError::InvalidArgument(
                        "external translation sends subtitle text off-device; set confirm_external_translation=true only with the user's explicit authorization".into(),
                    ));
                }
                Ok(Some(Box::new(provider)))
            }
            other => Err(MediaError::InvalidArgument(format!(
                "unknown translation provider {other:?} (none|local|tinytranslate|bergamot|mock|openai_compatible)"
            ))),
        }
    }

    fn run_pipeline(
        &self,
        request: &PipelineRequest,
        ctx: &crate::jobs::JobContext,
    ) -> Result<serde_json::Value> {
        let canonical =
            media::validate_input_path(Path::new(&request.path), &self.config.allowed_roots)?;
        let ext = media::extension_of(&canonical);
        let budget = crate::pipeline::ThreadBudget::resolve(
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
            request.workers,
            request.engine_threads,
        )?;

        // Inspect first so media errors surface before model errors.
        ctx.report("inspecting", None);
        let tools = MediaTools::discover();
        let mut duration_ms = 0u64;
        let source = if ext == "wav" && tools.is_err() {
            DecodeSource::Wav
        } else {
            let tools = tools?;
            let info = media::inspect(&tools, &canonical, &ctx.cancel_flag())?;
            duration_ms = info.duration_ms.unwrap_or(0);
            if info.audio_tracks().is_empty() {
                return Err(MediaError::UnsupportedFormat(
                    "media file has no audio track to transcribe".into(),
                ));
            }
            let track = match request.audio_track {
                Some(idx) => {
                    if !info.audio_tracks().iter().any(|t| t.index == idx) {
                        return Err(MediaError::InvalidArgument(format!(
                            "audio track {idx} not found; available: {:?}",
                            info.audio_tracks()
                                .iter()
                                .map(|t| t.index)
                                .collect::<Vec<_>>()
                        )));
                    }
                    Some(idx)
                }
                None => info.default_audio_track(),
            };
            DecodeSource::Ffmpeg { tools, track }
        };

        ctx.report("loading_model", None);
        let mm = self.model_manager()?;
        let pack = self.resolve_pack(&mm, request)?;
        if !mm.is_installed(&pack) {
            return Err(MediaError::NotFound(format!(
                "model pack {} is not installed; download it first (download_model)",
                pack.id
            )));
        }
        let engine = self.cached_engine(&mm, &pack, budget.engine_threads)?;

        // Producer/consumer: a decoder thread streams 16 kHz audio
        // through VAD segmentation into a bounded channel; workers
        // transcribe segments concurrently on the shared engine.
        // Nothing holds the whole recording (see pipeline.rs).
        ctx.report("transcribing", Some(0.0));
        let cancel = ctx.cancel_flag();
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = crate::pipeline::segment_channel(budget.workers);
        let producer_error: Arc<Mutex<Option<MediaError>>> = Arc::new(Mutex::new(None));
        let stats: Arc<Mutex<crate::pipeline::SegmentStats>> =
            Arc::new(Mutex::new(Default::default()));
        let gaps: Arc<Mutex<Vec<(u64, u64)>>> = Arc::new(Mutex::new(Vec::new()));
        let seg_cfg = request.segmenter_config();
        // Inner VAD policy: by default match the outer threshold so
        // kept quiet speech is not re-filtered inside TinyASR.
        let (_, vad_off) = engine.vad_thresholds();
        let outer_threshold = vad_off.clamp(0.0, 1.0) * seg_cfg.threshold_factor;
        let inner_threshold: Option<(f32, f32)> = if request.inner_vad_model {
            None
        } else {
            let t = request
                .inner_vad_threshold
                .unwrap_or(outer_threshold)
                .clamp(0.0, 1.0);
            Some((t, t))
        };
        let empty_retries = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let wav_duration_ms: Arc<Mutex<Option<u64>>> = Arc::new(Mutex::new(None));

        let outcome = std::thread::scope(|scope| {
            let producer = {
                let engine = engine.clone();
                let cancel = cancel.clone();
                let stop = stop.clone();
                let producer_error = producer_error.clone();
                let stats = stats.clone();
                let gaps = gaps.clone();
                let wav_duration_ms = wav_duration_ms.clone();
                let canonical = canonical.clone();
                let vad_enabled = request.vad_skip_silence;
                let timeout = Duration::from_secs(600 + duration_ms / 1000);
                let source = &source;
                scope.spawn(move || {
                    let result = produce_segments(
                        source,
                        &canonical,
                        &engine,
                        vad_enabled,
                        seg_cfg,
                        timeout,
                        &cancel,
                        &stop,
                        &tx,
                        &wav_duration_ms,
                    );
                    match result {
                        Ok((segment_stats, found_gaps)) => {
                            *stats.lock().unwrap_or_else(|e| e.into_inner()) = segment_stats;
                            *gaps.lock().unwrap_or_else(|e| e.into_inner()) = found_gaps;
                        }
                        Err(error) => {
                            stop.store(true, Ordering::Relaxed);
                            let mut slot = producer_error.lock().unwrap_or_else(|e| e.into_inner());
                            if slot.is_none() {
                                *slot = Some(error);
                            }
                        }
                    }
                })
            };

            // Early segments double as the language-detection
            // sample (speech, not leading silence — better than
            // the old first-55 s guess when a file opens quietly).
            // A brief opening utterance can be its own segment, so
            // accumulate up to ~10 s of speech (max 8 segments),
            // retrying detection as the sample grows, instead of
            // failing the job on one short segment.
            let explicit = (request.language != "auto").then_some(request.language.as_str());
            let need_lid = explicit.is_none() && pack.languages.len() > 1;
            let mut initial = Vec::new();
            let mut detected = None;
            if let Ok(first) = rx.recv() {
                initial.push(first);
            }
            if need_lid {
                loop {
                    let sample: Vec<f32> = initial
                        .iter()
                        .flat_map(|segment| {
                            segment.audio[segment.context_samples.min(segment.audio.len())..]
                                .iter()
                                .copied()
                        })
                        .collect();
                    detected = engine.detect_language(&sample);
                    let confident = detected.as_ref().is_some_and(|(lang, prob)| {
                        *prob >= languages::DEFAULT_MIN_LID_CONFIDENCE
                            && pack.languages.iter().any(|l| l == lang)
                    });
                    if confident || sample.len() >= 10 * 16_000 || initial.len() >= 8 {
                        break;
                    }
                    match rx.recv() {
                        Ok(segment) => initial.push(segment),
                        Err(_) => break,
                    }
                }
            }
            let language = match languages::resolve_language_confident(
                &pack.languages,
                explicit,
                detected.as_ref().map(|(l, p)| (l.as_str(), *p)),
                languages::DEFAULT_MIN_LID_CONFIDENCE,
            ) {
                Ok(language) => language,
                Err(error) => {
                    // Unblock the producer, then surface the error.
                    stop.store(true, Ordering::Relaxed);
                    while rx.recv().is_ok() {}
                    let _ = producer.join();
                    return Err(error.into());
                }
            };

            let expected_samples = duration_ms * 16;
            let furthest_end = std::sync::atomic::AtomicU64::new(0);
            let words = crate::pipeline::run_parallel(
                initial,
                rx,
                budget.workers,
                &cancel,
                &stop,
                &|segment| {
                    if expected_samples > 0 {
                        let end = furthest_end
                            .fetch_max(segment.end_sample(), Ordering::Relaxed)
                            .max(segment.end_sample());
                        ctx.report(
                            "transcribing",
                            Some((end as f64 / expected_samples as f64).min(1.0)),
                        );
                    }
                },
                |segment| {
                    let decode = avatype_core::session_config::DecodeConfig::default();
                    let audio = if request.normalize_gain {
                        crate::pipeline::normalize_gain(&segment.audio, 0.08)
                    } else {
                        segment.audio.clone()
                    };
                    let words = engine
                        .transcribe_with(
                            &audio,
                            &language,
                            &decode,
                            inner_threshold,
                            request.keep_pauses,
                        )
                        .map_err(avatype_core::Error::Transcription)
                        .map_err(MediaError::from)?;
                    // Empty output for audible audio is suspicious:
                    // retry once with gain normalization and a much
                    // lower inner threshold before accepting silence.
                    if words.is_empty() && avatype_core::audio::rms_level(&segment.audio) > 0.005 {
                        empty_retries.fetch_add(1, Ordering::Relaxed);
                        let boosted = crate::pipeline::normalize_gain(&segment.audio, 0.1);
                        let low = inner_threshold.map(|(on, _)| {
                            let t = on.min(0.08);
                            (t, t)
                        });
                        return engine
                            .transcribe_with(&boosted, &language, &decode, low, true)
                            .map_err(avatype_core::Error::Transcription)
                            .map_err(MediaError::from);
                    }
                    Ok(words)
                },
            );
            let _ = producer.join();
            words.map(|words| (language, words))
        });
        let (language, mut words) = outcome?;
        if let Some(error) = producer_error
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            // A decode failure after some segments transcribed is
            // still a failure: never present a truncated transcript
            // as complete. (Worker/cancel errors already returned.)
            if error.kind() != "cancelled" || cancel.load(Ordering::Relaxed) {
                return Err(error);
            }
        }
        let segment_stats = *stats.lock().unwrap_or_else(|e| e.into_inner());
        if segment_stats.total_samples == 0 {
            return Err(MediaError::InvalidArgument(
                "extracted audio is empty".into(),
            ));
        }
        if duration_ms == 0 {
            duration_ms = wav_duration_ms
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .unwrap_or(segment_stats.total_samples / 16);
        }
        // Recovery pass: re-decode suspicious gaps (loud/uncertain
        // audio the segmenter never emitted — partial misses) with
        // gain normalization and a low inner threshold, then merge.
        // Cost-capped at min(25% of the file, 10 minutes) of audio,
        // longest gaps first.
        let mut recovery_words = 0usize;
        let mut recovery_gap_s = 0.0f64;
        let found_gaps = gaps.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if request.recovery
            && request.vad_skip_silence
            && !found_gaps.is_empty()
            && !cancel.load(Ordering::Relaxed)
        {
            let cap = (segment_stats.total_samples / 4).min(600 * 16_000);
            let mut by_len = found_gaps.clone();
            by_len.sort_by_key(|&(a, b)| std::cmp::Reverse(b - a));
            let mut chosen: Vec<(u64, u64)> = Vec::new();
            let mut total = 0u64;
            for gap in by_len {
                if total + (gap.1 - gap.0) <= cap {
                    total += gap.1 - gap.0;
                    chosen.push(gap);
                }
            }
            chosen.sort();
            if !chosen.is_empty() {
                ctx.report("recovery", None);
                let timeout = Duration::from_secs(600 + duration_ms / 1000);
                if let Some(segments) = optional_recovery(extract_ranges(
                    &source,
                    &canonical,
                    &chosen,
                    seg_cfg.max_segment_samples,
                    timeout,
                    &cancel,
                ))? {
                    recovery_gap_s = total as f64 / 16_000.0;
                    let (tx2, rx2) = crate::pipeline::segment_channel(budget.workers);
                    drop(tx2);
                    let decode = avatype_core::session_config::DecodeConfig::default();
                    let low = inner_threshold.map(|(on, _)| {
                        let t = on.min(0.08);
                        (t, t)
                    });
                    let recovered = crate::pipeline::run_parallel(
                        segments,
                        rx2,
                        budget.workers,
                        &cancel,
                        &stop,
                        &|_| {},
                        |segment| {
                            let boosted = crate::pipeline::normalize_gain(&segment.audio, 0.1);
                            let words = engine
                                .transcribe_with(&boosted, &language, &decode, low, true)
                                .map_err(avatype_core::Error::Transcription)
                                .map_err(MediaError::from)?;
                            Ok(crate::pipeline::filter_recovery_words(
                                words,
                                0.0,
                                segment.audio.len() as f32 / 16_000.0,
                            ))
                        },
                    );
                    if let Some(recovered) = optional_recovery(recovered)? {
                        for word in recovered {
                            // Drop duplicates of words already found.
                            let norm = word
                                .text
                                .trim_matches(|c: char| !c.is_alphanumeric())
                                .to_lowercase();
                            let dup = words.iter().any(|w| {
                                (w.start - word.start).abs() < 0.6
                                    && w.text
                                        .trim_matches(|c: char| !c.is_alphanumeric())
                                        .to_lowercase()
                                        == norm
                            });
                            if !dup && !norm.is_empty() {
                                recovery_words += 1;
                                words.push(word);
                            }
                        }
                        words.sort_by(|a, b| {
                            a.start
                                .partial_cmp(&b.start)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        });
                    }
                }
            }
        }
        ctx.report("transcribing", Some(1.0));

        let transcript = Transcript {
            id: new_id("transcript"),
            source_name: canonical
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            language: language.clone(),
            pack_id: pack.id.clone(),
            text: words_to_text(&words),
            words: words
                .iter()
                .map(|w| WordOut {
                    text: w.text.clone(),
                    start_ms: (w.start.max(0.0) * 1000.0).round() as u64,
                    end_ms: (w.end.max(0.0) * 1000.0).round() as u64,
                    join: w.join,
                })
                .collect(),
            duration_ms,
            created_at_ms: now_ms(),
        };
        self.save_json(
            &self
                .config
                .data_dir
                .join("transcripts")
                .join(format!("{}.json", transcript.id)),
            &transcript,
        )?;

        let mut result = serde_json::json!({
            "transcript_id": transcript.id,
            "language": language,
            "pack_id": pack.id,
            "duration_ms": duration_ms,
            "word_count": transcript.words.len(),
            "text_preview": transcript.text.chars().take(280).collect::<String>(),
            "pipeline": {
                "workers": budget.workers,
                "engine_threads": budget.engine_threads,
                "vad_skip_silence": request.vad_skip_silence,
                "vad_fallback": segment_stats.vad_fallback,
                "segments": segment_stats.segments,
                "decoded_ratio": segment_stats.decoded_ratio(),
                "speech_ratio": if segment_stats.total_samples > 0 {
                    segment_stats.speech_samples as f64 / segment_stats.total_samples as f64
                } else { 0.0 },
                "outer_vad_threshold": outer_threshold,
                "inner_vad_threshold": inner_threshold.map(|(on, _)| on),
                "keep_pauses": request.keep_pauses,
                "normalize_gain": request.normalize_gain,
                "empty_segment_retries": empty_retries.load(Ordering::Relaxed),
                "suspicious_gaps": found_gaps.len(),
                "recovery_gap_s": recovery_gap_s,
                "recovery_words": recovery_words,
                "words_per_speech_s": if segment_stats.speech_samples > 0 {
                    transcript.words.len() as f64
                        / (segment_stats.speech_samples as f64 / 16_000.0)
                } else { 0.0 },
            },
        });

        if request.create_subtitles {
            ctx.report("segmenting_subtitles", None);
            let stored = self.create_subtitles(&transcript, &request.profile)?;
            result["subtitle_id"] = serde_json::json!(stored.id);
            result["cue_count"] = serde_json::json!(stored.document.cues.len());

            if let (Some(target), Some(provider)) = (
                &request.target_language,
                self.translation_provider(request)?,
            ) {
                ctx.report("translating_subtitles", Some(0.0));
                let translated = self.translate_stored(
                    &stored,
                    provider.as_ref(),
                    target,
                    &request.terminology,
                    ctx,
                )?;
                result["translated_subtitle_id"] = serde_json::json!(translated.id);
                result["target_language"] = serde_json::json!(target);
            }
        }
        Ok(result)
    }

    /// The shared engine for a pack + thread count, loading it if
    /// needed. Workers share this one instance (read-only weights);
    /// a different thread count loads a fresh engine rather than
    /// mutating one other jobs may be using.
    fn cached_engine(
        &self,
        mm: &ModelManager,
        pack: &avatype_core::manifest::Pack,
        engine_threads: usize,
    ) -> Result<Arc<avatype_core::engine::TinyAsrEngine>> {
        let mut cache = self.engine_cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((id, threads, engine)) = &*cache {
            if id == &pack.id && *threads == engine_threads {
                return Ok(engine.clone());
            }
        }
        let engine = Arc::new(avatype_core::engine::TinyAsrEngine::load(
            mm,
            pack,
            engine_threads,
        )?);
        *cache = Some((pack.id.clone(), engine_threads, engine.clone()));
        Ok(engine)
    }

    fn resolve_pack(
        &self,
        mm: &ModelManager,
        request: &PipelineRequest,
    ) -> Result<avatype_core::manifest::Pack> {
        if let Some(id) = &request.pack_id {
            return mm
                .manifest
                .pack(id)
                .cloned()
                .ok_or_else(|| MediaError::NotFound(format!("unknown model pack {id}")));
        }
        if request.language != "auto" {
            if let Some(pack) = languages::packs_for_language(&mm.manifest, &request.language)
                .into_iter()
                .find(|p| mm.is_installed(p))
            {
                return Ok(pack.clone());
            }
        }
        mm.manifest
            .default_pack()
            .cloned()
            .ok_or_else(|| MediaError::NotFound("no default model pack".into()))
    }

    // ---- transcripts / subtitles store ------------------------------------

    fn save_json<T: Serialize>(&self, path: &Path, value: &T) -> Result<()> {
        let raw = serde_json::to_string_pretty(value)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, raw)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    fn load_json<T: for<'de> Deserialize<'de>>(&self, path: &Path, what: &str) -> Result<T> {
        let raw = std::fs::read_to_string(path)
            .map_err(|_| MediaError::NotFound(format!("unknown {what}")))?;
        Ok(serde_json::from_str(&raw)?)
    }

    fn safe_id(id: &str) -> Result<&str> {
        if id.is_empty()
            || id.len() > 128
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(MediaError::InvalidArgument(format!("invalid id {id:?}")));
        }
        Ok(id)
    }

    pub fn get_transcript(&self, id: &str) -> Result<Transcript> {
        let id = Self::safe_id(id)?;
        self.load_json(
            &self
                .config
                .data_dir
                .join("transcripts")
                .join(format!("{id}.json")),
            "transcript id",
        )
    }

    pub fn get_subtitles(&self, id: &str) -> Result<StoredSubtitles> {
        let id = Self::safe_id(id)?;
        self.load_json(
            &self
                .config
                .data_dir
                .join("subtitles")
                .join(format!("{id}.json")),
            "subtitle id",
        )
    }

    pub fn create_subtitles(
        &self,
        transcript: &Transcript,
        profile_name: &str,
    ) -> Result<StoredSubtitles> {
        let profile = Profile::parse(profile_name)?;
        let words: Vec<TimedWord> = transcript
            .words
            .iter()
            .map(|w| {
                // Clamp to media duration: recognizer times can
                // spill past the end (context/tail effects).
                let start_ms = if transcript.duration_ms > 0 {
                    w.start_ms.min(transcript.duration_ms.saturating_sub(1))
                } else {
                    w.start_ms
                };
                let end_ms = w.end_ms.max(start_ms + 1);
                let end_ms = if transcript.duration_ms > 0 {
                    end_ms.min(transcript.duration_ms).max(start_ms + 1)
                } else {
                    end_ms
                };
                TimedWord {
                    text: w.text.clone(),
                    start_ms,
                    end_ms,
                    join: w.join,
                }
            })
            .collect();
        let cues = subtitles::segment(&words, &profile.config());
        let stored = StoredSubtitles {
            id: new_id("subtitles"),
            transcript_id: Some(transcript.id.clone()),
            profile: profile.name().to_string(),
            document: SubtitleDocument {
                language: transcript.language.clone(),
                translated_language: None,
                cues,
            },
            created_at_ms: now_ms(),
        };
        stored.document.validate()?;
        self.save_subtitles(&stored)?;
        Ok(stored)
    }

    fn save_subtitles(&self, stored: &StoredSubtitles) -> Result<()> {
        self.save_json(
            &self
                .config
                .data_dir
                .join("subtitles")
                .join(format!("{}.json", stored.id)),
            stored,
        )
    }

    #[allow(clippy::too_many_arguments)] // service API mirrors MCP/desktop args
    pub fn edit_cue(
        &self,
        subtitle_id: &str,
        cue_id: u64,
        start_ms: Option<u64>,
        end_ms: Option<u64>,
        original: Option<String>,
        translated: Option<String>,
        speaker: Option<String>,
    ) -> Result<StoredSubtitles> {
        let mut stored = self.get_subtitles(subtitle_id)?;
        let cue: &mut Cue = stored
            .document
            .cues
            .iter_mut()
            .find(|c| c.id == cue_id)
            .ok_or_else(|| MediaError::NotFound(format!("unknown cue id {cue_id}")))?;
        if let Some(v) = start_ms {
            cue.start_ms = v;
        }
        if let Some(v) = end_ms {
            cue.end_ms = v;
        }
        if let Some(v) = original {
            cue.original = v;
        }
        if let Some(v) = translated {
            cue.translated = Some(v);
        }
        if let Some(v) = speaker {
            cue.speaker = Some(v);
        }
        stored.document.validate()?;
        self.save_subtitles(&stored)?;
        Ok(stored)
    }

    fn translate_stored(
        &self,
        stored: &StoredSubtitles,
        provider: &dyn TranslationProvider,
        target_language: &str,
        terminology: &HashMap<String, String>,
        ctx: &crate::jobs::JobContext,
    ) -> Result<StoredSubtitles> {
        let opts = TranslateOptions {
            terminology: terminology.clone(),
            ..Default::default()
        };
        let cancel = ctx.cancel_flag();
        let document = translate_document(
            provider,
            &stored.document,
            target_language,
            &opts,
            &cancel,
            &mut |done, total| {
                ctx.report(
                    "translating_subtitles",
                    Some(done as f64 / total.max(1) as f64),
                );
            },
        )?;
        let out = StoredSubtitles {
            id: new_id("subtitles"),
            transcript_id: stored.transcript_id.clone(),
            profile: stored.profile.clone(),
            document,
            created_at_ms: now_ms(),
        };
        self.save_subtitles(&out)?;
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)] // service API mirrors MCP/desktop args
    pub fn submit_translate(
        self: &Arc<Self>,
        subtitle_id: &str,
        target_language: &str,
        provider_name: &str,
        endpoint: Option<String>,
        model: Option<String>,
        api_key_env: Option<String>,
        confirm_external: bool,
        terminology: HashMap<String, String>,
    ) -> Result<Job> {
        let _ = self.get_subtitles(subtitle_id)?;
        let request = PipelineRequest {
            target_language: Some(target_language.to_string()),
            translation_provider: provider_name.to_string(),
            translation_endpoint: endpoint,
            translation_model: model,
            translation_api_key_env: api_key_env,
            confirm_external_translation: confirm_external,
            terminology: terminology.clone(),
            ..Default::default()
        };
        self.translation_provider(&request)?;
        let service = self.clone();
        let subtitle_id = subtitle_id.to_string();
        let target_language = target_language.to_string();
        let request_json = serde_json::json!({
            "subtitle_id": subtitle_id,
            "target_language": target_language,
            "translation_provider": provider_name,
            "translation_endpoint": request.translation_endpoint,
            "translation_model": request.translation_model,
            "translation_api_key_env": request.translation_api_key_env,
            "confirm_external_translation": confirm_external,
            "terminology": terminology,
        });
        self.jobs
            .submit(JobKind::Translate, request_json, move |ctx| {
                let stored = service.get_subtitles(&subtitle_id)?;
                let provider = service
                    .translation_provider(&request)?
                    .ok_or_else(|| MediaError::InvalidArgument("no translation provider".into()))?;
                let out = service.translate_stored(
                    &stored,
                    provider.as_ref(),
                    &target_language,
                    &request.terminology,
                    ctx,
                )?;
                Ok(serde_json::json!({
                    "subtitle_id": out.id,
                    "source_subtitle_id": subtitle_id,
                    "target_language": target_language,
                    "cue_count": out.document.cues.len(),
                }))
            })
    }

    // ---- export / mux / extract ------------------------------------------

    pub fn export_document(
        &self,
        document: &SubtitleDocument,
        profile_name: &str,
        format: SubtitleFormat,
        output_path: Option<&str>,
        bilingual: bool,
        overwrite: bool,
    ) -> Result<PathBuf> {
        let profile = Profile::parse(profile_name).unwrap_or(Profile::General);
        let cfg = profile.config();
        let content = subtitles::export(
            document,
            format,
            &ExportOptions {
                bilingual,
                prefer_translated: document.translated_language.is_some() && !bilingual,
                wrap_chars: cfg.max_chars_per_line,
                wrap_lines: cfg.max_lines,
            },
        )?;
        let out = match output_path {
            Some(p) => {
                media::validate_output_path(Path::new(p), &self.config.allowed_roots, overwrite)?
            }
            None => self.config.data_dir.join("exports").join(format!(
                "{}-export.{}",
                new_id("subtitles"),
                format.extension()
            )),
        };
        std::fs::write(&out, content)?;
        Ok(out)
    }

    pub fn export_subtitles(
        &self,
        stored: &StoredSubtitles,
        format: SubtitleFormat,
        output_path: Option<&str>,
        bilingual: bool,
        overwrite: bool,
    ) -> Result<PathBuf> {
        let profile = Profile::parse(&stored.profile).unwrap_or(Profile::General);
        let cfg = profile.config();
        let content = subtitles::export(
            &stored.document,
            format,
            &ExportOptions {
                bilingual,
                prefer_translated: stored.document.translated_language.is_some() && !bilingual,
                wrap_chars: cfg.max_chars_per_line,
                wrap_lines: cfg.max_lines,
            },
        )?;
        let out = match output_path {
            Some(p) => {
                media::validate_output_path(Path::new(p), &self.config.allowed_roots, overwrite)?
            }
            None => self.config.data_dir.join("exports").join(format!(
                "{}.{}",
                stored.id,
                format.extension()
            )),
        };
        std::fs::write(&out, content)?;
        Ok(out)
    }

    pub fn export_transcript(
        &self,
        transcript: &Transcript,
        format: &str,
        output_path: Option<&str>,
        overwrite: bool,
    ) -> Result<PathBuf> {
        let (content, ext) = match format {
            "txt" | "text" => (transcript.text.clone(), "txt"),
            "json" => (serde_json::to_string_pretty(transcript)?, "json"),
            other => {
                return Err(MediaError::UnsupportedFormat(format!(
                    "transcript export format {other:?} not supported (txt|json; use subtitles for srt/vtt)"
                )))
            }
        };
        let out = match output_path {
            Some(p) => {
                media::validate_output_path(Path::new(p), &self.config.allowed_roots, overwrite)?
            }
            None => self
                .config
                .data_dir
                .join("exports")
                .join(format!("{}.{}", transcript.id, ext)),
        };
        std::fs::write(&out, content)?;
        Ok(out)
    }

    pub fn submit_extract(
        self: &Arc<Self>,
        path: &str,
        audio_track: Option<u32>,
        output_path: Option<String>,
        overwrite: bool,
    ) -> Result<Job> {
        let canonical = media::validate_input_path(Path::new(path), &self.config.allowed_roots)?;
        let service = self.clone();
        let request = serde_json::json!({
            "path": path, "audio_track": audio_track,
            "output_path": output_path, "overwrite": overwrite,
        });
        self.jobs.submit(JobKind::Extract, request, move |ctx| {
            let tools = MediaTools::discover()?;
            let out = match &output_path {
                Some(p) => media::validate_output_path(
                    Path::new(p),
                    &service.config.allowed_roots,
                    overwrite,
                )?,
                None => service
                    .config
                    .data_dir
                    .join("exports")
                    .join(format!("{}-audio.wav", new_id("extract"))),
            };
            ctx.report("extracting_audio", None);
            media::extract_audio_16k(
                &tools,
                &canonical,
                audio_track,
                &out,
                Duration::from_secs(3600),
                &ctx.cancel_flag(),
            )?;
            Ok(serde_json::json!({
                "output_path": out.to_string_lossy(),
                "format": "wav 16kHz mono pcm_s16le",
            }))
        })
    }

    pub fn submit_mux(
        self: &Arc<Self>,
        input_path: &str,
        subtitle_id_or_path: &str,
        output_path: &str,
        language: &str,
        overwrite: bool,
    ) -> Result<Job> {
        let input = media::validate_input_path(Path::new(input_path), &self.config.allowed_roots)?;
        let output = media::validate_output_path(
            Path::new(output_path),
            &self.config.allowed_roots,
            overwrite,
        )?;
        // Subtitle source: stored subtitle id or an .srt/.vtt file path.
        let subtitle_file: PathBuf = if subtitle_id_or_path.ends_with(".srt")
            || subtitle_id_or_path.ends_with(".vtt")
        {
            media::validate_input_path(Path::new(subtitle_id_or_path), &self.config.allowed_roots)?
        } else {
            let stored = self.get_subtitles(subtitle_id_or_path)?;
            self.export_subtitles(&stored, SubtitleFormat::Srt, None, false, true)?
        };
        let language = language.to_string();
        let request = serde_json::json!({
            "input_path": input_path,
            "subtitle": subtitle_id_or_path,
            "output_path": output_path,
            "language": language,
            "overwrite": overwrite,
        });
        self.jobs.submit(JobKind::Mux, request, move |ctx| {
            let tools = MediaTools::discover()?;
            ctx.report("muxing_subtitles", None);
            media::mux_subtitles(
                &tools,
                &input,
                &subtitle_file,
                &output,
                &language,
                Duration::from_secs(3600),
                &ctx.cancel_flag(),
            )?;
            Ok(serde_json::json!({
                "output_path": output.to_string_lossy(),
                "language": language,
            }))
        })
    }

    // ---- job retry dispatch ------------------------------------------------

    /// Retry a failed/cancelled/interrupted job by re-dispatching its
    /// stored request through the same service entry points.
    pub fn retry_job(self: &Arc<Self>, job_id: &str) -> Result<Job> {
        let job = self.jobs.get(job_id)?;
        let request = job.request.clone();
        // Validate re-dispatchability before mutating state.
        let new_job = match job.kind {
            JobKind::Pipeline | JobKind::Transcribe => {
                let req: PipelineRequest = serde_json::from_value(request)?;
                self.submit_pipeline(req)?
            }
            JobKind::ModelInstall => {
                let pack_id = request["pack_id"].as_str().unwrap_or_default().to_string();
                self.submit_download_model(&pack_id)?
            }
            JobKind::Translate => self.submit_translate(
                request["subtitle_id"].as_str().unwrap_or_default(),
                request["target_language"].as_str().unwrap_or_default(),
                request["translation_provider"].as_str().unwrap_or("none"),
                request["translation_endpoint"]
                    .as_str()
                    .map(|s| s.to_string()),
                request["translation_model"].as_str().map(|s| s.to_string()),
                request["translation_api_key_env"]
                    .as_str()
                    .map(|s| s.to_string()),
                request["confirm_external_translation"]
                    .as_bool()
                    .unwrap_or(false),
                serde_json::from_value(request["terminology"].clone()).unwrap_or_default(),
            )?,
            JobKind::Extract => self.submit_extract(
                request["path"].as_str().unwrap_or_default(),
                request["audio_track"].as_u64().map(|v| v as u32),
                request["output_path"].as_str().map(|s| s.to_string()),
                true,
            )?,
            JobKind::Mux => self.submit_mux(
                request["input_path"].as_str().unwrap_or_default(),
                request["subtitle"].as_str().unwrap_or_default(),
                request["output_path"].as_str().unwrap_or_default(),
                request["language"].as_str().unwrap_or("und"),
                true,
            )?,
            other => {
                return Err(MediaError::InvalidArgument(format!(
                    "job kind {} cannot be retried automatically",
                    other.name()
                )))
            }
        };
        // Mark the original as superseded by the retry in its error field
        // history: keep it terminal, link via result.
        let _ = self.jobs.prepare_retry(job_id).map(|_| {
            // Immediately cancel the prepared placeholder; the real work
            // runs as new_job. This keeps one clear retry chain.
            let _ = self.jobs.cancel(job_id);
        });
        Ok(new_job)
    }

    pub fn cancel_job(&self, job_id: &str) -> Result<Job> {
        self.jobs.cancel(job_id)
    }

    pub fn job_status(&self, job_id: &str) -> Result<Job> {
        self.jobs.get(job_id)
    }

    pub fn list_jobs(&self) -> Vec<Job> {
        self.jobs.list()
    }
}

/// Block until a job reaches a terminal state (CLI convenience).
pub fn wait_for_job(service: &AvaTypeService, job_id: &str, timeout: Duration) -> Result<Job> {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        let job = service.job_status(job_id)?;
        if job.status.is_terminal() {
            return Ok(job);
        }
        if std::time::Instant::now() > deadline {
            return Err(MediaError::Timeout(format!(
                "job {job_id} did not finish within {}s (still {:?}/{})",
                timeout.as_secs(),
                job.status,
                job.stage
            )));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub fn job_to_json(job: &Job) -> serde_json::Value {
    serde_json::to_value(job).unwrap_or_else(|_| serde_json::json!({"id": job.id}))
}

#[allow(dead_code)]
fn _unused(_: &AtomicBool) {
    let _ = Ordering::Relaxed;
}

/// Where decoded audio comes from: the user's FFmpeg (streamed
/// pipe) or, for WAV when FFmpeg is absent, the core WAV reader.
enum DecodeSource {
    Ffmpeg {
        tools: MediaTools,
        track: Option<u32>,
    },
    Wav,
}

/// Decoder thread body: stream 16 kHz mono audio from the source
/// through VAD segmentation into the segment channel. Bounded
/// memory regardless of duration. Stops promptly on cancel/stop;
/// the channel closing is how workers learn the stream ended.
#[allow(clippy::too_many_arguments)] // producer wiring, mirrors run_pipeline
fn produce_segments(
    source: &DecodeSource,
    canonical: &Path,
    engine: &avatype_core::engine::TinyAsrEngine,
    vad_enabled: bool,
    seg_cfg: crate::pipeline::SegmenterConfig,
    timeout: Duration,
    cancel: &AtomicBool,
    stop: &AtomicBool,
    tx: &std::sync::mpsc::SyncSender<crate::pipeline::Segment>,
    wav_duration_ms: &Mutex<Option<u64>>,
) -> Result<(crate::pipeline::SegmentStats, Vec<(u64, u64)>)> {
    let (_, vad_off) = engine.vad_thresholds();
    let mut segmenter = crate::pipeline::Segmenter::with_config(vad_enabled, vad_off, seg_cfg);
    let mut vad = engine.speech_vad();
    let send = |segments: Vec<crate::pipeline::Segment>| -> Result<()> {
        for segment in segments {
            if cancel.load(Ordering::Relaxed) {
                return Err(MediaError::Cancelled);
            }
            if tx.send(segment).is_err() {
                // Workers are gone (error/cancel): stop decoding.
                return Err(MediaError::Cancelled);
            }
        }
        Ok(())
    };
    let on_audio = |chunk: &[f32],
                    segmenter: &mut crate::pipeline::Segmenter,
                    vad: &mut avatype_core::engine::SpeechVad<'_>|
     -> Result<()> {
        if cancel.load(Ordering::Relaxed) {
            return Err(MediaError::Cancelled);
        }
        if stop.load(Ordering::Relaxed) {
            return Err(MediaError::Cancelled);
        }
        let probs = if vad_enabled {
            vad.push(chunk)
        } else {
            Vec::new()
        };
        send(segmenter.push(chunk, &probs))
    };

    match source {
        DecodeSource::Ffmpeg { tools, track } => {
            media::stream_audio_16k(tools, canonical, *track, timeout, cancel, &mut |chunk| {
                on_audio(chunk, &mut segmenter, &mut vad)
            })?;
        }
        DecodeSource::Wav => {
            let file = std::fs::File::open(canonical)?;
            let mut reader = audio::WavStreamReader::new(std::io::BufReader::new(file))?;
            *wav_duration_ms.lock().unwrap_or_else(|e| e.into_inner()) = reader.duration_ms();
            let mut resampler =
                audio::StreamingResampler::new(reader.sample_rate(), audio::TARGET_RATE);
            loop {
                let mono = reader.next_mono(audio::TARGET_RATE as usize)?;
                if mono.is_empty() {
                    break;
                }
                let chunk = resampler.push(&mono);
                if !chunk.is_empty() {
                    on_audio(&chunk, &mut segmenter, &mut vad)?;
                }
            }
            let tail = resampler.finish();
            if !tail.is_empty() {
                on_audio(&tail, &mut segmenter, &mut vad)?;
            }
        }
    }
    if vad_enabled {
        let probs = vad.finish();
        send(segmenter.push(&[], &probs))?;
    }
    send(segmenter.finish())?;
    Ok((segmenter.stats(), segmenter.suspicious_gaps()))
}

/// Recovery is optional: its failures must not lose the main
/// transcript, so they become `None`. Cancellation is not a
/// recovery failure, though — propagate it so the job runner
/// marks the job cancelled instead of succeeded.
fn optional_recovery<T>(result: Result<T>) -> Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(MediaError::Cancelled) => Err(MediaError::Cancelled),
        Err(_) => Ok(None),
    }
}

/// Re-decode the source and collect only the given sample ranges
/// (recovery pass). Ranges are split to at most `max_segment`
/// samples each. Memory is bounded by the ranges' total length,
/// which the caller caps.
fn extract_ranges(
    source: &DecodeSource,
    canonical: &Path,
    ranges: &[(u64, u64)],
    max_segment: usize,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<Vec<crate::pipeline::Segment>> {
    let mut pieces: Vec<(u64, u64)> = Vec::new();
    for &(a, b) in ranges {
        let mut start = a;
        while start < b {
            let end = (start + max_segment as u64).min(b);
            pieces.push((start, end));
            start = end;
        }
    }
    let mut segments: Vec<crate::pipeline::Segment> = pieces
        .iter()
        .enumerate()
        .map(|(i, &(a, _))| crate::pipeline::Segment {
            seq: i as u64,
            start_sample: a,
            context_samples: 0,
            audio: Vec::new(),
        })
        .collect();
    let mut pos: u64 = 0;
    let mut feed = |chunk: &[f32], segments: &mut Vec<crate::pipeline::Segment>| {
        let chunk_start = pos;
        let chunk_end = pos + chunk.len() as u64;
        pos = chunk_end;
        for (seg, &(a, b)) in segments.iter_mut().zip(&pieces) {
            let lo = a.max(chunk_start);
            let hi = b.min(chunk_end);
            if lo < hi {
                seg.audio.extend_from_slice(
                    &chunk[(lo - chunk_start) as usize..(hi - chunk_start) as usize],
                );
            }
        }
    };
    match source {
        DecodeSource::Ffmpeg { tools, track } => {
            media::stream_audio_16k(tools, canonical, *track, timeout, cancel, &mut |chunk| {
                feed(chunk, &mut segments);
                Ok(())
            })?;
        }
        DecodeSource::Wav => {
            let file = std::fs::File::open(canonical)?;
            let mut reader = audio::WavStreamReader::new(std::io::BufReader::new(file))?;
            let mut resampler =
                audio::StreamingResampler::new(reader.sample_rate(), audio::TARGET_RATE);
            loop {
                let mono = reader.next_mono(audio::TARGET_RATE as usize)?;
                if mono.is_empty() {
                    break;
                }
                let chunk = resampler.push(&mono);
                if !chunk.is_empty() {
                    feed(&chunk, &mut segments);
                }
            }
            let tail = resampler.finish();
            if !tail.is_empty() {
                feed(&tail, &mut segments);
            }
        }
    }
    segments.retain(|seg| !seg.audio.is_empty());
    Ok(segments)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::subtitles::Cue;

    /// Codex regression (PR #33): cancelling during the optional
    /// recovery pass must propagate, not yield a successful
    /// transcript; other recovery failures stay optional.
    #[test]
    fn optional_recovery_propagates_cancellation_only() {
        assert_eq!(optional_recovery(Ok(7)).unwrap(), Some(7));
        let err = optional_recovery::<i32>(Err(MediaError::Cancelled)).unwrap_err();
        assert_eq!(err.kind(), "cancelled");
        assert_eq!(
            optional_recovery::<i32>(Err(MediaError::ProcessFailed("boom".into()))).unwrap(),
            None
        );
    }

    /// Codex regression: under root restriction (MCP), neither
    /// subtitle export nor mux may write through a symlink leaf
    /// inside the root to a file outside it — even with overwrite.
    #[test]
    fn root_restricted_export_and_mux_reject_symlink_leaf() {
        let base = std::env::temp_dir().join(format!("avatype-svc-symlink-{}", std::process::id()));
        let root = base.join("root");
        let outside = base.join("outside");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        let service = AvaTypeService::new(ServiceConfig {
            data_dir: base.join("data"),
            model_dir: None,
            allowed_roots: vec![root.clone()],
        })
        .unwrap();

        // Export through a symlink leaf -> outside file.
        let victim = outside.join("victim.srt");
        std::fs::write(&victim, "original").unwrap();
        let export_link = root.join("export.srt");
        std::os::unix::fs::symlink(&victim, &export_link).unwrap();
        let document = SubtitleDocument {
            language: "fa".into(),
            translated_language: None,
            cues: vec![Cue {
                id: 1,
                start_ms: 0,
                end_ms: 1000,
                original: "سلام".into(),
                translated: None,
                speaker: None,
                style: None,
            }],
        };
        let err = service
            .export_document(
                &document,
                "general",
                SubtitleFormat::Srt,
                Some(export_link.to_str().unwrap()),
                false,
                true,
            )
            .unwrap_err();
        assert_eq!(err.kind(), "path_not_allowed");
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "original");

        // Mux to a symlink leaf -> outside file. Input/subtitle are
        // real files inside the root; rejection happens at output
        // validation, before any FFmpeg invocation.
        let input = root.join("in.mkv");
        std::fs::write(&input, b"not really mkv").unwrap();
        let subs = root.join("subs.srt");
        std::fs::write(&subs, "1\n00:00:00,000 --> 00:00:01,000\nسلام\n").unwrap();
        let mux_victim = outside.join("victim.mkv");
        std::fs::write(&mux_victim, "original").unwrap();
        let mux_link = root.join("out.mkv");
        std::os::unix::fs::symlink(&mux_victim, &mux_link).unwrap();
        let err = service
            .submit_mux(
                input.to_str().unwrap(),
                subs.to_str().unwrap(),
                mux_link.to_str().unwrap(),
                "fa",
                true,
            )
            .unwrap_err();
        assert_eq!(err.kind(), "path_not_allowed");
        assert_eq!(std::fs::read_to_string(&mux_victim).unwrap(), "original");
        let _ = std::fs::remove_dir_all(&base);
    }
}
