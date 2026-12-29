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
        _ => {
            println!("AvaType — offline voice typing\n\nUSAGE:\n  avatype download-model [pack] [--with-optional]\n  avatype languages\n  avatype transcribe <file.wav> [lang|auto] [pack]\n  avatype inspect <media-file>\n  avatype transcribe-media <file> [--lang fa|en|auto] [--pack id] [--track N] [--profile general|movie|education|short_form]\n  avatype export-subtitles <subtitle-id> [--format srt|vtt|txt|json] [--out path] [--bilingual]\n  avatype jobs [list|status|cancel|retry] [job-id]\n  avatype mcp-info\n  avatype doctor");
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

fn transcribe(args: &[String]) -> avatype_core::Result<()> {
    let wav = args
        .get(2)
        .ok_or("usage: avatype transcribe <file.wav> [fa|en|auto]")?;
    let lang_arg = args.get(3).map(|s| s.as_str()).unwrap_or("auto");
    let bytes = std::fs::read(wav)?;
    let (mono, rate) = audio::read_wav_pcm16(&bytes)?;
    let audio16k = audio::resample(&mono, rate, audio::TARGET_RATE);

    let mm = ModelManager::with_default_dir()?;
    // Pick the smallest installed pack that covers the language, or the
    // explicitly requested / default pack.
    let pack = match args.get(4) {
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
    let mut engine = avatype_core::engine::TinyAsrEngine::load(&mm, &pack, 4)?;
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
    let words = engine.transcribe(&audio16k, &lang)?;
    println!("{}", words_to_text(&words));
    Ok(())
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
