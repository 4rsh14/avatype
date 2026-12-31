//! Media/subtitle/job CLI commands over the shared service layer.
//! FFmpeg is an optional system dependency: `doctor` reports the
//! preflight and install instructions; nothing is auto-installed.

use std::sync::Arc;
use std::time::Duration;

use avatype_media::media::MediaTools;
use avatype_media::service::{job_to_json, wait_for_job, PipelineRequest};
use avatype_media::subtitles::SubtitleFormat;
use avatype_media::{AvaTypeService, ServiceConfig};

type BoxResult = Result<(), Box<dyn std::error::Error>>;

fn service() -> Result<Arc<AvaTypeService>, Box<dyn std::error::Error>> {
    Ok(AvaTypeService::new(ServiceConfig::local_default())?)
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}

fn has(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

pub fn doctor_ffmpeg() {
    let status = MediaTools::preflight();
    println!("\nFFmpeg (optional system dependency, not bundled):");
    if status.present {
        println!(
            "  ffmpeg:  {}",
            status.ffmpeg_path.as_deref().unwrap_or("?")
        );
        println!(
            "  ffprobe: {}",
            status.ffprobe_path.as_deref().unwrap_or("?")
        );
        println!("  version: {}", status.version.as_deref().unwrap_or("?"));
        println!(
            "  version_ok: {} (minimum {})",
            status.version_ok, status.minimum_version
        );
        println!(
            "  supported extensions (probed): {}",
            status.supported_extensions.join(", ")
        );
        println!("  encoders (probed): {}", status.encoders.join(", "));
    } else {
        println!("  NOT FOUND — media features (except WAV) need system FFmpeg.");
        println!("  Core voice typing and WAV transcription work without it.");
        if let Some(err) = &status.error {
            println!("  {err}");
        }
        println!(
            "  Install it yourself (AvaType never installs it automatically):\n{}",
            avatype_media::media::install_instructions_text()
        );
    }
}

pub fn inspect(args: &[String]) -> BoxResult {
    let path = args.get(2).ok_or("usage: avatype inspect <media-file>")?;
    let info = service()?.inspect_media(path)?;
    println!("{}", serde_json::to_string_pretty(&info)?);
    Ok(())
}

pub fn transcribe_media(args: &[String]) -> BoxResult {
    let path = args
        .get(2)
        .ok_or("usage: avatype transcribe-media <file> [--lang fa|en|auto] [--pack id] [--track N] [--profile general|movie|education|short_form] [--workers N] [--engine-threads N] [--no-vad] [--vad-threshold-factor F] [--vad-pad-ms N] [--vad-merge-gap-ms N] [--max-segment-s N] [--context-ms N] [--inner-vad-threshold F] [--inner-vad-model] [--no-keep-pauses] [--no-recovery] [--no-normalize-gain] [--target-lang code --provider mock|openai_compatible]")?
        .clone();
    const KNOWN: &[&str] = &[
        "--track",
        "--lang",
        "--pack",
        "--profile",
        "--no-subtitles",
        "--target-lang",
        "--provider",
        "--translation-endpoint",
        "--translation-model",
        "--translation-api-key-env",
        "--confirm-external-translation",
        "--workers",
        "--engine-threads",
        "--no-vad",
        "--vad-threshold-factor",
        "--vad-pad-ms",
        "--vad-merge-gap-ms",
        "--max-segment-s",
        "--context-ms",
        "--inner-vad-threshold",
        "--inner-vad-model",
        "--no-keep-pauses",
        "--no-recovery",
        "--normalize-gain",
        "--no-normalize-gain",
    ];
    for arg in &args[3..] {
        if arg.starts_with("--") && !KNOWN.contains(&arg.as_str()) {
            return Err(format!("unknown flag {arg} (see usage)").into());
        }
    }
    let request = PipelineRequest {
        path,
        audio_track: flag(args, "--track").and_then(|v| v.parse().ok()),
        language: flag(args, "--lang").unwrap_or_else(|| "auto".into()),
        pack_id: flag(args, "--pack"),
        profile: flag(args, "--profile").unwrap_or_else(|| "general".into()),
        create_subtitles: !has(args, "--no-subtitles"),
        target_language: flag(args, "--target-lang"),
        translation_provider: flag(args, "--provider").unwrap_or_else(|| "none".into()),
        translation_endpoint: flag(args, "--translation-endpoint"),
        translation_model: flag(args, "--translation-model"),
        translation_api_key_env: flag(args, "--translation-api-key-env"),
        confirm_external_translation: has(args, "--confirm-external-translation"),
        terminology: Default::default(),
        workers: flag(args, "--workers").and_then(|v| v.parse().ok()),
        engine_threads: flag(args, "--engine-threads").and_then(|v| v.parse().ok()),
        vad_skip_silence: !has(args, "--no-vad"),
        vad_threshold_factor: flag(args, "--vad-threshold-factor").and_then(|v| v.parse().ok()),
        vad_pad_ms: flag(args, "--vad-pad-ms").and_then(|v| v.parse().ok()),
        vad_merge_gap_ms: flag(args, "--vad-merge-gap-ms").and_then(|v| v.parse().ok()),
        max_segment_s: flag(args, "--max-segment-s").and_then(|v| v.parse().ok()),
        context_ms: flag(args, "--context-ms").and_then(|v| v.parse().ok()),
        inner_vad_threshold: flag(args, "--inner-vad-threshold").and_then(|v| v.parse().ok()),
        inner_vad_model: has(args, "--inner-vad-model"),
        keep_pauses: !has(args, "--no-keep-pauses"),
        recovery: !has(args, "--no-recovery"),
        normalize_gain: !has(args, "--no-normalize-gain"),
    };
    let service = service()?;
    let job = service.submit_pipeline(request)?;
    eprintln!("job {} started", job.id);
    let done = wait_for_job(&service, &job.id, Duration::from_secs(6 * 3600))?;
    println!("{}", serde_json::to_string_pretty(&job_to_json(&done))?);
    if done.status != avatype_media::jobs::JobStatus::Succeeded {
        return Err(format!(
            "job {} ended {:?}: {}",
            done.id,
            done.status,
            done.error.unwrap_or_default()
        )
        .into());
    }
    Ok(())
}

pub fn export_subtitles(args: &[String]) -> BoxResult {
    let subtitle_id = args
        .get(2)
        .ok_or("usage: avatype export-subtitles <subtitle-id> [--format srt|vtt|txt|json] [--out path] [--bilingual]")?;
    let service = service()?;
    let stored = service.get_subtitles(subtitle_id)?;
    let format = SubtitleFormat::parse(flag(args, "--format").as_deref().unwrap_or("srt"))?;
    let out = service.export_subtitles(
        &stored,
        format,
        flag(args, "--out").as_deref(),
        has(args, "--bilingual"),
        has(args, "--overwrite"),
    )?;
    println!("{}", out.display());
    Ok(())
}

pub fn jobs(args: &[String]) -> BoxResult {
    let service = service()?;
    match args.get(2).map(|s| s.as_str()) {
        Some("list") | None => {
            for job in service.list_jobs() {
                println!(
                    "{} {:?} {:?} {} progress={}",
                    job.id,
                    job.kind,
                    job.status,
                    job.stage,
                    job.progress
                        .map(|p| format!("{:.0}%", p * 100.0))
                        .unwrap_or_else(|| "-".into())
                );
            }
        }
        Some("status") => {
            let id = args.get(3).ok_or("usage: avatype jobs status <job-id>")?;
            println!(
                "{}",
                serde_json::to_string_pretty(&job_to_json(&service.job_status(id)?))?
            );
        }
        Some("cancel") => {
            let id = args.get(3).ok_or("usage: avatype jobs cancel <job-id>")?;
            println!(
                "{}",
                serde_json::to_string_pretty(&job_to_json(&service.cancel_job(id)?))?
            );
        }
        Some("retry") => {
            let id = args.get(3).ok_or("usage: avatype jobs retry <job-id>")?;
            println!(
                "{}",
                serde_json::to_string_pretty(&job_to_json(&service.retry_job(id)?))?
            );
        }
        Some(other) => return Err(format!("unknown jobs subcommand {other}").into()),
    }
    Ok(())
}

pub fn mcp_info() -> BoxResult {
    let exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("avatype-agent")))
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "avatype-agent".into());
    println!(
        "AvaType's agent is an optional separate STDIO binary (off by default,\n\
         no daemon/listener; your MCP client launches it). AvaType never edits\n\
         other apps' configs — add this to your client's MCP config yourself:\n\n\
         {{\n  \"mcpServers\": {{\n    \"avatype\": {{\n      \"command\": \"{exe}\",\n      \"args\": [\"mcp\", \"--root\", \"/path/to/your/media\"]\n    }}\n  }}\n}}\n\n\
         (Pre-0.5.0 configs using the deprecated avatype-mcp binary keep working.)\n\
         Remove that entry to disable it. Filesystem access is limited to --root dirs."
    );
    Ok(())
}
