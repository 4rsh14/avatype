//! AvaType CLI: `avatype download-model`, `avatype transcribe <wav> [fa|en|auto]`,
//! `avatype doctor`. Also the Wayland remote-control surface later:
//! shells bind a compositor shortcut to the running app's toggle command.

use std::sync::atomic::AtomicBool;

use avatype_core::model_manager::{ModelManager, Progress};
use avatype_core::{audio, words_to_text, AsrEngine};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let result = match cmd {
        "download-model" => download_model(args.get(2).map(|s| s.as_str())),
        "languages" => languages(),
        "transcribe" => transcribe(&args),
        "doctor" => doctor(),
        _ => {
            println!("AvaType — offline voice typing (fa/en)\n\nUSAGE:\n  avatype download-model\n  avatype transcribe <file.wav> [fa|en|auto]\n  avatype doctor");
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
        Some(id) => mm
            .manifest
            .pack(id)
            .cloned()
            .ok_or_else(|| format!("unknown pack {id}; run: avatype languages").into()),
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
    let mm = ModelManager::with_default_dir()?;
    let pack = resolve_pack(&mm, pack_id)?;
    println!(
        "pack {} ({}) — {:.1} MB total -> {}",
        pack.id,
        pack.languages.join("+"),
        pack.total_bytes() as f64 / 1e6,
        mm.dir.display()
    );
    let cancel = AtomicBool::new(false);
    mm.ensure_pack(&pack, &cancel, &mut |p| match p {
        Progress::Downloading { file, done, total } => {
            eprint!(
                "\r{file}: {:.1}/{:.1} MB",
                done as f64 / 1e6,
                total as f64 / 1e6
            )
        }
        Progress::Verifying { file } => eprintln!("\nverifying {file}"),
        Progress::Installing { file } => eprintln!("installing {file}"),
        Progress::Done { file } => eprintln!("done {file}"),
        Progress::AlreadyInstalled { file } => eprintln!("already installed {file}"),
    })?;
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
        return Err(format!(
            "model pack {} not installed; run: avatype download-model {}",
            pack.id, pack.id
        )
        .into());
    }
    let mut engine = avatype_core::engine::TinyAsrEngine::load(&mm, &pack, 4)?;
    let lang = if lang_arg == "auto" {
        engine
            .detect_language(&audio16k)
            .map(|(l, p)| {
                eprintln!("detected language: {l} (p={p:.2})");
                l
            })
            .unwrap_or_else(|| "fa".into())
    } else {
        lang_arg.to_string()
    };
    let words = engine.transcribe(&audio16k, &lang)?;
    println!("{}", words_to_text(&words));
    Ok(())
}

fn doctor() -> avatype_core::Result<()> {
    let mm = ModelManager::with_default_dir()?;
    let pack = mm.manifest.default_pack().ok_or("no default pack")?.clone();
    println!("model dir: {}", mm.dir.display());
    println!("pack: {} languages={:?}", pack.id, pack.languages);
    for f in &pack.files {
        let p = mm.installed_path(f);
        println!(
            "  {} {}",
            if p.is_file() {
                "installed"
            } else {
                "MISSING  "
            },
            p.display()
        );
    }
    println!("installed: {}", mm.is_installed(&pack));
    Ok(())
}
