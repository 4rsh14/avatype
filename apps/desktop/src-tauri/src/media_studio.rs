//! Desktop Media Studio + MCP settings commands over the shared
//! avatype-media service layer (same implementation as CLI/MCP).
//! FFmpeg is an optional system dependency: preflight status and
//! install instructions are surfaced, never auto-installed.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use avatype_media::media::MediaTools;
use avatype_media::service::PipelineRequest;
use avatype_media::subtitles::{Cue, SubtitleDocument, SubtitleFormat};
use avatype_media::{AvaTypeService, ServiceConfig};
use serde::Serialize;

fn service() -> Result<Arc<AvaTypeService>, String> {
    static SERVICE: OnceLock<Result<Arc<AvaTypeService>, String>> = OnceLock::new();
    SERVICE
        .get_or_init(|| {
            AvaTypeService::new(ServiceConfig::local_default()).map_err(|e| e.to_string())
        })
        .clone()
}

#[derive(Serialize)]
pub struct JobDto {
    id: String,
    kind: String,
    status: String,
    stage: String,
    progress: Option<f64>,
    error: Option<String>,
}

fn job_dto(job: &avatype_media::jobs::Job) -> JobDto {
    JobDto {
        id: job.id.clone(),
        kind: job.kind.name().to_string(),
        status: format!("{:?}", job.status).to_lowercase(),
        stage: job.stage.clone(),
        progress: job.progress,
        error: job.error.clone(),
    }
}

#[tauri::command]
pub fn media_inspect(path: String) -> Result<serde_json::Value, String> {
    let info = service()?.inspect_media(&path).map_err(|e| e.to_string())?;
    serde_json::to_value(info).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn media_ffmpeg_status() -> Result<serde_json::Value, String> {
    serde_json::to_value(MediaTools::preflight()).map_err(|e| e.to_string())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn media_start_transcription(
    path: String,
    audio_track: Option<u32>,
    language: String,
    pack_id: Option<String>,
    profile: String,
    target_language: Option<String>,
    translation_provider: String,
    translation_endpoint: Option<String>,
    translation_model: Option<String>,
    translation_api_key_env: Option<String>,
    confirm_external_translation: bool,
) -> Result<serde_json::Value, String> {
    // Provider config is only forwarded for the provider it belongs
    // to. The API key itself is never collected, logged or stored:
    // the UI sends only the NAME of an environment variable, and
    // the media layer reads the key from the process environment
    // at call time. Consent is per job, from the UI checkbox; the
    // service layer still refuses external endpoints without it.
    let external = translation_provider == "openai_compatible";
    let clean = |v: Option<String>| v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let api_key_env =
        if external {
            match clean(translation_api_key_env) {
                Some(name)
                    if name.bytes().enumerate().all(|(i, b)| {
                        b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit())
                    }) =>
                {
                    Some(name)
                }
                Some(_) => return Err(
                    "API key environment variable name must look like AVATYPE_TRANSLATION_API_KEY"
                        .into(),
                ),
                None => None,
            }
        } else {
            None
        };
    let request = PipelineRequest {
        path,
        audio_track,
        language: if language.is_empty() {
            "auto".into()
        } else {
            language
        },
        pack_id,
        profile,
        create_subtitles: true,
        target_language: target_language.filter(|s| !s.is_empty()),
        translation_provider,
        translation_endpoint: external.then(|| clean(translation_endpoint)).flatten(),
        translation_model: external.then(|| clean(translation_model)).flatten(),
        translation_api_key_env: api_key_env,
        confirm_external_translation: external && confirm_external_translation,
        ..Default::default()
    };
    let job = service()?
        .submit_pipeline(request)
        .map_err(|e| e.to_string())?;
    Ok(serde_json::json!({"job_id": job.id}))
}

#[tauri::command]
pub fn media_job_status(job_id: String) -> Result<JobDto, String> {
    let job = service()?.job_status(&job_id).map_err(|e| e.to_string())?;
    Ok(job_dto(&job))
}

#[tauri::command]
pub fn media_cancel_job(job_id: String) -> Result<JobDto, String> {
    let job = service()?.cancel_job(&job_id).map_err(|e| e.to_string())?;
    Ok(job_dto(&job))
}

#[tauri::command]
pub fn media_job_result(job_id: String) -> Result<serde_json::Value, String> {
    let service = service()?;
    let job = service.job_status(&job_id).map_err(|e| e.to_string())?;
    let result = job
        .result
        .clone()
        .ok_or_else(|| "job has no result yet".to_string())?;
    let transcript_id = result["transcript_id"]
        .as_str()
        .ok_or("job result has no transcript_id")?;
    let transcript = service
        .get_transcript(transcript_id)
        .map_err(|e| e.to_string())?;
    // Prefer translated subtitles when the pipeline produced them.
    let subtitle_id = result["translated_subtitle_id"]
        .as_str()
        .or_else(|| result["subtitle_id"].as_str());
    let cues = match subtitle_id {
        Some(id) => service
            .get_subtitles(id)
            .map(|s| serde_json::to_value(s.document.cues).unwrap_or_default())
            .map_err(|e| e.to_string())?,
        None => serde_json::json!([]),
    };
    Ok(serde_json::json!({
        "transcript": transcript.text,
        "language": transcript.language,
        "transcript_id": transcript.id,
        "subtitle_id": subtitle_id,
        "cues": cues,
    }))
}

#[tauri::command]
pub fn media_export_subtitles(
    cues: Vec<Cue>,
    format: String,
    output_path: String,
    bilingual: bool,
    overwrite: bool,
) -> Result<serde_json::Value, String> {
    let format = SubtitleFormat::parse(&format).map_err(|e| e.to_string())?;
    let has_translated = cues.iter().any(|c| c.translated.is_some());
    let document = SubtitleDocument {
        language: "und".into(),
        translated_language: has_translated.then(|| "und".to_string()),
        cues,
    };
    // No silent overwrite: the UI calls with overwrite=false first;
    // an existing file comes back as a structured `output_exists`
    // result so the UI can ask, and only a confirmed retry passes
    // overwrite=true.
    match service()?.export_document(
        &document,
        "general",
        format,
        Some(&output_path),
        bilingual,
        overwrite,
    ) {
        Ok(out) => Ok(serde_json::json!({
            "status": "written",
            "output_path": out.to_string_lossy(),
        })),
        Err(e) if e.kind() == "output_exists" => Ok(serde_json::json!({
            "status": "output_exists",
            "output_path": output_path,
            "message": e.to_string(),
        })),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn media_mux_subtitles(
    input_path: String,
    subtitle_path: String,
    output_path: String,
    language: String,
    overwrite: bool,
) -> Result<serde_json::Value, String> {
    let service = service()?;
    // overwrite comes from the UI's explicit mux confirmation; it
    // is never assumed here.
    let job = service
        .submit_mux(
            &input_path,
            &subtitle_path,
            &output_path,
            if language.is_empty() {
                "und"
            } else {
                &language
            },
            overwrite,
        )
        .map_err(|e| e.to_string())?;
    let done = avatype_media::service::wait_for_job(
        &service,
        &job.id,
        std::time::Duration::from_secs(3600),
    )
    .map_err(|e| e.to_string())?;
    if done.status != avatype_media::jobs::JobStatus::Succeeded {
        return Err(done
            .error
            .unwrap_or_else(|| format!("mux job ended {:?}", done.status)));
    }
    Ok(serde_json::json!({"output_path": output_path}))
}

fn find_mcp_executable() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    // 0.5.0: prefer the standalone avatype-agent binary; the
    // deprecated avatype-mcp alias keeps working as fallback.
    let candidates = [
        dir.join("avatype-agent"),
        dir.join("avatype-agent.exe"),
        dir.join("../avatype-agent"),
        dir.join("../../avatype-agent"),
        dir.join("avatype-mcp"),
        dir.join("avatype-mcp.exe"),
        dir.join("../avatype-mcp"),
        dir.join("../../avatype-mcp"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

#[tauri::command]
pub fn mcp_status() -> Result<serde_json::Value, String> {
    let found = find_mcp_executable();
    let path = found
        .as_ref()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "avatype-agent".to_string());
    let ffmpeg = MediaTools::preflight();
    let ffmpeg_note = if ffmpeg.present && ffmpeg.version_ok {
        format!(
            "System FFmpeg detected: {}",
            ffmpeg.version.as_deref().unwrap_or("")
        )
    } else {
        format!(
            "System FFmpeg not ready (media features except WAV need it; AvaType never installs it automatically): {}",
            avatype_media::media::install_instructions_text()
        )
    };
    Ok(serde_json::json!({
        "executable_path": found.as_ref().map(|p| p.to_string_lossy().to_string()),
        "exists": found.is_some(),
        "config_snippet": format!(
            "{{\n  \"mcpServers\": {{\n    \"avatype\": {{\n      \"command\": \"{path}\",\n      \"args\": [{args}]\n    }}\n  }}\n}}",
            args = if path.contains("avatype-mcp") {
                "\"--root\", \"/path/to/your/media\"".to_string()
            } else {
                "\"mcp\", \"--root\", \"/path/to/your/media\"".to_string()
            }
        ),
        "notes": format!(
            "Optional and off by default. Your MCP client launches avatype-agent (mcp subcommand; avatype-mcp alias still works) over STDIO; \
             there is no daemon, listener or polling, and it exits on disconnect. \
             AvaType never edits other apps' configs. Remove the config entry to disable. {ffmpeg_note}"
        ),
    }))
}
