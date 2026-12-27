//! TinyASR-backed engine. Validated 2026-12-28 (docs/en/tinyasr-validation.md):
//! 16 kHz mono f32 in, punctuated timestamped words out, exactly one
//! language per recognition chosen explicitly or via tinylid.

use std::path::Path;

use crate::manifest::Pack;
use crate::model_manager::ModelManager;
use crate::{AsrEngine, Event, Result, Word};

pub struct TinyAsrEngine {
    models: tinyasr::Models,
    lid: Option<tinyasr::lid::Model>,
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
        let asr = pack
            .file_by_suffix(".tzf")
            .ok_or("pack has no .tzf recognizer")?;
        let vad = pack
            .file_by_suffix("silero_vad.onnx")
            .ok_or("pack has no Silero VAD")?;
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
        let mut models = tinyasr::Models::load_file(asr_tzf, vad_onnx)
            .map_err(|e| crate::Error::Msg(format!("tinyasr load: {e}")))?;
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
                    .map_err(|e| crate::Error::Msg(format!("tinylid load: {e}")))?;
                lid.set_vad(&vad_bytes)
                    .map_err(|e| crate::Error::Msg(format!("tinylid vad: {e}")))?;
                Some(lid)
            }
            _ => None,
        };
        Ok(Self {
            models,
            lid,
            context_phrases: Vec::new(),
        })
    }

    pub fn set_dictionary_phrases(&mut self, phrases: Vec<String>) {
        self.context_phrases = phrases;
    }

    /// Start a streaming session in one language.
    pub fn session(&self, lang: &str, low_cpu: bool) -> Result<StreamingSession<'_>> {
        let opt = tinyasr::Options {
            low_cpu,
            ..Default::default()
        };
        let mut inner =
            tinyasr::Session::new(&self.models, lang, opt).map_err(crate::Error::Msg)?;
        if !self.context_phrases.is_empty() {
            let refs: Vec<&str> = self.context_phrases.iter().map(|s| s.as_str()).collect();
            inner.set_context_phrases(&refs, tinyasr::DEFAULT_CONTEXT_SCORE);
        }
        Ok(StreamingSession { inner })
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
        let langs = self.models.langs();
        self.lid.as_mut()?.detect(audio_16k_mono, &langs)
    }

    fn transcribe(
        &self,
        audio_16k_mono: &[f32],
        lang: &str,
    ) -> std::result::Result<Vec<Word>, String> {
        let mut tr = tinyasr::Transcription::new(&self.models, lang, tinyasr::DEFAULT_BEAM)?;
        if !self.context_phrases.is_empty() {
            let refs: Vec<&str> = self.context_phrases.iter().map(|s| s.as_str()).collect();
            tr.set_context_phrases(&refs, tinyasr::DEFAULT_CONTEXT_SCORE);
        }
        tr.push(audio_16k_mono);
        tr.finish();
        let mut words = Vec::new();
        for piece in tr.by_ref() {
            words.extend(map_words(piece));
        }
        Ok(words)
    }
}
