//! TinyASR-backed engine. Validated 2026-12-28 (docs/en/tinyasr-validation.md):
//! 16 kHz mono f32 in, punctuated timestamped words out, exactly one
//! language per recognition chosen explicitly or via tinylid.

use std::path::Path;

use crate::manifest::Pack;
use crate::model_manager::ModelManager;
use crate::session_config::DecodeConfig;
use crate::{AsrEngine, Error, Event, Result, Word};

pub struct TinyAsrEngine {
    models: tinyasr::Models,
    /// tinylid keeps per-call state, so detection serialises on
    /// this mutex; recognition/VAD do not touch it and stay fully
    /// concurrent on a shared engine.
    lid: std::sync::Mutex<Option<tinyasr::lid::Model>>,
    context_phrases: Vec<String>,
}

fn map_words(words: Vec<tinyasr::Word>) -> Vec<Word> {
    words
        .into_iter()
        .map(|w| Word {
            text: w.text,
            start: w.start,
            end: w.end,
            join: w.join,
        })
        .collect()
}

impl TinyAsrEngine {
    /// Load an installed pack from the model manager's directory.
    pub fn load(mm: &ModelManager, pack: &Pack, threads: usize) -> Result<Self> {
        let asr = pack.file_by_suffix(".tzf").ok_or_else(|| {
            Error::ModelMissing(format!("pack {} has no .tzf recognizer", pack.id))
        })?;
        let vad = pack
            .file_by_suffix("silero_vad.onnx")
            .ok_or_else(|| Error::ModelMissing(format!("pack {} has no Silero VAD", pack.id)))?;
        // Missing required files are a model-missing error the shell can
        // act on (offer download), distinct from a corrupt install.
        for file in pack.files.iter().filter(|f| !f.optional) {
            if !mm.installed_path(file).is_file() {
                return Err(Error::ModelMissing(format!(
                    "model file {} is not installed; download pack {} first",
                    file.install_as, pack.id
                )));
            }
        }
        Self::load_files(
            &mm.installed_path(asr),
            &mm.installed_path(vad),
            pack.file_by_suffix("tinylid.bin")
                .map(|f| mm.installed_path(f))
                .as_deref(),
            pack.file_by_suffix(".tpar")
                .map(|f| mm.installed_path(f))
                .as_deref(),
            threads,
        )
    }

    pub fn load_files(
        asr_tzf: &Path,
        vad_onnx: &Path,
        lid_bin: Option<&Path>,
        para_tpar: Option<&Path>,
        threads: usize,
    ) -> Result<Self> {
        for path in [asr_tzf, vad_onnx] {
            if !path.is_file() {
                return Err(Error::ModelMissing(format!(
                    "model file {} is not installed",
                    path.display()
                )));
            }
        }
        let mut models = tinyasr::Models::load_file(asr_tzf, vad_onnx)
            .map_err(|e| Error::EngineInit(format!("tinyasr load: {e}")))?;
        models.set_threads(threads.max(1));
        if let Some(para) = para_tpar {
            if para.is_file() {
                let _ = models.set_para_file(Some(para));
            }
        }
        let lid = match lid_bin {
            Some(p) if p.is_file() => {
                let bytes = std::fs::read(p)?;
                let vad_bytes = std::fs::read(vad_onnx)?;
                let mut lid = tinyasr::lid::Model::from_bytes(&bytes)
                    .map_err(|e| Error::EngineInit(format!("tinylid load: {e}")))?;
                lid.set_vad(&vad_bytes)
                    .map_err(|e| Error::EngineInit(format!("tinylid vad: {e}")))?;
                Some(lid)
            }
            _ => None,
        };
        Ok(Self {
            models,
            lid: std::sync::Mutex::new(lid),
            context_phrases: Vec::new(),
        })
    }

    pub fn set_dictionary_phrases(&mut self, phrases: Vec<String>) {
        self.context_phrases = phrases;
    }

    /// Change how many threads the model's bigger steps may use.
    /// Results are identical for any count (tinyasr parallel-for
    /// contract); this only trades CPU for latency.
    pub fn set_threads(&mut self, threads: usize) {
        self.models.set_threads(threads.max(1));
    }

    /// The pack's Silero VAD hysteresis thresholds `(on, off)`.
    pub fn vad_thresholds(&self) -> (f32, f32) {
        self.models.vad_thresholds()
    }

    /// A VAD cursor over one audio stream, sharing this engine's
    /// already-loaded Silero weights (no second copy). Several
    /// cursors — and several concurrent transcriptions — may share
    /// one engine: `tinyasr::Models` is read-only after load and its
    /// internal thread pool explicitly tolerates several sessions on
    /// one instance (contending parallel steps run on the calling
    /// thread instead of queueing).
    pub fn speech_vad(&self) -> SpeechVad<'_> {
        SpeechVad {
            engine: self,
            state: tinyasr::VadState::new(),
            pending: Vec::new(),
        }
    }

    /// Detect the spoken language among the pack's languages.
    /// Takes `&self` (tinylid state is mutex-guarded) so a shared
    /// engine can detect while other workers transcribe.
    pub fn detect_language(&self, audio_16k_mono: &[f32]) -> Option<(String, f32)> {
        let langs = self.models.langs();
        let mut lid = self.lid.lock().unwrap_or_else(|e| e.into_inner());
        lid.as_mut()?.detect(audio_16k_mono, &langs)
    }

    /// Transcribe independent segments concurrently on this shared
    /// engine (weights loaded once; each worker runs its own
    /// tinyasr transcription session), returning one word list per
    /// segment **in segment order**. This is the long-dictation
    /// final pass: live partials stay on the single streaming
    /// session, but re-transcribing recorded chunks at the end is
    /// embarrassingly parallel and latency-bound.
    ///
    /// `workers` is clamped to `1..=segments.len().max(1)` (see
    /// [`crate::perf::long_final_workers`] for the budget table).
    /// An empty segment yields an empty word list without touching
    /// the engine. The language is validated once up front:
    /// explicit languages must belong to the pack, and
    /// `"auto"`/empty resolves only on a single-language pack —
    /// there is no per-segment detection, so a multilingual pack
    /// needs the caller to detect/pass one language for the whole
    /// dictation. Results are identical to calling
    /// [`AsrEngine::transcribe`] per segment in order.
    pub fn transcribe_segments_parallel(
        &self,
        segments: &[&[f32]],
        lang: &str,
        workers: usize,
    ) -> std::result::Result<Vec<Vec<Word>>, String> {
        if segments.is_empty() {
            return Ok(Vec::new());
        }
        let langs = self.languages();
        let lang = crate::languages::resolve_language(&langs, Some(lang), None)
            .map_err(|e| e.to_string())?;
        crate::perf::parallel_map_ordered(segments.len(), workers, |i| {
            let segment = segments[i];
            if segment.is_empty() {
                return Ok(Vec::new());
            }
            self.transcribe(segment, &lang)
        })
    }

    /// Start a streaming session in one language (default decode
    /// config apart from `low_cpu`; see [`Self::session_configured`]).
    pub fn session(&self, lang: &str, low_cpu: bool) -> Result<StreamingSession<'_>> {
        self.session_configured(
            lang,
            &DecodeConfig {
                low_cpu,
                ..DecodeConfig::default()
            },
        )
    }

    /// Start a streaming session with an explicit two-stage decode
    /// config: streaming partials are greedy inside tinyasr, the
    /// config's beam drives full-context re-decodes and the final
    /// pass. Beam is clamped to 1..=16 by sanitization.
    pub fn session_configured(
        &self,
        lang: &str,
        decode: &DecodeConfig,
    ) -> Result<StreamingSession<'_>> {
        let decode = decode.clone().sanitized();
        let langs = self.languages();
        crate::languages::resolve_language(&langs, Some(lang), None)?;
        let opt = tinyasr::Options {
            low_cpu: decode.low_cpu,
            beam: decode.effective_final_beam(),
            decode_rtf: decode.decode_rtf,
            ..Default::default()
        };
        let mut inner =
            tinyasr::Session::new(&self.models, lang, opt).map_err(Error::EngineInit)?;
        if !self.context_phrases.is_empty() {
            let refs: Vec<&str> = self.context_phrases.iter().map(|s| s.as_str()).collect();
            inner.set_context_phrases(&refs, tinyasr::DEFAULT_CONTEXT_SCORE);
        }
        Ok(StreamingSession { inner })
    }
}

/// Stateful Silero VAD over one 16 kHz mono stream: feed samples in
/// any chunking, get one speech probability per 512 samples (32 ms).
/// Leftover samples (< 512) are buffered for the next push; call
/// [`SpeechVad::finish`] at end-of-stream to score the zero-padded
/// tail. Memory is bounded by the caller's chunk plus 511 samples.
pub struct SpeechVad<'e> {
    engine: &'e TinyAsrEngine,
    state: tinyasr::VadState,
    pending: Vec<f32>,
}

/// Samples per VAD probability (512 = 32 ms at 16 kHz).
pub const VAD_CHUNK_SAMPLES: usize = 512;

impl SpeechVad<'_> {
    pub fn push(&mut self, audio_16k_mono: &[f32]) -> Vec<f32> {
        self.pending.extend_from_slice(audio_16k_mono);
        let whole = self.pending.len() / VAD_CHUNK_SAMPLES * VAD_CHUNK_SAMPLES;
        let mut probs = Vec::with_capacity(whole / VAD_CHUNK_SAMPLES);
        for chunk in self.pending[..whole].as_chunks::<VAD_CHUNK_SAMPLES>().0 {
            probs.push(self.engine.models.vad_probability(&mut self.state, chunk));
        }
        self.pending.drain(..whole);
        probs
    }

    /// Score the buffered tail (zero-padded to 512), if any.
    pub fn finish(&mut self) -> Vec<f32> {
        if self.pending.is_empty() {
            return Vec::new();
        }
        let mut tail = std::mem::take(&mut self.pending);
        tail.resize(VAD_CHUNK_SAMPLES, 0.0);
        vec![self.engine.models.vad_probability(&mut self.state, &tail)]
    }
}

pub struct StreamingSession<'m> {
    inner: tinyasr::Session<'m>,
}

impl StreamingSession<'_> {
    pub fn push(&mut self, audio_16k_mono: &[f32]) -> Vec<Event> {
        map_events(self.inner.push(audio_16k_mono))
    }
    pub fn finish(&mut self) -> Vec<Event> {
        map_events(self.inner.finish())
    }
}

fn map_events(events: Vec<tinyasr::Event>) -> Vec<Event> {
    events
        .into_iter()
        .map(|e| match e {
            tinyasr::Event::Commit(w) => Event::Commit(map_words(w)),
            tinyasr::Event::Replace(w) => Event::Replace(map_words(w)),
            tinyasr::Event::Partial { open, tail } => Event::Partial {
                open: map_words(open),
                tail: map_words(tail),
            },
            tinyasr::Event::Eou { at, p } => Event::Eou { at, p },
        })
        .collect()
}

impl AsrEngine for TinyAsrEngine {
    fn languages(&self) -> Vec<String> {
        self.models
            .langs()
            .into_iter()
            .map(|s| s.to_string())
            .collect()
    }

    fn detect_language(&mut self, audio_16k_mono: &[f32]) -> Option<(String, f32)> {
        TinyAsrEngine::detect_language(self, audio_16k_mono)
    }

    fn transcribe(
        &self,
        audio_16k_mono: &[f32],
        lang: &str,
    ) -> std::result::Result<Vec<Word>, String> {
        self.transcribe_configured(audio_16k_mono, lang, &DecodeConfig::default())
    }
}

impl TinyAsrEngine {
    /// Batch/final-pass transcription with an explicit decode config
    /// (beam from `decode.effective_final_beam()`, clamped 1..=16)
    /// instead of the hardcoded upstream default.
    pub fn transcribe_configured(
        &self,
        audio_16k_mono: &[f32],
        lang: &str,
        decode: &DecodeConfig,
    ) -> std::result::Result<Vec<Word>, String> {
        self.transcribe_with(audio_16k_mono, lang, decode, None, false)
    }

    /// Batch transcription with explicit inner-VAD policy.
    /// `vad_thresholds`: override TinyASR's hysteresis `(on, off)`;
    /// a caller that segmented with a lower outer threshold must pass
    /// matching values or quiet speech is re-filtered inside the
    /// engine. `keep_pauses`: decode all audio instead of
    /// pause-compressing long unvoiced runs (offline media).
    pub fn transcribe_with(
        &self,
        audio_16k_mono: &[f32],
        lang: &str,
        decode: &DecodeConfig,
        vad_thresholds: Option<(f32, f32)>,
        keep_pauses: bool,
    ) -> std::result::Result<Vec<Word>, String> {
        let decode = decode.clone().sanitized();
        crate::validate_audio(audio_16k_mono).map_err(|e| e.to_string())?;
        let langs = self.languages();
        crate::languages::resolve_language(&langs, Some(lang), None).map_err(|e| e.to_string())?;
        let mut tr =
            tinyasr::Transcription::new(&self.models, lang, decode.effective_final_beam())?;
        if let Some((on, off)) = vad_thresholds {
            tr.set_vad_thresholds(on, off);
        }
        tr.set_keep_pauses(keep_pauses);
        if !self.context_phrases.is_empty() {
            let refs: Vec<&str> = self.context_phrases.iter().map(|s| s.as_str()).collect();
            tr.set_context_phrases(&refs, tinyasr::DEFAULT_CONTEXT_SCORE);
        }
        // Feed in slices and drain decoded pieces as they complete:
        // Transcription keeps a sliding window (~2-3 MiB) only when
        // the caller pulls pieces while feeding; pushing a whole
        // recording at once would copy it entire into the window.
        // Piece boundaries and words are the same either way (the
        // iterator is designed for chunked feeding).
        let mut words = Vec::new();
        for slice in audio_16k_mono.chunks(16_000 * 4) {
            tr.push(slice);
            for piece in tr.by_ref() {
                words.extend(map_words(piece));
            }
        }
        tr.finish();
        for piece in tr.by_ref() {
            words.extend(map_words(piece));
        }
        Ok(words)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The media pipeline shares one loaded engine across parallel
    /// transcription workers (separate tinyasr Transcription
    /// sessions, shared weights). That is only sound while the
    /// engine is Sync; pin it at compile time so a future field
    /// with interior mutability breaks the build here, not at
    /// runtime. Language detection is mutex-guarded internally, so
    /// it can run on the shared engine too.
    #[test]
    fn engine_is_sync_for_parallel_workers() {
        fn assert_sync<T: Sync>() {}
        assert_sync::<TinyAsrEngine>();
        assert_sync::<tinyasr::Models>();
    }

    #[test]
    fn load_missing_model_is_model_missing() {
        let dir = std::env::temp_dir().join(format!("avatype-engine-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let manifest = crate::manifest::Manifest::embedded().unwrap();
        let pack = manifest.default_pack().unwrap().clone();
        let mm = ModelManager::new(dir.clone(), manifest);
        let err = match TinyAsrEngine::load(&mm, &pack, 1) {
            Ok(_) => panic!("must fail"),
            Err(e) => e,
        };
        assert_eq!(err.code(), 2, "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_corrupt_model_is_engine_init_failure() {
        let dir =
            std::env::temp_dir().join(format!("avatype-engine-corrupt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let asr = dir.join("en-fa.tzf");
        let vad = dir.join("silero_vad.onnx");
        std::fs::write(&asr, b"not a model at all").unwrap();
        std::fs::write(&vad, b"also not a model").unwrap();
        let err = match TinyAsrEngine::load_files(&asr, &vad, None, None, 1) {
            Ok(_) => panic!("must fail"),
            Err(e) => e,
        };
        assert_eq!(err.code(), 6, "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
