//! Command-line surface of `avatype-agent` (and, for the legacy
//! bare invocation, of the `avatype-mcp` alias).
//!
//! Output contract (documented in docs/en/agent.md):
//! - Human mode: results on stdout, progress/diagnostics on stderr.
//! - `--json`: exactly one JSON object on stdout,
//!   `{"schema":"avatype-agent/v1","command":<name>,"data":...}`;
//!   errors as `{"schema":"avatype-agent/v1","error":{"code":...,
//!   "message":...}}` on stderr. `code` values are the stable
//!   `MediaError::kind()` strings plus `usage`.
//! - Exit codes: 0 success, 2 usage/invalid argument, 1 other
//!   runtime failure. MCP serving returns 0 on clean disconnect
//!   and on SIGINT/SIGTERM.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use avatype_core::format::{format_text, FormatProfile, Intent};
use avatype_core::gpu::{self, BackendPreference, Workload};
use avatype_core::theme::{self, Theme, ThemeError, ThemeStore};
use avatype_media::error::MediaError;
use avatype_media::jobs::JobStatus;
use avatype_media::service::{job_to_json, wait_for_job, PipelineRequest};
use avatype_media::AvaTypeService;
use serde_json::{json, Value};

use crate::config::{self, Overrides, Resolved};
use crate::{mcp, Mode, VERSION};

#[derive(Debug)]
struct AgentError {
    code: String,
    message: String,
    exit: i32,
}

impl From<MediaError> for AgentError {
    fn from(e: MediaError) -> Self {
        let exit = if e.kind() == "invalid_argument" { 2 } else { 1 };
        AgentError {
            code: e.kind().to_string(),
            message: e.to_string(),
            exit,
        }
    }
}

fn usage_err(message: impl Into<String>) -> AgentError {
    AgentError {
        code: "usage".into(),
        message: message.into(),
        exit: 2,
    }
}

type AgentResult<T> = Result<T, AgentError>;

const AGENT_HELP: &str = "\
avatype-agent — AvaType standalone agent (CLI + MCP over STDIO, no GUI/daemon/listener)

USAGE:
  avatype-agent [--json] [--config <path>] [--data-dir <dir>] [--model-dir <dir>]
                [--root <dir>]... <command> [args]

COMMANDS:
  mcp | serve              Serve MCP over stdin/stdout (roots default to cwd)
  transcribe <file>        Transcribe audio/video offline (waits for the job)
      [--lang fa|en|auto] [--pack <id>] [--track <n>]
      [--profile general|movie|education|short_form] [--subtitles] [--no-wait]
      [--workers <n>] [--engine-threads <n>] [--no-vad]
      [--vad-threshold-factor <f>] [--vad-pad-ms <n>] [--context-ms <n>]
      [--inner-vad-threshold <f>] [--inner-vad-model] [--no-keep-pauses]
      [--no-recovery] [--no-normalize-gain]
  inspect <file>           Media format/duration/streams (needs system FFmpeg)
  languages                List supported languages and model packs
  format [--intent <i>] [--stdin | <text...>]
                           Intent-aware local formatting (no LLM);
                           intents: casual|formal|email|technical_report|
                           notes|bullets|numbered_list|summary|verbatim|prose
                           (default: detect; verbatim is byte-identical)
  registry [--language <code>]
                           Multilingual pack registry / language availability
  models list              List model packs with install status
  models status <pack>     Per-file integrity status of one pack
  models download <pack>   Download a pack (pinned manifest, SHA-256 verified)
  models delete <pack> --confirm
                           Remove an installed pack (shared assets kept)
  translate [--from fa] [--to en] [--engine auto|tinytranslate|bergamot]
            [--beam 1..4] [--stdin | <text...>]
                           Offline translation of text, any pair among
                           the 73 speech languages (TinyTranslate
                           primary any-to-any; Bergamot fa<->en is the
                           light/fast fallback; auto prefers installed
                           TinyTranslate). --stdin: one segment/line.
  translate status         Engines, install state, storage, coverage
                           (speech 73; TinyTranslate 82 any-to-any;
                           Bergamot pinned fa<->en)
  translate download [--from fa] [--to en] [--engine ...]
                           Download+verify one direction (consent is
                           this command; SHA-256 pinned; shared
                           TinyTranslate files are fetched once)
  translate delete [--from fa] [--to en] [--engine ...] --confirm
                           Remove one downloaded direction
                           (shared files other directions need stay)
  status | doctor          Version, config paths, FFmpeg preflight, models
  gpu [--backend auto|cpu|gpu]
                           Detected GPUs, Vulkan loader, chosen ASR backend
                           (detection only in this build: transcription
                           stays CPU; see docs/en/gpu.md). Preference also
                           via AVATYPE_BACKEND=auto|cpu|gpu
  gpu bench [--rows N] [--cols N] [--inner N] [--iters N]
                           Time the CPU reference quantized-linear kernel
                           (the GPU kernel spec) + report detection
  config show              Effective configuration and where it came from
  config path              Default config file path
  theme list               Presets (pure-black default, soft-dark, light),
                           installed custom themes, current selection
  theme current            Currently applied theme
  theme validate <file>    Validate a theme JSON file (format v1: roles,
                           hex, WCAG contrast, recording distinctness)
  theme apply <preset-id|file|custom-id>
                           Apply a preset or import+apply a theme file
                           (invalid files leave the current theme untouched)
  theme export [preset-id|custom-id|current] [--output <file>] [--force]
                           Export a theme as JSON (default: current)
  jobs list                Recent jobs
  jobs status <job-id>     One job's status/result
  jobs cancel <job-id>     Cancel a running job
  jobs retry <job-id>      Retry a failed/cancelled/interrupted job
  version                  Print version

GLOBAL FLAGS (may appear before or after the command):
  --json                   Machine-readable output (schema avatype-agent/v1)
  --config <path>          Config file (JSON; see docs/en/agent.md)
  --data-dir <dir>         Data directory (transcripts/subtitles/jobs)
  --model-dir <dir>        Model directory
  --root <dir>             Restrict filesystem access to this root (repeatable;
                           MCP default: current directory, CLI default: none)
  -h, --help               This help
  -V, --version            Print version

Precedence: flags > environment > config file > defaults.
Exit codes: 0 ok, 2 usage/invalid argument, 1 runtime failure.
FFmpeg/FFprobe are optional system dependencies, never bundled.
";

const ALIAS_HELP: &str = "\
avatype-mcp — AvaType MCP server (STDIO) [DEPRECATED since 0.5.0]

Usage: avatype-mcp [--root <dir>]... [--data-dir <dir>] [--model-dir <dir>]
                   [--config <path>]

An MCP client launches this process and speaks MCP over stdin/stdout.
Filesystem access is restricted to --root dirs (default: current
directory; or AVATYPE_AGENT_ROOTS / legacy AVATYPE_MCP_ROOTS path
list). Diagnostics go to stderr; stdout is protocol-only.

Migration: point the client at `avatype-agent mcp` instead (same
tools/resources/prompts). This alias keeps working in 0.5.0.
";

struct Parsed {
    json: bool,
    overrides: Overrides,
    command: Vec<String>,
}

/// Extract global flags wherever they appear; everything else is the
/// command + its arguments, in order.
fn parse_global(args: &[String]) -> AgentResult<Parsed> {
    let mut parsed = Parsed {
        json: false,
        overrides: Overrides::default(),
        command: Vec::new(),
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut take_value = |flag: &str| -> AgentResult<String> {
            iter.next()
                .cloned()
                .ok_or_else(|| usage_err(format!("{flag} needs a value")))
        };
        match arg.as_str() {
            "--json" => parsed.json = true,
            "--config" => {
                parsed.overrides.config_path = Some(PathBuf::from(take_value("--config")?))
            }
            "--data-dir" => {
                parsed.overrides.data_dir = Some(PathBuf::from(take_value("--data-dir")?))
            }
            "--model-dir" => {
                parsed.overrides.model_dir = Some(PathBuf::from(take_value("--model-dir")?))
            }
            "--root" => parsed
                .overrides
                .roots
                .push(PathBuf::from(take_value("--root")?)),
            _ => parsed.command.push(arg.clone()),
        }
    }
    Ok(parsed)
}

fn flag_value<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].as_str())
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

/// Reject unknown `--flags` in a subcommand instead of ignoring a
/// typo (e.g. `--confrim` must not look like a successful delete).
/// First positional argument, skipping flags and the values of
/// flags that take one (`transcribe --lang fa file.wav` must not
/// mistake `fa` for the file).
fn positional<'a>(args: &'a [String], value_flags: &[&str]) -> Option<&'a str> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if value_flags.contains(&arg.as_str()) {
            iter.next();
        } else if !arg.starts_with("--") {
            return Some(arg.as_str());
        }
    }
    None
}

fn reject_unknown_flags(args: &[String], allowed: &[&str]) -> AgentResult<()> {
    for arg in args {
        if arg.starts_with("--") && !allowed.contains(&arg.as_str()) {
            return Err(usage_err(format!("unknown flag {arg} (try --help)")));
        }
    }
    Ok(())
}

struct Output {
    json: bool,
    command: &'static str,
}

impl Output {
    fn emit(&self, data: Value, human: String) {
        if self.json {
            println!(
                "{}",
                json!({"schema": "avatype-agent/v1", "command": self.command, "data": data})
            );
        } else {
            print!("{human}");
            if !human.ends_with('\n') {
                println!();
            }
        }
    }
}

fn service(resolved: &Resolved) -> AgentResult<Arc<AvaTypeService>> {
    // Rebuild ServiceConfig (avatype-media type has no Clone).
    let cfg = avatype_media::ServiceConfig {
        data_dir: resolved.service.data_dir.clone(),
        model_dir: resolved.service.model_dir.clone(),
        allowed_roots: resolved.service.allowed_roots.clone(),
    };
    Ok(AvaTypeService::new(cfg)?)
}

fn resolve(mode: Mode, parsed: &Parsed, for_mcp: bool) -> AgentResult<Resolved> {
    Ok(config::resolve(mode, &parsed.overrides, for_mcp)?)
}

/// Entry point for both binaries. `args` excludes argv[0].
pub fn run(mode: Mode, args: &[String]) -> i32 {
    let json_requested = args.iter().any(|a| a == "--json");
    match run_inner(mode, args) {
        Ok(code) => code,
        Err(e) => {
            if json_requested {
                eprintln!(
                    "{}",
                    json!({"schema": "avatype-agent/v1",
                           "error": {"code": e.code, "message": e.message}})
                );
            } else {
                eprintln!("{}: error[{}]: {}", mode.binary_name(), e.code, e.message);
            }
            e.exit
        }
    }
}

fn run_inner(mode: Mode, args: &[String]) -> AgentResult<i32> {
    // Legacy alias contract first: bare avatype-mcp (or only legacy
    // flags) serves MCP. --help/--version keep their old meaning.
    if mode == Mode::McpAlias {
        if has_flag(args, "--help") || has_flag(args, "-h") {
            print!("{ALIAS_HELP}");
            return Ok(0);
        }
        if has_flag(args, "--version") || has_flag(args, "-V") {
            println!("avatype-mcp {VERSION} (deprecated alias of avatype-agent)");
            return Ok(0);
        }
    }

    let parsed = parse_global(args)?;
    let cmd: Vec<&str> = parsed.command.iter().map(|s| s.as_str()).collect();

    if mode == Mode::McpAlias && (cmd.is_empty() || cmd == ["mcp"] || cmd == ["serve"]) {
        let resolved = resolve(mode, &parsed, true)?;
        let svc = service(&resolved)?;
        return Ok(mcp::serve(svc, mode));
    }
    if mode == Mode::McpAlias {
        return Err(usage_err(
            "avatype-mcp only serves MCP; use avatype-agent for CLI commands (try avatype-mcp --help)",
        ));
    }

    match cmd.first().copied() {
        None | Some("help") | Some("--help") | Some("-h") => {
            print!("{AGENT_HELP}");
            Ok(0)
        }
        Some("version") | Some("--version") | Some("-V") => {
            let out = Output {
                json: parsed.json,
                command: "version",
            };
            out.emit(
                json!({"name": "avatype-agent", "version": VERSION}),
                format!("avatype-agent {VERSION}\n"),
            );
            Ok(0)
        }
        Some("mcp") | Some("serve") => {
            reject_unknown_flags(&parsed.command[1..], &[])?;
            let resolved = resolve(mode, &parsed, true)?;
            let svc = service(&resolved)?;
            Ok(mcp::serve(svc, mode))
        }
        Some("transcribe") => cmd_transcribe(mode, &parsed),
        Some("inspect") => cmd_inspect(mode, &parsed),
        Some("languages") => cmd_languages(mode, &parsed),
        Some("format") => cmd_format(&parsed),
        Some("registry") => cmd_registry(mode, &parsed),
        Some("models") => cmd_models(mode, &parsed),
        Some("translate") => cmd_translate(mode, &parsed),
        Some("status") | Some("doctor") => cmd_status(mode, &parsed),
        Some("gpu") => cmd_gpu(&parsed),
        Some("config") => cmd_config(mode, &parsed),
        Some("theme") => cmd_theme(mode, &parsed),
        Some("jobs") => cmd_jobs(mode, &parsed),
        Some(other) => Err(usage_err(format!(
            "unknown command {other:?} (try avatype-agent --help)"
        ))),
    }
}

fn cmd_transcribe(mode: Mode, parsed: &Parsed) -> AgentResult<i32> {
    let args = &parsed.command[1..];
    reject_unknown_flags(
        args,
        &[
            "--lang",
            "--pack",
            "--track",
            "--profile",
            "--subtitles",
            "--no-wait",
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
            "--no-normalize-gain",
        ],
    )?;
    for flag in [
        "--lang",
        "--pack",
        "--track",
        "--profile",
        "--workers",
        "--engine-threads",
        "--vad-threshold-factor",
        "--vad-pad-ms",
        "--vad-merge-gap-ms",
        "--max-segment-s",
        "--context-ms",
        "--inner-vad-threshold",
    ] {
        if has_flag(args, flag) && flag_value(args, flag).is_none() {
            return Err(usage_err(format!("{flag} needs a value")));
        }
    }
    let path = positional(
        args,
        &[
            "--lang",
            "--pack",
            "--track",
            "--profile",
            "--workers",
            "--engine-threads",
            "--vad-threshold-factor",
            "--vad-pad-ms",
            "--vad-merge-gap-ms",
            "--max-segment-s",
            "--context-ms",
            "--inner-vad-threshold",
        ],
    )
    .ok_or_else(|| {
        usage_err(
            "usage: avatype-agent transcribe <file> [--lang fa|en|auto] [--pack <id>] [--workers N] [--engine-threads N] [--no-vad]",
        )
    })?
        .to_string();
    let track = match flag_value(args, "--track") {
        Some(v) => Some(v.parse::<u32>().map_err(|_| {
            usage_err(format!("--track must be a non-negative integer, got {v:?}"))
        })?),
        None => None,
    };
    let parse_count = |flag: &str| -> AgentResult<Option<u32>> {
        match flag_value(args, flag) {
            Some(v) => v
                .parse::<u32>()
                .map(Some)
                .map_err(|_| usage_err(format!("{flag} must be an integer 1-32, got {v:?}"))),
            None => Ok(None),
        }
    };
    let request = PipelineRequest {
        path,
        audio_track: track,
        workers: parse_count("--workers")?,
        engine_threads: parse_count("--engine-threads")?,
        vad_skip_silence: !has_flag(args, "--no-vad"),
        vad_threshold_factor: flag_value(args, "--vad-threshold-factor")
            .and_then(|v| v.parse().ok()),
        vad_pad_ms: flag_value(args, "--vad-pad-ms").and_then(|v| v.parse().ok()),
        vad_merge_gap_ms: flag_value(args, "--vad-merge-gap-ms").and_then(|v| v.parse().ok()),
        max_segment_s: flag_value(args, "--max-segment-s").and_then(|v| v.parse().ok()),
        context_ms: flag_value(args, "--context-ms").and_then(|v| v.parse().ok()),
        inner_vad_threshold: flag_value(args, "--inner-vad-threshold").and_then(|v| v.parse().ok()),
        inner_vad_model: has_flag(args, "--inner-vad-model"),
        keep_pauses: !has_flag(args, "--no-keep-pauses"),
        recovery: !has_flag(args, "--no-recovery"),
        normalize_gain: !has_flag(args, "--no-normalize-gain"),
        language: flag_value(args, "--lang").unwrap_or("auto").to_string(),
        pack_id: flag_value(args, "--pack").map(str::to_string),
        profile: flag_value(args, "--profile")
            .unwrap_or("general")
            .to_string(),
        create_subtitles: has_flag(args, "--subtitles"),
        ..Default::default()
    };
    let resolved = resolve(mode, parsed, false)?;
    let svc = service(&resolved)?;
    let job = svc.submit_pipeline(request)?;
    let out = Output {
        json: parsed.json,
        command: "transcribe",
    };
    if has_flag(args, "--no-wait") {
        out.emit(job_to_json(&job), format!("job {} started\n", job.id));
        return Ok(0);
    }
    if !parsed.json {
        eprintln!("job {} started", job.id);
    }
    let done = wait_for_job(&svc, &job.id, Duration::from_secs(6 * 3600))?;
    if done.status != JobStatus::Succeeded {
        return Err(AgentError {
            code: "job_failed".into(),
            message: format!(
                "job {} ended {:?}: {}",
                done.id,
                done.status,
                done.error.clone().unwrap_or_default()
            ),
            exit: 1,
        });
    }
    let transcript_id = done
        .result
        .as_ref()
        .and_then(|r| r.get("transcript_id"))
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let transcript = match &transcript_id {
        Some(id) => Some(svc.get_transcript(id)?),
        None => None,
    };
    let human = transcript
        .as_ref()
        .map(|t| format!("{}\n", t.text))
        .unwrap_or_default();
    out.emit(
        json!({
            "job": job_to_json(&done),
            "transcript": transcript.as_ref().map(|t| serde_json::to_value(t).unwrap_or_default()),
        }),
        human,
    );
    Ok(0)
}

fn cmd_inspect(mode: Mode, parsed: &Parsed) -> AgentResult<i32> {
    let args = &parsed.command[1..];
    reject_unknown_flags(args, &[])?;
    let path = args
        .first()
        .ok_or_else(|| usage_err("usage: avatype-agent inspect <file>"))?;
    let resolved = resolve(mode, parsed, false)?;
    let svc = service(&resolved)?;
    let info = svc.inspect_media(path)?;
    let data = serde_json::to_value(&info).map_err(MediaError::from)?;
    let human = format!(
        "{}\n",
        serde_json::to_string_pretty(&data).unwrap_or_default()
    );
    Output {
        json: parsed.json,
        command: "inspect",
    }
    .emit(data, human);
    Ok(0)
}

fn cmd_format(parsed: &Parsed) -> AgentResult<i32> {
    let args = &parsed.command[1..];
    reject_unknown_flags(args, &["--intent", "--stdin"])?;
    if has_flag(args, "--intent") && flag_value(args, "--intent").is_none() {
        return Err(usage_err("--intent needs a value"));
    }
    let mut profile = FormatProfile::default();
    if let Some(intent) = flag_value(args, "--intent") {
        profile.intent = Some(Intent::parse(intent).ok_or_else(|| {
            usage_err(format!(
                "unknown intent {intent:?}; expected one of {}",
                Intent::ALL
                    .iter()
                    .map(|i| i.as_str())
                    .collect::<Vec<_>>()
                    .join("|")
            ))
        })?);
    }
    let text = if has_flag(args, "--stdin") {
        use std::io::Read;
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| usage_err(format!("reading stdin: {e}")))?;
        buf
    } else {
        let words: Vec<&str> = {
            let mut out = Vec::new();
            let mut iter = args.iter();
            while let Some(arg) = iter.next() {
                if arg == "--intent" {
                    iter.next();
                } else if !arg.starts_with("--") {
                    out.push(arg.as_str());
                }
            }
            out
        };
        if words.is_empty() {
            return Err(usage_err(
                "usage: avatype-agent format [--intent <intent>] [--stdin | <text...>]",
            ));
        }
        words.join(" ")
    };
    if text.len() > 100_000 {
        return Err(usage_err("format input exceeds 100000 chars"));
    }
    let result = format_text(&text, &profile);
    Output {
        json: parsed.json,
        command: "format",
    }
    .emit(
        json!({
            "text": result.text,
            "intent": result.intent.as_str(),
            "detected": result.detected,
            "note": result.note,
        }),
        result.text.clone(),
    );
    Ok(0)
}

fn cmd_registry(mode: Mode, parsed: &Parsed) -> AgentResult<i32> {
    let args = &parsed.command[1..];
    reject_unknown_flags(args, &["--language"])?;
    if has_flag(args, "--language") && flag_value(args, "--language").is_none() {
        return Err(usage_err("--language needs a value"));
    }
    let resolved = resolve(mode, parsed, false)?;
    let svc = service(&resolved)?;
    let mm = svc.model_manager()?;
    let (data, human) = match flag_value(args, "--language") {
        Some(code) => {
            let avail = mm.language_availability(code);
            let human = format!(
                "{}: {} (installed packs: {}; covering packs: {})\n",
                avail.code,
                if avail.available {
                    "available"
                } else {
                    "not installed"
                },
                if avail.installed_packs.is_empty() {
                    "-".to_string()
                } else {
                    avail.installed_packs.join(", ")
                },
                avail.covering_packs.join(", ")
            );
            (serde_json::to_value(&avail).unwrap_or_default(), human)
        }
        None => {
            let packs = mm.registry_snapshot();
            let mut human = String::new();
            for pack in &packs {
                human.push_str(&format!(
                    "{:16} {:28} {}\n",
                    pack.pack_id,
                    pack.languages.join("+"),
                    if pack.installed { "installed" } else { "-" }
                ));
            }
            human.push_str(&format!("{} packs (one record per pack)\n", packs.len()));
            (
                json!({
                    "packs": serde_json::to_value(&packs).unwrap_or_default(),
                    "languages": serde_json::to_value(mm.all_language_availability())
                        .unwrap_or_default(),
                }),
                human,
            )
        }
    };
    Output {
        json: parsed.json,
        command: "registry",
    }
    .emit(data, human);
    Ok(0)
}

fn cmd_languages(mode: Mode, parsed: &Parsed) -> AgentResult<i32> {
    reject_unknown_flags(&parsed.command[1..], &[])?;
    let resolved = resolve(mode, parsed, false)?;
    let svc = service(&resolved)?;
    let data = svc.list_languages()?;
    let mut human = String::new();
    if let Some(langs) = data["languages"].as_array() {
        for l in langs {
            let packs: Vec<&str> = l["packs"]
                .as_array()
                .map(|a| a.iter().filter_map(|p| p.as_str()).collect())
                .unwrap_or_default();
            human.push_str(&format!(
                "{:4} {:24} {:24} packs: {}\n",
                l["code"].as_str().unwrap_or(""),
                l["english_name"].as_str().unwrap_or(""),
                l["native_name"].as_str().unwrap_or(""),
                packs.join(", ")
            ));
        }
    }
    human.push_str(&format!("{} languages\n", data["count"]));
    Output {
        json: parsed.json,
        command: "languages",
    }
    .emit(data, human);
    Ok(0)
}

/// Offline translation commands (TinyTranslate primary
/// any-to-any, Bergamot fa<->en fallback, 0.6.0). The model dir is the
/// resolved ASR model dir; packs install under its `translation/`
/// subdirectory. Downloading is the consent act — nothing here
/// fetches a model implicitly during translation.
fn cmd_translate(mode: Mode, parsed: &Parsed) -> AgentResult<i32> {
    use avatype_core::translation::{
        pinned_pairs, translation_status_json, upstream_directions_count, LocalTranslator,
        TextTranslator, TranslationEngine, TINYTRANSLATE_LANGUAGES,
    };
    let args = &parsed.command[1..];
    reject_unknown_flags(
        args,
        &[
            "--from",
            "--to",
            "--engine",
            "--beam",
            "--stdin",
            "--confirm",
        ],
    )?;
    let from = flag_value(args, "--from").unwrap_or("fa").to_string();
    let to = flag_value(args, "--to").unwrap_or("en").to_string();
    let engine = match flag_value(args, "--engine") {
        Some(raw) => TranslationEngine::parse(raw).ok_or_else(|| {
            usage_err(format!(
                "unknown --engine {raw:?} (auto, tinytranslate, bergamot)"
            ))
        })?,
        None => TranslationEngine::Auto,
    };
    let beam: u8 = match flag_value(args, "--beam") {
        Some(raw) => raw
            .parse::<u8>()
            .ok()
            .filter(|b| (1..=4).contains(b))
            .ok_or_else(|| usage_err(format!("--beam must be 1..4, got {raw:?}")))?,
        None => avatype_core::translation::DEFAULT_BEAM,
    };
    let resolved = resolve(mode, parsed, false)?;
    let model_dir = resolved
        .service
        .model_dir
        .clone()
        .unwrap_or_else(avatype_core::model_manager::default_model_dir);
    let translator =
        LocalTranslator::with_config(&model_dir, engine, beam).map_err(|e| AgentError {
            code: "translation".into(),
            message: e.to_string(),
            exit: 1,
        })?;
    let sub = positional(args, &["--from", "--to", "--engine", "--beam"]);
    match sub {
        Some("status") => {
            let status = translation_status_json(&translator);
            let mut human = String::new();
            human.push_str(&format!(
                "coverage: speech 73 languages; TinyTranslate {} languages direct any-to-any (incl. all 73); Bergamot pinned fa<->en (light/fast fallback)\n",
                TINYTRANSLATE_LANGUAGES.len()
            ));
            let tt = translator.tinytranslate();
            let (core_installed, core_bytes, core_disk) = tt.core_status();
            human.push_str(&format!(
                "tinytranslate core: {} ({:.1} MB download)\n",
                if core_installed {
                    format!("installed ({:.1} MB on disk)", core_disk as f64 / 1e6)
                } else {
                    "not downloaded".to_string()
                },
                core_bytes as f64 / 1e6
            ));
            for (src, tgt) in tt.downloaded_directions() {
                let st = tt.direction_status(&src, &tgt).ok();
                human.push_str(&format!(
                    "tinytranslate {src} -> {tgt}: {}\n",
                    match &st {
                        Some(st) if st.installed => format!(
                            "installed ({:.1} MB on disk incl. shared)",
                            st.on_disk_bytes as f64 / 1e6
                        ),
                        _ => "registered but files missing/corrupt".to_string(),
                    }
                ));
            }
            if let Ok(st) = tt.direction_status(&from, &to) {
                human.push_str(&format!(
                    "tinytranslate {from} -> {to}: {} ({:.1} MB still to download, {:.1} MB total)\n",
                    if st.installed { "installed" } else { "not downloaded" },
                    st.download_bytes as f64 / 1e6,
                    st.total_download_bytes as f64 / 1e6
                ));
            }
            for st in translator.bergamot().status() {
                human.push_str(&format!(
                    "bergamot {} -> {}  {:>5.1} MB download  {}\n",
                    st.pair.source,
                    st.pair.target,
                    st.pair.download_bytes as f64 / 1e6,
                    if st.installed {
                        format!(
                            "installed ({:.1} MB on disk)",
                            st.on_disk_bytes as f64 / 1e6
                        )
                    } else {
                        "not downloaded".to_string()
                    }
                ));
            }
            human.push_str(&format!(
                "upstream Bergamot coverage: {} directions (English axis); pinned in this release: {}\n",
                upstream_directions_count(),
                pinned_pairs().map(|p| p.len()).unwrap_or(0)
            ));
            Output {
                json: parsed.json,
                command: "translate status",
            }
            .emit(status, human);
            Ok(0)
        }
        Some("download") => {
            let cancel = std::sync::atomic::AtomicBool::new(false);
            let mut last_pct = u32::MAX;
            let concrete = translator
                .ensure_downloaded(engine, &from, &to, &cancel, &mut |progress| {
                    if parsed.json {
                        return;
                    }
                    if let avatype_core::model_manager::Progress::Downloading {
                        file,
                        done,
                        total,
                    } = progress
                    {
                        let pct = (done * 100).checked_div(total).unwrap_or(0) as u32;
                        if pct != last_pct {
                            last_pct = pct;
                            eprint!("\r{file}: {pct}%");
                        }
                    }
                })
                .map_err(|e| AgentError {
                    code: "download".into(),
                    message: e.to_string(),
                    exit: 1,
                })?;
            if !parsed.json {
                eprintln!();
            }
            Output {
                json: parsed.json,
                command: "translate download",
            }
            .emit(
                json!({"source": from, "target": to, "engine": concrete.as_str(), "installed": true}),
                format!(
                    "translation model {from} -> {to} ({}) ready (offline from here on)\n",
                    concrete.as_str()
                ),
            );
            Ok(0)
        }
        Some("delete") | Some("remove") => {
            if !has_flag(args, "--confirm") {
                return Err(usage_err(format!(
                    "refusing to delete translation model {from} -> {to} without --confirm (destructive)"
                )));
            }
            let freed = translator
                .delete(engine, &from, &to)
                .map_err(|e| AgentError {
                    code: "translation".into(),
                    message: e.to_string(),
                    exit: 1,
                })?;
            Output {
                json: parsed.json,
                command: "translate delete",
            }
            .emit(
                json!({"source": from, "target": to, "engine": engine.as_str(), "freed_bytes": freed}),
                format!("removed translation model {from} -> {to} ({freed} bytes freed)\n"),
            );
            Ok(0)
        }
        _ => {
            // Translate text: positional words joined, or one
            // segment per stdin line with --stdin (benchmarks and
            // pipelines). A leading subcommand-looking word that is
            // not status/download/delete is treated as text.
            let segments: Vec<String> = if has_flag(args, "--stdin") {
                use std::io::BufRead;
                std::io::stdin()
                    .lock()
                    .lines()
                    .map(|l| l.unwrap_or_default())
                    .collect()
            } else {
                let words = positionals(args, &["--from", "--to", "--engine", "--beam"]);
                if words.is_empty() {
                    return Err(usage_err(
                        "usage: avatype-agent translate [--from fa] [--to en] [--engine auto|tinytranslate|bergamot] [--beam 1..4] [--stdin | <text...>]",
                    ));
                }
                vec![words.join(" ")]
            };
            let started = std::time::Instant::now();
            let mut outputs = Vec::with_capacity(segments.len());
            for segment in &segments {
                if segment.trim().is_empty() {
                    outputs.push(String::new());
                    continue;
                }
                outputs.push(translator.translate(segment, &from, &to).map_err(|e| {
                    AgentError {
                        code: "translation".into(),
                        message: e.to_string(),
                        exit: 1,
                    }
                })?);
            }
            let elapsed_ms = started.elapsed().as_millis() as u64;
            Output {
                json: parsed.json,
                command: "translate",
            }
            .emit(
                json!({
                    "source": from,
                    "target": to,
                    "engine": engine.as_str(),
                    "resolved_engine": translator
                        .resolved_engine(&from, &to)
                        .map(|e| e.as_str()),
                    "beam": beam,
                    "segments": segments.len(),
                    "translations": outputs,
                    "elapsed_ms": elapsed_ms,
                }),
                format!("{}\n", outputs.join("\n")),
            );
            Ok(0)
        }
    }
}

fn cmd_models(mode: Mode, parsed: &Parsed) -> AgentResult<i32> {
    let args = &parsed.command[1..];
    let sub = args.first().map(|s| s.as_str()).unwrap_or("list");
    let resolved = resolve(mode, parsed, false)?;
    let svc = service(&resolved)?;
    match sub {
        "list" => {
            reject_unknown_flags(&args[1..], &[])?;
            let data = svc.list_models()?;
            let mut human = String::new();
            if let Some(packs) = data["packs"].as_array() {
                for p in packs {
                    let langs: Vec<&str> = p["languages"]
                        .as_array()
                        .map(|a| a.iter().filter_map(|x| x.as_str()).collect())
                        .unwrap_or_default();
                    human.push_str(&format!(
                        "{:12} {:24} {:>7.1} MB  {}\n",
                        p["id"].as_str().unwrap_or(""),
                        langs.join("+"),
                        p["download_bytes"].as_u64().unwrap_or(0) as f64 / 1e6,
                        if p["installed"].as_bool() == Some(true) {
                            "installed"
                        } else {
                            "-"
                        }
                    ));
                }
            }
            Output {
                json: parsed.json,
                command: "models list",
            }
            .emit(data, human);
            Ok(0)
        }
        "status" => {
            let pack = args
                .get(1)
                .ok_or_else(|| usage_err("usage: avatype-agent models status <pack>"))?;
            let data = svc.model_status(pack)?;
            let human = format!(
                "{}\n",
                serde_json::to_string_pretty(&data).unwrap_or_default()
            );
            Output {
                json: parsed.json,
                command: "models status",
            }
            .emit(data, human);
            Ok(0)
        }
        "download" => {
            let pack = args
                .get(1)
                .ok_or_else(|| usage_err("usage: avatype-agent models download <pack>"))?;
            let job = svc.submit_download_model(pack)?;
            if !parsed.json {
                eprintln!("job {} started (pinned manifest, SHA-256 verified)", job.id);
            }
            let done = wait_for_job(&svc, &job.id, Duration::from_secs(6 * 3600))?;
            if done.status != JobStatus::Succeeded {
                return Err(AgentError {
                    code: "job_failed".into(),
                    message: format!(
                        "download job {} ended {:?}: {}",
                        done.id,
                        done.status,
                        done.error.clone().unwrap_or_default()
                    ),
                    exit: 1,
                });
            }
            Output {
                json: parsed.json,
                command: "models download",
            }
            .emit(
                job_to_json(&done),
                format!("model {pack} ready (offline from here on)\n"),
            );
            Ok(0)
        }
        "delete" | "remove" => {
            reject_unknown_flags(&args[1..], &["--confirm"])?;
            let pack = args
                .iter()
                .skip(1)
                .find(|a| !a.starts_with("--"))
                .ok_or_else(|| usage_err("usage: avatype-agent models delete <pack> --confirm"))?;
            if !has_flag(args, "--confirm") {
                return Err(usage_err(format!(
                    "refusing to delete model pack {pack} without --confirm (destructive)"
                )));
            }
            let data = svc.remove_model(pack)?;
            Output {
                json: parsed.json,
                command: "models delete",
            }
            .emit(
                data,
                format!("removed model pack {pack} (shared assets kept)\n"),
            );
            Ok(0)
        }
        other => Err(usage_err(format!(
            "unknown models subcommand {other:?} (list|status|download|delete)"
        ))),
    }
}

fn status_data(mode: Mode, parsed: &Parsed) -> AgentResult<(Resolved, Value)> {
    let resolved = resolve(mode, parsed, false)?;
    let svc = service(&resolved)?;
    let caps = svc.capabilities();
    let models = svc.list_models()?;
    let installed = models["packs"]
        .as_array()
        .map(|packs| {
            packs
                .iter()
                .filter(|p| p["installed"].as_bool() == Some(true))
                .count()
        })
        .unwrap_or(0);
    let data = json!({
        "name": "avatype-agent",
        "version": VERSION,
        "config_file": resolved.config_file.as_ref().map(|p| p.to_string_lossy().to_string()),
        "data_dir": resolved.service.data_dir.to_string_lossy(),
        "model_dir": resolved.service.model_dir.as_ref().map(|p| p.to_string_lossy().to_string()),
        "allowed_roots": resolved.service.allowed_roots.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>(),
        "languages": caps["languages"],
        "model_packs": caps["model_packs"],
        "model_packs_installed": installed,
        "ffmpeg": caps["ffmpeg"],
        "mcp": {"transport": "stdio", "daemon": false, "listener": false,
                "command": "avatype-agent mcp", "deprecated_alias": "avatype-mcp"},
        "gpu": gpu_json(BackendPreference::from_env()),
        "offline_asr": true,
        "telemetry": false,
    });
    Ok((resolved, data))
}

/// GPU detection + backend choice as JSON, shared by CLI `gpu`,
/// CLI `status` and MCP `gpu_status`. Detection only: this build
/// compiles no GPU kernel, so `chosen_backend` is always "cpu" with
/// an explicit reason (docs/en/gpu.md).
pub(crate) fn gpu_json(pref: BackendPreference) -> Value {
    let report = gpu::detect();
    let media = gpu::choose(
        pref,
        &report,
        Workload::MediaBatch {
            chunks: gpu::GPU_MIN_MEDIA_CHUNKS,
        },
    );
    let dictation = gpu::choose(pref, &report, Workload::Dictation);
    json!({
        "preference": pref.as_str(),
        "gpu_kernel_available": gpu::GPU_KERNEL_AVAILABLE,
        "devices": serde_json::to_value(&report.devices).unwrap_or_default(),
        "vulkan_loader_present": report.vulkan_loader_present,
        "probes": serde_json::to_value(&report.probes).unwrap_or_default(),
        "chosen_backend": media.backend.as_str(),
        "chosen_reason": media.reason,
        "dictation_backend": dictation.backend.as_str(),
        "dictation_reason": dictation.reason,
        "note": "detection only in this build; transcription runs on CPU (docs/en/gpu.md)",
    })
}

fn gpu_human_summary(gpu: &Value) -> String {
    let devices = gpu["devices"].as_array().cloned().unwrap_or_default();
    if devices.is_empty() {
        "none detected".to_string()
    } else {
        devices
            .iter()
            .map(|d| d["name"].as_str().unwrap_or("GPU").to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn parse_backend_flag(args: &[String]) -> AgentResult<BackendPreference> {
    match flag_value(args, "--backend") {
        Some(v) => BackendPreference::parse(v)
            .ok_or_else(|| usage_err(format!("--backend must be auto|cpu|gpu, got {v:?}"))),
        None => Ok(BackendPreference::from_env()),
    }
}

fn cmd_gpu(parsed: &Parsed) -> AgentResult<i32> {
    let args = &parsed.command[1..];
    if args.first().map(|a| a.as_str()) == Some("bench") {
        return cmd_gpu_bench(parsed, &args[1..]);
    }
    reject_unknown_flags(args, &["--backend"])?;
    if let Some(extra) = positional(args, &["--backend"]) {
        return Err(usage_err(format!(
            "unknown gpu subcommand {extra:?} (try: avatype-agent gpu | gpu bench)"
        )));
    }
    let pref = parse_backend_flag(args)?;
    let data = gpu_json(pref);
    let human = format!(
        "gpu: {}\n\
         vulkan loader: {}\n\
         preference: {}  gpu kernel in this build: {}\n\
         media backend: {} ({})\n\
         dictation backend: {} ({})\n\
         note: {}\n",
        gpu_human_summary(&data),
        if data["vulkan_loader_present"].as_bool() == Some(true) {
            "present"
        } else {
            "not found"
        },
        data["preference"].as_str().unwrap_or("auto"),
        if gpu::GPU_KERNEL_AVAILABLE {
            "yes"
        } else {
            "no"
        },
        data["chosen_backend"].as_str().unwrap_or("cpu"),
        data["chosen_reason"].as_str().unwrap_or(""),
        data["dictation_backend"].as_str().unwrap_or("cpu"),
        data["dictation_reason"].as_str().unwrap_or(""),
        data["note"].as_str().unwrap_or(""),
    );
    Output {
        json: parsed.json,
        command: "gpu",
    }
    .emit(data, human);
    Ok(0)
}

/// Time the CPU reference implementation of the hottest kernel
/// (group-quantized int4 linear) at encoder-like shapes. This is a
/// CPU number for the kernel *spec*; it is not a GPU measurement.
fn cmd_gpu_bench(parsed: &Parsed, args: &[String]) -> AgentResult<i32> {
    reject_unknown_flags(
        args,
        &["--backend", "--rows", "--cols", "--inner", "--iters"],
    )?;
    let num = |name: &str, default: usize| -> AgentResult<usize> {
        match flag_value(args, name) {
            Some(v) => v
                .parse::<usize>()
                .ok()
                .filter(|n| *n > 0 && *n <= 1_000_000)
                .ok_or_else(|| usage_err(format!("{name} must be 1..=1000000, got {v:?}"))),
            None => Ok(default),
        }
    };
    // Defaults ~ one 55s media chunk's encoder linear shape class.
    let (rows, cols, inner, iters) = (
        num("--rows", 1375)?,
        num("--cols", 512)?,
        num("--inner", 512)?,
        num("--iters", 20)?,
    );
    if inner % 16 != 0 {
        return Err(usage_err("--inner must be a multiple of 16 (quant group)"));
    }
    // Aggregate bound: per-dimension caps alone allow shapes like
    // 100000x100000 whose output allocation alone is tens of GB.
    // Cap every buffer and the total work before allocating.
    const MAX_ELEMS: usize = 64_000_000;
    const MAX_MACS: u128 = 50_000_000_000;
    let elems = |a: usize, b: usize| a.checked_mul(b).filter(|n| *n <= MAX_ELEMS);
    if elems(rows, inner).is_none()
        || elems(cols, inner).is_none()
        || elems(rows, cols).is_none()
        || (rows as u128) * (cols as u128) * (inner as u128) * (iters as u128) > MAX_MACS
    {
        return Err(usage_err(
            "bench shape too large: rows*inner, cols*inner and rows*cols              must each be <= 64000000 and total work <= 50 GMAC",
        ));
    }
    let pref = parse_backend_flag(args)?;
    let group = 16usize;
    let act: Vec<f32> = (0..rows * inner)
        .map(|i| ((i * 2654435761usize) >> 24) as f32 / 128.0 - 1.0)
        .collect();
    let codes: Vec<u8> = (0..cols * inner / 2)
        .map(|i| ((i * 40503usize) >> 8) as u8)
        .collect();
    let scales = vec![0.01f32; cols * (inner / group)];
    let start = std::time::Instant::now();
    let mut checksum = 0.0f64;
    for _ in 0..iters {
        let out = gpu::quantized_linear_reference(
            &act,
            rows,
            inner,
            &codes,
            cols,
            group,
            gpu::QuantBits::Int4,
            &scales,
            None,
        )
        .ok_or_else(|| usage_err("invalid bench shape"))?;
        checksum += f64::from(out[out.len() / 2]);
    }
    let secs = start.elapsed().as_secs_f64();
    let macs = rows as f64 * cols as f64 * inner as f64 * iters as f64;
    let mut data = gpu_json(pref);
    data["bench"] = json!({
        "kernel": "group-quantized int4 linear (CPU reference of the GPU kernel spec)",
        "rows": rows, "cols": cols, "inner": inner, "group": group,
        "iters": iters,
        "seconds": secs,
        "ms_per_iter": secs * 1000.0 / iters as f64,
        "gmacs_per_sec": macs / secs / 1e9,
        "checksum": checksum,
        "note": "CPU reference timing only; no GPU was executed",
    });
    let human = format!(
        "gpu: {} (backend: {}, {})\n\
         cpu reference quantized-linear {}x{}x{} (group {}), {} iters: {:.1} ms/iter, {:.2} GMAC/s\n\
         note: CPU reference timing only; no GPU was executed\n",
        gpu_human_summary(&data),
        data["chosen_backend"].as_str().unwrap_or("cpu"),
        data["chosen_reason"].as_str().unwrap_or(""),
        rows,
        cols,
        inner,
        group,
        iters,
        secs * 1000.0 / iters as f64,
        macs / secs / 1e9,
    );
    Output {
        json: parsed.json,
        command: "gpu bench",
    }
    .emit(data, human);
    Ok(0)
}

fn cmd_status(mode: Mode, parsed: &Parsed) -> AgentResult<i32> {
    reject_unknown_flags(&parsed.command[1..], &[])?;
    let (_resolved, data) = status_data(mode, parsed)?;
    let ffmpeg = &data["ffmpeg"];
    let human = format!(
        "avatype-agent {VERSION}\n\
         data dir: {}\n\
         model dir: {}\n\
         config file: {}\n\
         languages: {}  model packs: {} ({} installed)\n\
         ffmpeg: {} (optional system dependency, never bundled)\n\
         gpu: {} (backend: {}; run `avatype-agent gpu`)\n\
         mcp: stdio only, no daemon/listener — run `avatype-agent mcp`\n",
        data["data_dir"].as_str().unwrap_or(""),
        data["model_dir"].as_str().unwrap_or("(default)"),
        data["config_file"].as_str().unwrap_or("(none)"),
        data["languages"],
        data["model_packs"],
        data["model_packs_installed"],
        if ffmpeg["present"].as_bool() == Some(true) {
            format!(
                "{} {}",
                ffmpeg["ffmpeg_path"].as_str().unwrap_or(""),
                ffmpeg["version"].as_str().unwrap_or("")
            )
        } else {
            "NOT FOUND — WAV transcription works without it; install system FFmpeg for media"
                .to_string()
        },
        gpu_human_summary(&data["gpu"]),
        data["gpu"]["chosen_backend"].as_str().unwrap_or("cpu"),
    );
    Output {
        json: parsed.json,
        command: "status",
    }
    .emit(data, human);
    Ok(0)
}

fn cmd_config(mode: Mode, parsed: &Parsed) -> AgentResult<i32> {
    let sub = parsed.command.get(1).map(|s| s.as_str()).unwrap_or("show");
    match sub {
        "path" => {
            let path = config::default_config_path();
            Output {
                json: parsed.json,
                command: "config path",
            }
            .emit(
                json!({"default_config_path": path.to_string_lossy(), "exists": path.is_file()}),
                format!("{}\n", path.display()),
            );
            Ok(0)
        }
        "show" => {
            let resolved = resolve(mode, parsed, false)?;
            let data = json!({
                "config_file": resolved.config_file.as_ref().map(|p| p.to_string_lossy().to_string()),
                "default_config_path": config::default_config_path().to_string_lossy(),
                "data_dir": {"value": resolved.service.data_dir.to_string_lossy(), "source": resolved.data_dir_source},
                "model_dir": {"value": resolved.service.model_dir.as_ref().map(|p| p.to_string_lossy().to_string()), "source": resolved.model_dir_source},
                "roots": {"value": resolved.service.allowed_roots.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>(), "source": resolved.roots_source},
                "precedence": "flags > environment > config file > defaults",
            });
            let human = format!(
                "config file: {}\n\
                 data_dir: {} ({})\n\
                 model_dir: {} ({})\n\
                 roots: {:?} ({})\n\
                 precedence: flags > environment > config file > defaults\n",
                data["config_file"].as_str().unwrap_or("(none)"),
                resolved.service.data_dir.display(),
                resolved.data_dir_source,
                resolved
                    .service
                    .model_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "(default)".into()),
                resolved.model_dir_source,
                resolved.service.allowed_roots,
                resolved.roots_source,
            );
            Output {
                json: parsed.json,
                command: "config show",
            }
            .emit(data, human);
            Ok(0)
        }
        other => Err(usage_err(format!(
            "unknown config subcommand {other:?} (show|path)"
        ))),
    }
}

fn cmd_jobs(mode: Mode, parsed: &Parsed) -> AgentResult<i32> {
    let args = &parsed.command[1..];
    let sub = args.first().map(|s| s.as_str()).unwrap_or("list");
    let resolved = resolve(mode, parsed, false)?;
    let svc = service(&resolved)?;
    match sub {
        "list" => {
            let jobs: Vec<Value> = svc.list_jobs().iter().map(job_to_json).collect();
            let mut human = String::new();
            for job in &jobs {
                human.push_str(&format!(
                    "{} {} {} {}\n",
                    job["id"].as_str().unwrap_or(""),
                    job["kind"].as_str().unwrap_or(""),
                    job["status"].as_str().unwrap_or(""),
                    job["stage"].as_str().unwrap_or(""),
                ));
            }
            if jobs.is_empty() {
                human.push_str("no jobs\n");
            }
            Output {
                json: parsed.json,
                command: "jobs list",
            }
            .emit(json!({"jobs": jobs}), human);
            Ok(0)
        }
        "status" | "cancel" | "retry" => {
            let id = args
                .get(1)
                .ok_or_else(|| usage_err(format!("usage: avatype-agent jobs {sub} <job-id>")))?;
            let job = match sub {
                "status" => svc.job_status(id)?,
                "cancel" => svc.cancel_job(id)?,
                _ => svc.retry_job(id)?,
            };
            let data = job_to_json(&job);
            let human = format!(
                "{}\n",
                serde_json::to_string_pretty(&data).unwrap_or_default()
            );
            Output {
                json: parsed.json,
                command: match sub {
                    "status" => "jobs status",
                    "cancel" => "jobs cancel",
                    _ => "jobs retry",
                },
            }
            .emit(data, human);
            Ok(0)
        }
        other => Err(usage_err(format!(
            "unknown jobs subcommand {other:?} (list|status|cancel|retry)"
        ))),
    }
}

// ---- themes (0.5.2) -------------------------------------------------------
//
// Theme selection/custom files live in `<data_dir>/themes/`
// (avatype_core::theme::ThemeStore): `current.json` records
// {"kind":"preset"|"custom","id":...}, custom themes are
// `<id>.json`, re-validated on every read. Shells read the same
// store; applying here is what the desktop/Android pickers mirror.

/// Map a theme error onto the agent's stable error kinds: invalid
/// theme content is `invalid_argument` (exit 2), missing themes
/// `not_found`, store corruption `core_error`, I/O `io_error`.
pub(crate) fn theme_media_err(e: ThemeError) -> MediaError {
    match e {
        ThemeError::Io(io) => MediaError::Io(io),
        ThemeError::NotFound(m) => MediaError::NotFound(m),
        ThemeError::CorruptStore(m) => MediaError::Core(avatype_core::Error::Msg(m)),
        other => MediaError::InvalidArgument(other.to_string()),
    }
}

pub(crate) fn theme_summary_json(theme: &Theme) -> Value {
    json!({
        "id": theme.id,
        "name": theme.name,
        "mode": theme.mode.as_str(),
        "preset": theme::is_preset_id(&theme.id),
        "author": theme.author,
        "description": theme.description,
    })
}

pub(crate) fn contrast_json(theme: &Theme) -> Value {
    Value::Array(
        theme
            .contrast_report()
            .iter()
            .map(|c| {
                json!({
                    "pair": c.pair,
                    "ratio": (c.ratio * 100.0).round() / 100.0,
                    "minimum": c.minimum,
                    "pass": c.pass,
                })
            })
            .collect(),
    )
}

fn theme_store(resolved: &Resolved) -> ThemeStore {
    ThemeStore::new(resolved.service.data_dir.clone())
}

/// All positional arguments, skipping flags and flag values.
fn positionals<'a>(args: &'a [String], value_flags: &[&str]) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if value_flags.contains(&arg.as_str()) {
            iter.next();
        } else if !arg.starts_with("--") {
            out.push(arg.as_str());
        }
    }
    out
}

/// Read a theme file with the 64 KiB cap checked before reading.
fn read_theme_file(path: &str) -> AgentResult<Vec<u8>> {
    let meta = std::fs::metadata(path).map_err(|e| {
        AgentError::from(MediaError::NotFound(format!(
            "cannot read theme file {path}: {e}"
        )))
    })?;
    if meta.len() > theme::MAX_THEME_BYTES as u64 {
        return Err(theme_media_err(ThemeError::TooLarge {
            bytes: meta.len() as usize,
            max: theme::MAX_THEME_BYTES,
        })
        .into());
    }
    std::fs::read(path).map_err(|e| AgentError::from(MediaError::Io(e)))
}

fn cmd_theme(mode: Mode, parsed: &Parsed) -> AgentResult<i32> {
    let args = &parsed.command[1..];
    let sub = args.first().map(|s| s.as_str()).unwrap_or("list");
    match sub {
        "validate" => {
            let rest = &args[1..];
            reject_unknown_flags(rest, &[])?;
            let files = positionals(rest, &[]);
            let [file] = files.as_slice() else {
                return Err(usage_err("usage: avatype-agent theme validate <file>"));
            };
            let bytes = read_theme_file(file)?;
            let theme = theme::parse_theme(&bytes).map_err(theme_media_err)?;
            let mut human = format!(
                "valid: {} ({}, {})\n",
                theme.id,
                theme.name,
                theme.mode.as_str()
            );
            for check in theme.contrast_report() {
                human.push_str(&format!(
                    "  contrast {:16} {:5.2}:1 (min {:.1})\n",
                    check.pair, check.ratio, check.minimum
                ));
            }
            Output {
                json: parsed.json,
                command: "theme validate",
            }
            .emit(
                json!({
                    "valid": true,
                    "theme": serde_json::to_value(&theme).unwrap_or_default(),
                    "contrast": contrast_json(&theme),
                }),
                human,
            );
            Ok(0)
        }
        "list" => {
            reject_unknown_flags(&args[1..], &[])?;
            let resolved = resolve(mode, parsed, false)?;
            let store = theme_store(&resolved);
            let selection = store.current_selection().map_err(theme_media_err)?;
            let mut human = String::new();
            let mut presets_json = Vec::new();
            for preset in theme::presets() {
                let current = selection.is_preset() && selection.id == preset.id;
                human.push_str(&format!(
                    "{} {:14} {:12} {} (preset{})\n",
                    if current { "*" } else { " " },
                    preset.id,
                    preset.name,
                    preset.mode.as_str(),
                    if preset.id == theme::DEFAULT_PRESET_ID {
                        ", default"
                    } else {
                        ""
                    }
                ));
                let mut summary = theme_summary_json(&preset);
                summary["current"] = json!(current);
                summary["default"] = json!(preset.id == theme::DEFAULT_PRESET_ID);
                presets_json.push(summary);
            }
            let mut custom_json = Vec::new();
            for installed in store.list_custom() {
                let current = !selection.is_preset() && selection.id == installed.id;
                match &installed.theme {
                    Ok(theme) => {
                        human.push_str(&format!(
                            "{} {:14} {:12} {} (custom)\n",
                            if current { "*" } else { " " },
                            theme.id,
                            theme.name,
                            theme.mode.as_str()
                        ));
                        let mut summary = theme_summary_json(theme);
                        summary["current"] = json!(current);
                        summary["path"] = json!(installed.path.to_string_lossy());
                        custom_json.push(summary);
                    }
                    Err(e) => {
                        human.push_str(&format!("  {:14} INVALID: {e}\n", installed.id));
                        custom_json.push(json!({
                            "id": installed.id,
                            "current": current,
                            "path": installed.path.to_string_lossy(),
                            "error": e.to_string(),
                        }));
                    }
                }
            }
            human.push_str(&format!(
                "current: {} ({})\nthemes dir: {}\n",
                selection.id,
                selection.kind,
                store.dir().display()
            ));
            Output {
                json: parsed.json,
                command: "theme list",
            }
            .emit(
                json!({
                    "presets": presets_json,
                    "custom": custom_json,
                    "current": {"kind": selection.kind, "id": selection.id},
                    "default_preset": theme::DEFAULT_PRESET_ID,
                    "curated_accents": theme::CURATED_ACCENTS.iter()
                        .map(|(id, hex)| json!({"id": id, "hex": hex}))
                        .collect::<Vec<_>>(),
                    "themes_dir": store.dir().to_string_lossy(),
                }),
                human,
            );
            Ok(0)
        }
        "current" => {
            reject_unknown_flags(&args[1..], &[])?;
            let resolved = resolve(mode, parsed, false)?;
            let store = theme_store(&resolved);
            let selection = store.current_selection().map_err(theme_media_err)?;
            let theme = store.current_theme().map_err(theme_media_err)?;
            Output {
                json: parsed.json,
                command: "theme current",
            }
            .emit(
                json!({
                    "selection": {"kind": selection.kind, "id": selection.id},
                    "theme": serde_json::to_value(&theme).unwrap_or_default(),
                    "contrast": contrast_json(&theme),
                }),
                format!(
                    "{} ({}, {}, {})\n",
                    theme.id,
                    theme.name,
                    theme.mode.as_str(),
                    selection.kind
                ),
            );
            Ok(0)
        }
        "apply" => {
            let rest = &args[1..];
            reject_unknown_flags(rest, &[])?;
            let targets = positionals(rest, &[]);
            let [target] = targets.as_slice() else {
                return Err(usage_err(
                    "usage: avatype-agent theme apply <preset-id|file|custom-id>",
                ));
            };
            let resolved = resolve(mode, parsed, false)?;
            let store = theme_store(&resolved);
            // Preset id wins, then an existing file, then an
            // installed custom id.
            let applied = if theme::is_preset_id(target) {
                store.apply_preset(target).map_err(theme_media_err)?
            } else if std::path::Path::new(target).is_file() {
                let bytes = read_theme_file(target)?;
                store.import_and_apply(&bytes).map_err(theme_media_err)?
            } else if store
                .list_custom()
                .iter()
                .any(|installed| installed.id == *target)
            {
                store.apply_installed(target).map_err(theme_media_err)?
            } else {
                return Err(usage_err(format!(
                    "unknown theme {target:?}: not a preset ({}), an existing file, or an installed custom theme",
                    theme::PRESET_IDS.join(", ")
                )));
            };
            let selection = store.current_selection().map_err(theme_media_err)?;
            Output {
                json: parsed.json,
                command: "theme apply",
            }
            .emit(
                json!({
                    "applied": theme_summary_json(&applied),
                    "selection": {"kind": selection.kind, "id": selection.id},
                }),
                format!(
                    "applied theme {} ({}, {})\n",
                    applied.id, applied.name, selection.kind
                ),
            );
            Ok(0)
        }
        "export" => {
            let rest = &args[1..];
            reject_unknown_flags(rest, &["--output", "--force"])?;
            if has_flag(rest, "--output") && flag_value(rest, "--output").is_none() {
                return Err(usage_err("--output needs a value"));
            }
            let targets = positionals(rest, &["--output"]);
            if targets.len() > 1 {
                return Err(usage_err(
                    "usage: avatype-agent theme export [preset-id|custom-id|current] [--output <file>] [--force]",
                ));
            }
            let resolved = resolve(mode, parsed, false)?;
            let store = theme_store(&resolved);
            let theme = match targets.first().copied() {
                None | Some("current") => store.current_theme().map_err(theme_media_err)?,
                Some(id) if theme::is_preset_id(id) => {
                    theme::preset(id).expect("preset id checked")
                }
                Some(id) => store.installed_theme(id).map_err(theme_media_err)?,
            };
            match flag_value(rest, "--output") {
                Some(output) => {
                    let path = std::path::Path::new(output);
                    if path.exists() && !has_flag(rest, "--force") {
                        return Err(AgentError::from(MediaError::OutputExists(format!(
                            "output {output} already exists; pass --force to replace it"
                        ))));
                    }
                    std::fs::write(path, format!("{}\n", theme.to_json()))
                        .map_err(|e| AgentError::from(MediaError::Io(e)))?;
                    Output {
                        json: parsed.json,
                        command: "theme export",
                    }
                    .emit(
                        json!({"theme_id": theme.id, "output_path": output}),
                        format!("wrote theme {} to {output}\n", theme.id),
                    );
                }
                None => {
                    Output {
                        json: parsed.json,
                        command: "theme export",
                    }
                    .emit(
                        serde_json::to_value(&theme).unwrap_or_default(),
                        format!("{}\n", theme.to_json()),
                    );
                }
            }
            Ok(0)
        }
        other => Err(usage_err(format!(
            "unknown theme subcommand {other:?} (list|current|validate|apply|export)"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn global_flags_extracted_anywhere() {
        let parsed =
            parse_global(&strings(&["--json", "models", "list", "--root", "/media"])).unwrap();
        assert!(parsed.json);
        assert_eq!(parsed.command, strings(&["models", "list"]));
        assert_eq!(parsed.overrides.roots, vec![PathBuf::from("/media")]);
        assert!(parse_global(&strings(&["--root"])).is_err());
    }

    #[test]
    fn positional_skips_flag_values() {
        let args = strings(&["--lang", "fa", "--subtitles", "file.wav"]);
        assert_eq!(positional(&args, &["--lang"]), Some("file.wav"));
        let args = strings(&["file.wav", "--lang", "fa"]);
        assert_eq!(positional(&args, &["--lang"]), Some("file.wav"));
        assert_eq!(positional(&strings(&["--lang", "fa"]), &["--lang"]), None);
    }

    #[test]
    fn unknown_flags_rejected() {
        assert!(reject_unknown_flags(&strings(&["--confrim"]), &["--confirm"]).is_err());
        assert!(reject_unknown_flags(&strings(&["--confirm"]), &["--confirm"]).is_ok());
    }

    #[test]
    fn theme_commands_end_to_end() {
        let dir =
            std::env::temp_dir().join(format!("avatype-agent-theme-cli-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let data = dir.to_string_lossy().to_string();
        let run_theme = |args: &[&str]| {
            let mut full = vec!["--data-dir", data.as_str(), "theme"];
            full.extend_from_slice(args);
            run(Mode::Agent, &strings(&full))
        };
        assert_eq!(run_theme(&["list"]), 0);
        assert_eq!(run_theme(&["current"]), 0);
        assert_eq!(run_theme(&["apply", "soft-dark"]), 0);
        // Unknown theme / invalid file: failure, current untouched.
        assert_ne!(run_theme(&["apply", "no-such-theme"]), 0);
        let bad = dir.join("bad.json");
        std::fs::write(&bad, "{\"schemaVersion\":1}").unwrap();
        assert_ne!(run_theme(&["validate", bad.to_str().unwrap()]), 0);
        assert_ne!(run_theme(&["apply", bad.to_str().unwrap()]), 0);
        let store = ThemeStore::new(dir.clone());
        assert_eq!(store.current_theme().unwrap().id, "soft-dark");
        // Example theme from brand/themes validates, applies, exports.
        let example = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../brand/themes/warm-paper.json"
        );
        assert_eq!(run_theme(&["validate", example]), 0);
        assert_eq!(run_theme(&["apply", example]), 0);
        assert_eq!(store.current_theme().unwrap().id, "warm-paper");
        assert_eq!(run_theme(&["apply", "warm-paper"]), 0);
        let out = dir.join("exported.json");
        assert_eq!(
            run_theme(&["export", "current", "--output", out.to_str().unwrap()]),
            0
        );
        // Refuses to overwrite without --force.
        assert_ne!(
            run_theme(&["export", "current", "--output", out.to_str().unwrap()]),
            0
        );
        let exported = theme::parse_theme(&std::fs::read(&out).unwrap()).unwrap();
        assert_eq!(exported.id, "warm-paper");
        assert_eq!(run_theme(&["export", "pure-black"]), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
