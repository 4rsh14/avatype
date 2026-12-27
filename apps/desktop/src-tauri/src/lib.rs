//! AvaType desktop shell: microphone capture (cpal), streaming dictation
//! through avatype-core, text insertion with clipboard fallback, tray,
//! global shortcut (X11/Windows/macOS) and `--toggle` remote control
//! for Wayland compositors that bind their own shortcut.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use avatype_core::engine::TinyAsrEngine;
use avatype_core::model_manager::{ModelManager, Progress};
use avatype_core::storage::{HistoryEntry, Storage};
use avatype_core::{audio, words_to_text, AsrEngine, Event, Word};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

struct AppState {
    dictating: Arc<AtomicBool>,
    stop_flag: Arc<AtomicBool>,
    lang: Mutex<String>,
}

#[derive(Serialize)]
struct Status {
    model_installed: bool,
    model_dir: String,
    dictating: bool,
}

#[derive(Serialize)]
struct PackInfo {
    id: String,
    languages: Vec<String>,
    total_bytes: u64,
    installed: bool,
    default: bool,
}

#[tauri::command]
fn list_packs() -> Result<Vec<PackInfo>, String> {
    let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
    Ok(mm
        .manifest
        .packs
        .iter()
        .map(|pack| PackInfo {
            id: pack.id.clone(),
            languages: pack.languages.clone(),
            total_bytes: pack.total_bytes(),
            installed: mm.is_installed(pack),
            default: pack.default,
        })
        .collect())
}

fn resolve_pack(mm: &ModelManager, pack_id: &str) -> Result<avatype_core::manifest::Pack, String> {
    if pack_id.is_empty() {
        mm.manifest.default_pack().cloned().ok_or_else(|| "no default pack".to_string())
    } else {
        mm.manifest
            .pack(pack_id)
            .cloned()
            .ok_or_else(|| format!("unknown pack {pack_id}"))
    }
}

fn storage() -> Storage {
    let dir = avatype_core::model_manager::default_model_dir()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    Storage::new(dir)
}

#[tauri::command]
fn get_status(state: State<'_, AppState>, pack_id: String) -> Result<Status, String> {
    let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
    let pack = resolve_pack(&mm, &pack_id)?;
    Ok(Status {
        model_installed: mm.is_installed(&pack),
        model_dir: mm.dir.display().to_string(),
        dictating: state.dictating.load(Ordering::Relaxed),
    })
}

#[tauri::command]
async fn download_model(app: AppHandle, pack_id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
        let pack = resolve_pack(&mm, &pack_id)?;
        let total = pack.total_bytes();
        let mut base = 0u64;
        let cancel = AtomicBool::new(false);
        mm.ensure_pack(&pack, &cancel, &mut |p| match p {
            Progress::Downloading {
                done,
                total: file_total,
                ..
            } => {
                let _ = app.emit(
                    "model-progress",
                    serde_json::json!({ "done": base + done, "total": total }),
                );
                if done >= file_total {
                    // progress continues with the next file
                }
            }
            Progress::Done { .. } | Progress::AlreadyInstalled { .. } => {
                base += pack.files.iter().map(|f| f.bytes).sum::<u64>()
                    / pack.files.len().max(1) as u64;
            }
            _ => {}
        })
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn get_history() -> Vec<HistoryEntry> {
    storage().history()
}

#[tauri::command]
fn clear_history() -> Result<(), String> {
    storage().clear_history().map_err(|e| e.to_string())
}

#[tauri::command]
fn start_dictation(
    app: AppHandle,
    state: State<'_, AppState>,
    lang: String,
    pack_id: String,
) -> Result<(), String> {
    if state.dictating.swap(true, Ordering::Relaxed) {
        return Ok(());
    }
    state.stop_flag.store(false, Ordering::Relaxed);
    *state.lang.lock().unwrap() = lang.clone();
    let dictating = state.dictating.clone();
    let stop_flag = state.stop_flag.clone();
    std::thread::spawn(move || {
        if let Err(e) = run_dictation(&app, &lang, &pack_id, &stop_flag) {
            let _ = app.emit("dictation-error", e);
        }
        dictating.store(false, Ordering::Relaxed);
    });
    Ok(())
}

#[tauri::command]
fn stop_dictation(state: State<'_, AppState>) {
    state.stop_flag.store(true, Ordering::Relaxed);
}

fn run_dictation(
    app: &AppHandle,
    lang_arg: &str,
    pack_id: &str,
    stop_flag: &AtomicBool,
) -> Result<(), String> {
    let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
    let pack = resolve_pack(&mm, pack_id)?;
    if !mm.is_installed(&pack) {
        return Err("model not installed".into());
    }
    let settings = storage().settings();
    let mut engine = TinyAsrEngine::load(&mm, &pack, 4).map_err(|e| e.to_string())?;
    engine.set_dictionary_phrases(settings.dictionary.context_phrases());

    // Microphone capture on its own thread; samples flow over a channel.
    let (tx, rx) = mpsc::channel::<Vec<f32>>();
    let capture_stop = Arc::new(AtomicBool::new(false));
    let capture_thread = {
        let capture_stop = capture_stop.clone();
        std::thread::spawn(move || capture_mic(tx, &capture_stop))
    };

    let started = std::time::Instant::now();
    let mut buffered: Vec<f32> = Vec::new();
    let mut session = None;
    let mut lang = if lang_arg == "auto" {
        String::new()
    } else {
        lang_arg.to_string()
    };
    let mut committed: Vec<Word> = Vec::new();

    while !stop_flag.load(Ordering::Relaxed) {
        let chunk = match rx.recv_timeout(std::time::Duration::from_millis(100)) {
            Ok(c) => c,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        let _ = app.emit("mic-level", audio::rms_level(&chunk).min(1.0));

        if session.is_none() {
            buffered.extend_from_slice(&chunk);
            // Auto language: wait for ~2 s of audio, detect, then stream.
            if lang.is_empty() && buffered.len() < 32_000 {
                continue;
            }
            if lang.is_empty() {
                lang = engine
                    .detect_language(&buffered)
                    .map(|(l, _)| l)
                    .unwrap_or_else(|| "fa".into());
            }
            let mut s = engine.session(&lang, false).map_err(|e| e.to_string())?;
            handle_events(app, s.push(&buffered), &mut committed);
            buffered.clear();
            session = Some(s);
        } else if let Some(s) = session.as_mut() {
            handle_events(app, s.push(&chunk), &mut committed);
        }
    }

    capture_stop.store(true, Ordering::Relaxed);
    let _ = capture_thread.join();
    // Drain whatever arrived while stopping.
    while let Ok(chunk) = rx.try_recv() {
        if session.is_none() {
            buffered.extend_from_slice(&chunk);
        } else if let Some(s) = session.as_mut() {
            handle_events(app, s.push(&chunk), &mut committed);
        }
    }

    if session.is_none() {
        // Very short utterance: detect + file pass over the buffer.
        if lang.is_empty() {
            lang = engine
                .detect_language(&buffered)
                .map(|(l, _)| l)
                .unwrap_or_else(|| "fa".into());
        }
        committed = engine.transcribe(&buffered, &lang)?;
    } else if let Some(s) = session.as_mut() {
        handle_events(app, s.finish(), &mut committed);
    }

    let raw = words_to_text(&committed);
    let text = avatype_core::text::normalize_spacing(&settings.dictionary.apply(&raw));
    if !text.is_empty() {
        if settings.insert_text {
            insert_text(&text, settings.clipboard_fallback);
        }
        let _ = storage().add_history(
            HistoryEntry {
                at: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
                language: lang.clone(),
                text: text.clone(),
                duration_s: started.elapsed().as_secs_f32(),
            },
            settings.keep_history,
        );
    }
    let _ = app.emit(
        "dictation-text",
        serde_json::json!({ "kind": "final", "text": text }),
    );
    Ok(())
}

fn handle_events(app: &AppHandle, events: Vec<Event>, committed: &mut Vec<Word>) {
    for event in events {
        match event {
            Event::Commit(words) => {
                committed.extend(words);
                let _ = app.emit(
                    "dictation-text",
                    serde_json::json!({ "kind": "commit", "text": words_to_text(committed) }),
                );
            }
            Event::Replace(words) => {
                *committed = words;
                let _ = app.emit(
                    "dictation-text",
                    serde_json::json!({ "kind": "commit", "text": words_to_text(committed) }),
                );
            }
            Event::Partial { open, tail } => {
                let mut all = open;
                all.extend(tail);
                let _ = app.emit(
                    "dictation-text",
                    serde_json::json!({ "kind": "partial", "text": words_to_text(&all) }),
                );
            }
            Event::Eou { .. } => {}
        }
    }
}

fn capture_mic(tx: mpsc::Sender<Vec<f32>>, stop: &AtomicBool) -> Result<(), String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let host = cpal::default_host();
    let device = host.default_input_device().ok_or("no microphone found")?;
    let config = device.default_input_config().map_err(|e| e.to_string())?;
    let channels = config.channels() as usize;
    let rate = config.sample_rate().0;
    let err_tx = tx.clone();
    let stream = device
        .build_input_stream(
            &config.into(),
            move |data: &[f32], _| {
                let mono16k = audio::to_engine_format(data, channels, rate);
                let _ = tx.send(mono16k);
            },
            move |err| {
                let _ = err_tx.send(Vec::new());
                eprintln!("microphone error: {err}");
            },
            None,
        )
        .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    drop(stream);
    Ok(())
}

/// Insert into the focused app. Primary: synthetic typing (enigo).
/// Fallback: clipboard + paste shortcut. On Wayland synthetic input is
/// restricted by the compositor; clipboard is the reliable path there.
fn insert_text(text: &str, clipboard_fallback: bool) {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let typed = match Enigo::new(&Settings::default()) {
        Ok(mut enigo) => enigo.text(text).is_ok(),
        Err(_) => false,
    };
    if typed {
        return;
    }
    if clipboard_fallback {
        if let Ok(mut clipboard) = arboard::Clipboard::new() {
            if clipboard.set_text(text.to_string()).is_ok() {
                if let Ok(mut enigo) = Enigo::new(&Settings::default()) {
                    let _ = enigo.key(Key::Control, Direction::Press);
                    let _ = enigo.key(Key::Unicode('v'), Direction::Click);
                    let _ = enigo.key(Key::Control, Direction::Release);
                }
            }
        }
    }
}

fn toggle_dictation(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.dictating.load(Ordering::Relaxed) {
        state.stop_flag.store(true, Ordering::Relaxed);
    } else {
        let lang = state.lang.lock().unwrap().clone();
        let _ = start_dictation(app.clone(), state, lang, String::new());
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    let remote_toggle = args.iter().any(|a| a == "--toggle" || a == "--cancel");

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(
            move |app, argv, _cwd| {
                // Wayland: compositor shortcut runs `avatype --toggle`;
                // the already-running instance receives it here.
                if argv.iter().any(|a| a == "--toggle") {
                    toggle_dictation(app);
                } else if argv.iter().any(|a| a == "--cancel") {
                    app.state::<AppState>()
                        .stop_flag
                        .store(true, Ordering::Relaxed);
                }
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            },
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState {
            dictating: Arc::new(AtomicBool::new(false)),
            stop_flag: Arc::new(AtomicBool::new(false)),
            lang: Mutex::new("auto".into()),
        })
        .invoke_handler(tauri::generate_handler![
            list_packs,
            get_status,
            download_model,
            get_history,
            clear_history,
            start_dictation,
            stop_dictation
        ])
        .setup(move |app| {
            // Tray with show/quit.
            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::TrayIconBuilder;
            let show = MenuItem::with_id(app, "show", "Show AvaType", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            // Global shortcut where the platform allows it (X11, Windows,
            // macOS). Registration failure on Wayland is expected and
            // documented; --toggle covers that case.
            use tauri_plugin_global_shortcut::{
                Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
            };
            let shortcut = Shortcut::new(Some(Modifiers::ALT), Code::Space);
            let handle = app.handle().clone();
            let _ = app
                .global_shortcut()
                .on_shortcut(shortcut, move |_app, _sc, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_dictation(&handle);
                    }
                });

            if remote_toggle {
                // First launch via --toggle: start dictating right away.
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(600));
                    toggle_dictation(&handle);
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Close button hides to tray; dictation keeps working.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running AvaType");
}
