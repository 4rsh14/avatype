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
        "download-model" => download_model(),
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

fn download_model() -> avatype_core::Result<()> {
    let mm = ModelManager::with_default_dir()?;
    let pack = mm.manifest.default_pack().ok_or("no default pack")?.clone();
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
    let pack = mm.manifest.default_pack().ok_or("no default pack")?.clone();
    if !mm.is_installed(&pack) {
        return Err("model not installed; run: avatype download-model".into());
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
