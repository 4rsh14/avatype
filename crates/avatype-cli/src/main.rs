//! AvaType CLI: `avatype download-model`, `avatype transcribe <wav> [fa|en|auto]`,
//! `avatype doctor`. Also the Wayland remote-control surface later:
//! shells bind a compositor shortcut to the running app's toggle command.

mod media_cli;

use std::sync::atomic::AtomicBool;

use avatype_core::model_manager::{ModelManager, ProgressAggregator};
use avatype_core::{audio, words_to_text, AsrEngine, Error};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let result = match cmd {
        "download-model" => download_model(args.get(2).map(|s| s.as_str())),
        "languages" => languages(),
        "transcribe" => transcribe(&args),
        "doctor" => doctor(),
        "inspect" => media_cli::inspect(&args).map_err(|e| Error::Msg(e.to_string())),
        "transcribe-media" => {
            media_cli::transcribe_media(&args).map_err(|e| Error::Msg(e.to_string()))
        }
        "export-subtitles" => {
            media_cli::export_subtitles(&args).map_err(|e| Error::Msg(e.to_string()))
        }
        "jobs" => media_cli::jobs(&args).map_err(|e| Error::Msg(e.to_string())),
        "mcp-info" => media_cli::mcp_info().map_err(|e| Error::Msg(e.to_string())),
        "update-check" => update_check(&args),
        "model-status" => model_status(&args),
        "model-cleanup" => model_cleanup(&args),
        _ => {
            println!("AvaType — offline voice typing\n\nUSAGE:\n  avatype download-model [pack] [--with-optional]\n  avatype languages\n  avatype transcribe <file.wav> [lang|auto] [pack] [--threads N|auto|low|balanced|max]\n  avatype inspect <media-file>\n  avatype transcribe-media <file> [--lang fa|en|auto] [--pack id] [--track N] [--profile general|movie|education|short_form] [--workers N] [--engine-threads N] [--no-vad]\n  avatype export-subtitles <subtitle-id> [--format srt|vtt|txt|json] [--out path] [--bilingual]\n  avatype jobs [list|status|cancel|retry] [job-id]\n  avatype mcp-info\n  avatype update-check --metadata <path|https-url> [--channel stable|beta|nightly] [--platform linux|windows|macos|android|ios] [--arch x86_64|aarch64|armv7] [--current x.y.z] [--os-version x.y]\n  avatype model-status [--available-manifest <path>]\n  avatype model-cleanup <pack> [--confirm]\n  avatype doctor");
            Ok(())
        }
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn resolve_pack(
    mm: &ModelManager,
    pack_id: Option<&str>,
) -> avatype_core::Result<avatype_core::manifest::Pack> {
    match pack_id {
        Some(id) => mm.manifest.pack(id).cloned().ok_or_else(|| {
            Error::UnknownPack(format!("unknown pack {id}; run: avatype languages"))
        }),
        None => mm
            .manifest
            .default_pack()
            .cloned()
            .ok_or_else(|| "no default pack".into()),
    }
}

fn languages() -> avatype_core::Result<()> {
    let mm = ModelManager::with_default_dir()?;
    for lang in avatype_core::languages::LANGUAGES {
        let packs: Vec<&str> = avatype_core::languages::packs_for_language(&mm.manifest, lang.code)
            .iter()
            .map(|p| p.id.as_str())
            .collect();
        println!(
            "{:4} {:24} {:24} packs: {}",
            lang.code,
            lang.english_name,
            lang.native_name,
            packs.join(", ")
        );
    }
    println!(
        "\n{} languages, {} packs",
        avatype_core::languages::LANGUAGES.len(),
        mm.manifest.packs.len()
    );
    Ok(())
}

fn download_model(pack_id: Option<&str>) -> avatype_core::Result<()> {
    // `avatype download-model [pack] [--with-optional]`
    let args: Vec<String> = std::env::args().collect();
    let include_optional = args.iter().any(|a| a == "--with-optional");
    let pack_id = pack_id.filter(|id| !id.starts_with("--"));
    let mm = ModelManager::with_default_dir()?;
    let pack = resolve_pack(&mm, pack_id)?;
    println!(
        "pack {} ({}) — {:.1} MB to download -> {}",
        pack.id,
        pack.languages.join("+"),
        pack.download_bytes(include_optional) as f64 / 1e6,
        mm.dir.display()
    );
    let cancel = AtomicBool::new(false);
    let mut aggregator = ProgressAggregator::new(&pack, include_optional);
    mm.ensure_pack_with_optional(&pack, include_optional, &cancel, &mut |p| {
        let (done, total) = aggregator.observe(&p);
        eprint!(
            "\r{:.1}/{:.1} MB ({:.0}%)   ",
            done as f64 / 1e6,
            total as f64 / 1e6,
            aggregator.percent()
        );
    })?;
    eprintln!();
    println!("model ready (offline from here on)");
    Ok(())
}

/// Resolve `--threads <n|auto|low|balanced|max>` (absent = auto
/// budget) to an engine thread count. Numeric values are 1..=32;
/// modes go through the same core budget table as desktop
/// dictation, so benchmark numbers map to what the app would do.
fn resolve_threads(value: Option<&str>, available: usize) -> avatype_core::Result<usize> {
    use avatype_core::perf::{desktop_threads, DictationPerf};
    match value {
        None => Ok(desktop_threads(available, DictationPerf::Auto)),
        Some(v) => {
            if let Some(mode) = DictationPerf::parse(v) {
                return Ok(desktop_threads(available, mode));
            }
            match v.trim().parse::<usize>() {
                Ok(n) if (1..=32).contains(&n) => Ok(n),
                _ => Err(Error::InvalidArgument(format!(
                    "--threads must be 1..=32 or auto|low|balanced|max, got {v:?}"
                ))),
            }
        }
    }
}

fn transcribe(args: &[String]) -> avatype_core::Result<()> {
    // `--threads <value>` may appear anywhere after the command;
    // the rest stays positional: <file.wav> [lang|auto] [pack].
    let mut positional: Vec<&str> = Vec::new();
    let mut threads_arg: Option<&str> = None;
    let mut iter = args.iter().skip(2).peekable();
    while let Some(arg) = iter.next() {
        if arg == "--threads" {
            threads_arg = Some(
                iter.next()
                    .map(|s| s.as_str())
                    .ok_or("--threads needs a value (1..=32 or auto|low|balanced|max)")?,
            );
        } else if let Some(v) = arg.strip_prefix("--threads=") {
            threads_arg = Some(v);
        } else {
            positional.push(arg.as_str());
        }
    }
    let wav = positional
        .first()
        .ok_or("usage: avatype transcribe <file.wav> [fa|en|auto] [pack] [--threads N|auto|low|balanced|max]")?;
    let lang_arg = positional.get(1).copied().unwrap_or("auto");
    let available = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let threads = resolve_threads(threads_arg, available)?;
    let bytes = std::fs::read(wav)?;
    let (mono, rate) = audio::read_wav_pcm16(&bytes)?;
    let audio16k = audio::resample(&mono, rate, audio::TARGET_RATE);

    let mm = ModelManager::with_default_dir()?;
    // Pick the smallest installed pack that covers the language, or the
    // explicitly requested / default pack.
    let pack = match positional.get(2) {
        Some(id) => resolve_pack(&mm, Some(id))?,
        None if lang_arg != "auto" => {
            avatype_core::languages::packs_for_language(&mm.manifest, lang_arg)
                .into_iter()
                .find(|p| mm.is_installed(p))
                .cloned()
                .unwrap_or(resolve_pack(&mm, None)?)
        }
        None => resolve_pack(&mm, None)?,
    };
    if !mm.is_installed(&pack) {
        return Err(Error::ModelMissing(format!(
            "model pack {} not installed (or failed integrity check); \
             run: avatype download-model {}",
            pack.id, pack.id
        )));
    }
    let load_started = std::time::Instant::now();
    let engine = avatype_core::engine::TinyAsrEngine::load(&mm, &pack, threads)?;
    let load_ms = load_started.elapsed().as_secs_f64() * 1000.0;
    // Pack-aware resolution, no hardcoded fallback: explicit language is
    // validated against the pack, single-language packs need no
    // detection, failed detection on a multilingual pack is an error.
    let explicit = (lang_arg != "auto").then_some(lang_arg);
    let detected = if explicit.is_none() && pack.languages.len() > 1 {
        engine.detect_language(&audio16k).map(|(l, p)| {
            eprintln!("detected language: {l} (p={p:.2})");
            l
        })
    } else {
        None
    };
    let lang =
        avatype_core::languages::resolve_language(&pack.languages, explicit, detected.as_deref())?;
    // Final-pass timing on stderr (stdout stays the transcript):
    // scripts/benchmark-dictation.py parses this line to separate
    // recognition latency from model load.
    let transcribe_started = std::time::Instant::now();
    let words = engine.transcribe(&audio16k, &lang)?;
    let transcribe_ms = transcribe_started.elapsed().as_secs_f64() * 1000.0;
    eprintln!(
        "avatype: threads={threads} load_ms={load_ms:.1} transcribe_ms={transcribe_ms:.1} audio_s={:.2}",
        audio16k.len() as f64 / 16_000.0
    );
    println!("{}", words_to_text(&words));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::resolve_threads;

    #[test]
    fn resolve_threads_modes_and_numbers() {
        // 8-core machine through the desktop budget table.
        assert_eq!(resolve_threads(None, 8).unwrap(), 6);
        assert_eq!(resolve_threads(Some("auto"), 8).unwrap(), 6);
        assert_eq!(resolve_threads(Some("low"), 8).unwrap(), 2);
        assert_eq!(resolve_threads(Some("balanced"), 8).unwrap(), 6);
        assert_eq!(resolve_threads(Some("max"), 8).unwrap(), 7);
        assert_eq!(resolve_threads(Some("4"), 8).unwrap(), 4);
        assert_eq!(resolve_threads(Some("1"), 8).unwrap(), 1);
        assert!(resolve_threads(Some("0"), 8).is_err());
        assert!(resolve_threads(Some("33"), 8).is_err());
        assert!(resolve_threads(Some("turbo"), 8).is_err());
    }
}

fn doctor() -> avatype_core::Result<()> {
    let mm = ModelManager::with_default_dir()?;
    let pack = mm.manifest.default_pack().ok_or("no default pack")?.clone();
    println!("model dir: {}", mm.dir.display());
    println!("pack: {} languages={:?}", pack.id, pack.languages);
    for (f, (_, status)) in pack.files.iter().zip(mm.verify_pack(&pack)) {
        let label = match &status {
            avatype_core::model_manager::FileStatus::Installed => "installed".to_string(),
            avatype_core::model_manager::FileStatus::Missing => "MISSING".to_string(),
            avatype_core::model_manager::FileStatus::Corrupt(why) => {
                format!("CORRUPT ({why})")
            }
            avatype_core::model_manager::FileStatus::Unverified(why) => {
                format!("UNVERIFIED ({why})")
            }
        };
        println!(
            "  {label} {}{}",
            mm.installed_path(f).display(),
            if f.optional { " [optional]" } else { "" }
        );
    }
    println!("installed: {}", mm.is_installed(&pack));
    media_cli::doctor_ffmpeg();
    Ok(())
}

fn flag_value<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].as_str())
}

/// Explicit, user-invoked update check. AvaType never checks in the
/// background from the CLI; automatic checks are opt-in in the apps.
fn update_check(args: &[String]) -> avatype_core::Result<()> {
    use avatype_update::{
        Arch, Channel, Decision, HttpConfig, HttpMetadataFetcher, MetadataFetcher, Platform,
        UpdateManager, UpdateMetadata, UpdatePreferences, Version,
    };
    let source = flag_value(args, "--metadata").ok_or(
        "usage: avatype update-check --metadata <path|https-url> [--channel stable|beta|nightly]",
    )?;
    let bytes = if source.starts_with("https://") {
        HttpMetadataFetcher {
            config: HttpConfig::default(),
        }
        .fetch(source)
        .map_err(|e| Error::Msg(e.to_string()))?
    } else {
        std::fs::read(source)?
    };
    let meta = UpdateMetadata::parse(&bytes).map_err(|e| Error::Msg(e.to_string()))?;
    let current =
        Version::parse(flag_value(args, "--current").unwrap_or(env!("CARGO_PKG_VERSION")))
            .map_err(|e| Error::Msg(e.to_string()))?;
    let platform = match flag_value(args, "--platform") {
        Some(p) => Platform::parse(p).map_err(|e| Error::Msg(e.to_string()))?,
        None => Platform::current().ok_or("unknown platform; pass --platform")?,
    };
    let arch = match flag_value(args, "--arch") {
        Some(a) => Arch::parse(a).map_err(|e| Error::Msg(e.to_string()))?,
        None => Arch::current().ok_or("unknown architecture; pass --arch")?,
    };
    let mut prefs = UpdatePreferences::default();
    if let Some(channel) = flag_value(args, "--channel") {
        prefs.channel = Channel::parse(channel).map_err(|e| Error::Msg(e.to_string()))?;
    }
    let mut manager = UpdateManager::new(current.clone(), platform, arch)
        .with_os_version(flag_value(args, "--os-version").map(str::to_string));
    // Running this command is the manual check; it bypasses staged
    // rollout but not channel/platform/min-OS/withdrawn rules.
    match manager.evaluate_metadata(&meta, &prefs, true) {
        Decision::UpToDate { current } => println!("up to date ({current})"),
        Decision::UpdateAvailable { release, artifact } => {
            println!(
                "update available: {} -> {} ({}, channel {})",
                current, release.version, platform, release.channel
            );
            if !release.notes.is_empty() {
                println!("\n{}", release.notes);
            }
            println!(
                "artifact: {:?} {}/{} size={} sha256={} signature={}",
                artifact.format,
                artifact.platform,
                artifact.arch,
                artifact
                    .size_bytes
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "-".into()),
                artifact.sha256.as_deref().unwrap_or("-"),
                if artifact.signature.is_some() {
                    "present (not verified by this check)"
                } else {
                    "none published"
                }
            );
            println!(
                "download/install happens in the app after your approval; nothing was downloaded"
            );
        }
        Decision::RollbackAvailable {
            from, to, reason, ..
        } => {
            println!(
                "rollback available: {from} was withdrawn; return to {}{}",
                to.version,
                reason.map(|r| format!(" ({r})")).unwrap_or_default()
            );
        }
        Decision::NotOffered { latest, reason } => {
            println!("{latest} exists but is not offered to this install: {reason:?}");
        }
        Decision::NoMatchingRelease => {
            println!(
                "no release matches {platform}/{arch} on channel {}",
                prefs.channel
            );
        }
    }
    Ok(())
}

fn model_status(args: &[String]) -> avatype_core::Result<()> {
    let mm = ModelManager::with_default_dir()?;
    let available = match flag_value(args, "--available-manifest") {
        Some(path) => {
            let raw = std::fs::read_to_string(path)?;
            avatype_core::manifest::Manifest::parse(&raw)?
        }
        None => mm.manifest.clone(),
    };
    let catalog =
        avatype_update::model_catalog(&mm, &available).map_err(|e| Error::Msg(e.to_string()))?;
    for pack in catalog {
        println!(
            "{:8} {:?} languages={} installed={} available={} download={:.1} MB{}",
            pack.pack_id,
            pack.state,
            pack.languages.join("+"),
            pack.installed_version.as_deref().unwrap_or("-"),
            pack.available_version,
            pack.download_bytes as f64 / 1e6,
            if pack.update_available {
                " UPDATE AVAILABLE"
            } else {
                ""
            }
        );
    }
    let partials = avatype_update::partial_downloads(&mm).map_err(|e| Error::Msg(e.to_string()))?;
    for partial in partials {
        println!(
            "partial download: {} ({:.1} MB, resumable)",
            partial.file_name,
            partial.bytes as f64 / 1e6
        );
    }
    Ok(())
}

fn model_cleanup(args: &[String]) -> avatype_core::Result<()> {
    let pack_id = args
        .get(2)
        .filter(|a| !a.starts_with("--"))
        .ok_or("usage: avatype model-cleanup <pack> [--confirm]")?;
    let mm = ModelManager::with_default_dir()?;
    let plan = avatype_update::cleanup_plan(&mm, pack_id).map_err(|e| Error::Msg(e.to_string()))?;
    println!(
        "pack {}: remove {} file(s), reclaim {:.1} MB; keep shared: {}",
        plan.pack_id,
        plan.remove.len(),
        plan.reclaim_bytes as f64 / 1e6,
        if plan.keep_shared.is_empty() {
            "-".to_string()
        } else {
            plan.keep_shared.join(", ")
        }
    );
    for name in &plan.remove {
        println!("  remove {name}");
    }
    if !args.iter().any(|a| a == "--confirm") {
        println!("nothing removed; re-run with --confirm to apply");
        return Ok(());
    }
    avatype_update::cleanup_pack(&mm, pack_id, true).map_err(|e| Error::Msg(e.to_string()))?;
    println!("removed");
    Ok(())
}
