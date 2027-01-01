//! MCP server over STDIO: launched by an MCP client
//! (`avatype-agent mcp`, or the deprecated bare `avatype-mcp`
//! alias); exits when the client disconnects, on stdin EOF, or on
//! SIGINT/SIGTERM. No daemon, no network listener, no polling, no
//! idle process. Stdout is reserved for the MCP protocol;
//! diagnostics go to stderr and never contain transcript content.
//! Built on the official Rust MCP SDK (`rmcp`).
//!
//! Filesystem access is restricted to configured roots
//! (`--root <dir>` repeatable, config `roots`, or the
//! `AVATYPE_AGENT_ROOTS` / legacy `AVATYPE_MCP_ROOTS` path list;
//! default: current working directory). Destructive/export side
//! effects require an explicit `confirm: true` argument. Long
//! operations return job IDs; poll with `get_job_status`.
//! Tool arguments are strictly validated (unknown keys, wrong
//! types and out-of-range integers are rejected) — the JSON
//! schemas are enforced here, not just advertised.

use std::collections::HashMap;
use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, GetPromptRequestParams,
    GetPromptResponse, GetPromptResult, Implementation, ListPromptsResult, ListResourcesResult,
    ListToolsResult, PaginatedRequestParams, Prompt, PromptArgument, PromptMessage,
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, Resource,
    ResourceContents, Role, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use serde_json::{json, Map, Value};

use avatype_core::format::{detect_intent, format_text, FormatProfile, Intent};
use avatype_core::theme::{self, ThemeStore};
use avatype_media::error::MediaError;
use avatype_media::service::{job_to_json, PipelineRequest};
use avatype_media::subtitles::SubtitleFormat;
use avatype_media::AvaTypeService;

use crate::cli::{contrast_json, gpu_json, theme_media_err, theme_summary_json};
use crate::Mode;

#[derive(Clone)]
struct AvaTypeMcp {
    service: Arc<AvaTypeService>,
    mode: Mode,
}

fn schema(properties: Value, required: &[&str]) -> Arc<Map<String, Value>> {
    let obj = json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    });
    Arc::new(obj.as_object().cloned().unwrap_or_default())
}

fn prop(ty: &str, description: &str) -> Value {
    json!({"type": ty, "description": description})
}

fn tool_defs() -> Vec<Tool> {
    let path = prop("string", "Path to a media file inside an allowed root");
    let confirm = prop(
        "boolean",
        "Must be true to confirm this side effect (destructive/export)",
    );
    vec![
        Tool::new("list_supported_languages", "List the 73 ASR languages and the model packs covering each", schema(json!({}), &[])),
        Tool::new("list_models", "List the 38 pinned model packs with install status", schema(json!({}), &[])),
        Tool::new("get_model_status", "Per-file integrity status of one model pack", schema(json!({"pack_id": prop("string", "Model pack id, e.g. en-fa")}), &["pack_id"])),
        Tool::new("download_model", "Download a model pack from the pinned manifest (SHA-256 verified). Returns a job id.", schema(json!({"pack_id": prop("string", "Model pack id")}), &["pack_id"])),
        Tool::new("verify_model", "Verify installed model pack files against the manifest", schema(json!({"pack_id": prop("string", "Model pack id")}), &["pack_id"])),
        Tool::new("remove_model", "Remove an installed model pack (shared assets kept). Destructive: requires confirm=true.", schema(json!({"pack_id": prop("string", "Model pack id"), "confirm": confirm}), &["pack_id", "confirm"])),
        Tool::new("inspect_media", "Inspect a media file: format, duration, streams (needs system FFmpeg)", schema(json!({"path": path}), &["path"])),
        Tool::new("list_audio_tracks", "List audio tracks of a media file", schema(json!({"path": path}), &["path"])),
        Tool::new("get_media_metadata", "Container metadata tags of a media file", schema(json!({"path": path}), &["path"])),
        Tool::new("extract_audio", "Extract an audio track to 16kHz mono WAV. Returns a job id.", schema(json!({"path": path, "audio_track": prop("integer", "Stream index; omit for default"), "output_path": prop("string", "Optional output path inside an allowed root"), "confirm": confirm}), &["path"])),
        Tool::new("transcribe_audio", "Transcribe an audio file offline. Returns a job id; result holds transcript_id.", schema(pipeline_props(), &["path"])),
        Tool::new("transcribe_media", "Transcribe audio/video media offline, optionally creating/translating subtitles. Returns a job id.", schema(pipeline_props(), &["path"])),
        Tool::new("get_transcript", "Fetch a transcript by id (text + word timings)", schema(json!({"transcript_id": prop("string", "Opaque transcript id")}), &["transcript_id"])),
        Tool::new("export_transcript", "Export a transcript as txt/json. Export side effect: confirm=true when output_path is given.", schema(json!({"transcript_id": prop("string", "Transcript id"), "format": prop("string", "txt|json"), "output_path": prop("string", "Optional output path"), "confirm": confirm}), &["transcript_id"])),
        Tool::new("create_subtitles", "Create subtitles from a transcript with a segmentation profile", schema(json!({"transcript_id": prop("string", "Transcript id"), "profile": prop("string", "general|movie|education|short_form")}), &["transcript_id"])),
        Tool::new("get_subtitles", "Fetch subtitle cues by id", schema(json!({"subtitle_id": prop("string", "Opaque subtitle id")}), &["subtitle_id"])),
        Tool::new("edit_subtitle_cue", "Edit one cue's timing/text/speaker (validated, no overlaps)", schema(json!({"subtitle_id": prop("string", "Subtitle id"), "cue_id": prop("integer", "Cue id"), "start_ms": prop("integer", "New start ms"), "end_ms": prop("integer", "New end ms"), "original": prop("string", "New original text"), "translated": prop("string", "New translated text"), "speaker": prop("string", "Speaker label")}), &["subtitle_id", "cue_id"])),
        Tool::new("translate_subtitles", "Translate subtitles via an explicitly configured provider (disabled by default). Returns a job id.", schema(json!({"subtitle_id": prop("string", "Subtitle id"), "target_language": prop("string", "Target language code"), "translation_provider": prop("string", "local|tinytranslate|bergamot|mock|openai_compatible (local engines are offline; models must be downloaded first)"), "translation_endpoint": prop("string", "Provider endpoint (user-configured)"), "translation_model": prop("string", "Provider model"), "translation_api_key_env": prop("string", "Env var name holding the API key (never the key itself)"), "confirm_external_translation": prop("boolean", "User authorized sending subtitle text to an external provider"), "terminology": {"type": "object", "description": "Source term -> required target term"}}), &["subtitle_id", "target_language", "translation_provider"])),
        Tool::new("export_subtitles", "Export subtitles as srt/vtt/txt/json. Export side effect: confirm=true when output_path is given.", schema(json!({"subtitle_id": prop("string", "Subtitle id"), "format": prop("string", "srt|vtt|txt|json"), "output_path": prop("string", "Optional output path"), "bilingual": prop("boolean", "Include original + translated lines"), "confirm": confirm}), &["subtitle_id", "format"])),
        Tool::new("mux_subtitles", "Mux subtitles into a video file (mp4/mov/mkv/webm) without re-encoding. Returns a job id; requires confirm=true.", schema(json!({"input_path": path, "subtitle": prop("string", "Subtitle id or .srt/.vtt path"), "output_path": prop("string", "Output video path"), "language": prop("string", "Subtitle language tag"), "confirm": confirm}), &["input_path", "subtitle", "output_path", "confirm"])),
        Tool::new("get_job_status", "Status/progress/result of a job", schema(json!({"job_id": prop("string", "Job id")}), &["job_id"])),
        Tool::new("list_jobs", "List recent jobs (persisted across restarts)", schema(json!({}), &[])),
        Tool::new("cancel_job", "Cancel a running job", schema(json!({"job_id": prop("string", "Job id")}), &["job_id"])),
        Tool::new("retry_job", "Retry a failed/cancelled/interrupted job; returns the new job", schema(json!({"job_id": prop("string", "Job id")}), &["job_id"])),
        Tool::new("format_text", "Intent-aware local formatting of dictated text (deterministic, no LLM, never invents facts). intent: casual|formal|email|technical_report|notes|bullets|numbered_list|summary|verbatim|prose; omit to detect. verbatim is byte-identical; summary is extractive only.", schema(json!({"text": prop("string", "Text to format (max 100000 chars)"), "intent": prop("string", "Formatting intent; omit to detect from markers"), "profile": {"type": "object", "description": "Optional FormatProfile overrides (dictionary, vocabulary, normalize_persian, capitalize_sentences, terminal_punctuation, summary_max_sentences, digit_style)"}}), &["text"])),
        Tool::new("detect_intent", "Detect the formatting intent of dictated text from explicit markers (never returns verbatim; ambiguous text is prose)", schema(json!({"text": prop("string", "Text to classify")}), &["text"])),
        Tool::new("language_availability", "Multilingual model registry: one pack serves many languages. With language: availability of that language (installed/covering packs). Without: full pack registry snapshot + all-language availability. Read-only.", schema(json!({"language": prop("string", "Optional language code, e.g. fa")}), &[])),
        Tool::new("validate_theme", "Validate a theme JSON object (format v1, data only, 64 KiB cap): required color roles, #RRGGBB, WCAG contrast minimums, recording color distinguishable from accent/danger. Returns valid + contrast ratios, or valid=false with the specific error. Read-only; validate before apply_theme.", schema(json!({"theme": {"type": "object", "description": "Theme object: {schemaVersion:1, id, name, mode:dark|light, colors:{bg,surface,surfaceRaised,border,text,textMuted,textFaint,accent,accentStrong,onAccent,focus,recording,success,warning,danger}, radius?, spacing?, author?, description?}"}}), &["theme"])),
        Tool::new("list_theme_presets", "List theme presets (pure-black default, soft-dark, light) as full theme JSON, installed custom themes, the current selection and curated accents. Read-only.", schema(json!({}), &[])),
        Tool::new("apply_theme", "Apply a theme: exactly one of preset_id, custom_id (installed), or theme (full theme JSON object, validated then installed). Writes only under the data dir themes/ store; an invalid theme leaves the current theme untouched. Side effect: requires confirm=true (ask the user first, preview with validate_theme/list_theme_presets).", schema(json!({"preset_id": prop("string", "Preset id: pure-black|soft-dark|light"), "custom_id": prop("string", "Installed custom theme id"), "theme": {"type": "object", "description": "Full theme JSON object to import and apply"}, "confirm": confirm}), &["confirm"])),
        Tool::new("gpu_status", "Detected GPUs, Vulkan loader presence, and the chosen ASR backend with reason. Detection only in this build: no GPU kernel is compiled in, transcription always runs on CPU, dictation stays CPU by design. Optional backend: auto|cpu|gpu preference. Read-only.", schema(json!({"backend": prop("string", "auto|cpu|gpu (default: AVATYPE_BACKEND env or auto)")}), &[])),
        Tool::new("export_theme", "Export a theme as JSON: id is a preset id, an installed custom id, or current (default). With output_path (inside an allowed root) writes the file instead; export side effect requires confirm=true then.", schema(json!({"id": prop("string", "Preset/custom theme id, or current (default)"), "output_path": prop("string", "Optional output path inside an allowed root"), "confirm": confirm}), &[])),
    ]
}

fn pipeline_props() -> Value {
    json!({
        "path": prop("string", "Media path inside an allowed root"),
        "audio_track": prop("integer", "Audio stream index; omit for default"),
        "language": prop("string", "Language code or auto (default auto)"),
        "pack_id": prop("string", "Model pack id; omit to auto-select"),
        "profile": prop("string", "general|movie|education|short_form"),
        "create_subtitles": prop("boolean", "Also segment into subtitles (default true)"),
        "target_language": prop("string", "Optional translation target language"),
        "translation_provider": prop("string", "none|local|tinytranslate|bergamot|mock|openai_compatible (default none)"),
        "translation_endpoint": prop("string", "User-configured provider endpoint"),
        "translation_model": prop("string", "Provider model"),
        "translation_api_key_env": prop("string", "Env var name holding the API key"),
        "confirm_external_translation": prop("boolean", "User authorized external translation"),
        "terminology": {"type": "object", "description": "Terminology dictionary"},
        "workers": prop("integer", "Parallel transcription workers 1-32; omit for the thermal-friendly CPU default"),
        "engine_threads": prop("integer", "Threads per worker engine 1-32 (workers x engine_threads <= 64); omit for default"),
        "vad_skip_silence": prop("boolean", "Skip silence with Silero VAD before decoding (default true)"),
        "vad_threshold_factor": prop("number", "Outer VAD threshold = factor x pack vad_off (default 0.4); lower keeps quieter speech"),
        "vad_pad_ms": prop("integer", "Silence padding around speech spans, ms (default 1000)"),
        "vad_merge_gap_ms": prop("integer", "Merge speech spans separated by less silence, ms (default 1200)"),
        "max_segment_s": prop("integer", "Longest segment per worker, seconds (default 55)"),
        "context_ms": prop("integer", "Left-context overlap after segment splits, ms (default 2500)"),
        "inner_vad_threshold": prop("number", "Inner TinyASR VAD threshold; default matches the outer threshold"),
        "inner_vad_model": prop("boolean", "Use model inner VAD thresholds instead of matching outer (default false)"),
        "keep_pauses": prop("boolean", "Decode all segment audio instead of pause-compressing (default true)"),
        "recovery": prop("boolean", "Second pass over suspicious loud/uncertain gaps (default true)"),
        "normalize_gain": prop("boolean", "RMS-normalize segments before decoding (default true)"),
    })
}

struct Args(Map<String, Value>);

impl Args {
    fn req_str(&self, key: &str) -> Result<String, MediaError> {
        self.0
            .get(key)
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| {
                MediaError::InvalidArgument(format!("missing required string argument {key}"))
            })
    }
    fn opt_str(&self, key: &str) -> Option<String> {
        self.0
            .get(key)
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    }
    fn opt_u32(&self, key: &str) -> Option<u32> {
        self.0
            .get(key)
            .and_then(|v| v.as_u64())
            .and_then(|v| u32::try_from(v).ok())
    }
    fn opt_u64(&self, key: &str) -> Option<u64> {
        self.0.get(key).and_then(|v| v.as_u64())
    }
    fn opt_bool(&self, key: &str) -> Option<bool> {
        self.0.get(key).and_then(|v| v.as_bool())
    }
    fn require_confirm(&self, what: &str) -> Result<(), MediaError> {
        if self.opt_bool("confirm") == Some(true) {
            Ok(())
        } else {
            Err(MediaError::InvalidArgument(format!(
                "{what} is a side effect and requires confirm=true (ask the user first)"
            )))
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ArgType {
    Str,
    Bool,
    /// Non-negative integer; `max` bounds u32 fields so a value
    /// like 2^32 can never silently truncate to track 0.
    Int(u64),
    /// Finite number in [0, 2] (threshold factors).
    Float,
    Object,
    /// Arbitrary JSON object, size-bounded; deserialized into a
    /// typed struct by the handler (e.g. FormatProfile).
    Json,
}

/// Allowed arguments per tool. Anything else is rejected: silently
/// ignoring a misspelled `confirm`/`output_path` (or accepting a
/// string where a boolean was meant) is how side-effect gates get
/// bypassed by accident.
fn arg_spec(name: &str) -> Option<&'static [(&'static str, ArgType)]> {
    use ArgType::*;
    const PIPELINE: &[(&str, ArgType)] = &[
        ("path", Str),
        ("audio_track", Int(u32::MAX as u64)),
        ("language", Str),
        ("pack_id", Str),
        ("profile", Str),
        ("create_subtitles", Bool),
        ("target_language", Str),
        ("translation_provider", Str),
        ("translation_endpoint", Str),
        ("translation_model", Str),
        ("translation_api_key_env", Str),
        ("confirm_external_translation", Bool),
        ("terminology", Object),
        ("workers", Int(32)),
        ("engine_threads", Int(32)),
        ("vad_skip_silence", Bool),
        ("vad_threshold_factor", Float),
        ("vad_pad_ms", Int(5000)),
        ("vad_merge_gap_ms", Int(10000)),
        ("max_segment_s", Int(300)),
        ("context_ms", Int(10000)),
        ("inner_vad_threshold", Float),
        ("inner_vad_model", Bool),
        ("keep_pauses", Bool),
        ("recovery", Bool),
        ("normalize_gain", Bool),
    ];
    Some(match name {
        "list_supported_languages" | "list_models" | "list_jobs" | "list_theme_presets" => &[],
        "validate_theme" => &[("theme", Json)],
        "apply_theme" => &[
            ("preset_id", Str),
            ("custom_id", Str),
            ("theme", Json),
            ("confirm", Bool),
        ],
        "export_theme" => &[("id", Str), ("output_path", Str), ("confirm", Bool)],
        "gpu_status" => &[("backend", Str)],
        "get_model_status" | "verify_model" | "download_model" => &[("pack_id", Str)],
        "remove_model" => &[("pack_id", Str), ("confirm", Bool)],
        "inspect_media" | "list_audio_tracks" | "get_media_metadata" => &[("path", Str)],
        "extract_audio" => &[
            ("path", Str),
            ("audio_track", Int(u32::MAX as u64)),
            ("output_path", Str),
            ("confirm", Bool),
        ],
        "transcribe_audio" | "transcribe_media" => PIPELINE,
        "get_transcript" => &[("transcript_id", Str)],
        "export_transcript" => &[
            ("transcript_id", Str),
            ("format", Str),
            ("output_path", Str),
            ("confirm", Bool),
        ],
        "create_subtitles" => &[("transcript_id", Str), ("profile", Str)],
        "get_subtitles" => &[("subtitle_id", Str)],
        "edit_subtitle_cue" => &[
            ("subtitle_id", Str),
            ("cue_id", Int(u64::MAX)),
            ("start_ms", Int(u64::MAX)),
            ("end_ms", Int(u64::MAX)),
            ("original", Str),
            ("translated", Str),
            ("speaker", Str),
        ],
        "translate_subtitles" => &[
            ("subtitle_id", Str),
            ("target_language", Str),
            ("translation_provider", Str),
            ("translation_endpoint", Str),
            ("translation_model", Str),
            ("translation_api_key_env", Str),
            ("confirm_external_translation", Bool),
            ("terminology", Object),
        ],
        "export_subtitles" => &[
            ("subtitle_id", Str),
            ("format", Str),
            ("output_path", Str),
            ("bilingual", Bool),
            ("confirm", Bool),
        ],
        "mux_subtitles" => &[
            ("input_path", Str),
            ("subtitle", Str),
            ("output_path", Str),
            ("language", Str),
            ("confirm", Bool),
        ],
        "get_job_status" | "cancel_job" | "retry_job" => &[("job_id", Str)],
        "format_text" => &[("text", Str), ("intent", Str), ("profile", Json)],
        "detect_intent" => &[("text", Str)],
        "language_availability" => &[("language", Str)],
        _ => return None,
    })
}

fn validate_args(name: &str, args: &Map<String, Value>) -> Result<(), MediaError> {
    let spec = arg_spec(name)
        .ok_or_else(|| MediaError::InvalidArgument(format!("unknown tool {name}")))?;
    for (key, value) in args {
        let ty = spec
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, t)| *t)
            .ok_or_else(|| {
                MediaError::InvalidArgument(format!("unknown argument {key:?} for tool {name}"))
            })?;
        let ok = match ty {
            ArgType::Str => value.as_str().is_some_and(|s| s.len() <= 100_000),
            ArgType::Bool => value.is_boolean(),
            ArgType::Int(max) => value.as_u64().is_some_and(|v| v <= max),
            ArgType::Float => value
                .as_f64()
                .is_some_and(|v| v.is_finite() && (0.0..=2.0).contains(&v)),
            ArgType::Object => value.as_object().is_some_and(|o| {
                o.len() <= 1000
                    && o.values()
                        .all(|v| v.as_str().is_some_and(|s| s.len() <= 10_000))
            }),
            ArgType::Json => value
                .as_object()
                .is_some_and(|o| o.len() <= 64 && value.to_string().len() <= 100_000),
        };
        if !ok {
            return Err(MediaError::InvalidArgument(format!(
                "argument {key:?} for tool {name} has the wrong type or is out of range"
            )));
        }
    }
    Ok(())
}

impl AvaTypeMcp {
    fn call(&self, name: &str, args: Args) -> Result<Value, MediaError> {
        validate_args(name, &args.0)?;
        let s = &self.service;
        Ok(match name {
            "list_supported_languages" => s.list_languages()?,
            "list_models" => s.list_models()?,
            "get_model_status" | "verify_model" => s.model_status(&args.req_str("pack_id")?)?,
            "download_model" => job_to_json(&s.submit_download_model(&args.req_str("pack_id")?)?),
            "remove_model" => {
                args.require_confirm("remove_model")?;
                s.remove_model(&args.req_str("pack_id")?)?
            }
            "inspect_media" => serde_json::to_value(s.inspect_media(&args.req_str("path")?)?)?,
            "list_audio_tracks" => {
                let info = s.inspect_media(&args.req_str("path")?)?;
                json!({"audio_tracks": info.audio_tracks(), "default_audio_track": info.default_audio_track()})
            }
            "get_media_metadata" => {
                let info = s.inspect_media(&args.req_str("path")?)?;
                json!({"format_name": info.format_name, "duration_ms": info.duration_ms, "size_bytes": info.size_bytes, "bit_rate": info.bit_rate, "metadata": info.metadata})
            }
            "extract_audio" => {
                if args.opt_str("output_path").is_some() {
                    args.require_confirm("extract_audio with output_path")?;
                }
                job_to_json(&s.submit_extract(
                    &args.req_str("path")?,
                    args.opt_u32("audio_track"),
                    args.opt_str("output_path"),
                    args.opt_bool("confirm").unwrap_or(false),
                )?)
            }
            "transcribe_audio" | "transcribe_media" => {
                let mut req: PipelineRequest =
                    serde_json::from_value(Value::Object(args.0.clone())).map_err(|e| {
                        MediaError::InvalidArgument(format!("invalid arguments: {e}"))
                    })?;
                if name == "transcribe_audio" && args.opt_bool("create_subtitles").is_none() {
                    req.create_subtitles = false;
                }
                job_to_json(&s.submit_pipeline(req)?)
            }
            "get_transcript" => {
                serde_json::to_value(s.get_transcript(&args.req_str("transcript_id")?)?)?
            }
            "export_transcript" => {
                if args.opt_str("output_path").is_some() {
                    args.require_confirm("export_transcript with output_path")?;
                }
                let transcript = s.get_transcript(&args.req_str("transcript_id")?)?;
                let out = s.export_transcript(
                    &transcript,
                    args.opt_str("format").as_deref().unwrap_or("txt"),
                    args.opt_str("output_path").as_deref(),
                    args.opt_bool("confirm").unwrap_or(false),
                )?;
                json!({"output_path": out.to_string_lossy()})
            }
            "create_subtitles" => {
                let transcript = s.get_transcript(&args.req_str("transcript_id")?)?;
                let stored = s.create_subtitles(
                    &transcript,
                    args.opt_str("profile").as_deref().unwrap_or("general"),
                )?;
                json!({"subtitle_id": stored.id, "cue_count": stored.document.cues.len(), "profile": stored.profile})
            }
            "get_subtitles" => {
                serde_json::to_value(s.get_subtitles(&args.req_str("subtitle_id")?)?)?
            }
            "edit_subtitle_cue" => {
                let stored = s.edit_cue(
                    &args.req_str("subtitle_id")?,
                    args.opt_u64("cue_id")
                        .ok_or_else(|| MediaError::InvalidArgument("missing cue_id".into()))?,
                    args.opt_u64("start_ms"),
                    args.opt_u64("end_ms"),
                    args.opt_str("original"),
                    args.opt_str("translated"),
                    args.opt_str("speaker"),
                )?;
                json!({"subtitle_id": stored.id, "cue_count": stored.document.cues.len()})
            }
            "translate_subtitles" => {
                let terminology: HashMap<String, String> = args
                    .0
                    .get("terminology")
                    .cloned()
                    .map(serde_json::from_value)
                    .transpose()
                    .map_err(|e| MediaError::InvalidArgument(format!("terminology: {e}")))?
                    .unwrap_or_default();
                job_to_json(
                    &s.submit_translate(
                        &args.req_str("subtitle_id")?,
                        &args.req_str("target_language")?,
                        &args.req_str("translation_provider")?,
                        args.opt_str("translation_endpoint"),
                        args.opt_str("translation_model"),
                        args.opt_str("translation_api_key_env"),
                        args.opt_bool("confirm_external_translation")
                            .unwrap_or(false),
                        terminology,
                    )?,
                )
            }
            "export_subtitles" => {
                if args.opt_str("output_path").is_some() {
                    args.require_confirm("export_subtitles with output_path")?;
                }
                let stored = s.get_subtitles(&args.req_str("subtitle_id")?)?;
                let format = SubtitleFormat::parse(&args.req_str("format")?)?;
                let out = s.export_subtitles(
                    &stored,
                    format,
                    args.opt_str("output_path").as_deref(),
                    args.opt_bool("bilingual").unwrap_or(false),
                    args.opt_bool("confirm").unwrap_or(false),
                )?;
                json!({"output_path": out.to_string_lossy(), "format": format.extension()})
            }
            "mux_subtitles" => {
                args.require_confirm("mux_subtitles")?;
                job_to_json(&s.submit_mux(
                    &args.req_str("input_path")?,
                    &args.req_str("subtitle")?,
                    &args.req_str("output_path")?,
                    args.opt_str("language").as_deref().unwrap_or("und"),
                    true,
                )?)
            }
            "get_job_status" => job_to_json(&s.job_status(&args.req_str("job_id")?)?),
            "list_jobs" => {
                json!({"jobs": s.list_jobs().iter().map(job_to_json).collect::<Vec<_>>() })
            }
            "cancel_job" => job_to_json(&s.cancel_job(&args.req_str("job_id")?)?),
            "retry_job" => job_to_json(&s.retry_job(&args.req_str("job_id")?)?),
            "format_text" => {
                let text = args.req_str("text")?;
                let mut profile: FormatProfile = match args.0.get("profile") {
                    Some(v) => serde_json::from_value(v.clone())
                        .map_err(|e| MediaError::InvalidArgument(format!("profile: {e}")))?,
                    None => FormatProfile::default(),
                };
                if let Some(intent) = args.opt_str("intent") {
                    profile.intent = Some(Intent::parse(&intent).ok_or_else(|| {
                        MediaError::InvalidArgument(format!(
                            "unknown intent {intent:?}; expected one of {}",
                            Intent::ALL
                                .iter()
                                .map(|i| i.as_str())
                                .collect::<Vec<_>>()
                                .join("|")
                        ))
                    })?);
                }
                let result = format_text(&text, &profile);
                json!({
                    "text": result.text,
                    "intent": result.intent.as_str(),
                    "detected": result.detected,
                    "note": result.note,
                })
            }
            "detect_intent" => {
                let text = args.req_str("text")?;
                json!({"intent": detect_intent(&text).as_str()})
            }
            "language_availability" => {
                let mm = s.model_manager()?;
                match args.opt_str("language") {
                    Some(code) => serde_json::to_value(mm.language_availability(&code))?,
                    None => json!({
                        "packs": serde_json::to_value(mm.registry_snapshot())?,
                        "languages": serde_json::to_value(mm.all_language_availability())?,
                    }),
                }
            }
            // Themes are data only: passed as JSON objects (never
            // paths, so no root escape), size-capped and validated
            // by avatype-core before anything is written. The store
            // lives under the configured data dir, like transcripts.
            "validate_theme" => {
                let raw = args
                    .0
                    .get("theme")
                    .ok_or_else(|| {
                        MediaError::InvalidArgument("missing required argument theme".into())
                    })?
                    .to_string();
                match theme::parse_theme_str(&raw) {
                    Ok(theme) => json!({
                        "valid": true,
                        "theme": serde_json::to_value(&theme)?,
                        "contrast": contrast_json(&theme),
                    }),
                    Err(e) => json!({"valid": false, "error": e.to_string()}),
                }
            }
            "list_theme_presets" => {
                let store = ThemeStore::new(s.config.data_dir.clone());
                let selection = store.current_selection().map_err(theme_media_err)?;
                json!({
                    "presets": theme::presets().iter()
                        .map(|t| serde_json::to_value(t).unwrap_or_default())
                        .collect::<Vec<_>>(),
                    "default_preset": theme::DEFAULT_PRESET_ID,
                    "curated_accents": theme::CURATED_ACCENTS.iter()
                        .map(|(id, hex)| json!({"id": id, "hex": hex}))
                        .collect::<Vec<_>>(),
                    "installed_custom": store.list_custom().iter().map(|installed| {
                        match &installed.theme {
                            Ok(t) => theme_summary_json(t),
                            Err(e) => json!({"id": installed.id, "error": e.to_string()}),
                        }
                    }).collect::<Vec<_>>(),
                    "current": {"kind": selection.kind, "id": selection.id},
                })
            }
            "apply_theme" => {
                args.require_confirm("apply_theme")?;
                let store = ThemeStore::new(s.config.data_dir.clone());
                let sources = [
                    args.opt_str("preset_id").is_some(),
                    args.opt_str("custom_id").is_some(),
                    args.0.contains_key("theme"),
                ]
                .iter()
                .filter(|present| **present)
                .count();
                if sources != 1 {
                    return Err(MediaError::InvalidArgument(
                        "apply_theme needs exactly one of preset_id, custom_id, theme".into(),
                    ));
                }
                let applied = if let Some(id) = args.opt_str("preset_id") {
                    store.apply_preset(&id).map_err(theme_media_err)?
                } else if let Some(id) = args.opt_str("custom_id") {
                    store.apply_installed(&id).map_err(theme_media_err)?
                } else {
                    let raw = args.0["theme"].to_string();
                    store
                        .import_and_apply(raw.as_bytes())
                        .map_err(theme_media_err)?
                };
                let selection = store.current_selection().map_err(theme_media_err)?;
                json!({
                    "applied": theme_summary_json(&applied),
                    "selection": {"kind": selection.kind, "id": selection.id},
                })
            }
            "export_theme" => {
                let store = ThemeStore::new(s.config.data_dir.clone());
                let theme = match args.opt_str("id").as_deref() {
                    None | Some("current") => store.current_theme().map_err(theme_media_err)?,
                    Some(id) if theme::is_preset_id(id) => {
                        theme::preset(id).expect("preset id checked")
                    }
                    Some(id) => store.installed_theme(id).map_err(theme_media_err)?,
                };
                match args.opt_str("output_path") {
                    Some(output_path) => {
                        args.require_confirm("export_theme with output_path")?;
                        let out = avatype_media::media::validate_output_path(
                            std::path::Path::new(&output_path),
                            &s.config.allowed_roots,
                            true,
                        )?;
                        std::fs::write(&out, format!("{}\n", theme.to_json()))?;
                        json!({"theme_id": theme.id, "output_path": out.to_string_lossy()})
                    }
                    None => json!({"theme": serde_json::to_value(&theme)?}),
                }
            }
            "gpu_status" => {
                let pref = match args.opt_str("backend") {
                    Some(v) => {
                        avatype_core::gpu::BackendPreference::parse(&v).ok_or_else(|| {
                            MediaError::InvalidArgument(format!(
                                "backend must be auto|cpu|gpu, got {v:?}"
                            ))
                        })?
                    }
                    None => avatype_core::gpu::BackendPreference::from_env(),
                };
                gpu_json(pref)
            }
            other => return Err(MediaError::InvalidArgument(format!("unknown tool {other}"))),
        })
    }

    fn resource_content(&self, uri: &str) -> Result<String, MediaError> {
        let s = &self.service;
        Ok(match uri {
            "avatype://capabilities" => serde_json::to_string_pretty(&s.capabilities())?,
            "avatype://supported-languages" => serde_json::to_string_pretty(&s.list_languages()?)?,
            "avatype://model-catalog" => serde_json::to_string_pretty(&s.list_models()?)?,
            "avatype://subtitle-formats" => serde_json::to_string_pretty(&json!({
                "export": ["srt", "vtt", "txt", "json"],
                "parse": ["srt", "vtt", "json"],
                "planned": ["ass", "ssa"],
                "profiles": ["general", "movie", "education", "short_form"],
                "cue_model": "integer milliseconds, original + optional translated text, speaker, style (ASS-ready)",
            }))?,
            "avatype://workflow/transcription" => WORKFLOW_TRANSCRIPTION.to_string(),
            "avatype://workflow/subtitle-translation" => WORKFLOW_SUBTITLE_TRANSLATION.to_string(),
            other => return Err(MediaError::NotFound(format!("unknown resource {other}"))),
        })
    }
}

const WORKFLOW_TRANSCRIPTION: &str = "\
High-level transcription workflow (no FFmpeg/temp internals needed):
1. inspect_media(path) — check streams and audio tracks.
2. list_models / get_model_status — ensure a pack for the language is installed; download_model if needed (pinned manifest, verified).
3. transcribe_media(path, language, audio_track) — returns a job id.
4. Poll get_job_status(job_id) until succeeded; result has transcript_id and subtitle_id.
5. get_transcript / get_subtitles to read results; export_subtitles(format=srt) to write a file (confirm=true with an explicit output_path).
If FFmpeg is missing, tools return a typed ffmpeg_missing error with per-OS install instructions: show them to the user and ask before installing anything; AvaType never installs it automatically. WAV files transcribe without FFmpeg.";

const WORKFLOW_SUBTITLE_TRANSLATION: &str = "\
Subtitle translation workflow:
1. Transcribe first (see avatype://workflow/transcription) to get a subtitle_id.
2. Translation is disabled by default. Use translate_subtitles only with a provider the user explicitly configured; external providers need confirm_external_translation=true after the user authorizes sending subtitle text off-device.
3. Poll the job; the result is a new subtitle_id with identical cue ids/timings and translated text.
4. export_subtitles(format=srt, bilingual=true) for bilingual output, or mux_subtitles to embed into the video (confirm=true).";

fn prompt_defs() -> Vec<Prompt> {
    let arg = |name: &str, desc: &str, required: bool| {
        PromptArgument::new(name)
            .with_description(desc)
            .with_required(required)
    };
    vec![
        Prompt::new(
            "transcribe_media",
            Some("Transcribe a media file offline with AvaType"),
            Some(vec![
                arg("path", "Media file path", true),
                arg("language", "Language code or auto", false),
            ]),
        ),
        Prompt::new(
            "create_movie_subtitles",
            Some("Create movie-profile subtitles for a video"),
            Some(vec![
                arg("path", "Video file path", true),
                arg("language", "Language code or auto", false),
            ]),
        ),
        Prompt::new(
            "translate_subtitles",
            Some("Translate existing subtitles with a user-configured provider"),
            Some(vec![
                arg("subtitle_id", "Subtitle id", true),
                arg("target_language", "Target language code", true),
            ]),
        ),
        Prompt::new(
            "create_bilingual_subtitles",
            Some("Transcribe, translate and export bilingual subtitles"),
            Some(vec![
                arg("path", "Media file path", true),
                arg("source_language", "Source language or auto", false),
                arg("target_language", "Target language code", true),
            ]),
        ),
        Prompt::new(
            "transcribe_meeting",
            Some("Transcribe a meeting recording into a readable transcript"),
            Some(vec![
                arg("path", "Recording path", true),
                arg("language", "Language code or auto", false),
            ]),
        ),
    ]
}

fn prompt_text(name: &str, args: &Map<String, Value>) -> Result<String, MediaError> {
    // Required prompt arguments must actually be present; silently
    // substituting "" would hand the client a broken instruction.
    for def in prompt_defs() {
        if def.name == name {
            for arg in def.arguments.unwrap_or_default() {
                if arg.required == Some(true)
                    && args
                        .get(&arg.name)
                        .and_then(|v| v.as_str())
                        .is_none_or(|s| s.is_empty())
                {
                    return Err(MediaError::InvalidArgument(format!(
                        "prompt {name} requires a non-empty {:?} argument",
                        arg.name
                    )));
                }
            }
        }
    }
    let get = |k: &str| {
        args.get(k)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    Ok(match name {
        "transcribe_media" => format!(
            "Use AvaType MCP tools to transcribe {} (language: {}). First inspect_media, check the model pack is installed, then transcribe_media and poll get_job_status. Report the transcript text and any typed errors (e.g. ffmpeg_missing with install instructions) honestly; do not install anything without asking the user.",
            get("path"),
            if get("language").is_empty() { "auto".into() } else { get("language") }
        ),
        "create_movie_subtitles" => format!(
            "Create movie subtitles for {} (language: {}): inspect_media, ensure model, transcribe_media with profile=movie, poll the job, then export_subtitles format=srt (ask the user before writing to an explicit output_path, confirm=true).",
            get("path"),
            if get("language").is_empty() { "auto".into() } else { get("language") }
        ),
        "translate_subtitles" => format!(
            "Translate subtitle {} to {}. Translation is disabled by default: ask the user which provider they configured; external providers require their explicit authorization (confirm_external_translation=true). Then translate_subtitles, poll, and export.",
            get("subtitle_id"),
            get("target_language")
        ),
        "create_bilingual_subtitles" => format!(
            "Create bilingual subtitles for {} (source: {}, target: {}): transcribe_media with subtitles, translate with a user-configured provider only after authorization, then export_subtitles bilingual=true format=srt.",
            get("path"),
            if get("source_language").is_empty() { "auto".into() } else { get("source_language") },
            get("target_language")
        ),
        "transcribe_meeting" => format!(
            "Transcribe the meeting recording {} (language: {}) with AvaType: inspect, ensure model, transcribe_media profile=education, poll, then summarize get_transcript. Note: speaker diarization is not available yet, so do not invent speaker labels.",
            get("path"),
            if get("language").is_empty() { "auto".into() } else { get("language") }
        ),
        other => return Err(MediaError::NotFound(format!("unknown prompt {other}"))),
    })
}

impl ServerHandler for AvaTypeMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        )
        .with_server_info(Implementation::new(self.mode.binary_name(), env!("CARGO_PKG_VERSION")))
        .with_instructions(
            "AvaType offline transcription/subtitles. Long operations return job ids; poll get_job_status. \
             FFmpeg is an optional system dependency (never bundled/auto-installed); typed errors carry install instructions to show the user. \
             Translation is disabled by default and external providers need explicit user authorization. \
             Destructive/export tools require confirm=true. \
             Themes are JSON data (validate_theme before apply_theme with confirm=true; list_theme_presets shows presets/current).",
        )
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult {
            tools: tool_defs(),
            ..Default::default()
        })
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        tool_defs().into_iter().find(|t| t.name == name)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let name = request.name.to_string();
        if self.get_tool(&name).is_none() {
            return Err(ErrorData::invalid_params(
                format!("unknown tool {name}"),
                None,
            ));
        }
        let args = Args(request.arguments.unwrap_or_default());
        // Service calls are blocking (filesystem/process); keep the async
        // runtime responsive. Long work already runs as jobs.
        let service = self.clone();
        let result = tokio::task::spawn_blocking(move || service.call(&name, args)).await;
        Ok(match result {
            Ok(Ok(value)) => CallToolResult::structured(value).into(),
            Ok(Err(e)) => CallToolResult::structured_error(json!({
                "error": {"kind": e.kind(), "message": e.to_string()}
            }))
            .into(),
            Err(join_err) => CallToolResult::structured_error(json!({
                "error": {"kind": "internal", "message": format!("tool worker failed: {join_err}")}
            }))
            .into(),
        })
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        let defs = [
            (
                "avatype://capabilities",
                "capabilities",
                "AvaType + system FFmpeg preflight capabilities",
            ),
            (
                "avatype://supported-languages",
                "supported-languages",
                "73 ASR languages and packs",
            ),
            (
                "avatype://model-catalog",
                "model-catalog",
                "38 pinned model packs",
            ),
            (
                "avatype://subtitle-formats",
                "subtitle-formats",
                "Subtitle formats and profiles",
            ),
            (
                "avatype://workflow/transcription",
                "workflow-transcription",
                "High-level transcription workflow",
            ),
            (
                "avatype://workflow/subtitle-translation",
                "workflow-subtitle-translation",
                "Subtitle translation workflow",
            ),
        ];
        Ok(ListResourcesResult {
            resources: defs
                .iter()
                .map(|(uri, name, desc)| {
                    Resource::new(*uri, *name)
                        .with_description(*desc)
                        .with_mime_type("application/json")
                })
                .collect(),
            ..Default::default()
        })
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        match self.resource_content(&request.uri) {
            Ok(text) => Ok(ReadResourceResult::new(vec![ResourceContents::text(
                text,
                request.uri.clone(),
            )
            .with_mime_type("application/json")])
            .into()),
            Err(e) => Err(ErrorData::invalid_params(e.to_string(), None)),
        }
    }

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        Ok(ListPromptsResult {
            prompts: prompt_defs(),
            ..Default::default()
        })
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, ErrorData> {
        let args = request.arguments.unwrap_or_default();
        match prompt_text(&request.name, &args) {
            Ok(text) => {
                Ok(GetPromptResult::new(vec![PromptMessage::new_text(Role::User, text)]).into())
            }
            Err(e) => Err(ErrorData::invalid_params(e.to_string(), None)),
        }
    }
}

/// Run the MCP server on stdio until the client disconnects
/// (stdin EOF), or SIGINT/SIGTERM arrives. Returns a process exit
/// code: 0 for clean shutdown (including signals), 1 on failure.
pub fn serve(service: Arc<AvaTypeService>, mode: Mode) -> i32 {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{}: failed to start runtime: {e}", mode.binary_name());
            return 1;
        }
    };
    let code = runtime.block_on(async move {
        eprintln!(
            "{} {} ready on stdio (roots: {:?}); stdout is protocol-only",
            mode.binary_name(),
            env!("CARGO_PKG_VERSION"),
            service.config.allowed_roots
        );
        if mode == Mode::McpAlias {
            eprintln!(
                "avatype-mcp is deprecated since 0.5.0; migrate the client config to: avatype-agent mcp"
            );
        }
        let server = AvaTypeMcp { service, mode };
        let running = match server.serve(rmcp::transport::stdio()).await {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: failed to serve stdio: {e}", mode.binary_name());
                return 1;
            }
        };
        tokio::select! {
            result = running.waiting() => match result {
                Ok(_) => {
                    eprintln!("{}: client disconnected, exiting cleanly", mode.binary_name());
                    0
                }
                Err(e) => {
                    eprintln!("{}: session ended with error: {e}", mode.binary_name());
                    1
                }
            },
            signal = shutdown_signal() => {
                eprintln!("{}: received {signal}, shutting down", mode.binary_name());
                0
            }
        }
    });
    // Exit directly instead of dropping the runtime: the stdio
    // transport's blocking stdin reader would otherwise keep
    // runtime shutdown waiting on a stdin that may stay open
    // after SIGTERM. Protocol output is flushed per message by
    // rmcp and diagnostics are unbuffered stderr.
    std::process::exit(code);
}

async fn shutdown_signal() -> &'static str {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut term = match signal(SignalKind::terminate()) {
            Ok(s) => s,
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
                return "SIGINT";
            }
        };
        tokio::select! {
            _ = tokio::signal::ctrl_c() => "SIGINT",
            _ = term.recv() => "SIGTERM",
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
        "SIGINT"
    }
}

// Keep ContentBlock import used across rmcp versions.
#[allow(dead_code)]
fn _content_marker() -> ContentBlock {
    ContentBlock::text("")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: Value) -> Map<String, Value> {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn strict_arg_validation() {
        // Unknown keys, wrong types, negative/fractional/overflowing
        // integers are all rejected instead of coerced or ignored.
        assert!(validate_args("list_models", &args(json!({"bogus": 1}))).is_err());
        assert!(validate_args(
            "remove_model",
            &args(json!({"pack_id": "en-fa", "confirm": "yes"}))
        )
        .is_err());
        assert!(validate_args(
            "extract_audio",
            &args(json!({"path": "a.wav", "audio_track": -1}))
        )
        .is_err());
        assert!(validate_args(
            "extract_audio",
            &args(json!({"path": "a.wav", "audio_track": 1.5}))
        )
        .is_err());
        assert!(validate_args(
            "extract_audio",
            &args(json!({"path": "a.wav", "audio_track": 4294967296u64}))
        )
        .is_err());
        assert!(validate_args("nope", &args(json!({}))).is_err());
        assert!(validate_args(
            "transcribe_media",
            &args(json!({"path": "a.mp4", "language": "fa", "create_subtitles": true}))
        )
        .is_ok());
        assert!(validate_args("list_models", &args(json!({}))).is_ok());
    }

    #[test]
    fn prompt_requires_its_arguments() {
        assert!(prompt_text("transcribe_media", &args(json!({}))).is_err());
        assert!(prompt_text("transcribe_media", &args(json!({"path": "a.mp4"}))).is_ok());
    }

    #[test]
    fn theme_tools_validate_apply_export() {
        let dir =
            std::env::temp_dir().join(format!("avatype-agent-theme-mcp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let service = AvaTypeService::new(avatype_media::ServiceConfig {
            data_dir: dir.clone(),
            model_dir: None,
            allowed_roots: vec![dir.clone()],
        })
        .unwrap();
        let mcp = AvaTypeMcp {
            service,
            mode: Mode::Agent,
        };
        let call = |name: &str, v: Value| mcp.call(name, Args(args(v)));

        let listed = call("list_theme_presets", json!({})).unwrap();
        assert_eq!(listed["presets"].as_array().unwrap().len(), 3);
        assert_eq!(listed["current"]["id"], "pure-black");

        // Invalid theme: valid=false with the specific error, no throw.
        let bad = call("validate_theme", json!({"theme": {"schemaVersion": 1}})).unwrap();
        assert_eq!(bad["valid"], false);
        assert!(bad["error"].as_str().unwrap().contains("missing"));

        // A preset exported, renamed, validates and applies as custom.
        let exported = call("export_theme", json!({"id": "pure-black"})).unwrap();
        let mut custom = exported["theme"].clone();
        custom["id"] = "agent-made".into();
        custom["name"] = "Agent Made".into();
        let ok = call("validate_theme", json!({"theme": custom.clone()})).unwrap();
        assert_eq!(ok["valid"], true);
        // Apply needs confirm and exactly one source.
        assert!(call("apply_theme", json!({"theme": custom.clone()})).is_err());
        assert!(call(
            "apply_theme",
            json!({"theme": custom.clone(), "preset_id": "light", "confirm": true})
        )
        .is_err());
        let applied = call("apply_theme", json!({"theme": custom, "confirm": true})).unwrap();
        assert_eq!(applied["applied"]["id"], "agent-made");
        let current = call("export_theme", json!({})).unwrap();
        assert_eq!(current["theme"]["id"], "agent-made");
        // Invalid apply leaves current untouched.
        assert!(call(
            "apply_theme",
            json!({"theme": {"schemaVersion": 1}, "confirm": true})
        )
        .is_err());
        let current = call("export_theme", json!({"id": "current"})).unwrap();
        assert_eq!(current["theme"]["id"], "agent-made");
        // Export to a path inside the root needs confirm.
        let out = dir.join("theme-out.json");
        assert!(call(
            "export_theme",
            json!({"output_path": out.to_string_lossy()})
        )
        .is_err());
        call(
            "export_theme",
            json!({"output_path": out.to_string_lossy(), "confirm": true}),
        )
        .unwrap();
        assert!(theme::parse_theme(&std::fs::read(&out).unwrap()).is_ok());
        // Path traversal outside the root is refused.
        assert!(call(
            "export_theme",
            json!({"output_path": "/tmp/avatype-theme-escape.json", "confirm": true})
        )
        .is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tool_surface_is_32_tools_6_resources_5_prompts() {
        assert_eq!(tool_defs().len(), 32);
        assert_eq!(prompt_defs().len(), 5);
        for tool in tool_defs() {
            assert!(
                arg_spec(&tool.name).is_some(),
                "no arg spec for {}",
                tool.name
            );
        }
    }
}
