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

mod media_studio;

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use avatype_core::dictation::{DictationEvent, DictationMachine};
use avatype_core::engine::TinyAsrEngine;
use avatype_core::model_manager::{ModelManager, Progress};
use avatype_core::perf::{desktop_threads, DictationPerf};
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
    /// Current recording-overlay snapshot (for `get_overlay_state`,
    /// so a late-loading overlay webview never renders blank).
    overlay: Mutex<OverlaySnapshot>,
    /// Bumped on every overlay transition; a pending auto-hide only
    /// fires if its generation is still current.
    overlay_gen: AtomicU64,
    /// Formal dictation lifecycle (core state machine). The atomic
    /// flags still drive the capture loop; the machine is fed at
    /// every boundary so illegal transitions are logged, not silent.
    machine: Mutex<DictationMachine>,
    /// Floating Mini Voice Studio snapshot (polled via
    /// `get_mini_state`; see the mini-window section below for why
    /// polling stays alongside the event capability).
    mini: Mutex<MiniSnapshot>,
    /// Last mini geometry write (throttles move/resize persistence).
    mini_geometry_saved: Mutex<Option<std::time::Instant>>,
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
    /// Dictation performance preference: "auto" | "low" |
    /// "balanced" | "max" (core `perf::DictationPerf`). Defaults
    /// so a frontend that predates the field still saves.
    #[serde(default = "default_dictation_perf")]
    dictation_perf: String,
    /// Offline speech translation: speak source, type target.
    /// Defaults keep older frontends saving safely.
    #[serde(default)]
    translation_enabled: bool,
    #[serde(default = "default_translation_source")]
    translation_source: String,
    #[serde(default = "default_translation_target")]
    translation_target: String,
    /// Engine: "auto" (TinyTranslate primary, Bergamot fallback),
    /// "tinytranslate" or "bergamot" (0.6.0).
    #[serde(default = "default_translation_engine")]
    translation_engine: String,
    /// TinyTranslate beam width 1..=4 (1 = greedy/fastest).
    #[serde(default = "default_translation_beam")]
    translation_beam: u8,
}

fn default_translation_engine() -> String {
    "auto".into()
}

fn default_translation_beam() -> u8 {
    avatype_core::translation::DEFAULT_BEAM
}

fn default_translation_source() -> String {
    "fa".into()
}

fn default_translation_target() -> String {
    "en".into()
}

fn default_dictation_perf() -> String {
    DictationPerf::Auto.as_str().to_string()
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct DesktopSettings {
    mic_device: Option<String>,
    /// Dictation performance preference (see `SettingsDto`);
    /// "auto" when absent, so pre-0.5.4 files load unchanged.
    #[serde(default = "default_dictation_perf")]
    dictation_perf: String,
    /// Floating Mini Voice Studio (0.4.0): off by default, pin and
    /// geometry remembered where the platform permits. All fields
    /// default, so pre-0.4.0 desktop-settings.json files load as-is.
    mini_enabled: bool,
    mini_pinned: bool,
    mini_x: Option<i32>,
    mini_y: Option<i32>,
    mini_w: Option<u32>,
    mini_h: Option<u32>,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            mic_device: None,
            dictation_perf: default_dictation_perf(),
            mini_enabled: false,
            mini_pinned: false,
            mini_x: None,
            mini_y: None,
            mini_w: None,
            mini_h: None,
        }
    }
}

impl DesktopSettings {
    /// The stored preference, normalized: anything unparseable
    /// (hand-edited file, future value) reads as Auto rather than
    /// failing dictation.
    fn dictation_perf_mode(&self) -> DictationPerf {
        DictationPerf::parse(&self.dictation_perf).unwrap_or_default()
    }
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
    let raw = std::fs::read_to_string(path).ok();
    let pinned_absent = raw
        .as_deref()
        .map(|text| !text.contains("\"mini_pinned\""))
        .unwrap_or(true);
    let mut ds: DesktopSettings = raw
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    if pinned_absent {
        ds.mini_pinned = true;
    }
    ds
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
    let ds = desktop_settings();
    let dictation_perf = ds.dictation_perf_mode().as_str().to_string();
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
        mic_device: ds.mic_device,
        dictation_perf,
        translation_enabled: s.translation.enabled,
        translation_source: s.translation.source.clone(),
        translation_target: s.translation.target.clone(),
        translation_engine: s.translation.engine.as_str().to_string(),
        translation_beam: s.translation.beam,
    }
}

// ------------------------------------------------- pure selection logic

/// One catalog entry per manifest pack: (id, languages, total
/// bytes, installed). Installed state comes from the core registry
/// snapshot (verified files, shared assets hashed once), so every
/// selection decision below is installed-aware: a language covered
/// by ANY installed pack is available, however many packs cover it.
type PackLangs = Vec<(String, Vec<String>, u64, bool)>;

fn pack_langs(mm: &ModelManager) -> PackLangs {
    let installed: std::collections::HashMap<String, bool> = mm
        .registry_snapshot()
        .into_iter()
        .map(|r| (r.pack_id, r.installed))
        .collect();
    mm.manifest
        .packs
        .iter()
        .map(|p| {
            (
                p.id.clone(),
                p.languages.clone(),
                p.total_bytes(),
                installed.get(&p.id).copied().unwrap_or(false),
            )
        })
        .collect()
}

/// Smallest installed pack covering `lang`, if any (core
/// `packs_for_language` order: smallest download first).
fn smallest_installed_covering<'a>(packs: &'a PackLangs, lang: &str) -> Option<&'a str> {
    packs
        .iter()
        .filter(|(_, langs, _, installed)| *installed && langs.iter().any(|l| l == lang))
        .min_by_key(|(_, _, bytes, _)| *bytes)
        .map(|(id, _, _, _)| id.as_str())
}

/// Validate a (pack, language) pair. `lang == "auto"` is always allowed
/// (detection is constrained to the pack at dictation time); an explicit
/// language must belong to the pack. Empty pack id is an error here —
/// callers must pass the stored selection, not rely on a default.
fn validate_selection(packs: &PackLangs, pack_id: &str, lang: &str) -> Result<Selection, String> {
    let (_, langs, _, _) = packs
        .iter()
        .find(|(id, _, _, _)| id == pack_id)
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

/// Startup normalization of persisted settings, installed-aware.
/// A persisted pack that is installed is kept as-is (language
/// outside it resets to "auto"). When the persisted pack is NOT
/// installed (deleted, or never downloaded) but the persisted
/// language is covered by an installed pack, the smallest installed
/// covering pack is selected instead — e.g. en-fa persisted with
/// only en-es-it-pt installed still dictates English with no
/// download. For "auto", the smallest installed pack covering
/// every language of the persisted pack is selected, preserving
/// the auto-detection scope. Otherwise the persisted pack stays
/// the download target; an unknown pack falls back to the manifest
/// default pack + "auto". Never invents a language.
fn normalize_selection(
    packs: &PackLangs,
    default_pack_id: &str,
    pack_id: &str,
    lang: &str,
) -> Selection {
    let persisted = packs.iter().find(|(id, _, _, _)| id == pack_id);
    if let Some((_, langs, _, installed)) = persisted {
        if *installed {
            let lang = if lang == "auto" || langs.iter().any(|l| l == lang) {
                lang.to_string()
            } else {
                "auto".to_string()
            };
            return Selection {
                pack_id: pack_id.to_string(),
                lang,
            };
        }
    }
    if lang != "auto" && !lang.is_empty() {
        if let Some(covering) = smallest_installed_covering(packs, lang) {
            return Selection {
                pack_id: covering.to_string(),
                lang: lang.to_string(),
            };
        }
    }
    if let Some((_, langs, _, _)) = persisted {
        if lang == "auto" || lang.is_empty() {
            // Auto: reuse an installed pack that covers the whole
            // persisted pack, smallest first.
            let superset = packs
                .iter()
                .filter(|(_, other, _, installed)| {
                    *installed && langs.iter().all(|l| other.iter().any(|o| o == l))
                })
                .min_by_key(|(_, _, bytes, _)| *bytes);
            if let Some((id, _, _, _)) = superset {
                return Selection {
                    pack_id: id.clone(),
                    lang: "auto".into(),
                };
            }
        }
        if validate_selection(packs, pack_id, lang).is_ok() {
            // Valid pair, just not downloaded yet: keep it as the
            // download target rather than silently switching packs.
            return Selection {
                pack_id: pack_id.to_string(),
                lang: lang.to_string(),
            };
        }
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
    let (_, langs, _, installed) = packs
        .iter()
        .find(|(id, _, _, _)| id == new_pack_id)
        .ok_or_else(|| format!("unknown model pack {new_pack_id:?}"))?;
    let lang = if new_lang == "auto" || langs.iter().any(|l| l == new_lang) {
        new_lang.to_string()
    } else {
        "auto".to_string()
    };
    // Language-first requests reuse an installed covering pack: if
    // the requested pack is not installed but another installed
    // pack covers the explicit language, select that instead of
    // pointing dictation at a pack that would need a download.
    // "auto" keeps the requested pack (it may be an intentional
    // download target).
    let pack_id = if !installed && lang != "auto" {
        smallest_installed_covering(packs, &lang)
            .map(|id| id.to_string())
            .unwrap_or_else(|| new_pack_id.to_string())
    } else {
        new_pack_id.to_string()
    };
    let next = Selection { pack_id, lang };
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
    detected: Option<(&str, f32)>,
    pack_languages: &[String],
) -> Result<String, String> {
    // Delegate to core: pack-aware, confidence-gated, no fallback.
    avatype_core::languages::resolve_language_confident(
        pack_languages,
        Some(requested),
        detected,
        avatype_core::languages::DEFAULT_MIN_LID_CONFIDENCE,
    )
    .map_err(|e| e.to_string())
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
    // If the selected pack was removed while running but an
    // installed pack covers the dictation language, report that
    // effective selection (dictation resolves the same way) instead
    // of claiming no model is installed.
    let (sel, pack) = if mm.is_installed(&pack) {
        (sel, pack)
    } else {
        let default_id = mm
            .manifest
            .default_pack()
            .map(|p| p.id.clone())
            .unwrap_or_else(|| sel.pack_id.clone());
        let effective = normalize_selection(&pack_langs(&mm), &default_id, &sel.pack_id, &sel.lang);
        let effective_pack = resolve_pack(&mm, &effective.pack_id)?;
        (effective, effective_pack)
    };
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
    if !matches!(settings.ui_language.as_str(), "fa" | "en" | "ar") {
        return Err(format!(
            "unsupported UI language {:?}",
            settings.ui_language
        ));
    }
    let dictation_perf = DictationPerf::parse(&settings.dictation_perf).ok_or_else(|| {
        format!(
            "unsupported dictation performance {:?} (expected auto, low, balanced or max)",
            settings.dictation_perf
        )
    })?;
    // Translation may only be enabled for a direction the chosen
    // engine can actually run; anything else is rejected before
    // persisting, never silently stored as a setting that can
    // never run. TinyTranslate/auto cover any-to-any among the 73
    // speech languages (82 with packs); Bergamot is pinned fa<->en.
    let engine = avatype_core::translation::TranslationEngine::parse(&settings.translation_engine)
        .ok_or_else(|| {
            format!(
                "unsupported translation engine {:?} (auto, tinytranslate, bergamot)",
                settings.translation_engine
            )
        })?;
    let translation = avatype_core::translation::TranslationConfig {
        enabled: settings.translation_enabled,
        source: settings.translation_source.clone(),
        target: settings.translation_target.clone(),
        engine,
        beam: settings.translation_beam,
    }
    .sanitized();
    if translation.enabled && translation.source != translation.target {
        let supported = match translation.engine {
            avatype_core::translation::TranslationEngine::Bergamot => {
                avatype_core::translation::pinned_pair(&translation.source, &translation.target)
                    .map_err(|e| e.to_string())?
                    .is_some()
            }
            _ => {
                avatype_core::translation::tinytranslate_supports(&translation.source)
                    && avatype_core::translation::tinytranslate_supports(&translation.target)
            }
        };
        if !supported {
            return Err(format!(
                "no offline translation model for {} -> {} with engine {} (TinyTranslate: any-to-any among 82 languages incl. all 73 speech languages; Bergamot pinned: fa -> en, en -> fa)",
                translation.source,
                translation.target,
                translation.engine.as_str()
            ));
        }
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
    // Preserve fields this DTO does not carry (voice session
    // config) instead of resetting them to defaults on every save.
    let existing = st.settings();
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
        voice: existing.voice,
        translation,
        ..Settings::default()
    };
    st.save_settings(&core).map_err(|e| e.to_string())?;
    let mut ds = desktop_settings();
    ds.mic_device = settings.mic_device.clone().filter(|m| !m.is_empty());
    ds.dictation_perf = dictation_perf.as_str().to_string();
    save_desktop_settings(&ds)?;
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

/// Offline translation status for the settings UI: Bergamot
/// pinned pairs plus TinyTranslate core/language/direction state
/// and honest coverage numbers (core `translation_status_json`).
#[tauri::command]
fn get_translation_status() -> Result<serde_json::Value, String> {
    let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
    let translator =
        avatype_core::translation::LocalTranslator::new(&mm.dir).map_err(|e| e.to_string())?;
    Ok(avatype_core::translation::translation_status_json(
        &translator,
    ))
}

/// Download one translation direction after explicit user consent
/// in the UI. `engine`: "auto" (TinyTranslate primary),
/// "tinytranslate" (any-to-any) or "bergamot" (fa<->en fast
/// fallback). Shares the single download slot (and its cancel
/// token) with ASR pack downloads.
#[tauri::command]
async fn download_translation(
    app: AppHandle,
    state: State<'_, AppState>,
    source: String,
    target: String,
    engine: Option<String>,
) -> Result<(), String> {
    let engine = match engine.as_deref() {
        Some(raw) => avatype_core::translation::TranslationEngine::parse(raw)
            .ok_or_else(|| format!("unknown translation engine {raw:?}"))?,
        None => avatype_core::translation::TranslationEngine::Auto,
    };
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
        let translator =
            avatype_core::translation::LocalTranslator::new(&mm.dir).map_err(|e| e.to_string())?;
        translator
            .ensure_downloaded(engine, &source, &target, &cancel, &mut |p| {
                let (phase, file, done, total) = match p {
                    Progress::Downloading { file, done, total } => {
                        ("downloading", file, done, total)
                    }
                    Progress::Verifying { file } => ("verifying", file, 0, 0),
                    Progress::Installing { file } => ("installing", file, 0, 0),
                    Progress::Done { file } | Progress::AlreadyInstalled { file } => {
                        ("done", file, 0, 0)
                    }
                };
                let _ = app.emit(
                    "translation-progress",
                    serde_json::json!({
                        "phase": phase, "file": file, "done": done, "total": total,
                    }),
                );
            })
            .map(|_| ())
            .map_err(|e| e.to_string())
    })
    .await;
    *state.download_cancel.lock().unwrap() = None;
    result.map_err(|e| e.to_string())?
}

#[tauri::command]
fn delete_translation(
    source: String,
    target: String,
    engine: Option<String>,
) -> Result<u64, String> {
    let engine = match engine.as_deref() {
        Some(raw) => avatype_core::translation::TranslationEngine::parse(raw)
            .ok_or_else(|| format!("unknown translation engine {raw:?}"))?,
        None => avatype_core::translation::TranslationEngine::Auto,
    };
    let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
    let translator =
        avatype_core::translation::LocalTranslator::new(&mm.dir).map_err(|e| e.to_string())?;
    translator
        .delete(engine, &source, &target)
        .map_err(|e| e.to_string())
}

/// Delete every downloaded TinyTranslate direction involving one
/// language (shared files other directions need survive).
#[tauri::command]
fn delete_translation_language(language: String) -> Result<u64, String> {
    let mm = ModelManager::with_default_dir().map_err(|e| e.to_string())?;
    let translator =
        avatype_core::translation::LocalTranslator::new(&mm.dir).map_err(|e| e.to_string())?;
    translator
        .tinytranslate()
        .delete_language(&language)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_history() -> Vec<HistoryEntry> {
    storage().history()
}

#[tauri::command]
fn clear_history() -> Result<(), String> {
    storage().clear_history().map_err(|e| e.to_string())
}

// ---------------------------------------------------- recording overlay
//
// A small always-on-top pill (second window, label "overlay", see
// tauri.conf.json + overlay.html) shown while dictating so hotkey /
// `--toggle` users get feedback without the main window. It must
// NEVER steal focus — the insertion target has to keep it — so the
// window is created `focusable: false`, shown without `set_focus`,
// and made click-through. Wayland limitation: positioning and
// focusability are requests the compositor may ignore (clients
// cannot place windows or guarantee focus policy there); this is
// documented in the settings hint, never bypassed. On macOS the
// transparent background needs the private API (not enabled, to
// stay App-Store eligible), so the pill simply paints its own
// opaque rounded background everywhere.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum OverlayState {
    #[default]
    Hidden,
    Recording,
    Transcribing,
    Inserted,
    Copied,
    Failed,
    Cancelled,
}

impl OverlayState {
    fn as_str(&self) -> &'static str {
        match self {
            OverlayState::Hidden => "hidden",
            OverlayState::Recording => "recording",
            OverlayState::Transcribing => "transcribing",
            OverlayState::Inserted => "inserted",
            OverlayState::Copied => "copied",
            OverlayState::Failed => "failed",
            OverlayState::Cancelled => "cancelled",
        }
    }

    /// How long a terminal state stays visible before auto-hide.
    /// `None` = stays until the next transition.
    fn auto_hide_ms(&self) -> Option<u64> {
        match self {
            OverlayState::Inserted | OverlayState::Copied => Some(1200),
            OverlayState::Failed => Some(2000),
            OverlayState::Cancelled => Some(700),
            _ => None,
        }
    }

    fn is_terminal(&self) -> bool {
        self.auto_hide_ms().is_some()
    }
}

/// Map an insertion outcome kind (see `InsertOutcome::kind`) to the
/// overlay state that reports it. Unknown kinds map to `None` so a
/// future outcome never shows a wrong pill.
fn overlay_state_for_insertion_kind(kind: &str) -> Option<OverlayState> {
    match kind {
        "inserted" | "pasted" => Some(OverlayState::Inserted),
        "copied-only" => Some(OverlayState::Copied),
        "failed" => Some(OverlayState::Failed),
        _ => None,
    }
}

/// After `run_dictation` returns, a pill still in Recording/
/// Transcribing got no terminal outcome (empty transcript, insertion
/// disabled, or an early error) and must not linger.
fn overlay_needs_cleanup(state: OverlayState) -> bool {
    state != OverlayState::Hidden && !state.is_terminal()
}

/// Bottom-center position (physical px) for the overlay on a monitor,
/// `margin` px above the bottom edge. Clamped inside the monitor so
/// a small display never pushes the pill off-screen. Pure.
fn overlay_position(
    mon_x: i32,
    mon_y: i32,
    mon_w: u32,
    mon_h: u32,
    win_w: u32,
    win_h: u32,
    margin: i32,
) -> (i32, i32) {
    let x = mon_x + (mon_w as i32 - win_w as i32) / 2;
    let y = mon_y + mon_h as i32 - win_h as i32 - margin;
    (
        x.clamp(mon_x, mon_x + (mon_w as i32 - win_w as i32).max(0)),
        y.clamp(mon_y, mon_y + (mon_h as i32 - win_h as i32).max(0)),
    )
}

/// Mic-level events are capped at ~20 Hz: cpal chunks arrive far
/// more often, and both windows only render a glow / waveform.
fn should_emit_level(last_ms: Option<u64>, now_ms: u64) -> bool {
    match last_ms {
        None => true,
        Some(last) => now_ms.saturating_sub(last) >= 50,
    }
}

#[derive(Default)]
struct OverlaySnapshot {
    state: OverlayState,
    lang: String,
    started: Option<std::time::Instant>,
}

#[derive(Clone, Serialize)]
struct OverlayPayload {
    state: String,
    lang: String,
    elapsed_ms: u64,
}

fn overlay_payload(snapshot: &OverlaySnapshot) -> OverlayPayload {
    OverlayPayload {
        state: snapshot.state.as_str().to_string(),
        lang: match snapshot.lang.as_str() {
            "en" => "en",
            "ar" => "ar",
            _ => "fa",
        }
        .to_string(),
        elapsed_ms: snapshot
            .started
            .map(|t| t.elapsed().as_millis() as u64)
            .unwrap_or(0),
    }
}

/// Current overlay snapshot for a freshly loaded overlay webview
/// (first launch via `--toggle` can start dictation before the
/// overlay frontend is listening).
#[tauri::command]
fn get_overlay_state(state: State<'_, AppState>) -> OverlayPayload {
    overlay_payload(&state.overlay.lock().unwrap())
}

// ------------------------------------------------- floating mini studio
//
// A compact second window (label "mini", index.html?window=mini)
// with Idle/Recording/Transcribing/Completed/Error states, live
// transcript preview and start/stop/copy/expand. Off by default;
// toggled from Settings or the tray; pin + position/size persist in
// desktop-settings.json.
//
// The mini frontend polls `get_mini_state` (~4x/s) and uses custom
// commands. Since 0.4.0 integration the "mini" label is in
// capabilities/default.json with the same minimal core:event listen
// set as "main", so it can also listen to mini-pin/mini-visibility.
// Polling stays for the snapshot itself: elapsed time and the mic
// level waveform need periodic sampling anyway, and a full
// event-switch of the snapshot is untested in a real GUI session;
// the poll is local IPC only and self-heals if an event is missed.
//
// Wayland degradation: always-on-top, skip-taskbar and absolute
// positioning are compositor decisions there and may be ignored.
// Every such call below swallows its error — the window still opens
// as a normal compact window and never crashes the app. This is
// documented in the Settings hint, never bypassed.

#[derive(Clone)]
struct MiniSnapshot {
    state: &'static str,
    text: String,
    error: Option<String>,
    level: f32,
    started: Option<std::time::Instant>,
}

impl Default for MiniSnapshot {
    fn default() -> Self {
        MiniSnapshot {
            state: "idle",
            text: String::new(),
            error: None,
            level: 0.0,
            started: None,
        }
    }
}

#[derive(Clone, Serialize)]
struct MiniPayload {
    state: String,
    text: String,
    error: Option<String>,
    level: f32,
    elapsed_ms: u64,
    lang: String,
    pinned: bool,
}

fn update_mini(app: &AppHandle, f: impl FnOnce(&mut MiniSnapshot)) {
    if let Some(state) = app.try_state::<AppState>() {
        f(&mut state.mini.lock().unwrap());
    }
}

/// Pure overlay→mini phase mapping. Terminal mini states survive
/// the overlay auto-hiding so the transcript preview stays readable.
fn mini_state_for_overlay(current: &str, next: OverlayState) -> &'static str {
    match next {
        OverlayState::Recording => "recording",
        OverlayState::Transcribing => "transcribing",
        OverlayState::Inserted | OverlayState::Copied => "completed",
        OverlayState::Failed => "error",
        OverlayState::Cancelled => "idle",
        OverlayState::Hidden => match current {
            "recording" | "transcribing" => "idle",
            "completed" => "completed",
            "error" => "error",
            _ => "idle",
        },
    }
}

/// Mirror an overlay transition into the mini snapshot so both
/// windows always agree on the dictation phase.
fn mini_mirror_overlay(app: &AppHandle, next: OverlayState) {
    update_mini(app, |mini| {
        if next == OverlayState::Recording {
            mini.text.clear();
            mini.error = None;
            mini.level = 0.0;
            mini.started = Some(std::time::Instant::now());
        }
        mini.state = mini_state_for_overlay(mini.state, next);
    });
}

#[tauri::command]
fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

// ------------------------------------------------------- update check
//
// Two update paths, one UX (frontend src/updater.ts):
//
// 1. Tauri updater plugin (registered in run()): checks
//    https://4rsh14.github.io/avatype/latest.json, downloads the
//    platform updater artifact and verifies its minisign signature
//    against plugins.updater.pubkey in tauri.conf.json before
//    installing. This is the in-place path for AppImage, Windows
//    (NSIS/MSI) and macOS (.app.tar.gz) installs.
// 2. crates/avatype-update version.json check (this section): the
//    fallback for installs the plugin cannot replace in place —
//    Linux deb/rpm (package-manager owned) and any other
//    non-AppImage Linux install — plus the manual "Check now"
//    cross-check. It never downloads or installs; it reports the
//    offered artifact's URL + SHA-256 so the user can fetch the
//    package from the project page and verify it before handing
//    it to their package manager.
//
// Launch checks are throttled (max once per 6 h) and opt-out in
// the frontend; nothing here runs on a timer. With no metadata
// URL configured this command makes no network request at all
// and says so (`not_configured`) instead of claiming the app is
// up to date. The frontend passes the official version.json URL
// by default; `AVATYPE_UPDATE_METADATA_URL` (env, for managed/
// test installs) wins over the Settings field. The fetcher
// enforces HTTPS and the crate validates the document before
// any decision is derived from it.
//
// Signature honesty: the version.json path has no signature key
// of its own, so it never reports a verified signature — an
// offered artifact is `unverified_no_signature` or
// `unverified_no_key`, exactly as `avatype_update::NoKeyVerifier`
// classifies it; its integrity anchor is the published SHA-256.
// Only the Tauri plugin path verifies a signature (minisign).

#[derive(Clone, Serialize)]
struct UpdateCheckStatus {
    /// not_configured | up_to_date | update_available |
    /// rollback_available | not_offered | no_matching_release | error
    status: String,
    current_version: String,
    latest_version: Option<String>,
    notes: Option<String>,
    notes_url: Option<String>,
    artifact_format: Option<String>,
    artifact_size_bytes: Option<u64>,
    /// Offered artifact download URL + published SHA-256, so the
    /// package-manager fallback can show verified-download
    /// guidance. `None` unless an update/rollback is offered.
    artifact_url: Option<String>,
    artifact_sha256: Option<String>,
    /// unverified_no_signature | unverified_no_key | not_applicable.
    /// Never "verified" from this command (no key configured).
    signature_status: String,
    signature_detail: String,
    /// English diagnostic detail; the frontend localizes by `status`.
    message: String,
    metadata_configured: bool,
}

fn update_status_base(
    status: &str,
    message: String,
    metadata_configured: bool,
) -> UpdateCheckStatus {
    UpdateCheckStatus {
        status: status.to_string(),
        current_version: env!("CARGO_PKG_VERSION").to_string(),
        latest_version: None,
        notes: None,
        notes_url: None,
        artifact_format: None,
        artifact_size_bytes: None,
        artifact_url: None,
        artifact_sha256: None,
        signature_status: "not_applicable".to_string(),
        signature_detail: String::new(),
        message,
        metadata_configured,
    }
}

/// Env wins over the Settings field; blank/whitespace means unset.
fn resolve_metadata_url(env_url: Option<String>, settings_url: Option<String>) -> Option<String> {
    [env_url, settings_url]
        .into_iter()
        .flatten()
        .map(|u| u.trim().to_string())
        .find(|u| !u.is_empty())
}

fn signature_fields(artifact: &avatype_update::Artifact) -> (String, String) {
    use avatype_update::{NoKeyVerifier, SignatureStatus, SignatureVerifier};
    // NoKeyVerifier ignores the path: it classifies from the
    // artifact metadata alone and can never claim verification.
    match NoKeyVerifier.verify(std::path::Path::new(""), artifact) {
        Ok(status @ SignatureStatus::UnverifiedNoSignature) => {
            ("unverified_no_signature".to_string(), status.describe())
        }
        Ok(status @ SignatureStatus::UnverifiedNoKey { .. }) => {
            ("unverified_no_key".to_string(), status.describe())
        }
        // Unreachable with NoKeyVerifier, but never pass a verified
        // claim through a metadata-only check regardless.
        Ok(status) => ("unverified_no_key".to_string(), status.describe()),
        Err(e) => ("unverified_no_key".to_string(), e.to_string()),
    }
}

fn status_from_decision(decision: avatype_update::Decision) -> UpdateCheckStatus {
    use avatype_update::Decision;
    match decision {
        Decision::UpToDate { current } => {
            let mut s = update_status_base("up_to_date", format!("up to date ({current})"), true);
            s.latest_version = Some(current.to_string());
            s
        }
        Decision::UpdateAvailable { release, artifact } => {
            let (sig_status, sig_detail) = signature_fields(&artifact);
            let mut s = update_status_base(
                "update_available",
                format!(
                    "update {} available; nothing was downloaded",
                    release.version
                ),
                true,
            );
            s.latest_version = Some(release.version.to_string());
            s.notes = (!release.notes.is_empty()).then(|| release.notes.clone());
            s.notes_url = release.notes_url.clone();
            s.artifact_format = Some(format!("{:?}", artifact.format));
            s.artifact_size_bytes = artifact.size_bytes;
            s.artifact_url = Some(artifact.url.clone());
            s.artifact_sha256 = artifact.sha256.clone();
            s.signature_status = sig_status;
            s.signature_detail = sig_detail;
            s
        }
        Decision::RollbackAvailable {
            from,
            to,
            artifact,
            reason,
        } => {
            let (sig_status, sig_detail) = signature_fields(&artifact);
            let mut s = update_status_base(
                "rollback_available",
                format!(
                    "rollback from {from} to {} available{}; nothing was downloaded",
                    to.version,
                    reason.map(|r| format!(" ({r})")).unwrap_or_default()
                ),
                true,
            );
            s.latest_version = Some(to.version.to_string());
            s.notes = (!to.notes.is_empty()).then(|| to.notes.clone());
            s.notes_url = to.notes_url.clone();
            s.artifact_format = Some(format!("{:?}", artifact.format));
            s.artifact_size_bytes = artifact.size_bytes;
            s.artifact_url = Some(artifact.url.clone());
            s.artifact_sha256 = artifact.sha256.clone();
            s.signature_status = sig_status;
            s.signature_detail = sig_detail;
            s
        }
        Decision::NotOffered { latest, reason } => {
            let mut s = update_status_base(
                "not_offered",
                format!("{latest} exists but is not offered to this install: {reason:?}"),
                true,
            );
            s.latest_version = Some(latest.to_string());
            s
        }
        Decision::NoMatchingRelease => update_status_base(
            "no_matching_release",
            "no release matches this platform/architecture on the stable channel".to_string(),
            true,
        ),
    }
}

/// Blocking check; run via spawn_blocking from the command. Pure
/// apart from the one HTTPS metadata fetch when a URL is configured.
fn run_update_check(metadata_url: Option<String>) -> UpdateCheckStatus {
    use avatype_update::{
        Arch, HttpConfig, HttpMetadataFetcher, Platform, UpdateManager, UpdatePreferences, Version,
    };
    let Some(url) = metadata_url else {
        return update_status_base(
            "not_configured",
            "no update metadata URL is configured; nothing was checked and no network request was made"
                .to_string(),
            false,
        );
    };
    let current = match Version::parse(env!("CARGO_PKG_VERSION")) {
        Ok(v) => v,
        Err(e) => {
            return update_status_base("error", format!("invalid app version: {e}"), true);
        }
    };
    let (Some(platform), Some(arch)) = (Platform::current(), Arch::current()) else {
        return update_status_base(
            "error",
            "unknown platform/architecture; update check cannot match a release".to_string(),
            true,
        );
    };
    // Defaults are opt-in (auto_check off); `manual = true` because
    // the user explicitly pressed "Check now". That bypasses staged
    // rollout only, never channel/platform/min-OS/withdrawn rules.
    let mut prefs = UpdatePreferences::default();
    let mut manager = UpdateManager::new(current, platform, arch);
    let now_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    match manager.check(
        &HttpMetadataFetcher {
            config: HttpConfig::default(),
        },
        &url,
        &mut prefs,
        true,
        now_unix,
    ) {
        Ok(decision) => status_from_decision(decision),
        Err(e) => update_status_base("error", e.to_string(), true),
    }
}

#[tauri::command]
async fn check_for_updates(metadata_url: Option<String>) -> UpdateCheckStatus {
    let url = resolve_metadata_url(
        std::env::var("AVATYPE_UPDATE_METADATA_URL").ok(),
        metadata_url,
    );
    tauri::async_runtime::spawn_blocking(move || run_update_check(url))
        .await
        .unwrap_or_else(|e| {
            update_status_base("error", format!("update check task failed: {e}"), true)
        })
}

/// How this install may be updated in place:
/// - `plugin`: Tauri updater can download, verify and install
///   (Linux AppImage, Windows NSIS/MSI, macOS .app bundle).
/// - `package_manager`: Linux install owned by the system package
///   manager (deb/rpm) or otherwise not an AppImage — the plugin
///   must not try to replace it; the frontend falls back to the
///   version.json check + verified-download guidance instead.
///
/// Pure classification, split out for tests: `os` is
/// `std::env::consts::OS`, `appimage_env` is whether the AppImage
/// runtime set `$APPIMAGE` (it always does for a running
/// AppImage).
fn classify_install_kind(os: &str, appimage_env: bool) -> &'static str {
    match os {
        "windows" | "macos" => "plugin",
        "linux" if appimage_env => "plugin",
        // A Linux binary that is not a running AppImage is either
        // package-manager installed (/usr/bin, /opt, …) or a bare
        // developer build; neither may be overwritten in place.
        _ => "package_manager",
    }
}

#[tauri::command]
fn updater_install_kind() -> &'static str {
    classify_install_kind(std::env::consts::OS, std::env::var_os("APPIMAGE").is_some())
}

/// Open the project page in the system browser. The URL is a
/// fixed constant — never frontend-supplied — so this command
/// cannot be turned into an arbitrary-URL opener.
#[tauri::command]
fn open_project_page() -> Result<(), String> {
    const URL: &str = "https://4rsh14.github.io/avatype/";
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(URL);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(URL);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", "", URL]);
        c
    };
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    return Err("opening a browser is not supported on this platform".to_string());
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    {
        cmd.spawn()
            .map(|_| ())
            .map_err(|e| format!("could not open the project page: {e}"))
    }
}

#[tauri::command]
fn get_mini_state(state: State<'_, AppState>) -> MiniPayload {
    let mini = state.mini.lock().unwrap().clone();
    let lang = storage().settings().ui_language;
    MiniPayload {
        state: mini.state.to_string(),
        text: mini.text,
        error: mini.error,
        level: mini.level,
        elapsed_ms: mini
            .started
            .map(|t| t.elapsed().as_millis() as u64)
            .unwrap_or(0),
        lang: match lang.as_str() {
            "en" => "en",
            "ar" => "ar",
            _ => "fa",
        }
        .to_string(),
        pinned: desktop_settings().mini_pinned,
    }
}

/// Create/show or hide the mini window and persist the choice.
/// Geometry and pin are restored where the platform permits.
fn set_mini_window_internal(app: &AppHandle, enabled: bool, pinned: bool) -> Result<(), String> {
    let mut ds = desktop_settings();
    ds.mini_enabled = enabled;
    ds.mini_pinned = pinned;
    save_desktop_settings(&ds)?;
    if !enabled {
        if let Some(window) = app.get_webview_window("mini") {
            persist_mini_geometry(&window);
            let _ = window.hide();
        }
        return Ok(());
    }
    if let Some(window) = app.get_webview_window("mini") {
        let _ = window.set_always_on_top(pinned);
        let _ = window.show();
        return Ok(());
    }
    let width = ds.mini_w.unwrap_or(360).clamp(300, 900) as f64;
    let height = ds.mini_h.unwrap_or(300).clamp(200, 900) as f64;
    let window = tauri::WebviewWindowBuilder::new(
        app,
        "mini",
        tauri::WebviewUrl::App("index.html?window=mini".into()),
    )
    .title("AvaType Mini")
    .inner_size(width, height)
    .min_inner_size(300.0, 200.0)
    .decorations(false)
    .resizable(true)
    .always_on_top(pinned)
    .skip_taskbar(true)
    .visible(true)
    .build()
    .map_err(|e| e.to_string())?;
    if let (Some(x), Some(y)) = (ds.mini_x, ds.mini_y) {
        // Best effort: Wayland compositors ignore client placement.
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
    Ok(())
}

#[tauri::command]
fn set_mini_window(app: AppHandle, enabled: bool, pinned: bool) -> Result<(), String> {
    set_mini_window_internal(&app, enabled, pinned)?;
    let _ = app.emit("mini-visibility", enabled);
    let _ = app.emit("mini-pin", pinned);
    Ok(())
}

#[tauri::command]
fn set_mini_pinned(app: AppHandle, pinned: bool) -> Result<(), String> {
    let mut ds = desktop_settings();
    ds.mini_pinned = pinned;
    save_desktop_settings(&ds)?;
    if let Some(window) = app.get_webview_window("mini") {
        let _ = window.set_always_on_top(pinned);
    }
    let _ = app.emit("mini-pin", pinned);
    Ok(())
}

#[tauri::command]
fn expand_main_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Drag the frameless mini window from its header. A custom command
/// so the mini label needs no core:window drag permission.
#[tauri::command]
fn start_mini_drag(window: tauri::WebviewWindow) {
    let _ = window.start_dragging();
}

fn persist_mini_geometry(window: &tauri::WebviewWindow) {
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.outer_size()) else {
        return;
    };
    let mut ds = desktop_settings();
    ds.mini_x = Some(pos.x);
    ds.mini_y = Some(pos.y);
    ds.mini_w = Some(size.width);
    ds.mini_h = Some(size.height);
    let _ = save_desktop_settings(&ds);
}

/// Drive the overlay to `next`: update the snapshot, notify the
/// overlay frontend, and show/hide the window. Showing never calls
/// `set_focus`; the window is focusable(false) + click-through.
fn set_overlay(app: &AppHandle, next: OverlayState) {
    let state = app.state::<AppState>();
    let gen = state.overlay_gen.fetch_add(1, Ordering::Relaxed) + 1;
    let payload = {
        let mut snap = state.overlay.lock().unwrap();
        snap.state = next;
        snap.lang = storage().settings().ui_language;
        match next {
            OverlayState::Recording => snap.started = Some(std::time::Instant::now()),
            OverlayState::Hidden => snap.started = None,
            _ => {}
        }
        overlay_payload(&snap)
    };
    mini_mirror_overlay(app, next);
    let _ = app.emit("overlay-state", payload);
    if let Some(window) = app.get_webview_window("overlay") {
        if next == OverlayState::Hidden {
            let _ = window.hide();
        } else {
            position_overlay(&window);
            // Click-through: clicks land on the app below and can
            // never focus the pill.
            let _ = window.set_ignore_cursor_events(true);
            let _ = window.show();
        }
    }
    if let Some(ms) = next.auto_hide_ms() {
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(ms));
            // Only hide if no newer transition superseded this one
            // (e.g. the user already started dictating again).
            if app.state::<AppState>().overlay_gen.load(Ordering::Relaxed) == gen {
                set_overlay(&app, OverlayState::Hidden);
            }
        });
    }
}

/// Emit a throttled (~20 Hz) mic level for the main-window glow and
/// the overlay waveform. `app.emit` reaches every window.
fn emit_mic_level(
    app: &AppHandle,
    chunk: &[f32],
    started: std::time::Instant,
    last_ms: &mut Option<u64>,
) {
    let now_ms = started.elapsed().as_millis() as u64;
    if should_emit_level(*last_ms, now_ms) {
        *last_ms = Some(now_ms);
        let level = audio::rms_level(chunk).min(1.0);
        update_mini(app, |mini| mini.level = level);
        let _ = app.emit("mic-level", level);
    }
}

/// Bottom-center of the primary monitor. On Wayland the compositor
/// decides placement and this is effectively a no-op request.
fn position_overlay(window: &tauri::WebviewWindow) {
    let monitor = window
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| window.current_monitor().ok().flatten());
    let Some(monitor) = monitor else { return };
    let scale = monitor.scale_factor();
    let (win_w, win_h) = window
        .outer_size()
        .map(|s| (s.width, s.height))
        .unwrap_or(((320.0 * scale) as u32, (64.0 * scale) as u32));
    let pos = monitor.position();
    let size = monitor.size();
    let (x, y) = overlay_position(
        pos.x,
        pos.y,
        size.width,
        size.height,
        win_w,
        win_h,
        (48.0 * scale) as i32,
    );
    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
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
    if state.dictating.load(Ordering::Relaxed) {
        state
            .machine
            .lock()
            .unwrap()
            .apply_logged(DictationEvent::Stop);
    }
    state.stop_flag.store(true, Ordering::Relaxed);
}

#[tauri::command]
fn cancel_dictation(state: State<'_, AppState>) {
    if state.dictating.load(Ordering::Relaxed) {
        state
            .machine
            .lock()
            .unwrap()
            .apply_logged(DictationEvent::Cancel);
    }
    state.cancel_flag.store(true, Ordering::Relaxed);
    state.stop_flag.store(true, Ordering::Relaxed);
}

fn machine_event(app: &AppHandle, event: DictationEvent) {
    let state = app.state::<AppState>();
    state.machine.lock().unwrap().apply_logged(event);
}

/// Start dictation with the stored selection if not already running.
fn start_if_idle(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.dictating.swap(true, Ordering::Relaxed) {
        return;
    }
    machine_event(app, DictationEvent::Start);
    state.stop_flag.store(false, Ordering::Relaxed);
    state.cancel_flag.store(false, Ordering::Relaxed);
    let sel = state.selection.lock().unwrap().clone();
    let dictating = state.dictating.clone();
    let stop_flag = state.stop_flag.clone();
    let cancel_flag = state.cancel_flag.clone();
    let app = app.clone();
    let _ = app.emit("dictation-state", true);
    // Immediate feedback for hotkey/tray/--toggle, without raising
    // or focusing any window.
    set_overlay(&app, OverlayState::Recording);
    std::thread::spawn(move || {
        let result = run_dictation(&app, &sel, &stop_flag, &cancel_flag);
        // Terminal overlay states (inserted/copied/failed/cancelled)
        // auto-hide themselves; anything else must not linger.
        let overlay_state = app.state::<AppState>().overlay.lock().unwrap().state;
        let failed = result.is_err();
        match result {
            Err(e) => {
                update_mini(&app, |mini| mini.error = Some(e.clone()));
                let _ = app.emit("dictation-error", e);
                if overlay_needs_cleanup(overlay_state) {
                    set_overlay(&app, OverlayState::Failed);
                }
            }
            Ok(()) => {
                if overlay_needs_cleanup(overlay_state) {
                    set_overlay(&app, OverlayState::Hidden);
                }
            }
        }
        // Close out the state machine to match the outcome. Cancel
        // was already applied at the cancel boundary if it happened.
        {
            let st = app.state::<AppState>();
            let mut machine = st.machine.lock().unwrap();
            match failed {
                true => {
                    machine.apply_logged(DictationEvent::Fail);
                }
                false => {
                    use avatype_core::dictation::DictationState as DS;
                    match machine.state() {
                        DS::Recording => {
                            machine.apply_logged(DictationEvent::Stop);
                            machine.apply_logged(DictationEvent::Transcribed);
                            machine.apply_logged(DictationEvent::Inserted);
                        }
                        DS::Transcribing => {
                            machine.apply_logged(DictationEvent::Transcribed);
                            machine.apply_logged(DictationEvent::Inserted);
                        }
                        DS::Inserting => {
                            machine.apply_logged(DictationEvent::Inserted);
                        }
                        _ => {}
                    }
                }
            }
        }
        dictating.store(false, Ordering::Relaxed);
        let _ = app.emit("dictation-state", false);
    });
}

fn toggle_dictation(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.dictating.load(Ordering::Relaxed) {
        machine_event(app, DictationEvent::Stop);
        state.stop_flag.store(true, Ordering::Relaxed);
    } else {
        start_if_idle(app);
    }
}

fn cancel_current_dictation(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.dictating.load(Ordering::Relaxed) {
        machine_event(app, DictationEvent::Cancel);
    }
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
    let mut pack = resolve_pack(&mm, &sel.pack_id)?;
    // Deletion sync at dictation time: if the selected pack is not
    // installed but an installed pack covers the dictation language
    // (or, for "auto", the whole selected pack), dictate with that
    // pack instead of demanding a redundant download.
    if !mm.is_installed(&pack) {
        let default_id = mm
            .manifest
            .default_pack()
            .map(|p| p.id.clone())
            .unwrap_or_else(|| sel.pack_id.clone());
        let effective = normalize_selection(&pack_langs(&mm), &default_id, &sel.pack_id, &sel.lang);
        if effective.pack_id != sel.pack_id {
            pack = resolve_pack(&mm, &effective.pack_id)?;
        }
    }
    // Validate the explicit language against the pack before recording.
    if sel.lang != "auto" {
        resolve_language(&sel.lang, None, &pack.languages)?;
    }
    if !mm.is_installed(&pack) {
        return Err(format!(
            "model pack {:?} is not installed; download it first",
            pack.id
        ));
    }
    let settings = storage().settings();
    let ds = desktop_settings();
    let mic_device = ds.mic_device.clone();
    // Dictation thread budget (0.5.4): derived from the machine
    // and the user's perf preference instead of the old hardcoded
    // 4 (which pinned a 4-core laptop and underused a desktop).
    // Live dictation is a single streaming session and the audio
    // is not retained (the pre-detection buffer is cleared once
    // the session starts), so there is no chunk final pass to
    // parallelize here without buffering up to 30 minutes of audio
    // for a re-transcribe; instead the finish latency benefits
    // from this budget, since the session's bigger decode steps
    // run on these threads. The parallel segment final pass lives
    // in core/FFI for shells that record chunks (mobile long
    // dictation).
    let available = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let threads = desktop_threads(available, ds.dictation_perf_mode());
    let mut engine = TinyAsrEngine::load(&mm, &pack, threads).map_err(|e| e.to_string())?;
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
    let mut last_level_ms: Option<u64> = None;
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
                emit_mic_level(app, &chunk, started, &mut last_level_ms);
                buffered.extend_from_slice(&chunk);
                if buffered.len() >= 32_000 {
                    let detected = engine.detect_language(&buffered);
                    match resolve_language(
                        "auto",
                        detected.as_ref().map(|(l, p)| (l.as_str(), *p)),
                        &pack.languages,
                    ) {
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
                // 30-minute cap, matching the FFI stream bound: stop
                // gracefully and transcribe what we have instead of
                // recording (and buffering events) forever.
                if started.elapsed() > std::time::Duration::from_secs(30 * 60) {
                    let _ = app.emit(
                        "dictation-warning",
                        "30-minute dictation limit reached; transcribing now",
                    );
                    break;
                }
                if let Some(e) = capture_error.lock().unwrap().clone() {
                    failure = Some(e);
                    break;
                }
                match rx.recv_timeout(std::time::Duration::from_millis(100)) {
                    Ok(chunk) => {
                        emit_mic_level(app, &chunk, started, &mut last_level_ms);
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
        set_overlay(app, OverlayState::Cancelled);
        return Ok(());
    }
    // Recording stopped; final recognition + insertion run now.
    set_overlay(app, OverlayState::Transcribing);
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
            let detected = engine.detect_language(&buffered);
            lang = resolve_language(
                "auto",
                detected.as_ref().map(|(l, p)| (l.as_str(), *p)),
                &pack.languages,
            )?;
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
    let recognized = avatype_core::text::normalize_spacing(&settings.dictionary.apply(&raw));
    // Offline speech translation: only the finalized
    // segment is translated, exactly once, before insertion.
    // Streaming partials above stayed provisional source-language
    // text and were never inserted. A language mismatch or any
    // translation failure commits the recognized text untouched
    // and surfaces the reason — committed text is never silently
    // corrupted or swallowed.
    let (text, text_language) = if settings.translation.applies_to(&lang) {
        match avatype_core::translation::LocalTranslator::from_translation_config(
            &mm.dir,
            &settings.translation,
        ) {
            Ok(translator) => {
                match avatype_core::translation::translate_finalized(
                    &translator,
                    &settings.translation,
                    &lang,
                    &recognized,
                ) {
                    avatype_core::translation::TranslationOutcome::Translated(t) => {
                        (t, settings.translation.target.clone())
                    }
                    avatype_core::translation::TranslationOutcome::Fallback {
                        original,
                        reason,
                    } => {
                        let _ = app.emit(
                            "dictation-warning",
                            format!("translation failed ({reason}); inserted the original text"),
                        );
                        (original, lang.clone())
                    }
                    avatype_core::translation::TranslationOutcome::Original(t) => (t, lang.clone()),
                }
            }
            Err(e) => {
                let _ = app.emit(
                    "dictation-warning",
                    format!("translation unavailable ({e}); inserted the original text"),
                );
                (recognized, lang.clone())
            }
        }
    } else {
        (recognized, lang.clone())
    };
    if !text.is_empty() {
        if settings.insert_text {
            let outcome = insert_text(&text, settings.clipboard_fallback);
            match &outcome {
                InsertOutcome::Inserted | InsertOutcome::Pasted => {}
                InsertOutcome::CopiedOnly => {
                    eprintln!("avatype: text copied to clipboard only; user must press Ctrl+V");
                }
                InsertOutcome::Failed(reason) => {
                    eprintln!("avatype: text insertion failed: {reason}");
                }
            }
            // The frontend turns copied-only/failed into a visible,
            // localized notice ("Copied — press Ctrl+V" etc.).
            let _ = app.emit(
                "insertion-result",
                serde_json::json!({
                    "outcome": outcome.kind(),
                    "detail": outcome.detail(),
                }),
            );
            if let Some(overlay) = overlay_state_for_insertion_kind(outcome.kind()) {
                set_overlay(app, overlay);
            }
        }
        if let Err(e) = storage().add_history(
            HistoryEntry {
                at: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
                language: text_language.clone(),
                text: text.clone(),
                duration_s: started.elapsed().as_secs_f32(),
            },
            settings.keep_history,
        ) {
            // History is best-effort, but never silently: the user
            // may rely on it to recover the text.
            let _ = app.emit(
                "dictation-warning",
                format!("could not save transcription to history: {e}"),
            );
        }
    }
    update_mini(app, |mini| {
        mini.text = text.clone();
        if mini.state == "recording" || mini.state == "transcribing" {
            mini.state = "completed";
        }
    });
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
                let text = words_to_text(committed);
                update_mini(app, |mini| mini.text = text);
                let _ = app.emit(
                    "dictation-text",
                    serde_json::json!({ "kind": "commit", "text": words_to_text(committed) }),
                );
            }
            Event::Replace(words) => {
                *committed = words;
                let text = words_to_text(committed);
                update_mini(app, |mini| mini.text = text);
                let _ = app.emit(
                    "dictation-text",
                    serde_json::json!({ "kind": "commit", "text": words_to_text(committed) }),
                );
            }
            Event::Partial { open, tail } => {
                let mut all = open;
                all.extend(tail);
                let text = words_to_text(&all);
                update_mini(app, |mini| mini.text = text);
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

// ------------------------------------------------------- text insertion
//
// Session matters: on Wayland, enigo's synthetic typing reports
// success but the compositor drops it (no global synthetic input
// without a protocol grant), so "type first, clipboard on error"
// silently loses the text. Wayland therefore never uses enigo: the
// text goes on the clipboard (wl-copy preferred — it forks and holds
// the selection; arboard otherwise) and a paste shortcut is injected
// with wtype/ydotool when available. With no injection tool the text
// is left on the clipboard and the UI says so — never claim the text
// was inserted when it was only copied. X11/macOS/Windows keep the
// enigo-typing path with clipboard+paste fallback.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SessionKind {
    Wayland,
    X11,
    /// macOS / Windows: native synthetic input works.
    Native,
    /// Linux with no recognizable session, or another OS: keep the
    /// historical enigo-first behaviour.
    Unknown,
}

impl SessionKind {
    fn as_str(&self) -> &'static str {
        match self {
            SessionKind::Wayland => "wayland",
            SessionKind::X11 => "x11",
            SessionKind::Native => "native",
            SessionKind::Unknown => "unknown",
        }
    }
}

/// Pure session detection from the OS name and environment values, so
/// it is unit-testable without touching the real environment.
/// `WAYLAND_DISPLAY` set (non-empty) or `XDG_SESSION_TYPE=wayland`
/// means Wayland — even when `DISPLAY` is also set (XWayland).
/// `XDG_SESSION_TYPE=x11`, or `DISPLAY` without `WAYLAND_DISPLAY`,
/// means X11.
fn detect_session(
    os: &str,
    wayland_display: Option<&str>,
    xdg_session_type: Option<&str>,
    display: Option<&str>,
) -> SessionKind {
    match os {
        "macos" | "windows" => return SessionKind::Native,
        "linux" => {}
        _ => return SessionKind::Unknown,
    }
    let set = |v: Option<&str>| v.map(|s| !s.trim().is_empty()).unwrap_or(false);
    let xdg = xdg_session_type
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    if set(wayland_display) || xdg == "wayland" {
        SessionKind::Wayland
    } else if xdg == "x11" || set(display) {
        SessionKind::X11
    } else {
        SessionKind::Unknown
    }
}

fn current_session() -> SessionKind {
    detect_session(
        std::env::consts::OS,
        std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
        std::env::var("XDG_SESSION_TYPE").ok().as_deref(),
        std::env::var("DISPLAY").ok().as_deref(),
    )
}

/// External Wayland insertion tools found on `PATH`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct InsertionTools {
    wl_copy: bool,
    wtype: bool,
    ydotool: bool,
}

/// Is `name` an executable file in any of the `PATH`-style dirs?
/// Pure apart from the injected existence check.
fn tool_in_path(
    name: &str,
    path_var: Option<&std::ffi::OsStr>,
    is_executable: impl Fn(&std::path::Path) -> bool,
) -> bool {
    let Some(path_var) = path_var else {
        return false;
    };
    std::env::split_paths(path_var).any(|dir| is_executable(&dir.join(name)))
}

fn which(name: &str) -> bool {
    tool_in_path(name, std::env::var_os("PATH").as_deref(), |p| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(p)
                .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
        }
        #[cfg(not(unix))]
        {
            p.is_file()
        }
    })
}

fn detect_insertion_tools() -> InsertionTools {
    InsertionTools {
        wl_copy: which("wl-copy"),
        wtype: which("wtype"),
        ydotool: which("ydotool"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClipboardVia {
    WlCopy,
    Arboard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PasteVia {
    Wtype,
    Ydotool,
}

/// What insertion will attempt, decided purely from session + tools +
/// the clipboard-fallback setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InsertionPlan {
    /// enigo synthetic typing; on failure, clipboard+paste shortcut
    /// iff `clipboard_fallback` is enabled.
    EnigoType { clipboard_fallback: bool },
    /// Wayland: clipboard, then inject Ctrl+V (tools tried in order;
    /// if every injection fails the outcome degrades to CopiedOnly).
    ClipboardAndPaste { clipboard: ClipboardVia },
    /// Wayland with no paste-injection tool: clipboard only, and the
    /// UI must tell the user to press Ctrl+V.
    ClipboardOnly { clipboard: ClipboardVia },
    /// Insertion is impossible under the current settings (Wayland
    /// with clipboard fallback disabled: direct typing cannot work
    /// and the user opted out of the clipboard). Reported visibly,
    /// never silently dropped.
    Unavailable,
}

fn plan_insertion(
    session: SessionKind,
    tools: InsertionTools,
    clipboard_fallback: bool,
) -> InsertionPlan {
    match session {
        SessionKind::Wayland => {
            if !clipboard_fallback {
                return InsertionPlan::Unavailable;
            }
            let clipboard = if tools.wl_copy {
                ClipboardVia::WlCopy
            } else {
                ClipboardVia::Arboard
            };
            if tools.wtype || tools.ydotool {
                InsertionPlan::ClipboardAndPaste { clipboard }
            } else {
                InsertionPlan::ClipboardOnly { clipboard }
            }
        }
        SessionKind::X11 | SessionKind::Native | SessionKind::Unknown => {
            InsertionPlan::EnigoType { clipboard_fallback }
        }
    }
}

/// Paste-injection tools to try, best first: wtype (virtual-keyboard
/// protocol, no daemon) before ydotool (uinput, needs ydotoold).
fn paste_tool_order(tools: InsertionTools) -> Vec<PasteVia> {
    let mut order = Vec::new();
    if tools.wtype {
        order.push(PasteVia::Wtype);
    }
    if tools.ydotool {
        order.push(PasteVia::Ydotool);
    }
    order
}

impl InsertionPlan {
    /// Stable machine-readable id for diagnostics/UI.
    fn as_str(&self, tools: InsertionTools) -> &'static str {
        match self {
            InsertionPlan::EnigoType { .. } => "enigo-type",
            InsertionPlan::ClipboardAndPaste { .. } => {
                if tools.wtype {
                    "clipboard+wtype"
                } else {
                    "clipboard+ydotool"
                }
            }
            InsertionPlan::ClipboardOnly { .. } => "clipboard-only",
            InsertionPlan::Unavailable => "unavailable",
        }
    }
}

/// Honest result of an insertion attempt. `CopiedOnly` means the text
/// is on the clipboard and the user still has to paste it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum InsertOutcome {
    Inserted,
    Pasted,
    CopiedOnly,
    Failed(String),
}

impl InsertOutcome {
    fn kind(&self) -> &'static str {
        match self {
            InsertOutcome::Inserted => "inserted",
            InsertOutcome::Pasted => "pasted",
            InsertOutcome::CopiedOnly => "copied-only",
            InsertOutcome::Failed(_) => "failed",
        }
    }

    fn detail(&self) -> Option<&str> {
        match self {
            InsertOutcome::Failed(reason) => Some(reason),
            _ => None,
        }
    }
}

/// Keep the arboard clipboard alive after setting it: on Linux the
/// selection is served by the owning process, so dropping the
/// `Clipboard` can drop the copied text before the user pastes.
/// Replacing the stored clipboard releases the previous selection
/// (which we owned anyway).
fn set_clipboard_arboard(text: &str) -> Result<(), String> {
    static OWNER: std::sync::OnceLock<Mutex<Option<arboard::Clipboard>>> =
        std::sync::OnceLock::new();
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    clipboard
        .set_text(text.to_string())
        .map_err(|e| e.to_string())?;
    *OWNER.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some(clipboard);
    Ok(())
}

/// Put text on the Wayland clipboard via wl-copy. Plain `wl-copy`
/// forks into the background and the child holds the selection, so
/// we write the text to its stdin and wait briefly for the parent to
/// exit (selection offered); if it stays in the foreground we leave
/// it running detached — either way the selection is served.
fn set_clipboard_wl_copy(text: &str) -> Result<(), String> {
    use std::io::Write;
    let mut child = std::process::Command::new("wl-copy")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("wl-copy: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(text.as_bytes())
            .map_err(|e| format!("wl-copy: {e}"))?;
        // stdin closed on drop: wl-copy now offers the selection.
    }
    for _ in 0..50 {
        match child.try_wait() {
            Ok(Some(status)) => {
                return if status.success() {
                    Ok(())
                } else {
                    Err(format!("wl-copy exited with {status}"))
                };
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(10)),
            Err(e) => return Err(format!("wl-copy: {e}")),
        }
    }
    // Still running after 500 ms: foreground selection server. Detach
    // a reaper so it never becomes a zombie, and treat as copied.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

fn set_clipboard(via: ClipboardVia, text: &str) -> Result<(), String> {
    match via {
        ClipboardVia::WlCopy => {
            // wl-copy can still fail at runtime (no compositor
            // access); arboard is the second chance before giving up.
            set_clipboard_wl_copy(text).or_else(|_| set_clipboard_arboard(text))
        }
        ClipboardVia::Arboard => set_clipboard_arboard(text),
    }
}

/// Inject Ctrl+V with an external tool. Success means the tool ran
/// cleanly; compositors without the virtual-keyboard protocol make
/// wtype exit non-zero, in which case the caller tries the next tool
/// and finally degrades to CopiedOnly.
fn inject_paste(via: PasteVia) -> Result<(), String> {
    let (program, args): (&str, &[&str]) = match via {
        PasteVia::Wtype => ("wtype", &["-M", "ctrl", "-k", "v", "-m", "ctrl"]),
        // Linux input event codes: 29 = KEY_LEFTCTRL, 47 = KEY_V.
        PasteVia::Ydotool => ("ydotool", &["key", "29:1", "47:1", "47:0", "29:0"]),
    };
    let status = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("{program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} exited with {status}"))
    }
}

/// Press modifier, click the paste key, ALWAYS release the
/// modifier if the press succeeded — including when the click
/// fails. Returns true only if all three steps succeeded.
/// Factored out with closures so the release-on-error behavior is
/// unit-testable without a real keyboard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PasteStep {
    Press,
    Click,
    Release,
}

fn paste_shortcut(mut step: impl FnMut(PasteStep) -> bool) -> bool {
    if !step(PasteStep::Press) {
        return false;
    }
    let clicked = step(PasteStep::Click);
    let released = step(PasteStep::Release);
    clicked && released
}

/// enigo typing, then (if allowed) clipboard + paste shortcut.
/// X11/macOS/Windows only — never called on Wayland, where enigo
/// reports success while the compositor drops the input.
fn insert_via_enigo(text: &str, clipboard_fallback: bool) -> InsertOutcome {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let typed = match Enigo::new(&Settings::default()) {
        Ok(mut enigo) => enigo.text(text).is_ok(),
        Err(_) => false,
    };
    if typed {
        return InsertOutcome::Inserted;
    }
    if !clipboard_fallback {
        return InsertOutcome::Failed(
            "direct text insertion failed and clipboard fallback is disabled".into(),
        );
    }
    if let Err(e) = set_clipboard_arboard(text) {
        return InsertOutcome::Failed(format!("could not copy text to clipboard: {e}"));
    }
    // Give the clipboard owner a moment to offer the selection
    // before the paste shortcut lands.
    std::thread::sleep(std::time::Duration::from_millis(60));
    let pasted = match Enigo::new(&Settings::default()) {
        Ok(mut enigo) => {
            let modifier = paste_modifier();
            // The modifier must be released on EVERY path: a failed
            // 'v' click after a successful press would otherwise
            // leave Ctrl/Cmd stuck down and corrupt the user's
            // subsequent typing (Codex review, PR #20).
            paste_shortcut(|step| {
                let (key, direction) = match step {
                    PasteStep::Press => (modifier, Direction::Press),
                    PasteStep::Click => (Key::Unicode('v'), Direction::Click),
                    PasteStep::Release => (modifier, Direction::Release),
                };
                enigo.key(key, direction).is_ok()
            })
        }
        Err(_) => false,
    };
    if pasted {
        InsertOutcome::Pasted
    } else {
        InsertOutcome::CopiedOnly
    }
}

/// Insert into the focused app according to the session-aware plan.
/// Always returns an honest outcome; callers log it and surface
/// `CopiedOnly`/`Failed` to the user.
fn insert_text(text: &str, clipboard_fallback: bool) -> InsertOutcome {
    let session = current_session();
    let tools = detect_insertion_tools();
    match plan_insertion(session, tools, clipboard_fallback) {
        InsertionPlan::EnigoType { clipboard_fallback } => {
            insert_via_enigo(text, clipboard_fallback)
        }
        InsertionPlan::ClipboardAndPaste { clipboard } => {
            if let Err(e) = set_clipboard(clipboard, text) {
                return InsertOutcome::Failed(format!("could not copy text to clipboard: {e}"));
            }
            std::thread::sleep(std::time::Duration::from_millis(60));
            for via in paste_tool_order(tools) {
                if inject_paste(via).is_ok() {
                    return InsertOutcome::Pasted;
                }
            }
            // Clipboard holds the text; the user pastes manually.
            InsertOutcome::CopiedOnly
        }
        InsertionPlan::ClipboardOnly { clipboard } => match set_clipboard(clipboard, text) {
            Ok(()) => InsertOutcome::CopiedOnly,
            Err(e) => InsertOutcome::Failed(format!("could not copy text to clipboard: {e}")),
        },
        InsertionPlan::Unavailable => InsertOutcome::Failed(
            "on Wayland text can only be inserted via the clipboard, \
             but clipboard fallback is disabled in settings"
                .into(),
        ),
    }
}

#[derive(Serialize)]
struct InsertionDiagnostics {
    session: &'static str,
    wl_copy: bool,
    wtype: bool,
    ydotool: bool,
    /// enigo is compiled in; it is used on X11/macOS/Windows only.
    enigo: bool,
    /// Planned insertion method under current settings.
    method: &'static str,
}

#[tauri::command]
fn insertion_diagnostics() -> InsertionDiagnostics {
    let session = current_session();
    let tools = detect_insertion_tools();
    let clipboard_fallback = storage().settings().clipboard_fallback;
    InsertionDiagnostics {
        session: session.as_str(),
        wl_copy: tools.wl_copy,
        wtype: tools.wtype,
        ydotool: tools.ydotool,
        enigo: true,
        method: plan_insertion(session, tools, clipboard_fallback).as_str(tools),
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
            let sel = normalize_selection(
                &packs,
                &default_id,
                &settings.model_pack,
                &settings.dictation_language,
            );
            // Persist a changed normalization (e.g. persisted pack
            // deleted, language now served by another installed
            // pack) so settings, status and the UI agree.
            if sel.pack_id != settings.model_pack || sel.lang != settings.dictation_language {
                let _ = persist_selection(&sel);
            }
            sel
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
        // In-app updater (0.5.6): endpoint + minisign public key live
        // in tauri.conf.json (plugins.updater); the frontend drives
        // check/download/install and the relaunch prompt. Process
        // plugin is registered only so the frontend can relaunch
        // after an install (capability: process:allow-restart).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(AppState {
            dictating: Arc::new(AtomicBool::new(false)),
            stop_flag: Arc::new(AtomicBool::new(false)),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            selection: Mutex::new(initial_selection()),
            download_cancel: Mutex::new(None),
            push_to_talk: AtomicBool::new(settings.push_to_talk),
            registered_hotkey: Mutex::new(None),
            overlay: Mutex::new(OverlaySnapshot::default()),
            overlay_gen: AtomicU64::new(0),
            machine: Mutex::new(DictationMachine::new()),
            mini: Mutex::new(MiniSnapshot::default()),
            mini_geometry_saved: Mutex::new(None),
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
            get_translation_status,
            download_translation,
            delete_translation,
            delete_translation_language,
            get_history,
            clear_history,
            start_dictation,
            stop_dictation,
            cancel_dictation,
            insertion_diagnostics,
            get_overlay_state,
            app_version,
            check_for_updates,
            updater_install_kind,
            open_project_page,
            get_mini_state,
            set_mini_window,
            set_mini_pinned,
            expand_main_window,
            start_mini_drag,
            media_studio::media_inspect,
            media_studio::media_ffmpeg_status,
            media_studio::media_start_transcription,
            media_studio::media_job_status,
            media_studio::media_cancel_job,
            media_studio::media_job_result,
            media_studio::media_export_subtitles,
            media_studio::media_mux_subtitles,
            media_studio::mcp_status
        ])
        .setup(move |app| {
            // Recording overlay starts hidden (tauri.conf.json) and
            // click-through; set_overlay shows it per dictation.
            if let Some(w) = app.get_webview_window("overlay") {
                let _ = w.set_ignore_cursor_events(true);
            }
            // Tray: toggle (stored pack/language), cancel, show, quit.
            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::TrayIconBuilder;
            let toggle =
                MenuItem::with_id(app, "toggle", "Start/stop dictation", true, None::<&str>)?;
            let cancel = MenuItem::with_id(app, "cancel", "Cancel dictation", true, None::<&str>)?;
            let show = MenuItem::with_id(app, "show", "Show AvaType", true, None::<&str>)?;
            let mini = MenuItem::with_id(app, "mini", "Mini studio", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &cancel, &show, &mini, &quit])?;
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
                    "mini" => {
                        let ds = desktop_settings();
                        let enabled = !ds.mini_enabled;
                        if set_mini_window_internal(app, enabled, ds.mini_pinned).is_ok() {
                            let _ = app.emit("mini-visibility", enabled);
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            // Floating Mini Studio: restore only if left enabled
            // (off by default). Failure never blocks startup.
            let ds = desktop_settings();
            if ds.mini_enabled {
                let _ = set_mini_window_internal(app.handle(), true, ds.mini_pinned);
            }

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
            match event {
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    // Close button hides to tray; dictation keeps working.
                    api.prevent_close();
                    if window.label() == "mini" {
                        if let Some(w) = window.app_handle().get_webview_window("mini") {
                            persist_mini_geometry(&w);
                        }
                        let mut ds = desktop_settings();
                        ds.mini_enabled = false;
                        let _ = save_desktop_settings(&ds);
                        let _ = window.app_handle().emit("mini-visibility", false);
                    }
                    let _ = window.hide();
                }
                tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_)
                    if window.label() == "mini" =>
                {
                    // Remember position/size, throttled so a drag
                    // does not rewrite the settings file per pixel.
                    let app = window.app_handle();
                    let due = {
                        let state = app.state::<AppState>();
                        let mut last = state.mini_geometry_saved.lock().unwrap();
                        let due = last
                            .map(|t| t.elapsed() > std::time::Duration::from_millis(700))
                            .unwrap_or(true);
                        if due {
                            *last = Some(std::time::Instant::now());
                        }
                        due
                    };
                    if due {
                        if let Some(w) = app.get_webview_window("mini") {
                            persist_mini_geometry(&w);
                        }
                    }
                }
                _ => {}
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
            ("en-fa".into(), vec!["en".into(), "fa".into()], 100, true),
            ("de".into(), vec!["de".into()], 100, true),
            ("multi".into(), vec!["fr".into(), "es".into()], 100, true),
        ]
    }

    /// (id, languages, bytes, installed) catalog builder for the
    /// multi-pack overlap cases.
    fn catalog(rows: &[(&str, &[&str], u64, bool)]) -> PackLangs {
        rows.iter()
            .map(|(id, langs, bytes, installed)| {
                (
                    id.to_string(),
                    langs.iter().map(|l| l.to_string()).collect(),
                    *bytes,
                    *installed,
                )
            })
            .collect()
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
        // Unknown pack, but the language is covered by an installed
        // pack: that pack serves it, language preserved.
        assert_eq!(
            normalize_selection(&packs(), "en-fa", "gone", "fa"),
            Selection {
                pack_id: "en-fa".into(),
                lang: "fa".into()
            }
        );
        // Unknown pack + auto falls back to default pack + auto.
        assert_eq!(
            normalize_selection(&packs(), "en-fa", "gone", "auto"),
            Selection {
                pack_id: "en-fa".into(),
                lang: "auto".into()
            }
        );
    }

    #[test]
    fn normalize_reuses_installed_covering_pack_for_overlap_languages() {
        // en-es-it-pt installed, en-fa (persisted) not: English is
        // already available, no en-fa download may be demanded.
        let cat = catalog(&[
            ("en-fa", &["en", "fa"], 36_641_314, false),
            ("en-km", &["en", "km"], 36_657_524, false),
            ("en-es-it-pt", &["en", "es", "it", "pt"], 38_731_524, true),
            ("en-ru-uk", &["en", "ru", "uk"], 39_930_618, false),
        ]);
        assert_eq!(
            normalize_selection(&cat, "en-fa", "en-fa", "en"),
            Selection {
                pack_id: "en-es-it-pt".into(),
                lang: "en".into()
            }
        );
        // A language-first change request resolves the same way.
        let cur = Selection {
            pack_id: "en-es-it-pt".into(),
            lang: "auto".into(),
        };
        assert_eq!(
            apply_selection_change(&cat, &cur, "en-fa", "en", false).unwrap(),
            Selection {
                pack_id: "en-es-it-pt".into(),
                lang: "en".into()
            }
        );
        // Persian is not covered by the installed pack: the
        // persisted pack stays the download target.
        assert_eq!(
            normalize_selection(&cat, "en-fa", "en-fa", "fa"),
            Selection {
                pack_id: "en-fa".into(),
                lang: "fa".into()
            }
        );
        // Persisted pack installed wins over other covering packs.
        let cat = catalog(&[
            ("en-fa", &["en", "fa"], 36_641_314, true),
            ("en-es-it-pt", &["en", "es", "it", "pt"], 38_731_524, true),
        ]);
        assert_eq!(
            normalize_selection(&cat, "en-fa", "en-fa", "en"),
            Selection {
                pack_id: "en-fa".into(),
                lang: "en".into()
            }
        );
        // Overlap with en-km as the only installed English pack.
        let cat = catalog(&[
            ("en-fa", &["en", "fa"], 36_641_314, false),
            ("en-km", &["en", "km"], 36_657_524, true),
            ("en-es-it-pt", &["en", "es", "it", "pt"], 38_731_524, false),
        ]);
        assert_eq!(
            normalize_selection(&cat, "en-fa", "en-fa", "en"),
            Selection {
                pack_id: "en-km".into(),
                lang: "en".into()
            }
        );
        // Smallest installed covering pack wins when several are in.
        let cat = catalog(&[
            ("en-fa", &["en", "fa"], 36_641_314, false),
            ("en-km", &["en", "km"], 36_657_524, true),
            ("en-ru-uk", &["en", "ru", "uk"], 39_930_618, true),
        ]);
        assert_eq!(
            normalize_selection(&cat, "en-fa", "en-fa", "en").pack_id,
            "en-km"
        );
    }

    #[test]
    fn normalize_generic_multilingual_packs_fr_de_tr_az_six_lang() {
        // fr-de / tr-az: second language of an installed pack is
        // available even when the persisted pack is gone.
        let cat = catalog(&[
            ("en-fa", &["en", "fa"], 36_641_314, false),
            ("fr-de", &["fr", "de"], 38_804_276, true),
            ("tr-az", &["tr", "az"], 37_843_179, true),
        ]);
        assert_eq!(
            normalize_selection(&cat, "en-fa", "en-fa", "de"),
            Selection {
                pack_id: "fr-de".into(),
                lang: "de".into()
            }
        );
        assert_eq!(
            normalize_selection(&cat, "en-fa", "en-fa", "az"),
            Selection {
                pack_id: "tr-az".into(),
                lang: "az".into()
            }
        );
        // Six-language pack: any of its languages resolves to it,
        // and "auto" for a persisted subset pack reuses it too.
        let cat = catalog(&[
            ("hr", &["hr"], 40_000_000, false),
            (
                "bg-sr-hr-bs-sl-mk",
                &["bg", "sr", "hr", "bs", "sl", "mk"],
                43_322_593,
                true,
            ),
        ]);
        for code in ["bg", "sr", "hr", "bs", "sl", "mk"] {
            assert_eq!(
                normalize_selection(&cat, "bg-sr-hr-bs-sl-mk", "hr", code),
                Selection {
                    pack_id: "bg-sr-hr-bs-sl-mk".into(),
                    lang: code.into()
                },
                "{code}"
            );
        }
        assert_eq!(
            normalize_selection(&cat, "bg-sr-hr-bs-sl-mk", "hr", "auto"),
            Selection {
                pack_id: "bg-sr-hr-bs-sl-mk".into(),
                lang: "auto".into()
            }
        );
        // Auto with no installed superset keeps the persisted pack
        // as the intentional download target.
        let cat = catalog(&[
            ("en-fa", &["en", "fa"], 36_641_314, false),
            ("en-es-it-pt", &["en", "es", "it", "pt"], 38_731_524, true),
        ]);
        assert_eq!(
            normalize_selection(&cat, "en-fa", "en-fa", "auto"),
            Selection {
                pack_id: "en-fa".into(),
                lang: "auto".into()
            }
        );
    }

    #[test]
    fn normalize_after_pack_deletion_keeps_overlap_language() {
        // Both English packs installed: persisted en-fa kept.
        let before = catalog(&[
            ("en-fa", &["en", "fa"], 36_641_314, true),
            ("en-km", &["en", "km"], 36_657_524, true),
        ]);
        assert_eq!(
            normalize_selection(&before, "en-fa", "en-fa", "en").pack_id,
            "en-fa"
        );
        // en-fa deleted (no delete UI in desktop; core remove_pack
        // or external removal): English syncs to en-km, Persian
        // has no installed covering pack and stays on en-fa as the
        // download target.
        let after = catalog(&[
            ("en-fa", &["en", "fa"], 36_641_314, false),
            ("en-km", &["en", "km"], 36_657_524, true),
        ]);
        assert_eq!(
            normalize_selection(&after, "en-fa", "en-fa", "en"),
            Selection {
                pack_id: "en-km".into(),
                lang: "en".into()
            }
        );
        assert_eq!(
            normalize_selection(&after, "en-fa", "en-fa", "fa"),
            Selection {
                pack_id: "en-fa".into(),
                lang: "fa".into()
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
        assert_eq!(
            resolve_language("auto", Some(("fa", 0.9)), &en_fa).unwrap(),
            "fa"
        );
        // Detection failure / out-of-pack detection is an error, not "fa".
        assert!(resolve_language("auto", None, &en_fa).is_err());
        assert!(resolve_language("auto", Some(("de", 0.9)), &en_fa).is_err());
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
    fn paste_shortcut_releases_modifier_even_when_click_fails() {
        use std::cell::RefCell;
        // Click fails: release must still run, result false.
        let steps = RefCell::new(Vec::new());
        let ok = paste_shortcut(|step| {
            steps.borrow_mut().push(step);
            step != PasteStep::Click
        });
        assert!(!ok);
        assert_eq!(
            *steps.borrow(),
            vec![PasteStep::Press, PasteStep::Click, PasteStep::Release],
            "modifier must be released after failed click"
        );
        // Press fails: click and release must not run.
        let steps = RefCell::new(Vec::new());
        let ok = paste_shortcut(|step| {
            steps.borrow_mut().push(step);
            false
        });
        assert!(!ok);
        assert_eq!(*steps.borrow(), vec![PasteStep::Press]);
        // All succeed; release failure means never claim pasted.
        assert!(paste_shortcut(|_| true));
        assert!(!paste_shortcut(|step| step != PasteStep::Release));
    }

    #[test]
    fn paste_modifier_matches_platform() {
        #[cfg(target_os = "macos")]
        assert!(matches!(paste_modifier(), enigo::Key::Meta));
        #[cfg(not(target_os = "macos"))]
        assert!(matches!(paste_modifier(), enigo::Key::Control));
    }

    #[test]
    fn session_detection_wayland_wins_over_xwayland_display() {
        // WAYLAND_DISPLAY set => Wayland even with DISPLAY (XWayland).
        assert_eq!(
            detect_session("linux", Some("wayland-1"), None, Some(":0")),
            SessionKind::Wayland
        );
        assert_eq!(
            detect_session("linux", None, Some("wayland"), Some(":0")),
            SessionKind::Wayland
        );
        assert_eq!(
            detect_session("linux", Some("wayland-1"), Some("x11"), None),
            SessionKind::Wayland
        );
        // Empty WAYLAND_DISPLAY does not count as set.
        assert_eq!(
            detect_session("linux", Some(""), None, Some(":0")),
            SessionKind::X11
        );
    }

    #[test]
    fn session_detection_x11_native_and_unknown() {
        assert_eq!(
            detect_session("linux", None, Some("x11"), None),
            SessionKind::X11
        );
        assert_eq!(
            detect_session("linux", None, None, Some(":0")),
            SessionKind::X11
        );
        assert_eq!(
            detect_session("linux", None, Some("tty"), None),
            SessionKind::Unknown
        );
        assert_eq!(
            detect_session("linux", None, None, None),
            SessionKind::Unknown
        );
        // macOS/Windows ignore Linux session env entirely.
        assert_eq!(
            detect_session("macos", Some("wayland-1"), Some("wayland"), None),
            SessionKind::Native
        );
        assert_eq!(
            detect_session("windows", None, None, None),
            SessionKind::Native
        );
        assert_eq!(
            detect_session("freebsd", None, None, Some(":0")),
            SessionKind::Unknown
        );
    }

    #[test]
    fn insertion_plan_wayland_never_uses_enigo() {
        let all = InsertionTools {
            wl_copy: true,
            wtype: true,
            ydotool: true,
        };
        assert_eq!(
            plan_insertion(SessionKind::Wayland, all, true),
            InsertionPlan::ClipboardAndPaste {
                clipboard: ClipboardVia::WlCopy
            }
        );
        // No wl-copy: arboard clipboard, still paste injection.
        let no_wl_copy = InsertionTools {
            wl_copy: false,
            ..all
        };
        assert_eq!(
            plan_insertion(SessionKind::Wayland, no_wl_copy, true),
            InsertionPlan::ClipboardAndPaste {
                clipboard: ClipboardVia::Arboard
            }
        );
        // No injection tool: clipboard only (UI tells user to paste).
        let no_inject = InsertionTools {
            wl_copy: true,
            wtype: false,
            ydotool: false,
        };
        assert_eq!(
            plan_insertion(SessionKind::Wayland, no_inject, true),
            InsertionPlan::ClipboardOnly {
                clipboard: ClipboardVia::WlCopy
            }
        );
        assert_eq!(
            plan_insertion(SessionKind::Wayland, InsertionTools::default(), true),
            InsertionPlan::ClipboardOnly {
                clipboard: ClipboardVia::Arboard
            }
        );
        // Clipboard fallback disabled on Wayland: visibly unavailable,
        // never a silent enigo attempt the compositor would drop.
        assert_eq!(
            plan_insertion(SessionKind::Wayland, all, false),
            InsertionPlan::Unavailable
        );
    }

    #[test]
    fn insertion_plan_x11_and_native_keep_enigo() {
        for session in [SessionKind::X11, SessionKind::Native, SessionKind::Unknown] {
            assert_eq!(
                plan_insertion(session, InsertionTools::default(), true),
                InsertionPlan::EnigoType {
                    clipboard_fallback: true
                }
            );
            assert_eq!(
                plan_insertion(session, InsertionTools::default(), false),
                InsertionPlan::EnigoType {
                    clipboard_fallback: false
                }
            );
        }
    }

    #[test]
    fn paste_tools_try_wtype_before_ydotool() {
        let both = InsertionTools {
            wl_copy: false,
            wtype: true,
            ydotool: true,
        };
        assert_eq!(
            paste_tool_order(both),
            vec![PasteVia::Wtype, PasteVia::Ydotool]
        );
        let only_ydotool = InsertionTools {
            ydotool: true,
            ..Default::default()
        };
        assert_eq!(paste_tool_order(only_ydotool), vec![PasteVia::Ydotool]);
        assert!(paste_tool_order(InsertionTools::default()).is_empty());
    }

    #[test]
    fn tool_lookup_searches_path_dirs() {
        let path = std::ffi::OsString::from("/nope:/also-nope");
        assert!(tool_in_path("wl-copy", Some(&path), |p| {
            p == std::path::Path::new("/also-nope/wl-copy")
        }));
        assert!(!tool_in_path("wl-copy", Some(&path), |_| false));
        assert!(!tool_in_path("wl-copy", None, |_| true));
    }

    #[test]
    fn insert_outcome_kinds_are_stable_for_the_frontend() {
        assert_eq!(InsertOutcome::Inserted.kind(), "inserted");
        assert_eq!(InsertOutcome::Pasted.kind(), "pasted");
        assert_eq!(InsertOutcome::CopiedOnly.kind(), "copied-only");
        let failed = InsertOutcome::Failed("boom".into());
        assert_eq!(failed.kind(), "failed");
        assert_eq!(failed.detail(), Some("boom"));
        assert_eq!(InsertOutcome::CopiedOnly.detail(), None);
    }

    #[test]
    fn autostart_entries_start_hidden() {
        assert!(linux_autostart_entry("/usr/bin/avatype").contains("--hide"));
        assert!(macos_launch_agent("/Applications/AvaType").contains("--hide"));
    }

    #[test]
    fn overlay_maps_insertion_outcomes_and_auto_hides() {
        assert_eq!(
            overlay_state_for_insertion_kind("inserted"),
            Some(OverlayState::Inserted)
        );
        assert_eq!(
            overlay_state_for_insertion_kind("pasted"),
            Some(OverlayState::Inserted)
        );
        assert_eq!(
            overlay_state_for_insertion_kind("copied-only"),
            Some(OverlayState::Copied)
        );
        assert_eq!(
            overlay_state_for_insertion_kind("failed"),
            Some(OverlayState::Failed)
        );
        assert_eq!(overlay_state_for_insertion_kind("whatever"), None);
        // Every InsertOutcome kind has an overlay mapping.
        for outcome in [
            InsertOutcome::Inserted,
            InsertOutcome::Pasted,
            InsertOutcome::CopiedOnly,
            InsertOutcome::Failed("x".into()),
        ] {
            assert!(overlay_state_for_insertion_kind(outcome.kind()).is_some());
        }
        assert_eq!(OverlayState::Inserted.auto_hide_ms(), Some(1200));
        assert_eq!(OverlayState::Copied.auto_hide_ms(), Some(1200));
        assert_eq!(OverlayState::Cancelled.auto_hide_ms(), Some(700));
        assert!(OverlayState::Failed.is_terminal());
        assert_eq!(OverlayState::Recording.auto_hide_ms(), None);
        assert_eq!(OverlayState::Transcribing.auto_hide_ms(), None);
        assert_eq!(OverlayState::Hidden.as_str(), "hidden");
        assert_eq!(OverlayState::Recording.as_str(), "recording");
    }

    #[test]
    fn overlay_cleanup_only_for_non_terminal_states() {
        assert!(overlay_needs_cleanup(OverlayState::Recording));
        assert!(overlay_needs_cleanup(OverlayState::Transcribing));
        for state in [
            OverlayState::Hidden,
            OverlayState::Inserted,
            OverlayState::Copied,
            OverlayState::Failed,
            OverlayState::Cancelled,
        ] {
            assert!(!overlay_needs_cleanup(state));
        }
    }

    #[test]
    fn overlay_position_is_bottom_center_and_clamped() {
        // 1920x1080 monitor at origin, 320x64 pill, 48px margin.
        assert_eq!(overlay_position(0, 0, 1920, 1080, 320, 64, 48), (800, 968));
        // Second monitor offset to the right.
        assert_eq!(
            overlay_position(1920, 0, 1280, 720, 320, 64, 48),
            (2400, 608)
        );
        // Tiny monitor: pill clamped inside, never off-screen.
        assert_eq!(overlay_position(0, 0, 300, 100, 320, 64, 48), (0, 0));
    }

    #[test]
    fn mic_level_emits_are_throttled_to_20hz() {
        assert!(should_emit_level(None, 0));
        assert!(!should_emit_level(Some(100), 120));
        assert!(!should_emit_level(Some(100), 149));
        assert!(should_emit_level(Some(100), 150));
        assert!(should_emit_level(Some(100), 5000));
    }

    #[test]
    fn mini_phase_mirrors_overlay_and_survives_auto_hide() {
        assert_eq!(
            mini_state_for_overlay("idle", OverlayState::Recording),
            "recording"
        );
        assert_eq!(
            mini_state_for_overlay("recording", OverlayState::Transcribing),
            "transcribing"
        );
        assert_eq!(
            mini_state_for_overlay("transcribing", OverlayState::Inserted),
            "completed"
        );
        assert_eq!(
            mini_state_for_overlay("transcribing", OverlayState::Copied),
            "completed"
        );
        assert_eq!(
            mini_state_for_overlay("recording", OverlayState::Failed),
            "error"
        );
        assert_eq!(
            mini_state_for_overlay("recording", OverlayState::Cancelled),
            "idle"
        );
        // Overlay auto-hide must not erase a finished mini preview.
        assert_eq!(
            mini_state_for_overlay("completed", OverlayState::Hidden),
            "completed"
        );
        assert_eq!(
            mini_state_for_overlay("error", OverlayState::Hidden),
            "error"
        );
        assert_eq!(
            mini_state_for_overlay("recording", OverlayState::Hidden),
            "idle"
        );
    }

    #[test]
    fn desktop_settings_defaults_keep_mini_off_and_pinned() {
        let ds: DesktopSettings = serde_json::from_str("{}").unwrap();
        assert!(!ds.mini_enabled);
        assert!(ds.mic_device.is_none());
        // Pre-0.4.0 files (mic only) still parse.
        let old: DesktopSettings = serde_json::from_str(r#"{"mic_device":"USB Mic"}"#).unwrap();
        assert_eq!(old.mic_device.as_deref(), Some("USB Mic"));
        assert!(!old.mini_enabled);
        // Dictation perf defaults to auto in old files and in
        // Default; stored values parse, garbage reads as auto.
        assert_eq!(ds.dictation_perf, "auto");
        assert_eq!(old.dictation_perf_mode(), DictationPerf::Auto);
        assert_eq!(DesktopSettings::default().dictation_perf, "auto");
        let max: DesktopSettings = serde_json::from_str(r#"{"dictation_perf":"max"}"#).unwrap();
        assert_eq!(max.dictation_perf_mode(), DictationPerf::Max);
        let junk: DesktopSettings = serde_json::from_str(r#"{"dictation_perf":"turbo"}"#).unwrap();
        assert_eq!(junk.dictation_perf_mode(), DictationPerf::Auto);
    }

    fn offered_artifact(signature: Option<&str>) -> avatype_update::Artifact {
        avatype_update::Artifact {
            platform: avatype_update::Platform::Linux,
            arch: avatype_update::Arch::X86_64,
            format: avatype_update::ArtifactFormat::AppImage,
            url: "https://example.invalid/avatype.AppImage".into(),
            size_bytes: Some(1234),
            sha256: Some("0".repeat(64)),
            signature: signature.map(str::to_string),
            signature_algorithm: signature.map(|_| "minisign".to_string()),
            min_os_version: None,
            package_id: None,
            signing_cert_sha256: None,
        }
    }

    fn offered_release() -> avatype_update::Release {
        avatype_update::Release {
            version: avatype_update::Version::parse("9.9.9").unwrap(),
            channel: avatype_update::Channel::Stable,
            notes: "notes".into(),
            notes_url: None,
            published_at_unix: 0,
            rollout_percent: 100,
            withdrawn: false,
            rollback: None,
            critical: false,
            artifacts: vec![],
        }
    }

    #[test]
    fn update_metadata_url_env_wins_and_blank_is_unset() {
        assert_eq!(
            resolve_metadata_url(
                Some(" https://env.invalid/m.json ".into()),
                Some("https://settings.invalid/m.json".into())
            )
            .as_deref(),
            Some("https://env.invalid/m.json")
        );
        assert_eq!(
            resolve_metadata_url(Some("  ".into()), Some("https://s.invalid/m.json".into()))
                .as_deref(),
            Some("https://s.invalid/m.json")
        );
        assert_eq!(resolve_metadata_url(None, Some("".into())), None);
        assert_eq!(resolve_metadata_url(None, None), None);
    }

    #[test]
    fn update_check_without_url_is_not_configured_not_up_to_date() {
        let status = run_update_check(None);
        assert_eq!(status.status, "not_configured");
        assert!(!status.metadata_configured);
        assert_eq!(status.signature_status, "not_applicable");
        assert_eq!(status.current_version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn update_available_never_claims_verified_signature() {
        let unsigned = status_from_decision(avatype_update::Decision::UpdateAvailable {
            release: offered_release(),
            artifact: offered_artifact(None),
        });
        assert_eq!(unsigned.status, "update_available");
        assert_eq!(unsigned.latest_version.as_deref(), Some("9.9.9"));
        assert_eq!(unsigned.signature_status, "unverified_no_signature");

        let signed = status_from_decision(avatype_update::Decision::UpdateAvailable {
            release: offered_release(),
            artifact: offered_artifact(Some("sig")),
        });
        // Signature published but no key configured in this build:
        // reported unverified, never verified.
        assert_eq!(signed.signature_status, "unverified_no_key");
        assert!(signed.signature_detail.contains("not verified"));
    }

    #[test]
    fn updater_install_kind_classification() {
        assert_eq!(classify_install_kind("linux", true), "plugin");
        // deb/rpm and bare Linux binaries: never overwritten.
        assert_eq!(classify_install_kind("linux", false), "package_manager");
        assert_eq!(classify_install_kind("windows", false), "plugin");
        assert_eq!(classify_install_kind("macos", false), "plugin");
        assert_eq!(classify_install_kind("freebsd", false), "package_manager");
    }

    #[test]
    fn update_available_carries_verified_download_fields() {
        let s = status_from_decision(avatype_update::Decision::UpdateAvailable {
            release: offered_release(),
            artifact: offered_artifact(None),
        });
        assert_eq!(
            s.artifact_url.as_deref(),
            Some("https://example.invalid/avatype.AppImage")
        );
        assert_eq!(s.artifact_sha256.as_deref(), Some(&"0".repeat(64)[..]));
    }

    #[test]
    fn update_decision_statuses_map_honestly() {
        let up = status_from_decision(avatype_update::Decision::UpToDate {
            current: avatype_update::Version::parse("0.4.0").unwrap(),
        });
        assert_eq!(up.status, "up_to_date");
        let none = status_from_decision(avatype_update::Decision::NoMatchingRelease);
        assert_eq!(none.status, "no_matching_release");
        assert!(none.latest_version.is_none());
    }
}
