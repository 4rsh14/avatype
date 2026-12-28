//! AvaType desktop shell: microphone capture (cpal), streaming dictation
//! through avatype-core, text insertion with clipboard fallback, tray,
//! global shortcut (X11/Windows/macOS) and remote-control flags
//! (`--toggle`/`--cancel`/`--show`/`--hide`) for Wayland compositors
//! that bind their own shortcut.
//!
//! The selected model pack + dictation language live in [`AppState`]
//! (persisted in settings), so the button, hotkey, tray and `--toggle`
//! all dictate with the same pack the user picked — never an implicit
//! default.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use avatype_core::engine::TinyAsrEngine;
use avatype_core::model_manager::{ModelManager, Progress};
use avatype_core::storage::{HistoryEntry, Settings, Storage};
use avatype_core::{audio, words_to_text, AsrEngine, Event, Word};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

// ---------------------------------------------------------------- state

#[derive(Clone, Debug, PartialEq, Eq)]
struct Selection {
    pack_id: String,
    lang: String,
}

struct AppState {
    dictating: Arc<AtomicBool>,
    stop_flag: Arc<AtomicBool>,
    cancel_flag: Arc<AtomicBool>,
    selection: Mutex<Selection>,
    /// `Some` while a model download runs; the token cancels it and its
    /// presence rejects duplicate downloads.
    download_cancel: Mutex<Option<Arc<AtomicBool>>>,
    push_to_talk: AtomicBool,
    registered_hotkey: Mutex<Option<String>>,
}

#[derive(Serialize)]
struct Status {
    model_installed: bool,
    model_dir: String,
    dictating: bool,
    pack_id: String,
    lang: String,
    downloading: bool,
}

#[derive(Serialize)]
struct PackInfo {
    id: String,
    languages: Vec<String>,
    total_bytes: u64,
    installed: bool,
    default: bool,
}

/// Settings as exchanged with the frontend: core `Settings` plus the
/// desktop-only microphone choice (core has no mic field yet).
#[derive(Clone, Serialize, Deserialize)]
struct SettingsDto {
    ui_language: String,
    dictation_language: String,
    model_pack: String,
    hotkey: String,
    push_to_talk: bool,
    insert_text: bool,
    clipboard_fallback: bool,
    start_on_login: bool,
    keep_history: bool,
    dictionary: Vec<(String, String)>,
    mic_device: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct DesktopSettings {
    mic_device: Option<String>,
}

fn storage() -> Storage {
    let dir = avatype_core::model_manager::default_model_dir()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    Storage::new(dir)
}

fn desktop_settings() -> DesktopSettings {
    let path = storage().dir.join("desktop-settings.json");
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_desktop_settings(ds: &DesktopSettings) -> Result<(), String> {
    let dir = storage().dir;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = dir.join("desktop-settings.json.tmp");
    std::fs::write(
        &tmp,
        serde_json::to_string_pretty(ds).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, dir.join("desktop-settings.json")).map_err(|e| e.to_string())
}

fn current_settings_dto() -> SettingsDto {
    let s = storage().settings();
    SettingsDto {
        ui_language: s.ui_language,
        dictation_language: s.dictation_language,
        model_pack: s.model_pack,
        hotkey: s.hotkey,
        push_to_talk: s.push_to_talk,
        insert_text: s.insert_text,
        clipboard_fallback: s.clipboard_fallback,
        start_on_login: s.start_on_login,
        keep_history: s.keep_history,
        dictionary: s.dictionary.replacements,
        mic_device: desktop_settings().mic_device,
    }
}

// ------------------------------------------------- pure selection logic

type PackLangs = Vec<(String, Vec<String>)>;

fn pack_langs(mm: &ModelManager) -> PackLangs {
    mm.manifest
        .packs
        .iter()
        .map(|p| (p.id.clone(), p.languages.clone()))
        .collect()
}

/// Validate a (pack, language) pair. `lang == "auto"` is always allowed
/// (detection is constrained to the pack at dictation time); an explicit
/// language must belong to the pack. Empty pack id is an error here —
/// callers must pass the stored selection, not rely on a default.
fn validate_selection(packs: &PackLangs, pack_id: &str, lang: &str) -> Result<Selection, String> {
    let (_, langs) = packs
        .iter()
        .find(|(id, _)| id == pack_id)
        .ok_or_else(|| format!("unknown model pack {pack_id:?}"))?;
    if lang != "auto" && !langs.iter().any(|l| l == lang) {
        return Err(format!(
            "language {lang:?} is not in model pack {pack_id:?} (has: {})",
            langs.join(", ")
        ));
    }
    Ok(Selection {
        pack_id: pack_id.to_string(),
        lang: lang.to_string(),
    })
}

/// Startup normalization of persisted settings: an unknown pack falls
/// back to the manifest default pack, a language outside the pack
/// resets to "auto". Never invents a language.
fn normalize_selection(
    packs: &PackLangs,
    default_pack_id: &str,
    pack_id: &str,
    lang: &str,
) -> Selection {
    if let Ok(sel) = validate_selection(packs, pack_id, lang) {
        return sel;
    }
    if packs.iter().any(|(id, _)| id == pack_id) {
        // Pack exists, language doesn't belong to it.
        return Selection {
            pack_id: pack_id.to_string(),
            lang: "auto".into(),
        };
    }
    Selection {
        pack_id: default_pack_id.to_string(),
        lang: "auto".into(),
    }
}

/// Apply a pack/language change. Changing either mid-recording is
/// rejected (the running session keeps its pack; the UI disables the
/// selectors while dictating) rather than silently switching models
/// under a live session. A language that doesn't belong to the new
/// pack resets to "auto".
fn apply_selection_change(
    packs: &PackLangs,
    current: &Selection,
    new_pack_id: &str,
    new_lang: &str,
    dictating: bool,
) -> Result<Selection, String> {
    let (_, langs) = packs
        .iter()
        .find(|(id, _)| id == new_pack_id)
        .ok_or_else(|| format!("unknown model pack {new_pack_id:?}"))?;
    let lang = if new_lang == "auto" || langs.iter().any(|l| l == new_lang) {
        new_lang.to_string()
    } else {
        "auto".to_string()
    };
    let next = Selection {
        pack_id: new_pack_id.to_string(),
        lang,
    };
    if dictating && next != *current {
        return Err(
            "cannot change model pack or language while dictating; stop dictation first".into(),
        );
    }
    Ok(next)
}

/// Resolve the recognition language. Explicit language must be in the
/// pack. For "auto", a detection outside the pack (or no detection)
/// is an error the user sees — except a single-language pack, where
/// the only language is unambiguous. No silent fallback to any
/// particular language.
fn resolve_language(
    requested: &str,
    detected: Option<&str>,
    pack_languages: &[String],
) -> Result<String, String> {
    if requested != "auto" {
        if pack_languages.iter().any(|l| l == requested) {
            return Ok(requested.to_string());
        }
        return Err(format!(
            "language {requested:?} is not in the selected model pack (has: {})",
            pack_languages.join(", ")
        ));
    }
    if let Some(d) = detected {
        if pack_languages.iter().any(|l| l == d) {
            return Ok(d.to_string());
        }
    }
    if pack_languages.len() == 1 {
        return Ok(pack_languages[0].clone());
    }
    Err(
        "could not detect the dictation language for the selected model pack; \
         pick a language explicitly and try again"
            .into(),
    )
}

fn resolve_pack(mm: &ModelManager, pack_id: &str) -> Result<avatype_core::manifest::Pack, String> {
    // No empty-id defaulting: an empty id is a bug, surface it.
    mm.manifest
        .pack(pack_id)
        .cloned()
        .ok_or_else(|| format!("unknown model pack {pack_id:?}"))
}

fn persist_selection(sel: &Selection) -> Result<(), String> {
    let st = storage();
    let mut s = st.settings();
    s.model_pack = sel.pack_id.clone();
    s.dictation_language = sel.lang.clone();
    st.save_settings(&s).map_err(|e| e.to_string())
}

// ------------------------------------------------------- remote control

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RemoteAction {
    Toggle,
    Cancel,
    Show,
    Hide,
    None,
}

/// Parse remote-control flags. `--cancel` wins over `--toggle` (never
/// start dictating when the user asked to cancel), then `--hide`,
/// then `--show`.
fn parse_remote_action<I, S>(args: I) -> RemoteAction
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args.into_iter().map(|a| a.as_ref().to_string()).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--cancel") {
        RemoteAction::Cancel
    } else if has("--toggle") {
        RemoteAction::Toggle
    } else if has("--hide") {
        RemoteAction::Hide
    } else if has("--show") {
        RemoteAction::Show
    } else {
        RemoteAction::None
    }
}

/// Whether a forwarded invocation should raise the window. Toggle and
/// cancel (the Wayland shortcut path) must never steal focus; a plain
/// re-launch or explicit `--show` does.
fn should_show_window(action: RemoteAction) -> bool {
    matches!(action, RemoteAction::Show | RemoteAction::None)
}

// ----------------------------------------------------- download progress

/// Monotonic pack-download progress: completed files (downloaded or
/// already installed/skipped) + current file bytes, capped at the pack
/// total. Retries that restart a file (byte count goes backwards) and
/// partial resumes never move the reported value backwards.
struct ProgressTracker {
    files: Vec<(String, u64)>,
    completed: HashSet<String>,
    current_file: Option<String>,
    current_done: u64,
    peak_done: u64,
}

impl ProgressTracker {
    fn new(files: Vec<(String, u64)>) -> Self {
        Self {
            files,
            completed: HashSet::new(),
            current_file: None,
            current_done: 0,
            peak_done: 0,
        }
    }

    fn total(&self) -> u64 {
        self.files.iter().map(|(_, b)| b).sum()
    }

    fn file_bytes(&self, file: &str) -> u64 {
        self.files
            .iter()
            .find(|(name, _)| name == file)
            .map(|(_, b)| *b)
            .unwrap_or(0)
    }

    fn completed_bytes(&self) -> u64 {
        self.files
            .iter()
            .filter(|(name, _)| self.completed.contains(name))
            .map(|(_, b)| *b)
            .sum()
    }

    fn on_downloading(&mut self, file: &str, done: u64) {
        if self.current_file.as_deref() != Some(file) {
            self.current_file = Some(file.to_string());
            self.current_done = 0;
        }
        // Cap at the file's declared size; keep the max within the file
        // so a retry restarting from 0 doesn't regress the total.
        self.current_done = self.current_done.max(done.min(self.file_bytes(file)));
        self.refresh_peak();
    }

    fn on_file_complete(&mut self, file: &str) {
        self.completed.insert(file.to_string());
        if self.current_file.as_deref() == Some(file) {
            self.current_file = None;
            self.current_done = 0;
        }
        self.refresh_peak();
    }

    fn refresh_peak(&mut self) {
        let done = self.done();
        self.peak_done = self.peak_done.max(done);
    }

    fn done(&self) -> u64 {
        let current = match &self.current_file {
            Some(f) if !self.completed.contains(f) => self.current_done,
            _ => 0,
        };
        (self.completed_bytes() + current).min(self.total())
    }

    /// Reported (done, total, percent): monotonic, percent ≤ 100.
    fn report(&self) -> (u64, u64, u32) {
        let total = self.total();
        let done = self.peak_done.max(self.done()).min(total);
        let percent = if total == 0 {
            100
        } else {
            ((done as u128 * 100) / total as u128) as u32
        };
        (done, total, percent.min(100))
    }
}

// ------------------------------------------------------------ audio bits

fn i16_to_f32(v: i16) -> f32 {
    v as f32 / 32768.0
}
fn u16_to_f32(v: u16) -> f32 {
    (v as f32 - 32768.0) / 32768.0
}
fn i8_to_f32(v: i8) -> f32 {
    v as f32 / 128.0
}
fn u8_to_f32(v: u8) -> f32 {
    (v as f32 - 128.0) / 128.0
}
fn i32_to_f32(v: i32) -> f32 {
    v as f32 / 2_147_483_648.0
}
fn u32_to_f32(v: u32) -> f32 {
    (v as f64 - 2_147_483_648.0) as f32 / 2_147_483_648.0
}

/// Bounded-channel send with drop-newest overflow: the capture callback
/// must never block (it runs on the audio thread) and memory must stay
/// bounded if recognition falls behind. Drops are counted.
fn try_send_drop_newest(
    tx: &mpsc::SyncSender<Vec<f32>>,
    chunk: Vec<f32>,
    dropped: &AtomicU64,
) -> bool {
    match tx.try_send(chunk) {
        Ok(()) => true,
        Err(mpsc::TrySendError::Full(_)) => {
            let n = dropped.fetch_add(1, Ordering::Relaxed) + 1;
            if n == 1 || n % 100 == 0 {
                eprintln!("avatype: audio channel full, dropped {n} chunk(s) so far");
            }
            false
        }
        Err(mpsc::TrySendError::Disconnected(_)) => false,
    }
}

// ---------------------------------------------------------------- hotkey

fn parse_hotkey(
    s: &str,
) -> Result<
    (
        tauri_plugin_global_shortcut::Modifiers,
        tauri_plugin_global_shortcut::Code,
    ),
    String,
> {
    use tauri_plugin_global_shortcut::{Code, Modifiers};
    let mut mods = Modifiers::empty();
    let mut code: Option<Code> = None;
    for part in s.split('+') {
        let p = part.trim().to_ascii_lowercase();
        match p.as_str() {
            "" => return Err(format!("invalid hotkey {s:?}")),
            "alt" | "option" => mods |= Modifiers::ALT,
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "shift" => mods |= Modifiers::SHIFT,
            "meta" | "cmd" | "command" | "super" | "win" => mods |= Modifiers::META,
            "space" => code = Some(Code::Space),
            _ => {
                let c = match p.as_str() {
                    "a" => Code::KeyA,
                    "b" => Code::KeyB,
                    "c" => Code::KeyC,
                    "d" => Code::KeyD,
                    "e" => Code::KeyE,
                    "f" => Code::KeyF,
                    "g" => Code::KeyG,
                    "h" => Code::KeyH,
                    "i" => Code::KeyI,
                    "j" => Code::KeyJ,
                    "k" => Code::KeyK,
                    "l" => Code::KeyL,
                    "m" => Code::KeyM,
                    "n" => Code::KeyN,
                    "o" => Code::KeyO,
                    "p" => Code::KeyP,
                    "q" => Code::KeyQ,
                    "r" => Code::KeyR,
                    "s" => Code::KeyS,
                    "t" => Code::KeyT,
                    "u" => Code::KeyU,
                    "v" => Code::KeyV,
                    "w" => Code::KeyW,
                    "x" => Code::KeyX,
                    "y" => Code::KeyY,
                    "z" => Code::KeyZ,
                    "0" => Code::Digit0,
                    "1" => Code::Digit1,
                    "2" => Code::Digit2,
                    "3" => Code::Digit3,
                    "4" => Code::Digit4,
                    "5" => Code::Digit5,
                    "6" => Code::Digit6,
                    "7" => Code::Digit7,
                    "8" => Code::Digit8,
                    "9" => Code::Digit9,
                    "f1" => Code::F1,
                    "f2" => Code::F2,
                    "f3" => Code::F3,
                    "f4" => Code::F4,
                    "f5" => Code::F5,
                    "f6" => Code::F6,
                    "f7" => Code::F7,
                    "f8" => Code::F8,
                    "f9" => Code::F9,
                    "f10" => Code::F10,
                    "f11" => Code::F11,
                    "f12" => Code::F12,
                    other => return Err(format!("unsupported hotkey key {other:?} in {s:?}")),
                };
                if code.is_some() {
                    return Err(format!("hotkey {s:?} has more than one key"));
                }
                code = Some(c);
            }
        }
    }
    let code = code.ok_or_else(|| format!("hotkey {s:?} has no key"))?;
    Ok((mods, code))
}

fn register_hotkey(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
    let (mods, code) = parse_hotkey(hotkey)?;
    let shortcut = Shortcut::new(if mods.is_empty() { None } else { Some(mods) }, code);
    let handle = app.clone();
    app.global_shortcut()
        .on_shortcut(shortcut, move |_app, _sc, event| {
            let state = handle.state::<AppState>();
            match event.state() {
                ShortcutState::Pressed => {
                    if state.push_to_talk.load(Ordering::Relaxed) {
                        start_if_idle(&handle);
                    } else {
                        toggle_dictation(&handle);
                    }
                }
                ShortcutState::Released => {
                    if state.push_to_talk.load(Ordering::Relaxed) {
                        state.stop_flag.store(true, Ordering::Relaxed);
                    }
                }
            }
        })
        .map_err(|e| e.to_string())?;
    *app.state::<AppState>().registered_hotkey.lock().unwrap() = Some(hotkey.to_string());
    Ok(())
}

fn unregister_hotkey(app: &AppHandle, hotkey: &str) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
    if let Ok((mods, code)) = parse_hotkey(hotkey) {
        let shortcut = Shortcut::new(if mods.is_empty() { None } else { Some(mods) }, code);
        let _ = app.global_shortcut().unregister(shortcut);
    }
}

// ---------------------------------------------------------- start on login

#[allow(dead_code)] // used on Linux; tested on every platform
fn linux_autostart_entry(exe: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=AvaType\nExec=\"{exe}\" --hide\nX-GNOME-Autostart-enabled=true\n"
    )
}

#[allow(dead_code)] // used on macOS; tested on every platform
fn macos_launch_agent(exe: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>app.avatype.desktop</string><key>ProgramArguments</key><array><string>{exe}</string><string>--hide</string></array><key>RunAtLoad</key><true/></dict></plist>\n"
    )
}

/// Enable/disable start-on-login with the platform's per-user mechanism
/// (XDG autostart / LaunchAgent / HKCU Run key). No admin rights, no
/// extra plugin dependency.
fn apply_start_on_login(enabled: bool) -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .display()
        .to_string();
    #[cfg(target_os = "linux")]
    {
        let dir = std::env::var("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| {
                std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config")
            })
            .join("autostart");
        let file = dir.join("avatype.desktop");
        if enabled {
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            std::fs::write(&file, linux_autostart_entry(&exe)).map_err(|e| e.to_string())
        } else {
            match std::fs::remove_file(&file) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e.to_string()),
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let dir = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("Library/LaunchAgents");
        let file = dir.join("app.avatype.desktop.plist");
        if enabled {
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            std::fs::write(&file, macos_launch_agent(&exe)).map_err(|e| e.to_string())
        } else {
            match std::fs::remove_file(&file) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e.to_string()),
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let status = if enabled {
            std::process::Command::new("reg")
                .args([
                    "add",
                    key,
                    "/v",
                    "AvaType",
                    "/t",
                    "REG_SZ",
                    "/d",
                    &format!("\"{exe}\" --hide"),
                    "/f",
                ])
                .status()
        } else {
            std::process::Command::new("reg")
                .args(["delete", key, "/v", "AvaType", "/f"])
                .status()
        }
        .map_err(|e| e.to_string())?;
        // Deleting a value that doesn't exist exits non-zero; that's fine.
        if enabled && !status.success() {
            return Err("failed to set start-on-login registry value".into());
        }
        Ok(())
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (enabled, exe);
        Err("start on login is not supported on this platform".into())
    }
}

// ---------------------------------------------------------------- commands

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

#[tauri::command]
fn get_status(state: State<'_, AppState>) -> Result<Status, String> {
    let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
    let sel = state.selection.lock().unwrap().clone();
    let pack = resolve_pack(&mm, &sel.pack_id)?;
    Ok(Status {
        model_installed: mm.is_installed(&pack),
        model_dir: mm.dir.display().to_string(),
        dictating: state.dictating.load(Ordering::Relaxed),
        pack_id: sel.pack_id,
        lang: sel.lang,
        downloading: state.download_cancel.lock().unwrap().is_some(),
    })
}

#[tauri::command]
fn get_settings() -> SettingsDto {
    current_settings_dto()
}

#[tauri::command]
fn set_selection(
    state: State<'_, AppState>,
    pack_id: String,
    lang: String,
) -> Result<SettingsDto, String> {
    let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
    let packs = pack_langs(&mm);
    let mut guard = state.selection.lock().unwrap();
    let next = apply_selection_change(
        &packs,
        &guard,
        &pack_id,
        &lang,
        state.dictating.load(Ordering::Relaxed),
    )?;
    persist_selection(&next)?;
    *guard = next;
    drop(guard);
    Ok(current_settings_dto())
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: SettingsDto,
) -> Result<SettingsDto, String> {
    // Validate everything before persisting anything.
    parse_hotkey(&settings.hotkey)?;
    if settings.ui_language != "fa" && settings.ui_language != "en" {
        return Err(format!(
            "unsupported UI language {:?}",
            settings.ui_language
        ));
    }
    let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
    let packs = pack_langs(&mm);
    {
        let mut guard = state.selection.lock().unwrap();
        let next = apply_selection_change(
            &packs,
            &guard,
            &settings.model_pack,
            &settings.dictation_language,
            state.dictating.load(Ordering::Relaxed),
        )?;
        *guard = next;
    }
    let sel = state.selection.lock().unwrap().clone();

    let st = storage();
    let core = Settings {
        ui_language: settings.ui_language.clone(),
        dictation_language: sel.lang.clone(),
        model_pack: sel.pack_id.clone(),
        hotkey: settings.hotkey.clone(),
        push_to_talk: settings.push_to_talk,
        insert_text: settings.insert_text,
        clipboard_fallback: settings.clipboard_fallback,
        start_on_login: settings.start_on_login,
        keep_history: settings.keep_history,
        dictionary: avatype_core::text::Dictionary {
            replacements: settings
                .dictionary
                .iter()
                .filter(|(from, _)| !from.trim().is_empty())
                .cloned()
                .collect(),
        },
    };
    st.save_settings(&core).map_err(|e| e.to_string())?;
    save_desktop_settings(&DesktopSettings {
        mic_device: settings.mic_device.clone().filter(|m| !m.is_empty()),
    })?;
    state
        .push_to_talk
        .store(settings.push_to_talk, Ordering::Relaxed);

    // Re-register the global shortcut if it changed. Failure (e.g.
    // Wayland, where registration is expected to fail) is a warning,
    // not a reason to reject the whole settings save.
    let previous = state.registered_hotkey.lock().unwrap().clone();
    if previous.as_deref() != Some(settings.hotkey.as_str()) {
        if let Some(old) = &previous {
            unregister_hotkey(&app, old);
        }
        if let Err(e) = register_hotkey(&app, &settings.hotkey) {
            let _ = app.emit(
                "settings-warning",
                format!(
                    "global shortcut {} could not be registered ({e}); \
                     on Wayland bind a compositor shortcut to `avatype --toggle` instead",
                    settings.hotkey
                ),
            );
            // Best effort: restore the previous shortcut.
            if let Some(old) = &previous {
                let _ = register_hotkey(&app, old);
            }
        }
    }
    apply_start_on_login(settings.start_on_login)?;
    Ok(current_settings_dto())
}

#[tauri::command]
fn list_microphones() -> Result<Vec<String>, String> {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    let devices = host.input_devices().map_err(|e| e.to_string())?;
    let mut names: Vec<String> = devices.filter_map(|d| d.name().ok()).collect();
    names.sort();
    names.dedup();
    Ok(names)
}

#[tauri::command]
async fn download_model(
    app: AppHandle,
    state: State<'_, AppState>,
    pack_id: Option<String>,
) -> Result<(), String> {
    let pack_id = match pack_id {
        Some(id) if !id.is_empty() => id,
        _ => state.selection.lock().unwrap().pack_id.clone(),
    };
    // Claim the single download slot; a second request is rejected
    // instead of running a duplicate download of the same files.
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut slot = state.download_cancel.lock().unwrap();
        if slot.is_some() {
            return Err("a model download is already in progress".into());
        }
        *slot = Some(cancel.clone());
    }
    let result = tauri::async_runtime::spawn_blocking(move || {
        let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
        let pack = resolve_pack(&mm, &pack_id)?;
        let mut tracker = ProgressTracker::new(
            pack.files
                .iter()
                .map(|f| (f.install_as.clone(), f.bytes))
                .collect(),
        );
        let emit = |app: &AppHandle, tracker: &ProgressTracker, phase: &str, file: &str| {
            let (done, total, percent) = tracker.report();
            let _ = app.emit(
                "model-progress",
                serde_json::json!({
                    "done": done, "total": total, "percent": percent,
                    "phase": phase, "file": file,
                }),
            );
        };
        emit(&app, &tracker, "downloading", "");
        let result = mm
            .ensure_pack(&pack, &cancel, &mut |p| match p {
                Progress::Downloading { file, done, .. } => {
                    tracker.on_downloading(&file, done);
                    emit(&app, &tracker, "downloading", &file);
                }
                Progress::Verifying { file } => emit(&app, &tracker, "verifying", &file),
                Progress::Installing { file } => emit(&app, &tracker, "installing", &file),
                Progress::Done { file } | Progress::AlreadyInstalled { file } => {
                    tracker.on_file_complete(&file);
                    emit(&app, &tracker, "downloading", &file);
                }
            })
            .map_err(|e| e.to_string());
        if result.is_ok() {
            // Ensure the UI lands on exactly 100%.
            for (name, _) in tracker.files.clone() {
                tracker.on_file_complete(&name);
            }
            emit(&app, &tracker, "done", "");
        }
        result
    })
    .await;
    // Always release the download slot, even if the task panicked.
    *state.download_cancel.lock().unwrap() = None;
    result.map_err(|e| e.to_string())?
}

#[tauri::command]
fn cancel_download(state: State<'_, AppState>) {
    if let Some(cancel) = state.download_cancel.lock().unwrap().as_ref() {
        cancel.store(true, Ordering::Relaxed);
    }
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
    lang: Option<String>,
    pack_id: Option<String>,
) -> Result<(), String> {
    // Explicit args update+persist the selection; omitted args use the
    // stored selection. Either way the pack is never empty/defaulted.
    if lang.is_some() || pack_id.is_some() {
        let current = state.selection.lock().unwrap().clone();
        let pack_id = pack_id.unwrap_or_else(|| current.pack_id.clone());
        let lang = lang.unwrap_or_else(|| current.lang.clone());
        let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
        let packs = pack_langs(&mm);
        let mut guard = state.selection.lock().unwrap();
        let next = apply_selection_change(
            &packs,
            &guard,
            &pack_id,
            &lang,
            state.dictating.load(Ordering::Relaxed),
        )?;
        persist_selection(&next)?;
        *guard = next;
    }
    start_if_idle(&app);
    Ok(())
}

#[tauri::command]
fn stop_dictation(state: State<'_, AppState>) {
    state.stop_flag.store(true, Ordering::Relaxed);
}

#[tauri::command]
fn cancel_dictation(state: State<'_, AppState>) {
    state.cancel_flag.store(true, Ordering::Relaxed);
    state.stop_flag.store(true, Ordering::Relaxed);
}

/// Start dictation with the stored selection if not already running.
fn start_if_idle(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.dictating.swap(true, Ordering::Relaxed) {
        return;
    }
    state.stop_flag.store(false, Ordering::Relaxed);
    state.cancel_flag.store(false, Ordering::Relaxed);
    let sel = state.selection.lock().unwrap().clone();
    let dictating = state.dictating.clone();
    let stop_flag = state.stop_flag.clone();
    let cancel_flag = state.cancel_flag.clone();
    let app = app.clone();
    let _ = app.emit("dictation-state", true);
    std::thread::spawn(move || {
        if let Err(e) = run_dictation(&app, &sel, &stop_flag, &cancel_flag) {
            let _ = app.emit("dictation-error", e);
        }
        dictating.store(false, Ordering::Relaxed);
        let _ = app.emit("dictation-state", false);
    });
}

fn toggle_dictation(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.dictating.load(Ordering::Relaxed) {
        state.stop_flag.store(true, Ordering::Relaxed);
    } else {
        start_if_idle(app);
    }
}

fn cancel_current_dictation(app: &AppHandle) {
    let state = app.state::<AppState>();
    state.cancel_flag.store(true, Ordering::Relaxed);
    state.stop_flag.store(true, Ordering::Relaxed);
}

fn run_dictation(
    app: &AppHandle,
    sel: &Selection,
    stop_flag: &AtomicBool,
    cancel_flag: &AtomicBool,
) -> Result<(), String> {
    let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
    let pack = resolve_pack(&mm, &sel.pack_id)?;
    // Validate the explicit language against the pack before recording.
    if sel.lang != "auto" {
        resolve_language(&sel.lang, None, &pack.languages)?;
    }
    if !mm.is_installed(&pack) {
        return Err(format!(
            "model pack {:?} is not installed; download it first",
            sel.pack_id
        ));
    }
    let settings = storage().settings();
    let mic_device = desktop_settings().mic_device;
    let mut engine = TinyAsrEngine::load(&mm, &pack, 4).map_err(|e| e.to_string())?;
    engine.set_dictionary_phrases(settings.dictionary.context_phrases());

    // Bounded channel: ~48 chunks of headroom; drop-newest on overflow
    // (counted + logged) instead of unbounded growth.
    let (tx, rx) = mpsc::sync_channel::<Vec<f32>>(48);
    let capture_stop = Arc::new(AtomicBool::new(false));
    let capture_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let dropped = Arc::new(AtomicU64::new(0));
    let capture_thread = {
        let capture_stop = capture_stop.clone();
        let capture_error = capture_error.clone();
        let dropped = dropped.clone();
        std::thread::spawn(move || {
            if let Err(e) = capture_mic(tx, &capture_stop, mic_device.as_deref(), &dropped) {
                let mut slot = capture_error.lock().unwrap();
                if slot.is_none() {
                    *slot = Some(e);
                }
            }
        })
    };

    let started = std::time::Instant::now();
    let mut buffered: Vec<f32> = Vec::new();
    let mut lang = if sel.lang == "auto" {
        String::new()
    } else {
        sel.lang.clone()
    };
    let mut committed: Vec<Word> = Vec::new();
    let mut failure: Option<String> = None;

    // Phase 1: buffer until the language is known (explicit, or ~2 s of
    // audio for auto-detection). Keeping detection before the streaming
    // session exists avoids holding an engine borrow across detection.
    while lang.is_empty() && !stop_flag.load(Ordering::Relaxed) {
        if let Some(e) = capture_error.lock().unwrap().clone() {
            failure = Some(e);
            break;
        }
        match rx.recv_timeout(std::time::Duration::from_millis(100)) {
            Ok(chunk) => {
                let _ = app.emit("mic-level", audio::rms_level(&chunk).min(1.0));
                buffered.extend_from_slice(&chunk);
                if buffered.len() >= 32_000 {
                    let detected = engine.detect_language(&buffered).map(|(l, _)| l);
                    match resolve_language("auto", detected.as_deref(), &pack.languages) {
                        Ok(l) => lang = l,
                        Err(e) => failure = Some(e),
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                if !stop_flag.load(Ordering::Relaxed) {
                    failure = Some(
                        capture_error
                            .lock()
                            .unwrap()
                            .clone()
                            .unwrap_or_else(|| "microphone stream ended unexpectedly".into()),
                    );
                }
                break;
            }
        }
        if failure.is_some() {
            break;
        }
    }

    // Phase 2: stream through a session in the resolved language. If
    // recording stopped during phase 1 (short utterance, language still
    // unknown), `session` stays None and we do a file pass below.
    let mut session = None;
    if failure.is_none() && !lang.is_empty() {
        match engine.session(&lang, false) {
            Ok(mut sess) => {
                handle_events(app, sess.push(&buffered), &mut committed);
                buffered.clear();
                session = Some(sess);
            }
            Err(e) => failure = Some(e.to_string()),
        }
    }
    if failure.is_none() {
        if let Some(sess) = session.as_mut() {
            while !stop_flag.load(Ordering::Relaxed) {
                if let Some(e) = capture_error.lock().unwrap().clone() {
                    failure = Some(e);
                    break;
                }
                match rx.recv_timeout(std::time::Duration::from_millis(100)) {
                    Ok(chunk) => {
                        let _ = app.emit("mic-level", audio::rms_level(&chunk).min(1.0));
                        handle_events(app, sess.push(&chunk), &mut committed);
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        if !stop_flag.load(Ordering::Relaxed) {
                            failure =
                                Some(capture_error.lock().unwrap().clone().unwrap_or_else(|| {
                                    "microphone stream ended unexpectedly".into()
                                }));
                        }
                        break;
                    }
                }
            }
        }
    }

    capture_stop.store(true, Ordering::Relaxed);
    let _ = capture_thread.join();
    if let Some(e) = failure {
        return Err(e);
    }
    if cancel_flag.load(Ordering::Relaxed) {
        // Cancelled: discard, insert nothing, keep no history.
        let _ = app.emit(
            "dictation-text",
            serde_json::json!({ "kind": "cancelled", "text": "" }),
        );
        return Ok(());
    }
    // Drain whatever arrived while stopping.
    while let Ok(chunk) = rx.try_recv() {
        if session.is_none() {
            buffered.extend_from_slice(&chunk);
        } else if let Some(s) = session.as_mut() {
            handle_events(app, s.push(&chunk), &mut committed);
        }
    }

    if let Some(sess) = session.as_mut() {
        handle_events(app, sess.finish(), &mut committed);
    } else {
        // Very short utterance: detect + file pass over the buffer.
        drop(session);
        if lang.is_empty() {
            let detected = engine.detect_language(&buffered).map(|(l, _)| l);
            lang = resolve_language("auto", detected.as_deref(), &pack.languages)?;
        }
        committed = engine.transcribe(&buffered, &lang)?;
    }

    let dropped_n = dropped.load(Ordering::Relaxed);
    if dropped_n > 0 {
        let _ = app.emit(
            "dictation-warning",
            format!("microphone audio fell behind recognition; {dropped_n} chunk(s) were dropped"),
        );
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

/// Capture from the selected (or default) microphone. Supports the
/// sample formats CPAL devices commonly report (F32/I16/U16, plus
/// I8/U8/I32/U32/F64), mixes to mono and resamples to 16 kHz via core.
/// Missing/disconnected devices and stream errors are returned as
/// errors for the UI — never a panic, never silent empty audio.
fn capture_mic(
    tx: mpsc::SyncSender<Vec<f32>>,
    stop: &AtomicBool,
    mic_name: Option<&str>,
    dropped: &Arc<AtomicU64>,
) -> Result<(), String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let host = cpal::default_host();
    let device = match mic_name {
        Some(name) => host
            .input_devices()
            .map_err(|e| e.to_string())?
            .find(|d| d.name().map(|n| n == name).unwrap_or(false))
            .ok_or_else(|| {
                format!("selected microphone {name:?} not found; pick another in settings")
            })?,
        None => host.default_input_device().ok_or("no microphone found")?,
    };
    let config = device
        .default_input_config()
        .map_err(|e| format!("microphone configuration error: {e}"))?;
    let channels = config.channels() as usize;
    let rate = config.sample_rate().0;
    let stream_config: cpal::StreamConfig = config.clone().into();

    // Stream errors (device unplugged etc.) are recorded and stop the
    // capture loop so run_dictation can surface them.
    let stream_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let err_slot = stream_error.clone();
    let err_fn = move |err: cpal::StreamError| {
        eprintln!("avatype: microphone stream error: {err}");
        let mut slot = err_slot.lock().unwrap();
        if slot.is_none() {
            *slot = Some(format!("microphone error: {err}"));
        }
    };

    macro_rules! build {
        ($t:ty, $conv:expr) => {{
            let tx = tx.clone();
            let dropped = dropped.clone();
            device
                .build_input_stream(
                    &stream_config,
                    move |data: &[$t], _| {
                        let conv: fn($t) -> f32 = $conv;
                        let f32s: Vec<f32> = data.iter().map(|&v| conv(v)).collect();
                        let mono16k = audio::to_engine_format(&f32s, channels, rate);
                        try_send_drop_newest(&tx, mono16k, &dropped);
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| format!("could not open microphone stream: {e}"))?
        }};
    }

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => build!(f32, |v: f32| v),
        cpal::SampleFormat::I16 => build!(i16, i16_to_f32),
        cpal::SampleFormat::U16 => build!(u16, u16_to_f32),
        cpal::SampleFormat::I8 => build!(i8, i8_to_f32),
        cpal::SampleFormat::U8 => build!(u8, u8_to_f32),
        cpal::SampleFormat::I32 => build!(i32, i32_to_f32),
        cpal::SampleFormat::U32 => build!(u32, u32_to_f32),
        cpal::SampleFormat::F64 => build!(f64, |v: f64| v as f32),
        other => return Err(format!("unsupported microphone sample format: {other:?}")),
    };
    stream
        .play()
        .map_err(|e| format!("could not start microphone stream: {e}"))?;
    while !stop.load(Ordering::Relaxed) {
        if let Some(e) = stream_error.lock().unwrap().clone() {
            drop(stream);
            return Err(e);
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    drop(stream);
    if let Some(e) = stream_error.lock().unwrap().clone() {
        return Err(e);
    }
    Ok(())
}

/// Paste modifier: Command (Meta) on macOS, Control elsewhere.
fn paste_modifier() -> enigo::Key {
    #[cfg(target_os = "macos")]
    {
        enigo::Key::Meta
    }
    #[cfg(not(target_os = "macos"))]
    {
        enigo::Key::Control
    }
}

/// Insert into the focused app. Primary: synthetic typing (enigo).
/// Fallback: clipboard + paste shortcut (Cmd+V on macOS, Ctrl+V on
/// Windows/Linux). On Wayland synthetic input is restricted by the
/// compositor; clipboard is the reliable path there.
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
                    let modifier = paste_modifier();
                    let _ = enigo.key(modifier, Direction::Press);
                    let _ = enigo.key(Key::Unicode('v'), Direction::Click);
                    let _ = enigo.key(modifier, Direction::Release);
                }
            }
        }
    }
}

fn initial_selection() -> Selection {
    let settings = storage().settings();
    match ModelManager::with_default_dir() {
        Ok(mm) => {
            let packs = pack_langs(&mm);
            let default_id = mm
                .manifest
                .default_pack()
                .map(|p| p.id.clone())
                .unwrap_or_else(|| settings.model_pack.clone());
            normalize_selection(
                &packs,
                &default_id,
                &settings.model_pack,
                &settings.dictation_language,
            )
        }
        Err(_) => Selection {
            pack_id: settings.model_pack,
            lang: settings.dictation_language,
        },
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    let initial_action = parse_remote_action(args.iter().skip(1));
    let settings = storage().settings();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(
            move |app, argv, _cwd| {
                // Wayland: compositor shortcut runs `avatype --toggle`;
                // the already-running instance receives it here. Toggle and
                // cancel must not raise/focus the window.
                let action = parse_remote_action(argv.iter().skip(1));
                match action {
                    RemoteAction::Toggle => toggle_dictation(app),
                    RemoteAction::Cancel => cancel_current_dictation(app),
                    RemoteAction::Hide => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.hide();
                        }
                    }
                    RemoteAction::Show | RemoteAction::None => {}
                }
                if should_show_window(action) {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            },
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState {
            dictating: Arc::new(AtomicBool::new(false)),
            stop_flag: Arc::new(AtomicBool::new(false)),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            selection: Mutex::new(initial_selection()),
            download_cancel: Mutex::new(None),
            push_to_talk: AtomicBool::new(settings.push_to_talk),
            registered_hotkey: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            list_packs,
            get_status,
            get_settings,
            save_settings,
            set_selection,
            list_microphones,
            download_model,
            cancel_download,
            get_history,
            clear_history,
            start_dictation,
            stop_dictation,
            cancel_dictation
        ])
        .setup(move |app| {
            // Tray: toggle (stored pack/language), cancel, show, quit.
            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::TrayIconBuilder;
            let toggle =
                MenuItem::with_id(app, "toggle", "Start/stop dictation", true, None::<&str>)?;
            let cancel = MenuItem::with_id(app, "cancel", "Cancel dictation", true, None::<&str>)?;
            let show = MenuItem::with_id(app, "show", "Show AvaType", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &cancel, &show, &quit])?;
            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => toggle_dictation(app),
                    "cancel" => cancel_current_dictation(app),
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

            // Global shortcut from settings where the platform allows
            // it (X11, Windows, macOS). Registration failure on
            // Wayland is expected and documented; --toggle covers it.
            let hotkey = storage().settings().hotkey;
            if let Err(e) = register_hotkey(app.handle(), &hotkey) {
                eprintln!(
                    "avatype: global shortcut {hotkey} not registered ({e}); \
                     on Wayland bind a compositor shortcut to `avatype --toggle`"
                );
            }

            match initial_action {
                RemoteAction::Toggle => {
                    // First launch via --toggle: start dictating right
                    // away, without raising the window.
                    if let Some(w) = app.get_webview_window("main") {
                        let _ = w.hide();
                    }
                    let handle = app.handle().clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(600));
                        start_if_idle(&handle);
                    });
                }
                RemoteAction::Hide | RemoteAction::Cancel => {
                    if let Some(w) = app.get_webview_window("main") {
                        let _ = w.hide();
                    }
                }
                RemoteAction::Show | RemoteAction::None => {}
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

#[cfg(test)]
mod tests {
    use super::*;

    fn packs() -> PackLangs {
        vec![
            ("en-fa".into(), vec!["en".into(), "fa".into()]),
            ("de".into(), vec!["de".into()]),
            ("multi".into(), vec!["fr".into(), "es".into()]),
        ]
    }

    #[test]
    fn selection_requires_known_pack_and_member_language() {
        assert!(validate_selection(&packs(), "en-fa", "fa").is_ok());
        assert!(validate_selection(&packs(), "en-fa", "auto").is_ok());
        assert!(validate_selection(&packs(), "de", "fa").is_err());
        assert!(validate_selection(&packs(), "", "auto").is_err());
        assert!(validate_selection(&packs(), "nope", "auto").is_err());
    }

    #[test]
    fn normalize_persisted_selection() {
        // Valid persisted selection (non-default pack) is kept.
        assert_eq!(
            normalize_selection(&packs(), "en-fa", "multi", "es"),
            Selection {
                pack_id: "multi".into(),
                lang: "es".into()
            }
        );
        // Language outside pack resets to auto, pack kept.
        assert_eq!(
            normalize_selection(&packs(), "en-fa", "de", "fa"),
            Selection {
                pack_id: "de".into(),
                lang: "auto".into()
            }
        );
        // Unknown pack falls back to default pack + auto (not a language).
        assert_eq!(
            normalize_selection(&packs(), "en-fa", "gone", "fa"),
            Selection {
                pack_id: "en-fa".into(),
                lang: "auto".into()
            }
        );
    }

    #[test]
    fn pack_change_resets_foreign_language_and_is_blocked_while_dictating() {
        let cur = Selection {
            pack_id: "en-fa".into(),
            lang: "fa".into(),
        };
        let next = apply_selection_change(&packs(), &cur, "multi", "fa", false).unwrap();
        assert_eq!(
            next,
            Selection {
                pack_id: "multi".into(),
                lang: "auto".into()
            }
        );
        // Same change while dictating is rejected, not applied silently.
        assert!(apply_selection_change(&packs(), &cur, "multi", "auto", true).is_err());
        // No-op change while dictating is fine.
        assert!(apply_selection_change(&packs(), &cur, "en-fa", "fa", true).is_ok());
    }

    #[test]
    fn language_resolution_never_falls_back_to_a_fixed_language() {
        let en_fa = vec!["en".to_string(), "fa".to_string()];
        assert_eq!(resolve_language("en", None, &en_fa).unwrap(), "en");
        assert!(resolve_language("de", None, &en_fa).is_err());
        assert_eq!(resolve_language("auto", Some("fa"), &en_fa).unwrap(), "fa");
        // Detection failure / out-of-pack detection is an error, not "fa".
        assert!(resolve_language("auto", None, &en_fa).is_err());
        assert!(resolve_language("auto", Some("de"), &en_fa).is_err());
        // Single-language pack is unambiguous.
        assert_eq!(
            resolve_language("auto", None, &["de".to_string()]).unwrap(),
            "de"
        );
    }

    #[test]
    fn remote_actions_parse_and_focus_rules() {
        assert_eq!(parse_remote_action(["--toggle"]), RemoteAction::Toggle);
        assert_eq!(parse_remote_action(["--cancel"]), RemoteAction::Cancel);
        assert_eq!(parse_remote_action(["--show"]), RemoteAction::Show);
        assert_eq!(parse_remote_action(["--hide"]), RemoteAction::Hide);
        assert_eq!(parse_remote_action(Vec::<&str>::new()), RemoteAction::None);
        // Cancel wins over toggle.
        assert_eq!(
            parse_remote_action(["--toggle", "--cancel"]),
            RemoteAction::Cancel
        );
        assert!(!should_show_window(RemoteAction::Toggle));
        assert!(!should_show_window(RemoteAction::Cancel));
        assert!(!should_show_window(RemoteAction::Hide));
        assert!(should_show_window(RemoteAction::Show));
        assert!(should_show_window(RemoteAction::None));
    }

    #[test]
    fn progress_is_monotonic_capped_and_counts_skipped_files() {
        let mut t = ProgressTracker::new(vec![
            ("a.tzf".into(), 100),
            ("b.bin".into(), 300),
            ("c.onnx".into(), 100),
        ]);
        assert_eq!(t.report(), (0, 500, 0));
        // Already-installed (skipped) file counts in full.
        t.on_file_complete("a.tzf");
        assert_eq!(t.report(), (100, 500, 20));
        // Partial resume: done includes previously downloaded bytes.
        t.on_downloading("b.bin", 150);
        assert_eq!(t.report(), (250, 500, 50));
        // Retry restarting the file must not regress.
        t.on_downloading("b.bin", 10);
        assert_eq!(t.report(), (250, 500, 50));
        // Overshoot is capped at file size, then completion counts once.
        t.on_downloading("b.bin", 9999);
        assert_eq!(t.report(), (400, 500, 80));
        t.on_file_complete("b.bin");
        t.on_file_complete("b.bin");
        assert_eq!(t.report(), (400, 500, 80));
        t.on_downloading("c.onnx", 100);
        t.on_file_complete("c.onnx");
        assert_eq!(t.report(), (500, 500, 100));
    }

    #[test]
    fn sample_format_conversions() {
        assert_eq!(i16_to_f32(0), 0.0);
        assert_eq!(i16_to_f32(-32768), -1.0);
        assert!((i16_to_f32(32767) - 0.99997).abs() < 0.001);
        assert_eq!(u16_to_f32(32768), 0.0);
        assert_eq!(u16_to_f32(0), -1.0);
        assert!((u16_to_f32(65535) - 0.99997).abs() < 0.001);
        assert_eq!(u8_to_f32(128), 0.0);
        assert_eq!(i8_to_f32(-128), -1.0);
    }

    #[test]
    fn bounded_channel_drops_newest_and_counts() {
        let (tx, rx) = mpsc::sync_channel::<Vec<f32>>(2);
        let dropped = AtomicU64::new(0);
        assert!(try_send_drop_newest(&tx, vec![1.0], &dropped));
        assert!(try_send_drop_newest(&tx, vec![2.0], &dropped));
        assert!(!try_send_drop_newest(&tx, vec![3.0], &dropped));
        assert_eq!(dropped.load(Ordering::Relaxed), 1);
        // Oldest retained, newest dropped.
        assert_eq!(rx.recv().unwrap(), vec![1.0]);
        assert_eq!(rx.recv().unwrap(), vec![2.0]);
    }

    #[test]
    fn hotkey_parsing() {
        use tauri_plugin_global_shortcut::{Code, Modifiers};
        let (m, c) = parse_hotkey("Alt+Space").unwrap();
        assert_eq!(m, Modifiers::ALT);
        assert_eq!(c, Code::Space);
        let (m, c) = parse_hotkey("ctrl+shift+d").unwrap();
        assert_eq!(m, Modifiers::CONTROL | Modifiers::SHIFT);
        assert_eq!(c, Code::KeyD);
        assert!(parse_hotkey("Alt+").is_err());
        assert!(parse_hotkey("Alt").is_err());
        assert!(parse_hotkey("Alt+Banana").is_err());
        assert!(parse_hotkey("A+B").is_err());
    }

    #[test]
    fn paste_modifier_matches_platform() {
        #[cfg(target_os = "macos")]
        assert!(matches!(paste_modifier(), enigo::Key::Meta));
        #[cfg(not(target_os = "macos"))]
        assert!(matches!(paste_modifier(), enigo::Key::Control));
    }

    #[test]
    fn autostart_entries_start_hidden() {
        assert!(linux_autostart_entry("/usr/bin/avatype").contains("--hide"));
        assert!(macos_launch_agent("/Applications/AvaType").contains("--hide"));
    }
}
