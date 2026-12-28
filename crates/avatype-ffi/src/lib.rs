//! C ABI over avatype-core for the Android (JNI) and iOS (Swift) shells.
//!
//! # Batch-mode transcription (mobile)
//!
//! Mobile transcription is **batch mode**: the shell records a finished
//! utterance (AudioRecord / AVAudioEngine), then calls
//! `avatype_transcribe` once with the complete 16 kHz mono f32 buffer.
//! There is no live-streaming FFI API and no partial-result callback;
//! shells must not claim live dictation on mobile. (The desktop shell
//! has its own streaming session in the core; it is not exposed here.)
//!
//! # Ownership
//!
//! - Input strings are borrowed NUL-terminated UTF-8; the caller keeps
//!   ownership and they are only read during the call.
//! - Returned `*mut c_char` strings are heap-allocated by Rust and
//!   owned by the caller, who must free each exactly once with
//!   `avatype_string_free`. This includes `avatype_last_error_message`.
//! - `avatype_engine_create*` returns an opaque handle owned by the
//!   caller; free it exactly once with `avatype_engine_free`. An engine
//!   handle must not be used concurrently from multiple threads
//!   (`avatype_transcribe`/`avatype_detect_language` take it mutably).
//! - The audio buffer is borrowed for the duration of the call only.
//! - The progress callback is invoked synchronously on the calling
//!   thread during `avatype_ensure_model_pack`; `ctx` is passed through
//!   untouched and must stay valid until that call returns.
//!
//! # Error contract
//!
//! Every entry point clears the thread-local last error on entry and
//! sets it on failure. After a call returns its failure sentinel
//! (`-1`, `0`, null, or an empty string), read the details on the
//! **same thread** with `avatype_last_error_code` /
//! `avatype_last_error_message` before making another AvaType call
//! (any call clears it). Reading the error does not clear it.
//! `avatype_string_free` and `avatype_engine_free` are cleanup and do
//! not touch the last error, so they are safe to call before reading it.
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

use avatype_core::engine::TinyAsrEngine;
use avatype_core::model_manager::{ModelManager, ProgressAggregator};
use avatype_core::{words_to_text, AsrEngine, Error};

pub struct Engine {
    inner: TinyAsrEngine,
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
    clear_error();
    let Some((mm, pack)) = manager_and_pack(dir, pack_id) else {
        return -1;
    };
    let mut aggregator = ProgressAggregator::new(&pack, false);
    let cancel = AtomicBool::new(false);
    let result = mm.ensure_pack(&pack, &cancel, &mut |p| {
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
    match manager_and_pack(dir, pack_id) {
        Some((mm, pack)) => mm.is_installed(&pack) as i32,
        None => 0,
    }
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
    let Some((mm, pack)) = manager_and_pack(dir, pack_id) else {
        return std::ptr::null_mut();
    };
    match TinyAsrEngine::load(&mm, &pack, threads.max(1) as usize) {
        Ok(inner) => Box::into_raw(Box::new(Engine { inner })),
        Err(e) => {
            set_core_error(&e);
            std::ptr::null_mut()
        }
    }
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
fn audio_slice<'a>(audio: *const c_float, len: usize) -> Option<&'a [f32]> {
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
    if engine.is_null() {
        set_error(1, "engine handle is null");
        return string_to_c(String::new());
    }
    let Some(samples) = audio_slice(audio, len) else {
        return string_to_c(String::new());
    };
    let engine = unsafe { &mut *engine };
    let pack_languages = engine.inner.languages();
    let detected = if pack_languages.len() > 1 {
        engine.inner.detect_language(samples).map(|(l, _)| l)
    } else {
        None
    };
    match avatype_core::languages::resolve_language(&pack_languages, None, detected.as_deref()) {
        Ok(lang) => string_to_c(lang),
        Err(e) => {
            set_core_error(&e);
            string_to_c(String::new())
        }
    }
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
    if engine.is_null() {
        set_error(1, "engine handle is null");
        return string_to_c(String::new());
    }
    let Some(samples) = audio_slice(audio, len) else {
        return string_to_c(String::new());
    };
    let engine = unsafe { &mut *engine };
    let explicit = cstr_to_string(lang);
    match avatype_core::transcribe_resolved(&mut engine.inner, samples, explicit.as_deref()) {
        Ok(words) => string_to_c(avatype_core::text::normalize_spacing(&words_to_text(
            &words,
        ))),
        Err(e) => {
            set_core_error(&e);
            string_to_c(String::new())
        }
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
    use jni::sys::{jint, jlong, jstring};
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
}
