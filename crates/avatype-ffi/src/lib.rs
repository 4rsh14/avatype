//! C ABI over avatype-core for the Android (JNI) and iOS (Swift) shells.
//!
//! # Transcription modes
//!
//! **Batch mode**: the shell records a finished utterance
//! (AudioRecord / AVAudioEngine), then calls `avatype_transcribe`
//! once with the complete 16 kHz mono f32 buffer.
//!
//! **Streaming mode**: `avatype_stream_create` starts a session in
//! exactly one language, `avatype_stream_feed` pushes 16 kHz mono f32
//! chunks (processed synchronously, bounded — see
//! [`MAX_STREAM_CHUNK_SAMPLES`]), `avatype_stream_poll_partial`
//! returns the full current hypothesis text (committed words plus the
//! not-yet-final tail) when it changed since the last poll, and
//! `avatype_stream_finish` flushes and returns the final text.
//! `avatype_stream_create_configured` additionally takes the final
//! beam width (<= 0 = upstream default 4, clamped 1..=16) and the
//! low-CPU flag, so shells benchmark named decode configs instead of
//! inheriting a hardcoded beam. For writing hypotheses into an
//! editor, `avatype_text_sync_*` wraps the core prefix-diff
//! synchronizer: feed each partial/final hypothesis plus the
//! editor's actual region text and get a JSON decision (minimal
//! range update in UTF-16 offsets, no-change, or a fallback that
//! still carries the text to deliver) instead of rewriting the
//! whole region on every partial.
//! `avatype_stream_cancel` discards the session; `avatype_stream_free`
//! releases the handle (finish/cancel do not free it). The language is
//! fixed at create time and validated against the loaded pack:
//! `"auto"`/empty/null only resolves on a single-language pack — on a
//! multilingual pack the shell must detect first (e.g. batch
//! `avatype_detect_language` over a buffered prefix, like the desktop
//! shell) and create the stream with the explicit language; creating
//! with `"auto"` there fails with code 10 instead of guessing.
//!
//! # Ownership
//!
//! - Input strings are borrowed NUL-terminated UTF-8; the caller keeps
//!   ownership and they are only read during the call.
//! - Returned `*mut c_char` strings are heap-allocated by Rust and
//!   owned by the caller, who must free each exactly once with
//!   `avatype_string_free`. This includes `avatype_last_error_message`
//!   and the partial/final stream strings.
//! - `avatype_engine_create*` returns an opaque handle owned by the
//!   caller; free it exactly once with `avatype_engine_free`. An engine
//!   handle must not be used concurrently from multiple threads.
//! - `avatype_stream_create` returns an opaque stream handle owned by
//!   the caller; free it exactly once with `avatype_stream_free`. A
//!   stream keeps the engine's models alive internally, so freeing the
//!   engine before its streams is safe (freeing streams first is still
//!   the recommended order). Stream feed/poll/finish/cancel are
//!   serialized by an internal mutex and may be called from different
//!   threads (e.g. feed on the recorder thread, poll on the UI
//!   thread); poll never blocks behind an in-progress feed — it
//!   returns null ("no partial ready") instead. `avatype_stream_free`
//!   must not race any other call on the same stream.
//! - The audio buffer is borrowed for the duration of the call only.
//! - The progress callback is invoked synchronously on the calling
//!   thread during `avatype_ensure_model_pack`; `ctx` is passed through
//!   untouched and must stay valid until that call returns.
//! - `avatype_cancel_token_create` returns a token the caller owns
//!   and frees exactly once with `avatype_cancel_token_free`.
//!   `avatype_cancel_token_request` may be called from any thread
//!   while `avatype_ensure_model_pack_cancellable` runs on another;
//!   the token must outlive that call. Cancellation is cooperative:
//!   the download stops between chunks/retries, partial `.part`
//!   files stay for resume, and the call fails with code 9.
//!
//! # Error contract
//!
//! Every entry point clears the thread-local last error on entry and
//! sets it on failure. After a call returns its failure sentinel
//! (`-1`, `0`, null, or an empty string), read the details on the
//! **same thread** with `avatype_last_error_code` /
//! `avatype_last_error_message` before making another AvaType call
//! (any call clears it). Reading the error does not clear it.
//! `avatype_string_free`, `avatype_engine_free` and
//! `avatype_stream_free` are cleanup and do not touch the last error,
//! so they are safe to call before reading it. Two stream calls return
//! the typed code directly instead of a sentinel:
//! `avatype_stream_feed` and `avatype_stream_cancel` return 0 on
//! success or the nonzero error code (the last error is also set, with
//! the message). `avatype_stream_poll_partial` returning null with
//! code 0 means no new partial is ready; null with a nonzero code is
//! a failure. `avatype_stream_finish` returning null is a failure;
//! the handle still needs `avatype_stream_free`.
//!
//! Codes: 0 ok, 1 invalid argument, 2 model missing, 3 model
//! corrupt/integrity, 4 download failure, 5 unsupported language,
//! 6 engine init failure, 7 invalid audio, 8 transcription failure,
//! 9 cancelled, 10 language detection failed, 11 unknown pack,
//! 12 internal.
//!
//! Language selection is pack-aware with no hardcoded fallback: an
//! explicit language must belong to the loaded pack (else code 5), a
//! single-language pack needs no detection, and `"auto"` on a
//! multilingual pack whose detection fails returns code 10 instead of
//! silently transcribing in some default language.

// The C ABI contract (documented per function) requires callers to pass
// valid pointers; nulls are checked before every dereference.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::cell::RefCell;
use std::ffi::{c_char, c_float, c_void, CStr, CString};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, TryLockError};

use avatype_core::engine::{StreamingSession, TinyAsrEngine};
use avatype_core::model_manager::{ModelManager, ProgressAggregator};
use avatype_core::session_config::DecodeConfig;
use avatype_core::text_sync::{HypothesisKind, TextSynchronizer};
use avatype_core::{words_to_text, AsrEngine, Error, Event, Word};

pub struct Engine {
    /// Shared so a stream session can keep the models alive after the
    /// engine handle is freed; the mutex serializes batch
    /// transcribe/detect (language detection mutates the LID model).
    inner: Arc<Mutex<TinyAsrEngine>>,
}

thread_local! {
    static LAST_ERROR: RefCell<(i32, String)> = const { RefCell::new((0, String::new())) };
}

fn clear_error() {
    LAST_ERROR.with(|e| *e.borrow_mut() = (0, String::new()));
}

fn set_error(code: i32, message: impl Into<String>) {
    LAST_ERROR.with(|e| *e.borrow_mut() = (code, message.into()));
}

fn set_core_error(err: &Error) {
    set_error(err.code(), err.to_string());
}

/// Lock a mutex, mapping poisoning (a panic while locked elsewhere) to
/// last-error code 12 instead of propagating the panic across the FFI.
fn lock<T>(mutex: &Mutex<T>) -> Option<std::sync::MutexGuard<'_, T>> {
    match mutex.lock() {
        Ok(guard) => Some(guard),
        Err(_) => {
            set_error(12, "internal lock poisoned by an earlier panic");
            None
        }
    }
}

/// Run `f`, converting a Rust panic into last-error code 12 instead
/// of unwinding across the C ABI (which is UB/abort for the caller).
/// Every batch entry point goes through here; streaming already
/// guards its session calls individually.
fn guard<T>(what: &str, fallback: T, f: impl FnOnce() -> T) -> T {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(v) => v,
        Err(_) => {
            set_error(12, format!("internal panic in {what}"));
            fallback
        }
    }
}

/// Last error code on this thread (0 = ok). See module docs for the
/// full contract and code table.
#[no_mangle]
pub extern "C" fn avatype_last_error_code() -> i32 {
    LAST_ERROR.with(|e| e.borrow().0)
}

/// Last error message on this thread (empty when code is 0), as a new
/// C string the caller frees with `avatype_string_free`.
#[no_mangle]
pub extern "C" fn avatype_last_error_message() -> *mut c_char {
    LAST_ERROR.with(|e| string_to_c(e.borrow().1.clone()))
}

fn cstr_to_string(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .ok()
        .map(|s| s.to_string())
}

fn string_to_c(s: String) -> *mut c_char {
    CString::new(s.replace('\0', ""))
        .map(|c| c.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

/// Resolve `dir` + `pack_id` (null/empty = default pack), setting the
/// last error (1 invalid argument / 11 unknown pack) on failure.
fn manager_and_pack(
    dir: *const c_char,
    pack_id: *const c_char,
) -> Option<(ModelManager, avatype_core::manifest::Pack)> {
    let Some(dir) = cstr_to_string(dir).filter(|d| !d.is_empty()) else {
        set_error(1, "model directory is null, empty or not valid UTF-8");
        return None;
    };
    let manifest = match avatype_core::manifest::Manifest::embedded() {
        Ok(m) => m,
        Err(e) => {
            set_core_error(&e);
            return None;
        }
    };
    let mm = ModelManager::new(PathBuf::from(dir), manifest);
    let pack = match cstr_to_string(pack_id) {
        Some(id) if !id.is_empty() => match mm.manifest.pack(&id) {
            Some(p) => p.clone(),
            None => {
                set_error(11, format!("unknown pack {id:?}"));
                return None;
            }
        },
        _ => match mm.manifest.default_pack() {
            Some(p) => p.clone(),
            None => {
                set_error(12, "manifest has no default pack");
                return None;
            }
        },
    };
    Some((mm, pack))
}

/// Download (if needed) and install a model pack into `dir`, repairing
/// corrupt/unverifiable files. Optional files are not downloaded.
/// `pack_id` null/empty = default pack (en-fa); any of the 38 manifest
/// pack ids works. `progress(done_bytes, total_bytes, ctx)` may be
/// null; `done_bytes` is monotonic and never exceeds `total_bytes`
/// (required files only), across retries and already-installed files.
/// Returns 0 on success, -1 on failure (see last-error contract).
#[no_mangle]
pub extern "C" fn avatype_ensure_model_pack(
    dir: *const c_char,
    pack_id: *const c_char,
    progress: Option<extern "C" fn(u64, u64, *mut c_void)>,
    ctx: *mut c_void,
) -> i32 {
    ensure_model_pack_inner(dir, pack_id, progress, ctx, None)
}

/// Opaque download-cancellation token; see module docs.
pub struct CancelToken {
    flag: std::sync::Arc<AtomicBool>,
}

/// Create a cancellation token for
/// `avatype_ensure_model_pack_cancellable`.
#[no_mangle]
pub extern "C" fn avatype_cancel_token_create() -> *mut CancelToken {
    Box::into_raw(Box::new(CancelToken {
        flag: std::sync::Arc::new(AtomicBool::new(false)),
    }))
}

/// Request cancellation. Thread-safe; may be called while the
/// ensure call runs on another thread. Null is a no-op.
#[no_mangle]
pub extern "C" fn avatype_cancel_token_request(token: *mut CancelToken) {
    if !token.is_null() {
        let token = unsafe { &*token };
        token.flag.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Free a cancellation token. Null is a no-op. Must not race an
/// in-flight ensure call using the token.
#[no_mangle]
pub extern "C" fn avatype_cancel_token_free(token: *mut CancelToken) {
    if !token.is_null() {
        unsafe { drop(Box::from_raw(token)) };
    }
}

/// Like `avatype_ensure_model_pack`, but cancellable via `token`
/// (null token = not cancellable). A cancelled download fails with
/// code 9 and keeps `.part` files for later resume.
#[no_mangle]
pub extern "C" fn avatype_ensure_model_pack_cancellable(
    dir: *const c_char,
    pack_id: *const c_char,
    progress: Option<extern "C" fn(u64, u64, *mut c_void)>,
    ctx: *mut c_void,
    token: *mut CancelToken,
) -> i32 {
    let flag = if token.is_null() {
        None
    } else {
        Some(unsafe { &*token }.flag.clone())
    };
    ensure_model_pack_inner(dir, pack_id, progress, ctx, flag)
}

fn ensure_model_pack_inner(
    dir: *const c_char,
    pack_id: *const c_char,
    progress: Option<extern "C" fn(u64, u64, *mut c_void)>,
    ctx: *mut c_void,
    cancel_flag: Option<std::sync::Arc<AtomicBool>>,
) -> i32 {
    clear_error();
    guard("avatype_ensure_model_pack", -1, || {
        let Some((mm, pack)) = manager_and_pack(dir, pack_id) else {
            return -1;
        };
        let mut aggregator = ProgressAggregator::new(&pack, false);
        let owned = AtomicBool::new(false);
        let cancel: &AtomicBool = match &cancel_flag {
            Some(flag) => flag,
            None => &owned,
        };
        let result = mm.ensure_pack(&pack, cancel, &mut |p| {
            let (done, total) = aggregator.observe(&p);
            if let Some(cb) = progress {
                cb(done, total, ctx);
            }
        });
        match result {
            Ok(()) => 0,
            Err(e) => {
                set_core_error(&e);
                -1
            }
        }
    })
}

/// Default-pack convenience wrapper around avatype_ensure_model_pack.
#[no_mangle]
pub extern "C" fn avatype_ensure_model(
    dir: *const c_char,
    progress: Option<extern "C" fn(u64, u64, *mut c_void)>,
    ctx: *mut c_void,
) -> i32 {
    avatype_ensure_model_pack(dir, std::ptr::null(), progress, ctx)
}

/// 1 if the pack is fully installed *and integrity-verified* in `dir`,
/// else 0 (with the last error set when the arguments/pack are wrong;
/// a merely missing/corrupt pack returns 0 with code 0, since "not
/// installed" is a normal state the caller handles by downloading).
/// `pack_id` null/empty = default pack.
#[no_mangle]
pub extern "C" fn avatype_model_installed_pack(dir: *const c_char, pack_id: *const c_char) -> i32 {
    clear_error();
    guard(
        "avatype_model_installed_pack",
        0,
        || match manager_and_pack(dir, pack_id) {
            Some((mm, pack)) => mm.is_installed(&pack) as i32,
            None => 0,
        },
    )
}

/// Default-pack convenience wrapper.
#[no_mangle]
pub extern "C" fn avatype_model_installed(dir: *const c_char) -> i32 {
    avatype_model_installed_pack(dir, std::ptr::null())
}

/// Load the engine for a pack from an installed model directory.
/// `pack_id` null/empty = default pack. Null on failure: code 2 when
/// model files are missing, 6 when they fail to load, 11 unknown pack.
#[no_mangle]
pub extern "C" fn avatype_engine_create_pack(
    dir: *const c_char,
    pack_id: *const c_char,
    threads: i32,
) -> *mut Engine {
    clear_error();
    guard("avatype_engine_create_pack", std::ptr::null_mut(), || {
        let Some((mm, pack)) = manager_and_pack(dir, pack_id) else {
            return std::ptr::null_mut();
        };
        match TinyAsrEngine::load(&mm, &pack, threads.max(1) as usize) {
            Ok(inner) => Box::into_raw(Box::new(Engine {
                inner: Arc::new(Mutex::new(inner)),
            })),
            Err(e) => {
                set_core_error(&e);
                std::ptr::null_mut()
            }
        }
    })
}

/// Default-pack convenience wrapper.
#[no_mangle]
pub extern "C" fn avatype_engine_create(dir: *const c_char, threads: i32) -> *mut Engine {
    avatype_engine_create_pack(dir, std::ptr::null(), threads)
}

/// Free an engine handle. Null is a no-op. Does not touch last error.
#[no_mangle]
pub extern "C" fn avatype_engine_free(engine: *mut Engine) {
    if !engine.is_null() {
        unsafe { drop(Box::from_raw(engine)) };
    }
}

/// Borrow the caller's audio buffer, validating pointer/length.
/// Sets last error (1 invalid argument / 7 invalid audio) on failure.
/// Largest batch buffer accepted: 30 minutes of 16 kHz audio, same
/// bound as streaming. Checked before forming a slice over the
/// caller's pointer, so a bogus huge length is rejected, not read.
pub const MAX_BATCH_SAMPLES: usize = 16_000 * 60 * 30;

fn audio_slice<'a>(audio: *const c_float, len: usize) -> Option<&'a [f32]> {
    if len > MAX_BATCH_SAMPLES {
        set_error(
            1,
            format!("audio of {len} samples exceeds the {MAX_BATCH_SAMPLES}-sample (30 min) limit"),
        );
        return None;
    }
    if audio.is_null() {
        set_error(1, "audio pointer is null");
        return None;
    }
    let samples = unsafe { std::slice::from_raw_parts(audio, len) };
    if let Err(e) = avatype_core::validate_audio(samples) {
        set_core_error(&e);
        return None;
    }
    Some(samples)
}

/// Detect language among the loaded pack languages; returns the code
/// as a new C string, or an empty string on failure (code 10 when
/// detection fails, 1/7 for bad arguments/audio). A single-language
/// pack returns its only language without needing detection.
#[no_mangle]
pub extern "C" fn avatype_detect_language(
    engine: *mut Engine,
    audio: *const c_float,
    len: usize,
) -> *mut c_char {
    clear_error();
    guard(
        "avatype_detect_language",
        string_to_c(String::new()),
        || {
            if engine.is_null() {
                set_error(1, "engine handle is null");
                return string_to_c(String::new());
            }
            let Some(samples) = audio_slice(audio, len) else {
                return string_to_c(String::new());
            };
            let engine = unsafe { &*engine };
            let Some(inner) = lock(&engine.inner) else {
                return string_to_c(String::new());
            };
            let pack_languages = inner.languages();
            let detected = if pack_languages.len() > 1 {
                inner.detect_language(samples)
            } else {
                None
            };
            match avatype_core::languages::resolve_language_confident(
                &pack_languages,
                None,
                detected.as_ref().map(|(l, p)| (l.as_str(), *p)),
                avatype_core::languages::DEFAULT_MIN_LID_CONFIDENCE,
            ) {
                Ok(lang) => string_to_c(lang),
                Err(e) => {
                    set_core_error(&e);
                    string_to_c(String::new())
                }
            }
        },
    )
}

/// Transcribe a finished recording (batch mode; see module docs).
/// `lang` is a language code of the loaded pack (any of the 73
/// TinyASR languages), or `"auto"`/empty/null for pack-aware
/// detection. Returns the transcript as a new C string, or an empty
/// string on failure with the last error set (5 unsupported language,
/// 7 invalid audio, 8 transcription failure, 10 detection failed).
/// Note an empty transcript can also be a successful recognition of
/// silence; check `avatype_last_error_code() == 0` to tell them apart.
#[no_mangle]
pub extern "C" fn avatype_transcribe(
    engine: *mut Engine,
    audio: *const c_float,
    len: usize,
    lang: *const c_char,
) -> *mut c_char {
    clear_error();
    guard("avatype_transcribe", string_to_c(String::new()), || {
        if engine.is_null() {
            set_error(1, "engine handle is null");
            return string_to_c(String::new());
        }
        let Some(samples) = audio_slice(audio, len) else {
            return string_to_c(String::new());
        };
        let engine = unsafe { &*engine };
        let Some(mut inner) = lock(&engine.inner) else {
            return string_to_c(String::new());
        };
        let explicit = cstr_to_string(lang);
        match avatype_core::transcribe_resolved(&mut *inner, samples, explicit.as_deref()) {
            Ok(words) => string_to_c(avatype_core::text::normalize_spacing(&words_to_text(
                &words,
            ))),
            Err(e) => {
                set_core_error(&e);
                string_to_c(String::new())
            }
        }
    })
}

/// Largest chunk `avatype_stream_feed` accepts: 30 s of 16 kHz audio.
/// Feed is synchronous, so this bounds how long one call can block;
/// shells feeding microphone frames are far below it. A larger chunk
/// is rejected whole (code 1), never partially processed.
pub const MAX_STREAM_CHUNK_SAMPLES: usize = 16_000 * 30;

/// Largest total audio one stream accepts: 30 minutes of 16 kHz audio.
/// A feed that would exceed it is rejected whole (code 7); finish or
/// cancel and start a new stream for longer dictation.
pub const MAX_STREAM_TOTAL_SAMPLES: usize = 16_000 * 60 * 30;

#[derive(Clone, Copy, PartialEq, Eq)]
enum StreamStatus {
    Active,
    Cancelled,
    Finished,
}

struct StreamState {
    /// `Some` exactly while `status == Active` in production (a panic
    /// during feed/finish also drops it and ends the stream).
    session: Option<StreamingSession<'static>>,
    status: StreamStatus,
    committed: Vec<Word>,
    /// Not-yet-final words from the latest `Event::Partial`.
    partial: Vec<Word>,
    /// Full current hypothesis: committed + partial, normalized.
    current_text: String,
    /// Last text handed out by poll, for change detection.
    returned_text: String,
    total_samples: usize,
}

impl StreamState {
    fn new(session: Option<StreamingSession<'static>>) -> Self {
        Self {
            session,
            status: StreamStatus::Active,
            committed: Vec::new(),
            partial: Vec::new(),
            current_text: String::new(),
            returned_text: String::new(),
            total_samples: 0,
        }
    }

    fn refresh_text(&mut self) {
        let mut words = self.committed.clone();
        words.extend(self.partial.iter().cloned());
        self.current_text = avatype_core::text::normalize_spacing(&words_to_text(&words));
    }

    fn apply_events(&mut self, events: Vec<Event>) {
        for event in events {
            match event {
                Event::Commit(words) => {
                    self.committed.extend(words);
                    // Committed words supersede the previous partial.
                    self.partial.clear();
                }
                Event::Replace(words) => {
                    self.committed = words;
                    self.partial.clear();
                }
                Event::Partial { open, tail } => {
                    self.partial = open;
                    self.partial.extend(tail);
                }
                Event::Eou { .. } => {}
            }
        }
        self.refresh_text();
    }

    /// The current hypothesis if it changed since the last poll.
    fn poll_text(&mut self) -> Option<String> {
        if self.current_text == self.returned_text {
            None
        } else {
            self.returned_text = self.current_text.clone();
            Some(self.current_text.clone())
        }
    }

    fn final_text(&self) -> String {
        // Committed words are the final transcript (desktop semantics);
        // fall back to the partial tail only when nothing committed,
        // so a very short utterance is not lost.
        let words = if self.committed.is_empty() && !self.partial.is_empty() {
            &self.partial
        } else {
            &self.committed
        };
        avatype_core::text::normalize_spacing(&words_to_text(words))
    }
}

/// Opaque streaming-session handle; see module docs for ownership and
/// threading.
pub struct Stream {
    state: Mutex<StreamState>,
    /// Keeps the engine's models alive for the session, which borrows
    /// them. Declared after `state` (and dropped explicitly in `Drop`)
    /// so the session is always destroyed before this reference.
    /// `None` only in unit tests, which build a session-less stream.
    _engine: Option<Arc<Mutex<TinyAsrEngine>>>,
}

impl Drop for Stream {
    fn drop(&mut self) {
        // Destroy the session while `_engine` still keeps the models
        // it borrows alive, regardless of field drop order.
        if let Ok(mut state) = self.state.lock() {
            state.session = None;
        }
    }
}

/// Start a streaming session on `engine` in exactly one language.
/// `lang` must be a language of the loaded pack (else code 5);
/// `"auto"`/empty/null resolves only on a single-language pack (code
/// 10 on a multilingual pack — detect first, then pass the explicit
/// language; see module docs). Null on failure with the last error
/// set (1 null engine / invalid UTF-8 language, 5, 10, 6 session
/// init, 12 internal). The returned handle is owned by the caller and
/// must be freed exactly once with `avatype_stream_free`; it keeps
/// the engine's models alive, so the engine may be freed first.
#[no_mangle]
pub extern "C" fn avatype_stream_create(engine: *mut Engine, lang: *const c_char) -> *mut Stream {
    // Historical defaults: low_cpu on (mobile shells), upstream beam.
    stream_create_inner(
        engine,
        lang,
        DecodeConfig {
            low_cpu: true,
            ..DecodeConfig::default()
        },
    )
}

/// [`avatype_stream_create`] with an explicit two-stage decode
/// config: `final_beam` is the beam width of full-context re-decodes
/// and the final pass (<= 0 = upstream default 4; clamped 1..=16;
/// 1 = greedy), `low_cpu` nonzero cheapens mid-sentence refreshes.
/// Streaming partials are greedy regardless; the beam is a benchmark
/// knob per device class, not a quality guarantee.
#[no_mangle]
pub extern "C" fn avatype_stream_create_configured(
    engine: *mut Engine,
    lang: *const c_char,
    final_beam: i32,
    low_cpu: i32,
) -> *mut Stream {
    let mut decode = DecodeConfig {
        low_cpu: low_cpu != 0,
        ..DecodeConfig::default()
    };
    if final_beam > 0 {
        decode.final_beam = final_beam as usize;
    }
    stream_create_inner(engine, lang, decode)
}

fn stream_create_inner(
    engine: *mut Engine,
    lang: *const c_char,
    decode: DecodeConfig,
) -> *mut Stream {
    clear_error();
    if engine.is_null() {
        set_error(1, "engine handle is null");
        return std::ptr::null_mut();
    }
    let lang = if lang.is_null() {
        None
    } else {
        match cstr_to_string(lang) {
            Some(s) => Some(s),
            None => {
                set_error(1, "language is not valid UTF-8");
                return std::ptr::null_mut();
            }
        }
    };
    let engine = unsafe { &*engine };
    let engine_keep_alive = engine.inner.clone();
    let session = {
        let Some(inner) = lock(&engine.inner) else {
            return std::ptr::null_mut();
        };
        let pack_languages = inner.languages();
        let resolved =
            match avatype_core::languages::resolve_language(&pack_languages, lang.as_deref(), None)
            {
                Ok(l) => l,
                Err(e) => {
                    set_core_error(&e);
                    return std::ptr::null_mut();
                }
            };
        let session = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            inner.session_configured(&resolved, &decode)
        })) {
            Ok(Ok(session)) => session,
            Ok(Err(e)) => {
                set_core_error(&e);
                return std::ptr::null_mut();
            }
            Err(_) => {
                set_error(12, "internal panic while creating stream session");
                return std::ptr::null_mut();
            }
        };
        // SAFETY: the session borrows the models inside
        // `engine_keep_alive`'s `Mutex<TinyAsrEngine>`, whose address
        // is stable (heap allocation behind `Arc`, contents never
        // replaced — no API swaps the engine). The stream stores that
        // `Arc` and destroys the session before releasing it (`Drop`
        // above, plus field order), so the borrow outlives every use.
        // Extending the lifetime to `'static` is sound under those
        // two invariants.
        let session: StreamingSession<'static> = unsafe { std::mem::transmute(session) };
        session
    };
    Box::into_raw(Box::new(Stream {
        state: Mutex::new(StreamState::new(Some(session))),
        _engine: Some(engine_keep_alive),
    }))
}

/// Feed one chunk of 16 kHz mono f32 audio, processed synchronously
/// before returning. Returns 0 on success or the typed error code
/// (also set as the last error): 1 null stream / null audio with
/// nonzero length / chunk over [`MAX_STREAM_CHUNK_SAMPLES`] / stream
/// already finished, 7 non-finite samples or stream over
/// [`MAX_STREAM_TOTAL_SAMPLES`], 9 stream cancelled, 12 internal.
/// A rejected chunk is not processed at all. An empty chunk on an
/// active stream is a successful no-op. May be called from a
/// different thread than poll/finish/cancel; calls are serialized.
#[no_mangle]
pub extern "C" fn avatype_stream_feed(stream: *mut Stream, pcm: *const c_float, len: usize) -> i32 {
    clear_error();
    if stream.is_null() {
        set_error(1, "stream handle is null");
        return 1;
    }
    // Bound before touching the caller's buffer.
    if len > MAX_STREAM_CHUNK_SAMPLES {
        set_error(
            1,
            format!(
                "stream chunk of {len} samples exceeds the {MAX_STREAM_CHUNK_SAMPLES}-sample (30 s) limit"
            ),
        );
        return 1;
    }
    if len > 0 && pcm.is_null() {
        set_error(1, "audio pointer is null");
        return 1;
    }
    let stream = unsafe { &*stream };
    let Some(mut state) = lock(&stream.state) else {
        return 12;
    };
    match state.status {
        StreamStatus::Cancelled => {
            set_error(9, "stream is cancelled");
            return 9;
        }
        StreamStatus::Finished => {
            set_error(1, "stream is already finished");
            return 1;
        }
        StreamStatus::Active => {}
    }
    if len == 0 {
        return 0;
    }
    if state.total_samples + len > MAX_STREAM_TOTAL_SAMPLES {
        set_error(
            7,
            "stream exceeds the 30-minute limit; finish and start a new stream",
        );
        return 7;
    }
    let samples = unsafe { std::slice::from_raw_parts(pcm, len) };
    if let Err(e) = avatype_core::validate_audio(samples) {
        let code = e.code();
        set_core_error(&e);
        return code;
    }
    let Some(session) = state.session.as_mut() else {
        set_error(12, "stream session is not active");
        return 12;
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| session.push(samples))) {
        Ok(events) => {
            state.total_samples += len;
            state.apply_events(events);
            0
        }
        Err(_) => {
            // Session state is unknown after a panic; end the stream.
            state.session = None;
            state.status = StreamStatus::Cancelled;
            set_error(12, "internal panic while feeding stream; stream cancelled");
            12
        }
    }
}

/// Latest partial hypothesis (full text so far: committed words plus
/// the not-yet-final tail) as a new C string the caller frees with
/// `avatype_string_free`, or null when no new partial is ready (last
/// error code 0) — including while a feed is still processing on
/// another thread, since poll never blocks. An empty string means
/// the hypothesis cleared. Null with a nonzero code is a failure
/// (1 null stream / already finished, 9 cancelled, 12 internal).
#[no_mangle]
pub extern "C" fn avatype_stream_poll_partial(stream: *mut Stream) -> *mut c_char {
    clear_error();
    if stream.is_null() {
        set_error(1, "stream handle is null");
        return std::ptr::null_mut();
    }
    let stream = unsafe { &*stream };
    match stream.state.try_lock() {
        Ok(mut state) => match state.status {
            StreamStatus::Cancelled => {
                set_error(9, "stream is cancelled");
                std::ptr::null_mut()
            }
            StreamStatus::Finished => {
                set_error(1, "stream is already finished");
                std::ptr::null_mut()
            }
            StreamStatus::Active => match state.poll_text() {
                Some(text) => string_to_c(text),
                None => std::ptr::null_mut(),
            },
        },
        // A feed/finish is processing: no partial ready yet.
        Err(TryLockError::WouldBlock) => std::ptr::null_mut(),
        Err(TryLockError::Poisoned(_)) => {
            set_error(12, "internal lock poisoned by an earlier panic");
            std::ptr::null_mut()
        }
    }
}

/// Flush the stream and return the final transcript as a new C string
/// the caller frees with `avatype_string_free` (an empty string is a
/// successful recognition of silence). Null on failure with the last
/// error set (1 null stream / already finished, 9 cancelled, 12
/// internal). Finish does **not** free the handle — call
/// `avatype_stream_free` afterwards either way. A second finish fails
/// with code 1; the final text is returned only once.
#[no_mangle]
pub extern "C" fn avatype_stream_finish(stream: *mut Stream) -> *mut c_char {
    clear_error();
    if stream.is_null() {
        set_error(1, "stream handle is null");
        return std::ptr::null_mut();
    }
    let stream = unsafe { &*stream };
    let Some(mut state) = lock(&stream.state) else {
        return std::ptr::null_mut();
    };
    match state.status {
        StreamStatus::Cancelled => {
            set_error(9, "stream is cancelled");
            return std::ptr::null_mut();
        }
        StreamStatus::Finished => {
            set_error(1, "stream is already finished");
            return std::ptr::null_mut();
        }
        StreamStatus::Active => {}
    }
    // Consumed even on failure: the session cannot be finished twice.
    state.status = StreamStatus::Finished;
    let Some(mut session) = state.session.take() else {
        set_error(12, "stream session is not active");
        return std::ptr::null_mut();
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| session.finish())) {
        Ok(events) => {
            state.apply_events(events);
            string_to_c(state.final_text())
        }
        Err(_) => {
            set_error(12, "internal panic while finishing stream");
            std::ptr::null_mut()
        }
    }
}

/// Cancel the stream, discarding its audio and partial text. Returns
/// 0 on success or the typed error code (1 null stream, 12 internal).
/// Idempotent: cancelling an already-cancelled or finished stream is
/// a successful no-op, so cleanup paths may call it unconditionally.
/// Does not free the handle; `avatype_stream_free` is still required.
#[no_mangle]
pub extern "C" fn avatype_stream_cancel(stream: *mut Stream) -> i32 {
    clear_error();
    if stream.is_null() {
        set_error(1, "stream handle is null");
        return 1;
    }
    let stream = unsafe { &*stream };
    let Some(mut state) = lock(&stream.state) else {
        return 12;
    };
    if state.status == StreamStatus::Active {
        state.status = StreamStatus::Cancelled;
        state.session = None;
        state.partial.clear();
        state.refresh_text();
    }
    0
}

/// Free a stream handle. Null is a no-op. Does not touch last error.
/// Must not race any other call on the same stream.
#[no_mangle]
pub extern "C" fn avatype_stream_free(stream: *mut Stream) {
    if !stream.is_null() {
        unsafe { drop(Box::from_raw(stream)) };
    }
}

/// Opaque prefix-diff text synchronizer for one dictation region in
/// one editor (core `text_sync`). Create one per dictation session;
/// free exactly once with `avatype_text_sync_free`. Calls are
/// serialized by an internal mutex.
pub struct TextSync {
    inner: Mutex<TextSynchronizer>,
}

/// Create a text synchronizer with an empty region. Never null.
#[no_mangle]
pub extern "C" fn avatype_text_sync_create() -> *mut TextSync {
    clear_error();
    Box::into_raw(Box::new(TextSync {
        inner: Mutex::new(TextSynchronizer::new()),
    }))
}

/// Feed one hypothesis and get the synchronization decision as a
/// JSON string (caller frees with `avatype_string_free`):
///
/// - `kind`: 0 = partial, 1 = commit, 2 = final, 3 = replace.
/// - `text`: full region hypothesis so far (committed + provisional),
///   e.g. the string from `avatype_stream_poll_partial`/`finish`.
/// - `editor_text`: what the editor region actually contains now, or
///   null if the shell cannot read it back. When given, user edits
///   are detected: appends/prepends are protected, an inside edit
///   freezes the region, a cleared editor restarts it.
///
/// Decision JSON (`action` discriminates):
/// `{"action":"update","revision":N,"update":{"char_start":..,
/// "delete_chars":..,"byte_start":..,"delete_bytes":..,
/// "utf16_start":..,"delete_utf16":..,"insert":".."}}` — apply the
/// single range replacement at the region start + `utf16_start`
/// (Android `Editable.replace`). `{"action":"no_change",...}` —
/// duplicate hypothesis, do nothing. `{"action":"fallback",
/// "reason":"user_edit|editor_lost|committed_diverged","text":..}` —
/// deliver `text` as documented in core `SyncDecision`; recognized
/// text is never silently dropped. `frozen_preview` /
/// `append_new` cover the post-user-edit flow. Null on failure with
/// last error set (1 null handle / invalid kind / invalid UTF-8,
/// 12 internal).
#[no_mangle]
pub extern "C" fn avatype_text_sync_apply(
    sync: *mut TextSync,
    kind: i32,
    text: *const c_char,
    editor_text: *const c_char,
) -> *mut c_char {
    clear_error();
    if sync.is_null() {
        set_error(1, "text sync handle is null");
        return std::ptr::null_mut();
    }
    let kind = match kind {
        0 => HypothesisKind::Partial,
        1 => HypothesisKind::Commit,
        2 => HypothesisKind::Final,
        3 => HypothesisKind::Replace,
        _ => {
            set_error(1, format!("invalid hypothesis kind {kind} (0..=3)"));
            return std::ptr::null_mut();
        }
    };
    let Some(text) = cstr_to_string(text) else {
        set_error(1, "hypothesis text is null or not valid UTF-8");
        return std::ptr::null_mut();
    };
    let editor = if editor_text.is_null() {
        None
    } else {
        match cstr_to_string(editor_text) {
            Some(e) => Some(e),
            None => {
                set_error(1, "editor text is not valid UTF-8");
                return std::ptr::null_mut();
            }
        }
    };
    let sync = unsafe { &*sync };
    let Some(mut inner) = lock(&sync.inner) else {
        return std::ptr::null_mut();
    };
    guard("text_sync_apply", std::ptr::null_mut(), || {
        let decision = inner.apply(kind, &text, editor.as_deref());
        match serde_json::to_string(&decision) {
            Ok(json) => string_to_c(json),
            Err(e) => {
                set_error(12, format!("decision serialization failed: {e}"));
                std::ptr::null_mut()
            }
        }
    })
}

/// Forget the managed region (new editor / new dictation) while
/// keeping revisions monotonic. Returns 0, or 1 on a null handle.
#[no_mangle]
pub extern "C" fn avatype_text_sync_reset(sync: *mut TextSync) -> i32 {
    clear_error();
    if sync.is_null() {
        set_error(1, "text sync handle is null");
        return 1;
    }
    let sync = unsafe { &*sync };
    match lock(&sync.inner) {
        Some(mut inner) => {
            inner.reset();
            0
        }
        None => 12,
    }
}

/// Free a text synchronizer. Null is a no-op; does not touch the
/// last error.
#[no_mangle]
pub extern "C" fn avatype_text_sync_free(sync: *mut TextSync) {
    if !sync.is_null() {
        unsafe { drop(Box::from_raw(sync)) };
    }
}

/// Free a string returned by this library. Null is a no-op.
/// Does not touch last error.
#[no_mangle]
pub extern "C" fn avatype_string_free(s: *mut c_char) {
    if !s.is_null() {
        unsafe { drop(CString::from_raw(s)) };
    }
}

#[cfg(feature = "jni")]
mod jni_bindings {
    use super::*;
    use jni::errors::{Result as JniResult, ThrowRuntimeExAndDefault};
    use jni::objects::{JClass, JFloatArray, JString};
    use jni::sys::{jboolean, jint, jlong, jstring};
    use jni::{Env, EnvUnowned};

    fn jstring_to_string(env: &mut Env, s: &JString) -> String {
        #[allow(deprecated)]
        env.get_string(s).map(|v| v.to_string()).unwrap_or_default()
    }

    fn samples(env: &mut Env, arr: &JFloatArray) -> Vec<f32> {
        #[allow(deprecated)]
        let len = env.get_array_length(arr).unwrap_or(0) as usize;
        let mut buf = vec![0f32; len];
        #[allow(deprecated)]
        let _ = env.get_float_array_region(arr, 0, &mut buf);
        buf
    }

    fn to_jstring(env: &mut Env, text: String) -> jstring {
        env.new_string(text)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }

    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_ensureModel<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        dir: JString<'caller>,
        pack: JString<'caller>,
    ) -> jint {
        env.with_env(|env| -> JniResult<jint> {
            let dir = jstring_to_string(env, &dir);
            let pack = jstring_to_string(env, &pack);
            let c = CString::new(dir).unwrap_or_default();
            let pc = CString::new(pack).unwrap_or_default();
            Ok(avatype_ensure_model_pack(
                c.as_ptr(),
                pc.as_ptr(),
                None,
                std::ptr::null_mut(),
            ))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_createCancelToken<'caller>(
        _env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
    ) -> jlong {
        avatype_cancel_token_create() as jlong
    }

    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_requestCancel<'caller>(
        _env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        token: jlong,
    ) {
        avatype_cancel_token_request(token as *mut CancelToken);
    }

    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_freeCancelToken<'caller>(
        _env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        token: jlong,
    ) {
        avatype_cancel_token_free(token as *mut CancelToken);
    }

    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_ensureModelCancellable<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        dir: JString<'caller>,
        pack: JString<'caller>,
        token: jlong,
    ) -> jint {
        env.with_env(|env| -> JniResult<jint> {
            let dir = jstring_to_string(env, &dir);
            let pack = jstring_to_string(env, &pack);
            let c = CString::new(dir).unwrap_or_default();
            let pc = CString::new(pack).unwrap_or_default();
            Ok(avatype_ensure_model_pack_cancellable(
                c.as_ptr(),
                pc.as_ptr(),
                None,
                std::ptr::null_mut(),
                token as *mut CancelToken,
            ))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_modelInstalled<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        dir: JString<'caller>,
        pack: JString<'caller>,
    ) -> jint {
        env.with_env(|env| -> JniResult<jint> {
            let dir = jstring_to_string(env, &dir);
            let pack = jstring_to_string(env, &pack);
            let c = CString::new(dir).unwrap_or_default();
            let pc = CString::new(pack).unwrap_or_default();
            Ok(avatype_model_installed_pack(c.as_ptr(), pc.as_ptr()))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_createEngine<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        dir: JString<'caller>,
        pack: JString<'caller>,
        threads: jint,
    ) -> jlong {
        env.with_env(|env| -> JniResult<jlong> {
            let dir = jstring_to_string(env, &dir);
            let pack = jstring_to_string(env, &pack);
            let c = CString::new(dir).unwrap_or_default();
            let pc = CString::new(pack).unwrap_or_default();
            Ok(avatype_engine_create_pack(c.as_ptr(), pc.as_ptr(), threads) as jlong)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_freeEngine<'caller>(
        _env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        handle: jlong,
    ) {
        avatype_engine_free(handle as *mut Engine);
    }

    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_transcribe<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        handle: jlong,
        audio: JFloatArray<'caller>,
        lang: JString<'caller>,
    ) -> jstring {
        env.with_env(|env| -> JniResult<jstring> {
            let buf = samples(env, &audio);
            let lang = jstring_to_string(env, &lang);
            let c = CString::new(lang).unwrap_or_default();
            let out =
                avatype_transcribe(handle as *mut Engine, buf.as_ptr(), buf.len(), c.as_ptr());
            let text = if out.is_null() {
                String::new()
            } else {
                let s = unsafe { CStr::from_ptr(out) }
                    .to_string_lossy()
                    .into_owned();
                avatype_string_free(out);
                s
            };
            Ok(to_jstring(env, text))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    /// Kotlin: `external fun lastErrorCode(): Int` in `object Native`.
    /// Thread-local, same contract as `avatype_last_error_code`.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_lastErrorCode<'caller>(
        _env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
    ) -> jint {
        avatype_last_error_code()
    }

    /// Kotlin: `external fun lastErrorMessage(): String` in
    /// `object Native`. Empty string when the last error code is 0.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_lastErrorMessage<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
    ) -> jstring {
        env.with_env(|env| -> JniResult<jstring> {
            let msg = LAST_ERROR.with(|e| e.borrow().1.clone());
            Ok(to_jstring(env, msg))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    /// Take ownership of a C string from the stream API: `None` for
    /// null (no partial ready / finish failure), else the text.
    fn take_stream_string(out: *mut c_char) -> Option<String> {
        if out.is_null() {
            None
        } else {
            let s = unsafe { CStr::from_ptr(out) }
                .to_string_lossy()
                .into_owned();
            avatype_string_free(out);
            Some(s)
        }
    }

    /// Kotlin: `external fun streamCreate(engine: Long, lang: String): Long`.
    /// 0 on failure; see `avatype_stream_create` for language rules
    /// and the last-error contract.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_streamCreate<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        engine: jlong,
        lang: JString<'caller>,
    ) -> jlong {
        env.with_env(|env| -> JniResult<jlong> {
            let lang = jstring_to_string(env, &lang);
            let c = CString::new(lang).unwrap_or_default();
            Ok(avatype_stream_create(engine as *mut Engine, c.as_ptr()) as jlong)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    /// Kotlin: `external fun streamFeed(stream: Long, pcm: FloatArray): Int`.
    /// 0 on success, else the typed error code (see
    /// `avatype_stream_feed`); the last error is set on this thread.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_streamFeed<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        stream: jlong,
        pcm: JFloatArray<'caller>,
    ) -> jint {
        env.with_env(|env| -> JniResult<jint> {
            // Reject an oversized chunk before copying it out of the
            // Java array, matching the C API's bounded-feed contract.
            #[allow(deprecated)]
            let len = env.get_array_length(&pcm).unwrap_or(0) as usize;
            if len > MAX_STREAM_CHUNK_SAMPLES {
                clear_error();
                set_error(
                    1,
                    format!(
                        "stream chunk of {len} samples exceeds the {MAX_STREAM_CHUNK_SAMPLES}-sample (30 s) limit"
                    ),
                );
                return Ok(1);
            }
            let buf = samples(env, &pcm);
            Ok(avatype_stream_feed(
                stream as *mut Stream,
                buf.as_ptr(),
                buf.len(),
            ))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    /// Kotlin: `external fun streamPollPartial(stream: Long): String?`.
    /// Null when no new partial is ready; see
    /// `avatype_stream_poll_partial`.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_streamPollPartial<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        stream: jlong,
    ) -> jstring {
        env.with_env(|env| -> JniResult<jstring> {
            match take_stream_string(avatype_stream_poll_partial(stream as *mut Stream)) {
                Some(text) => Ok(to_jstring(env, text)),
                None => Ok(std::ptr::null_mut()),
            }
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    /// Kotlin: `external fun streamFinish(stream: Long): String?`.
    /// Null on failure; the handle still needs `streamFree`. See
    /// `avatype_stream_finish`.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_streamFinish<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        stream: jlong,
    ) -> jstring {
        env.with_env(|env| -> JniResult<jstring> {
            match take_stream_string(avatype_stream_finish(stream as *mut Stream)) {
                Some(text) => Ok(to_jstring(env, text)),
                None => Ok(std::ptr::null_mut()),
            }
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    /// Kotlin: `external fun streamCancel(stream: Long): Int`.
    /// 0 on success (idempotent), else the typed error code.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_streamCancel<'caller>(
        _env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        stream: jlong,
    ) -> jint {
        avatype_stream_cancel(stream as *mut Stream)
    }

    /// Kotlin: `external fun streamFree(stream: Long)`.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_streamFree<'caller>(
        _env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        stream: jlong,
    ) {
        avatype_stream_free(stream as *mut Stream);
    }

    /// Kotlin: `external fun streamCreateConfigured(engine: Long,
    /// lang: String, finalBeam: Int, lowCpu: Boolean): Long`.
    /// `finalBeam <= 0` = upstream default 4 (clamped 1..=16);
    /// 0 on failure, see `avatype_stream_create_configured`.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_streamCreateConfigured<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        engine: jlong,
        lang: JString<'caller>,
        final_beam: jint,
        low_cpu: jboolean,
    ) -> jlong {
        env.with_env(|env| -> JniResult<jlong> {
            let lang = jstring_to_string(env, &lang);
            let c = CString::new(lang).unwrap_or_default();
            Ok(avatype_stream_create_configured(
                engine as *mut Engine,
                c.as_ptr(),
                final_beam,
                i32::from(low_cpu),
            ) as jlong)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    /// Kotlin: `external fun textSyncCreate(): Long`.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_textSyncCreate<'caller>(
        _env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
    ) -> jlong {
        avatype_text_sync_create() as jlong
    }

    /// Kotlin: `external fun textSyncApply(sync: Long, kind: Int,
    /// text: String, editorText: String?): String?` — JSON decision,
    /// see `avatype_text_sync_apply`. Null on failure (last error set).
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_textSyncApply<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        sync: jlong,
        kind: jint,
        text: JString<'caller>,
        editor_text: JString<'caller>,
    ) -> jstring {
        env.with_env(|env| -> JniResult<jstring> {
            let text = jstring_to_string(env, &text);
            let text_c = CString::new(text).unwrap_or_default();
            // A null editorText means "cannot read the editor back";
            // an empty string is a real (cleared) editor. JNI gives
            // us a null reference for Kotlin null.
            let editor_c;
            let editor_ptr = if editor_text.is_null() {
                std::ptr::null()
            } else {
                editor_c = CString::new(jstring_to_string(env, &editor_text)).unwrap_or_default();
                editor_c.as_ptr()
            };
            match take_stream_string(avatype_text_sync_apply(
                sync as *mut TextSync,
                kind,
                text_c.as_ptr(),
                editor_ptr,
            )) {
                Some(json) => Ok(to_jstring(env, json)),
                None => Ok(std::ptr::null_mut()),
            }
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    /// Kotlin: `external fun textSyncReset(sync: Long): Int`.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_textSyncReset<'caller>(
        _env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        sync: jlong,
    ) -> jint {
        avatype_text_sync_reset(sync as *mut TextSync)
    }

    /// Kotlin: `external fun textSyncFree(sync: Long)`.
    #[no_mangle]
    pub extern "system" fn Java_app_avatype_Native_textSyncFree<'caller>(
        _env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        sync: jlong,
    ) {
        avatype_text_sync_free(sync as *mut TextSync);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn take_c_string(ptr: *mut c_char) -> String {
        assert!(!ptr.is_null());
        let s = unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned();
        avatype_string_free(ptr);
        s
    }

    fn last_message() -> String {
        take_c_string(avatype_last_error_message())
    }

    #[test]
    fn text_sync_json_decision_flow() {
        let sync = avatype_text_sync_create();
        assert!(!sync.is_null());
        let apply = |kind: i32, text: &str, editor: Option<&str>| -> String {
            let text_c = CString::new(text).unwrap();
            let editor_c = editor.map(|e| CString::new(e).unwrap());
            let ptr = avatype_text_sync_apply(
                sync,
                kind,
                text_c.as_ptr(),
                editor_c.as_ref().map_or(std::ptr::null(), |c| c.as_ptr()),
            );
            take_c_string(ptr)
        };
        // Partial -> minimal update JSON with UTF-16 offsets.
        let json = apply(0, "سلام دنیا", Some(""));
        assert!(json.contains(r#""action":"update""#), "{json}");
        assert!(json.contains(r#""insert":"سلام دنیا""#), "{json}");
        // Duplicate partial -> no_change.
        let json = apply(0, "سلام دنیا", Some("سلام دنیا"));
        assert!(json.contains(r#""action":"no_change""#), "{json}");
        // User edited inside -> frozen preview, final appends remainder.
        let json = apply(0, "سلام دنیا خوب", Some("سلام رفیق"));
        assert!(json.contains(r#""action":"frozen_preview""#), "{json}");
        let json = apply(2, "سلام دنیا خوب.", None);
        assert!(json.contains(r#""action":"append_new""#), "{json}");
        // Reset + invalid kind / null handle are typed errors.
        assert_eq!(avatype_text_sync_reset(sync), 0);
        let text_c = CString::new("سلام").unwrap();
        assert!(avatype_text_sync_apply(sync, 9, text_c.as_ptr(), std::ptr::null()).is_null());
        assert_eq!(avatype_last_error_code(), 1);
        assert!(avatype_text_sync_apply(
            std::ptr::null_mut(),
            0,
            text_c.as_ptr(),
            std::ptr::null()
        )
        .is_null());
        assert_eq!(avatype_last_error_code(), 1);
        avatype_text_sync_free(sync);
        avatype_text_sync_free(std::ptr::null_mut()); // no-op
    }

    #[test]
    fn stream_create_configured_validates_engine() {
        let lang = CString::new("fa").unwrap();
        assert!(
            avatype_stream_create_configured(std::ptr::null_mut(), lang.as_ptr(), 1, 1).is_null()
        );
        assert_eq!(avatype_last_error_code(), 1);
    }

    #[test]
    fn unknown_pack_sets_code_11() {
        let dir = CString::new("/tmp/avatype-ffi-test").unwrap();
        let pack = CString::new("no-such-pack").unwrap();
        assert_eq!(
            avatype_ensure_model_pack(dir.as_ptr(), pack.as_ptr(), None, std::ptr::null_mut()),
            -1
        );
        assert_eq!(avatype_last_error_code(), 11);
        assert!(last_message().contains("no-such-pack"));
        // Reading does not clear.
        assert_eq!(avatype_last_error_code(), 11);
        assert_eq!(avatype_model_installed_pack(dir.as_ptr(), pack.as_ptr()), 0);
        assert_eq!(avatype_last_error_code(), 11);
        assert!(avatype_engine_create_pack(dir.as_ptr(), pack.as_ptr(), 1).is_null());
        assert_eq!(avatype_last_error_code(), 11);
    }

    #[test]
    fn invalid_arguments_set_code_1_and_success_clears() {
        assert_eq!(
            avatype_ensure_model_pack(
                std::ptr::null(),
                std::ptr::null(),
                None,
                std::ptr::null_mut()
            ),
            -1
        );
        assert_eq!(avatype_last_error_code(), 1);
        assert!(!last_message().is_empty());

        // Null engine / null audio on transcribe and detect.
        let audio = [0.0f32; 16];
        let out = avatype_transcribe(
            std::ptr::null_mut(),
            audio.as_ptr(),
            audio.len(),
            std::ptr::null(),
        );
        assert_eq!(take_c_string(out), "");
        assert_eq!(avatype_last_error_code(), 1);
        let out = avatype_detect_language(std::ptr::null_mut(), audio.as_ptr(), audio.len());
        assert_eq!(take_c_string(out), "");
        assert_eq!(avatype_last_error_code(), 1);

        // A successful call clears the previous error: pack simply not
        // installed in an empty dir is 0 with code 0.
        let dir = std::env::temp_dir().join(format!("avatype-ffi-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let cdir = CString::new(dir.to_str().unwrap()).unwrap();
        assert_eq!(avatype_model_installed(cdir.as_ptr()), 0);
        assert_eq!(avatype_last_error_code(), 0);
        assert_eq!(last_message(), "");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_model_engine_create_sets_code_2() {
        let dir = std::env::temp_dir().join(format!("avatype-ffi-missing-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let cdir = CString::new(dir.to_str().unwrap()).unwrap();
        assert!(avatype_engine_create(cdir.as_ptr(), 1).is_null());
        assert_eq!(avatype_last_error_code(), 2);
        assert!(!last_message().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn last_error_is_thread_local() {
        let dir = CString::new("/tmp/avatype-ffi-test").unwrap();
        let pack = CString::new("no-such-pack").unwrap();
        avatype_model_installed_pack(dir.as_ptr(), pack.as_ptr());
        assert_eq!(avatype_last_error_code(), 11);
        let other = std::thread::spawn(avatype_last_error_code).join().unwrap();
        assert_eq!(other, 0);
        // Main thread's error is untouched by the other thread.
        assert_eq!(avatype_last_error_code(), 11);
    }

    /// Session-less stream for state-machine tests without a model:
    /// feed/finish of real audio then report code 12, everything else
    /// behaves exactly as production.
    fn test_stream() -> *mut Stream {
        Box::into_raw(Box::new(Stream {
            state: Mutex::new(StreamState::new(None)),
            _engine: None,
        }))
    }

    fn word(text: &str) -> Word {
        Word {
            text: text.to_string(),
            start: 0.0,
            end: 0.0,
            join: false,
        }
    }

    #[test]
    fn stream_null_handles_set_code_1_and_free_is_noop() {
        let lang = CString::new("fa").unwrap();
        assert!(avatype_stream_create(std::ptr::null_mut(), lang.as_ptr()).is_null());
        assert_eq!(avatype_last_error_code(), 1);
        assert!(!last_message().is_empty());

        let audio = [0.0f32; 16];
        assert_eq!(
            avatype_stream_feed(std::ptr::null_mut(), audio.as_ptr(), audio.len()),
            1
        );
        assert_eq!(avatype_last_error_code(), 1);
        assert!(avatype_stream_poll_partial(std::ptr::null_mut()).is_null());
        assert_eq!(avatype_last_error_code(), 1);
        assert!(avatype_stream_finish(std::ptr::null_mut()).is_null());
        assert_eq!(avatype_last_error_code(), 1);
        assert_eq!(avatype_stream_cancel(std::ptr::null_mut()), 1);
        assert_eq!(avatype_last_error_code(), 1);

        // Freeing null is a no-op and does not touch the last error.
        avatype_stream_free(std::ptr::null_mut());
        assert_eq!(avatype_last_error_code(), 1);
    }

    #[test]
    fn stream_feed_bounds_and_invalid_audio() {
        let stream = test_stream();
        let audio = [0.0f32; 16];

        // Oversized chunk: rejected whole with code 1 before the
        // buffer is read (the pointer only backs 16 samples).
        assert_eq!(
            avatype_stream_feed(stream, audio.as_ptr(), MAX_STREAM_CHUNK_SAMPLES + 1),
            1
        );
        assert_eq!(avatype_last_error_code(), 1);
        assert!(last_message().contains("exceeds"));

        // Null audio with nonzero length.
        assert_eq!(avatype_stream_feed(stream, std::ptr::null(), 16), 1);
        assert_eq!(avatype_last_error_code(), 1);

        // Non-finite samples: code 7.
        let bad = [0.0f32, f32::NAN];
        assert_eq!(avatype_stream_feed(stream, bad.as_ptr(), bad.len()), 7);
        assert_eq!(avatype_last_error_code(), 7);
        let bad = [f32::INFINITY];
        assert_eq!(avatype_stream_feed(stream, bad.as_ptr(), bad.len()), 7);

        // Empty chunk is a successful no-op and clears the error.
        assert_eq!(avatype_stream_feed(stream, std::ptr::null(), 0), 0);
        assert_eq!(avatype_last_error_code(), 0);

        // A valid chunk reaches the (absent) session: code 12 in this
        // session-less test stream, proving bounds checks passed.
        assert_eq!(avatype_stream_feed(stream, audio.as_ptr(), audio.len()), 12);
        assert_eq!(avatype_last_error_code(), 12);
        avatype_stream_free(stream);
    }

    #[test]
    fn stream_cancel_is_idempotent_and_terminal() {
        let stream = test_stream();
        let audio = [0.0f32; 16];

        // No partial yet: null with code 0.
        assert!(avatype_stream_poll_partial(stream).is_null());
        assert_eq!(avatype_last_error_code(), 0);

        assert_eq!(avatype_stream_cancel(stream), 0);
        assert_eq!(avatype_last_error_code(), 0);
        // Idempotent for cleanup paths.
        assert_eq!(avatype_stream_cancel(stream), 0);

        assert_eq!(avatype_stream_feed(stream, audio.as_ptr(), audio.len()), 9);
        assert_eq!(avatype_last_error_code(), 9);
        assert!(avatype_stream_poll_partial(stream).is_null());
        assert_eq!(avatype_last_error_code(), 9);
        assert!(avatype_stream_finish(stream).is_null());
        assert_eq!(avatype_last_error_code(), 9);
        // Cancel after the failed finish is still a no-op success.
        assert_eq!(avatype_stream_cancel(stream), 0);
        avatype_stream_free(stream);
    }

    #[test]
    fn stream_finish_consumes_once_and_handle_still_freed() {
        let stream = test_stream();
        // Session-less test stream: finish fails with code 12 but
        // still consumes the stream (finish never frees the handle).
        assert!(avatype_stream_finish(stream).is_null());
        assert_eq!(avatype_last_error_code(), 12);

        assert!(avatype_stream_finish(stream).is_null());
        assert_eq!(avatype_last_error_code(), 1);
        let audio = [0.0f32; 16];
        assert_eq!(avatype_stream_feed(stream, audio.as_ptr(), audio.len()), 1);
        assert!(avatype_stream_poll_partial(stream).is_null());
        assert_eq!(avatype_last_error_code(), 1);
        // Cancel after finish: idempotent no-op.
        assert_eq!(avatype_stream_cancel(stream), 0);
        avatype_stream_free(stream);
    }

    #[test]
    fn stream_partial_assembly_and_poll_change_detection() {
        let mut state = StreamState::new(None);
        assert_eq!(state.poll_text(), None);

        state.apply_events(vec![Event::Partial {
            open: vec![word("hello")],
            tail: vec![word("wor")],
        }]);
        assert_eq!(state.poll_text().as_deref(), Some("hello wor"));
        // Unchanged hypothesis: no new partial.
        assert_eq!(state.poll_text(), None);

        // Commit supersedes the partial; display is committed + tail.
        state.apply_events(vec![
            Event::Commit(vec![word("hello"), word("world")]),
            Event::Partial {
                open: vec![],
                tail: vec![word("again")],
            },
        ]);
        assert_eq!(state.poll_text().as_deref(), Some("hello world again"));

        // Replace swaps all committed words (final formatted pass).
        state.apply_events(vec![Event::Replace(vec![word("Hello"), word("world.")])]);
        assert_eq!(state.poll_text().as_deref(), Some("Hello world."));
        assert_eq!(state.final_text(), "Hello world.");

        // Hypothesis clearing is a change: empty string, not None.
        let mut state = StreamState::new(None);
        state.apply_events(vec![Event::Partial {
            open: vec![word("hi")],
            tail: vec![],
        }]);
        assert_eq!(state.poll_text().as_deref(), Some("hi"));
        state.apply_events(vec![Event::Partial {
            open: vec![],
            tail: vec![],
        }]);
        assert_eq!(state.poll_text().as_deref(), Some(""));
        // Nothing committed and no partial: final is empty.
        assert_eq!(state.final_text(), "");
        // Partial-only final falls back to the tail.
        state.apply_events(vec![Event::Partial {
            open: vec![word("short")],
            tail: vec![],
        }]);
        assert_eq!(state.final_text(), "short");
    }

    #[test]
    fn stream_poll_does_not_block_behind_feed() {
        // Hold the state lock as an in-progress feed would; poll from
        // another thread must return null/code 0, not block.
        let stream = test_stream();
        let addr = stream as usize;
        let guard = unsafe { &*stream }.state.lock().unwrap();
        let polled = std::thread::spawn(move || {
            let ptr = avatype_stream_poll_partial(addr as *mut Stream);
            (ptr.is_null(), avatype_last_error_code())
        })
        .join()
        .unwrap();
        assert_eq!(polled, (true, 0));
        drop(guard);
        avatype_stream_free(stream);
    }

    /// Real-model streaming, gated on `AVATYPE_TEST_MODEL_DIR` (a
    /// directory with an installed pack; `AVATYPE_TEST_PACK` and
    /// `AVATYPE_TEST_LANG` optionally override the default pack and
    /// the stream language). Skipped when the model is absent, like
    /// the other model-dependent checks.
    #[test]
    fn stream_real_model_when_available() {
        let Ok(dir) = std::env::var("AVATYPE_TEST_MODEL_DIR") else {
            return;
        };
        if !std::path::Path::new(&dir).is_dir() {
            return;
        }
        let pack = std::env::var("AVATYPE_TEST_PACK").unwrap_or_default();
        let lang = std::env::var("AVATYPE_TEST_LANG").unwrap_or_else(|_| "en".into());
        let cdir = CString::new(dir).unwrap();
        let cpack = CString::new(pack).unwrap();
        let engine = avatype_engine_create_pack(cdir.as_ptr(), cpack.as_ptr(), 2);
        assert!(
            !engine.is_null(),
            "engine create failed: {}",
            last_message()
        );

        // Unsupported language is rejected against the pack (code 5);
        // "auto" on a multilingual pack is code 10, never a guess.
        let bad = CString::new("xx").unwrap();
        assert!(avatype_stream_create(engine, bad.as_ptr()).is_null());
        assert_eq!(avatype_last_error_code(), 5);

        let clang = CString::new(lang).unwrap();
        let stream = avatype_stream_create(engine, clang.as_ptr());
        assert!(
            !stream.is_null(),
            "stream create failed: {}",
            last_message()
        );
        assert_eq!(avatype_last_error_code(), 0);

        // Feed in microphone-sized chunks, polling between chunks:
        // a 16 kHz mono 16-bit WAV from `AVATYPE_TEST_WAV` when set
        // (then partials and the final text must be non-empty), else
        // 2 s of silence (null partials and an empty final are valid).
        let chunk = vec![0.0f32; 1600];
        let wav = std::env::var("AVATYPE_TEST_WAV").ok().map(|path| {
            let bytes = std::fs::read(&path).expect("read AVATYPE_TEST_WAV");
            let data = bytes
                .windows(4)
                .position(|w| w == b"data")
                .expect("wav data chunk")
                + 8;
            bytes[data..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| i16::from_le_bytes(*b) as f32 / 32768.0)
                .collect::<Vec<f32>>()
        });
        let audio = wav.clone().unwrap_or_else(|| vec![0.0f32; 32_000]);
        let mut saw_partial = false;
        for chunk in audio.chunks(1600) {
            assert_eq!(
                avatype_stream_feed(stream, chunk.as_ptr(), chunk.len()),
                0,
                "feed failed: {}",
                last_message()
            );
            let partial = avatype_stream_poll_partial(stream);
            if !partial.is_null() {
                saw_partial |= !take_c_string(partial).is_empty();
            } else {
                assert_eq!(avatype_last_error_code(), 0);
            }
        }
        if wav.is_some() {
            assert!(saw_partial, "speech produced no partial text");
        }

        // Finish returns the final string, does not free the handle,
        // and cannot be repeated.
        let final_ptr = avatype_stream_finish(stream);
        assert!(!final_ptr.is_null(), "finish failed: {}", last_message());
        let final_text = take_c_string(final_ptr);
        if wav.is_some() {
            assert!(!final_text.is_empty(), "speech produced empty final");
        }
        assert!(avatype_stream_finish(stream).is_null());
        assert_eq!(avatype_last_error_code(), 1);
        avatype_stream_free(stream);

        // A stream keeps the models alive: freeing the engine first
        // must not break feed/finish/free of its stream.
        let stream = avatype_stream_create(engine, clang.as_ptr());
        assert!(!stream.is_null());
        avatype_engine_free(engine);
        assert_eq!(avatype_stream_feed(stream, chunk.as_ptr(), chunk.len()), 0);
        let final_ptr = avatype_stream_finish(stream);
        assert!(!final_ptr.is_null());
        let _ = take_c_string(final_ptr);
        avatype_stream_free(stream);
    }

    #[test]
    fn cancel_token_and_oversized_audio() {
        // Pre-cancelled ensure fails with code 9 without downloading.
        let dir = std::env::temp_dir().join(format!("avatype-ffi-cancel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cdir = CString::new(dir.to_str().unwrap()).unwrap();
        let token = avatype_cancel_token_create();
        assert!(!token.is_null());
        avatype_cancel_token_request(token);
        let rc = avatype_ensure_model_pack_cancellable(
            cdir.as_ptr(),
            std::ptr::null(),
            None,
            std::ptr::null_mut(),
            token,
        );
        assert_eq!(rc, -1);
        assert_eq!(avatype_last_error_code(), 9);
        avatype_cancel_token_free(token);
        avatype_cancel_token_free(std::ptr::null_mut());
        avatype_cancel_token_request(std::ptr::null_mut());
        // Oversized batch length rejected before touching the buffer.
        let tiny = [0.0f32; 4];
        assert!(audio_slice(tiny.as_ptr(), MAX_BATCH_SAMPLES + 1).is_none());
        assert_eq!(avatype_last_error_code(), 1);
        assert!(audio_slice(tiny.as_ptr(), tiny.len()).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
