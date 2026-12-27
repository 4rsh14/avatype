//! C ABI over avatype-core for the Android (JNI) and iOS (Swift) shells.
//! All strings are UTF-8; returned strings must be freed with
//! `avatype_string_free`. Audio is 16 kHz mono f32.

// The C ABI contract (documented per function) requires callers to pass
// valid pointers; nulls are checked before every dereference.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::{c_char, c_float, c_void, CStr, CString};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use avatype_core::engine::TinyAsrEngine;
use avatype_core::model_manager::{ModelManager, Progress};
use avatype_core::{words_to_text, AsrEngine};

pub struct Engine {
    inner: TinyAsrEngine,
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

fn manager_and_pack(
    dir: &str,
    pack_id: Option<&str>,
) -> Option<(ModelManager, avatype_core::manifest::Pack)> {
    let manifest = avatype_core::manifest::Manifest::embedded().ok()?;
    let mm = ModelManager::new(PathBuf::from(dir), manifest);
    let pack = match pack_id {
        Some(id) if !id.is_empty() => mm.manifest.pack(id).cloned()?,
        _ => mm.manifest.default_pack().cloned()?,
    };
    Some((mm, pack))
}

/// Download (if needed) and install a model pack into `dir`.
/// `pack_id` null/empty = default pack (en-fa); any of the 38 manifest
/// pack ids works. `progress(done_bytes, total_bytes, ctx)` may be null.
/// Returns 0 on success, -1 on failure.
#[no_mangle]
pub extern "C" fn avatype_ensure_model_pack(
    dir: *const c_char,
    pack_id: *const c_char,
    progress: Option<extern "C" fn(u64, u64, *mut c_void)>,
    ctx: *mut c_void,
) -> i32 {
    let Some(dir) = cstr_to_string(dir) else {
        return -1;
    };
    let pack_id = cstr_to_string(pack_id);
    let Some((mm, pack)) = manager_and_pack(&dir, pack_id.as_deref()) else {
        return -1;
    };
    let total = pack.total_bytes();
    let mut base = 0u64;
    let cancel = AtomicBool::new(false);
    let result = mm.ensure_pack(&pack, &cancel, &mut |p| match p {
        Progress::Downloading { done, .. } => {
            if let Some(cb) = progress {
                cb(base + done, total, ctx);
            }
        }
        Progress::Done { file } | Progress::AlreadyInstalled { file } => {
            if let Some(f) = pack.files.iter().find(|f| f.install_as == file) {
                base += f.bytes;
            }
            if let Some(cb) = progress {
                cb(base, total, ctx);
            }
        }
        _ => {}
    });
    if result.is_ok() {
        0
    } else {
        -1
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

/// 1 if the pack is fully installed in `dir`, else 0.
/// `pack_id` null/empty = default pack.
#[no_mangle]
pub extern "C" fn avatype_model_installed_pack(dir: *const c_char, pack_id: *const c_char) -> i32 {
    let Some(dir) = cstr_to_string(dir) else {
        return 0;
    };
    let pack_id = cstr_to_string(pack_id);
    match manager_and_pack(&dir, pack_id.as_deref()) {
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
/// `pack_id` null/empty = default pack. Null on failure.
#[no_mangle]
pub extern "C" fn avatype_engine_create_pack(
    dir: *const c_char,
    pack_id: *const c_char,
    threads: i32,
) -> *mut Engine {
    let Some(dir) = cstr_to_string(dir) else {
        return std::ptr::null_mut();
    };
    let pack_id = cstr_to_string(pack_id);
    let Some((mm, pack)) = manager_and_pack(&dir, pack_id.as_deref()) else {
        return std::ptr::null_mut();
    };
    match TinyAsrEngine::load(&mm, &pack, threads.max(1) as usize) {
        Ok(inner) => Box::into_raw(Box::new(Engine { inner })),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Default-pack convenience wrapper.
#[no_mangle]
pub extern "C" fn avatype_engine_create(dir: *const c_char, threads: i32) -> *mut Engine {
    avatype_engine_create_pack(dir, std::ptr::null(), threads)
}

#[no_mangle]
pub extern "C" fn avatype_engine_free(engine: *mut Engine) {
    if !engine.is_null() {
        unsafe { drop(Box::from_raw(engine)) };
    }
}

/// Detect language among the loaded pack languages; writes the code
/// (or empty) into a new C string.
#[no_mangle]
pub extern "C" fn avatype_detect_language(
    engine: *mut Engine,
    audio: *const c_float,
    len: usize,
) -> *mut c_char {
    if engine.is_null() || audio.is_null() {
        return string_to_c(String::new());
    }
    let engine = unsafe { &mut *engine };
    let samples = unsafe { std::slice::from_raw_parts(audio, len) };
    let lang = engine
        .inner
        .detect_language(samples)
        .map(|(l, _)| l)
        .unwrap_or_default();
    string_to_c(lang)
}

/// Transcribe a finished recording. `lang` is a language code of the
/// loaded pack (any of the 73 TinyASR languages) or "auto".
#[no_mangle]
pub extern "C" fn avatype_transcribe(
    engine: *mut Engine,
    audio: *const c_float,
    len: usize,
    lang: *const c_char,
) -> *mut c_char {
    if engine.is_null() || audio.is_null() {
        return string_to_c(String::new());
    }
    let engine = unsafe { &mut *engine };
    let samples = unsafe { std::slice::from_raw_parts(audio, len) };
    let mut lang = cstr_to_string(lang).unwrap_or_else(|| "auto".into());
    if lang == "auto" || lang.is_empty() {
        lang = engine
            .inner
            .detect_language(samples)
            .map(|(l, _)| l)
            .unwrap_or_else(|| "fa".into());
    }
    match engine.inner.transcribe(samples, &lang) {
        Ok(words) => string_to_c(avatype_core::text::normalize_spacing(&words_to_text(
            &words,
        ))),
        Err(_) => string_to_c(String::new()),
    }
}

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
            let c = CString::new(dir).unwrap();
            let pc = CString::new(pack).unwrap();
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
            let c = CString::new(dir).unwrap();
            let pc = CString::new(pack).unwrap();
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
            let c = CString::new(dir).unwrap();
            let pc = CString::new(pack).unwrap();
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
            let c = CString::new(lang).unwrap();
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
            Ok(env
                .new_string(text)
                .map(|s| s.into_raw())
                .unwrap_or(std::ptr::null_mut()))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }
}
