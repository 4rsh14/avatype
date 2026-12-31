//! Voice-session configuration and VAD session logic (0.5.5).
//!
//! Before this module the numbers that shape a dictation session were
//! scattered or hardcoded: beam width was tinyasr's `DEFAULT_BEAM`
//! (4) with no way to change it, `low_cpu` was a bare bool at the FFI
//! boundary, and silence handling lived in each shell. Here they are
//! one serializable config ([`SessionConfig`], stored in
//! [`crate::storage::Settings`]) plus a pure [`VadTracker`] state
//! machine shells feed with Silero probabilities from
//! `engine::SpeechVad` (or any probability source) to get speech
//! start/end, short-pause, end-of-speech, long-speech segmentation
//! and no-speech timeout events with identical semantics everywhere.
//!
//! Defaults are documented starting points, not benchmark claims:
//! thresholds mirror the pack defaults tinyasr reports (0.5/0.35),
//! beam 4 is the upstream default, and the timings are conventional
//! dictation values. What is right for a given phone is a benchmark
//! question (time-to-first-partial, final latency, CPU/RAM, quality
//! on a fixed set) — the presets exist so that benchmarking compares
//! named configurations instead of magic numbers.

use serde::{Deserialize, Serialize};

use crate::paragraph::ParagraphMode;

/// Voice-activity / session timing configuration. All durations in
/// milliseconds of audio.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VadConfig {
    /// Probability at/above which speech may start (hysteresis high).
    /// Default 0.5 = the pack default tinyasr reports; a shell that
    /// loaded a pack should prefer `TinyAsrEngine::vad_thresholds`.
    pub speech_on_threshold: f32,
    /// Probability at/below which speech may end (hysteresis low).
    pub speech_off_threshold: f32,
    /// Speech must persist this long before `SpeechStart` fires, so
    /// clicks/coughs do not open a session. Audio before confirmation
    /// is covered by `pre_roll_ms` in the shell's ring buffer.
    pub min_speech_ms: u32,
    /// Silence this long inside speech = short pause (sentence /
    /// paragraph hint, partial flush point), not end of dictation.
    pub short_pause_ms: u32,
    /// Silence this long after speech = end of speech: shells stop
    /// recording and run the final pass. This is the user-visible
    /// "silence timeout"; 0 disables auto-stop (manual stop only).
    pub end_of_speech_silence_ms: u32,
    /// No speech at all for this long after session start = timeout
    /// (shell closes the mic and tells the user). 0 disables.
    pub no_speech_timeout_ms: u32,
    /// Continuous speech this long = segment boundary: shells commit
    /// the current segment and start a fresh decoder segment so
    /// memory/latency stay bounded on long dictation. 0 disables.
    pub long_speech_segment_ms: u32,
    /// Audio kept before confirmed speech start (shell ring buffer).
    pub pre_roll_ms: u32,
}

impl Default for VadConfig {
    fn default() -> Self {
        Self {
            speech_on_threshold: 0.5,
            speech_off_threshold: 0.35,
            min_speech_ms: 120,
            short_pause_ms: 700,
            end_of_speech_silence_ms: 1_500,
            no_speech_timeout_ms: 8_000,
            long_speech_segment_ms: 25_000,
            pre_roll_ms: 300,
        }
    }
}

impl VadConfig {
    /// Clamp to ranges that cannot wedge a session (e.g. off >= on
    /// would never end speech; a 0 ms short pause would fire
    /// constantly). Applied by [`VadTracker::new`] and settings load.
    pub fn sanitized(mut self) -> Self {
        self.speech_on_threshold = self.speech_on_threshold.clamp(0.05, 0.95);
        self.speech_off_threshold = self
            .speech_off_threshold
            .clamp(0.01, self.speech_on_threshold - 0.01);
        self.min_speech_ms = self.min_speech_ms.min(2_000);
        self.short_pause_ms = self.short_pause_ms.clamp(150, 5_000);
        if self.end_of_speech_silence_ms != 0 {
            self.end_of_speech_silence_ms = self
                .end_of_speech_silence_ms
                .clamp(self.short_pause_ms, 30_000);
        }
        if self.no_speech_timeout_ms != 0 {
            self.no_speech_timeout_ms = self.no_speech_timeout_ms.clamp(1_000, 120_000);
        }
        if self.long_speech_segment_ms != 0 {
            self.long_speech_segment_ms = self.long_speech_segment_ms.clamp(5_000, 300_000);
        }
        self.pre_roll_ms = self.pre_roll_ms.min(2_000);
        self
    }
}

/// Events from [`VadTracker::feed`]. `at_ms` is audio time since the
/// tracker was created/reset, so shells can align events with their
/// sample buffers without a wall clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VadEvent {
    /// Confirmed speech started (after `min_speech_ms`).
    SpeechStart { at_ms: u64 },
    /// Silence reached `short_pause_ms` inside speech. Fires once
    /// per pause; speech may still resume.
    ShortPause { at_ms: u64, pause_ms: u32 },
    /// Silence reached `end_of_speech_silence_ms`: stop + finalize.
    EndOfSpeech { at_ms: u64 },
    /// Continuous speech reached `long_speech_segment_ms`: commit
    /// this segment, keep listening in a fresh one.
    SegmentBoundary { at_ms: u64 },
    /// No speech within `no_speech_timeout_ms` of session start.
    NoSpeechTimeout { at_ms: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VadState {
    Waiting,
    /// Above on-threshold but not yet confirmed.
    Candidate,
    Speech,
    /// In speech, currently silent (pause clock running).
    Paused,
    Ended,
}

/// Pure VAD session state machine. Feed one probability per audio
/// chunk with the chunk's duration (Silero: 512 samples = 32 ms at
/// 16 kHz, see `engine::VAD_CHUNK_SAMPLES`); get events back. No
/// audio, no clock, no allocation beyond the event vec — trivially
/// unit-testable and identical on every shell.
#[derive(Clone, Debug)]
pub struct VadTracker {
    config: VadConfig,
    state: VadState,
    elapsed_ms: u64,
    candidate_ms: u32,
    silence_ms: u32,
    speech_ms: u64,
    segment_ms: u64,
    short_pause_fired: bool,
    ever_spoke: bool,
}

impl VadTracker {
    pub fn new(config: VadConfig) -> Self {
        Self {
            config: config.sanitized(),
            state: VadState::Waiting,
            elapsed_ms: 0,
            candidate_ms: 0,
            silence_ms: 0,
            speech_ms: 0,
            segment_ms: 0,
            short_pause_fired: false,
            ever_spoke: false,
        }
    }

    pub fn config(&self) -> &VadConfig {
        &self.config
    }
    pub fn is_speaking(&self) -> bool {
        matches!(self.state, VadState::Speech | VadState::Paused)
    }
    pub fn has_spoken(&self) -> bool {
        self.ever_spoke
    }
    pub fn elapsed_ms(&self) -> u64 {
        self.elapsed_ms
    }

    /// Back to Waiting for a new utterance in the same session.
    pub fn reset(&mut self) {
        *self = Self::new(self.config.clone());
    }

    /// Feed one chunk probability. Non-finite probabilities are
    /// treated as silence (a broken VAD must not wedge the session
    /// open forever).
    pub fn feed(&mut self, probability: f32, chunk_ms: u32) -> Vec<VadEvent> {
        let mut events = Vec::new();
        if self.state == VadState::Ended || chunk_ms == 0 {
            return events;
        }
        self.elapsed_ms += chunk_ms as u64;
        let p = if probability.is_finite() {
            probability
        } else {
            0.0
        };
        let cfg = &self.config;
        match self.state {
            VadState::Waiting | VadState::Candidate => {
                if p >= cfg.speech_on_threshold {
                    self.candidate_ms += chunk_ms;
                    self.state = VadState::Candidate;
                    if self.candidate_ms >= cfg.min_speech_ms {
                        self.state = VadState::Speech;
                        self.ever_spoke = true;
                        self.silence_ms = 0;
                        self.speech_ms = self.candidate_ms as u64;
                        self.segment_ms = self.candidate_ms as u64;
                        self.short_pause_fired = false;
                        events.push(VadEvent::SpeechStart {
                            at_ms: self.elapsed_ms,
                        });
                    }
                } else {
                    self.candidate_ms = 0;
                    self.state = VadState::Waiting;
                    if !self.ever_spoke
                        && cfg.no_speech_timeout_ms != 0
                        && self.elapsed_ms >= cfg.no_speech_timeout_ms as u64
                    {
                        self.state = VadState::Ended;
                        events.push(VadEvent::NoSpeechTimeout {
                            at_ms: self.elapsed_ms,
                        });
                    }
                }
            }
            VadState::Speech | VadState::Paused => {
                self.segment_ms += chunk_ms as u64;
                if p > cfg.speech_off_threshold {
                    self.state = VadState::Speech;
                    self.silence_ms = 0;
                    self.short_pause_fired = false;
                    self.speech_ms += chunk_ms as u64;
                } else {
                    self.state = VadState::Paused;
                    self.silence_ms += chunk_ms;
                    if !self.short_pause_fired && self.silence_ms >= cfg.short_pause_ms {
                        self.short_pause_fired = true;
                        events.push(VadEvent::ShortPause {
                            at_ms: self.elapsed_ms,
                            pause_ms: self.silence_ms,
                        });
                    }
                    if cfg.end_of_speech_silence_ms != 0
                        && self.silence_ms >= cfg.end_of_speech_silence_ms
                    {
                        self.state = VadState::Ended;
                        events.push(VadEvent::EndOfSpeech {
                            at_ms: self.elapsed_ms,
                        });
                        return events;
                    }
                }
                if cfg.long_speech_segment_ms != 0
                    && self.segment_ms >= cfg.long_speech_segment_ms as u64
                {
                    self.segment_ms = 0;
                    events.push(VadEvent::SegmentBoundary {
                        at_ms: self.elapsed_ms,
                    });
                }
            }
            VadState::Ended => {}
        }
        events
    }

    /// Feed a run of equal-duration chunk probabilities (the
    /// `SpeechVad::push` output shape).
    pub fn feed_probs(&mut self, probabilities: &[f32], chunk_ms: u32) -> Vec<VadEvent> {
        probabilities
            .iter()
            .flat_map(|&p| self.feed(p, chunk_ms))
            .collect()
    }
}

/// Two-stage decoding configuration: fast streaming partials, then an
/// accurate final pass. In tinyasr, streaming text is always greedy;
/// the beam applies to the full-context re-decodes of the open
/// sentence and to the final/batch pass. Beam width trades latency
/// and CPU for accuracy with diminishing returns — it is a benchmark
/// knob, not a constant: 1 = greedy (fastest), 4 = upstream default,
/// higher only where device benchmarks show a quality win.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DecodeConfig {
    /// Beam width of full-context/final decoding, 1..=16.
    pub final_beam: usize,
    /// Cheapen mid-sentence refreshes on low/mid-range devices
    /// (tinyasr `low_cpu`); the final pass still uses `final_beam`.
    pub low_cpu: bool,
    /// Estimated decode real-time factor used to space re-decodes
    /// when no clock is supplied (tinyasr default 0.1).
    pub decode_rtf: f32,
    pub final_pass: FinalPassOptions,
}

impl Default for DecodeConfig {
    fn default() -> Self {
        Self {
            // tinyasr::DEFAULT_BEAM. Kept as the balanced default
            // because it is the upstream-tuned value, not because 4
            // is magic: presets below cover greedy and wider.
            final_beam: 4,
            low_cpu: false,
            decode_rtf: 0.1,
            final_pass: FinalPassOptions::default(),
        }
    }
}

impl DecodeConfig {
    pub fn sanitized(mut self) -> Self {
        self.final_beam = self.final_beam.clamp(1, 16);
        self.decode_rtf = if self.decode_rtf.is_finite() {
            self.decode_rtf.clamp(0.01, 1.0)
        } else {
            0.1
        };
        self.final_pass = self.final_pass.sanitized();
        self
    }

    /// Greedy final pass + low-CPU refreshes: weakest devices,
    /// lowest latency. Quality cost must be measured, not assumed.
    pub fn low_end() -> Self {
        Self {
            final_beam: 1,
            low_cpu: true,
            ..Self::default()
        }
    }
    /// Upstream defaults (beam 4).
    pub fn balanced() -> Self {
        Self::default()
    }
    /// Wider beam for devices where benchmarks justify it.
    pub fn accurate() -> Self {
        Self {
            final_beam: 8,
            low_cpu: false,
            ..Self::default()
        }
    }
    /// Beam the final pass actually runs (override wins).
    pub fn effective_final_beam(&self) -> usize {
        self.final_pass.beam.unwrap_or(self.final_beam).clamp(1, 16)
    }
}

/// Options for the accurate final pass over a finished utterance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FinalPassOptions {
    /// Run a final full-context pass at all. Off = keep the last
    /// streaming hypothesis (lowest latency, no tail revision).
    pub enabled: bool,
    /// Beam override for the final pass only (`None` = `final_beam`).
    pub beam: Option<usize>,
    /// Paragraph production for the final text.
    pub paragraph_mode: ParagraphMode,
    /// Apply Persian normalization (`format::normalize_persian`) to
    /// the final text when the language is Persian.
    pub normalize_persian: bool,
}

impl Default for FinalPassOptions {
    fn default() -> Self {
        Self {
            enabled: true,
            beam: None,
            paragraph_mode: ParagraphMode::Deterministic,
            normalize_persian: true,
        }
    }
}

impl FinalPassOptions {
    pub fn sanitized(mut self) -> Self {
        self.beam = self.beam.map(|b| b.clamp(1, 16));
        self
    }
}

/// Everything a voice-typing session needs, in one serializable
/// value shells can store, show in settings and pass to the engine.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionConfig {
    pub vad: VadConfig,
    pub decode: DecodeConfig,
    pub paragraph: crate::paragraph::ParagraphConfig,
}

impl SessionConfig {
    pub fn sanitized(self) -> Self {
        Self {
            vad: self.vad.sanitized(),
            decode: self.decode.sanitized(),
            paragraph: self.paragraph.sanitized(),
        }
    }
    pub fn low_end() -> Self {
        Self {
            decode: DecodeConfig::low_end(),
            ..Self::default()
        }
    }
    pub fn accurate() -> Self {
        Self {
            decode: DecodeConfig::accurate(),
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed_ms(t: &mut VadTracker, p: f32, total_ms: u32) -> Vec<VadEvent> {
        // 32 ms Silero chunks, like SpeechVad output.
        let mut events = Vec::new();
        let mut fed = 0;
        while fed < total_ms {
            events.extend(t.feed(p, 32));
            fed += 32;
        }
        events
    }

    #[test]
    fn speech_start_needs_min_speech() {
        let mut t = VadTracker::new(VadConfig::default());
        // A 64 ms blip (click) never opens the session.
        assert!(feed_ms(&mut t, 0.9, 64).is_empty());
        assert!(feed_ms(&mut t, 0.0, 320).is_empty());
        assert!(!t.has_spoken());
        // Sustained speech confirms.
        let events = feed_ms(&mut t, 0.9, 160);
        assert!(matches!(events[0], VadEvent::SpeechStart { .. }));
        assert!(t.is_speaking());
    }

    #[test]
    fn hysteresis_band_holds_state() {
        let mut t = VadTracker::new(VadConfig::default());
        // 0.42 is between off (0.35) and on (0.5): cannot start…
        assert!(feed_ms(&mut t, 0.42, 1_000).is_empty());
        feed_ms(&mut t, 0.9, 200);
        // …and cannot end speech either.
        let events = feed_ms(&mut t, 0.42, 3_000);
        assert!(events.is_empty(), "{events:?}");
        assert!(t.is_speaking());
    }

    #[test]
    fn short_pause_then_resume_then_end() {
        let mut t = VadTracker::new(VadConfig::default());
        feed_ms(&mut t, 0.9, 500);
        // 800 ms pause: short-pause event once, no end.
        let events = feed_ms(&mut t, 0.0, 800);
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], VadEvent::ShortPause { .. }));
        // Resume, then 1.6 s silence: short pause + end of speech.
        feed_ms(&mut t, 0.9, 500);
        let events = feed_ms(&mut t, 0.0, 1_600);
        assert!(matches!(events[0], VadEvent::ShortPause { .. }));
        assert!(matches!(events[1], VadEvent::EndOfSpeech { .. }));
        // Ended: further audio produces nothing.
        assert!(feed_ms(&mut t, 0.9, 500).is_empty());
    }

    #[test]
    fn no_speech_timeout_and_disable() {
        let mut t = VadTracker::new(VadConfig::default());
        let events = feed_ms(&mut t, 0.0, 8_100);
        assert!(matches!(events[0], VadEvent::NoSpeechTimeout { .. }));
        let cfg = VadConfig {
            no_speech_timeout_ms: 0,
            end_of_speech_silence_ms: 0,
            ..VadConfig::default()
        };
        let mut t = VadTracker::new(cfg);
        assert!(feed_ms(&mut t, 0.0, 20_000).is_empty());
        feed_ms(&mut t, 0.9, 500);
        // Auto-stop disabled: long silence only reports short pause.
        let events = feed_ms(&mut t, 0.0, 10_000);
        assert!(events
            .iter()
            .all(|e| matches!(e, VadEvent::ShortPause { .. })));
    }

    #[test]
    fn long_speech_segment_boundaries() {
        let cfg = VadConfig {
            long_speech_segment_ms: 5_000,
            ..VadConfig::default()
        };
        let mut t = VadTracker::new(cfg);
        let events = feed_ms(&mut t, 0.9, 16_000);
        let boundaries = events
            .iter()
            .filter(|e| matches!(e, VadEvent::SegmentBoundary { .. }))
            .count();
        assert_eq!(boundaries, 3, "{events:?}");
        assert!(t.is_speaking());
    }

    #[test]
    fn non_finite_probability_is_silence() {
        let mut t = VadTracker::new(VadConfig::default());
        feed_ms(&mut t, 0.9, 500);
        let events = feed_ms(&mut t, f32::NAN, 1_600);
        assert!(matches!(events.last(), Some(VadEvent::EndOfSpeech { .. })));
    }

    #[test]
    fn config_sanitizes_and_presets() {
        let cfg = VadConfig {
            speech_on_threshold: 0.3,
            speech_off_threshold: 0.9, // inverted: must be clamped below on
            short_pause_ms: 0,
            end_of_speech_silence_ms: 10, // below short pause
            ..VadConfig::default()
        }
        .sanitized();
        assert!(cfg.speech_off_threshold < cfg.speech_on_threshold);
        assert!(cfg.end_of_speech_silence_ms >= cfg.short_pause_ms);

        assert_eq!(DecodeConfig::low_end().effective_final_beam(), 1);
        assert!(DecodeConfig::low_end().low_cpu);
        assert_eq!(DecodeConfig::balanced().effective_final_beam(), 4);
        assert_eq!(DecodeConfig::accurate().effective_final_beam(), 8);
        let mut d = DecodeConfig::default();
        d.final_pass.beam = Some(99);
        assert_eq!(d.sanitized().effective_final_beam(), 16);
        assert_eq!(
            DecodeConfig {
                final_beam: 0,
                ..Default::default()
            }
            .sanitized()
            .final_beam,
            1
        );
    }

    #[test]
    fn session_config_serde_roundtrip_and_partial_json() {
        let cfg = SessionConfig::accurate();
        let json = serde_json::to_string(&cfg).unwrap();
        assert_eq!(serde_json::from_str::<SessionConfig>(&json).unwrap(), cfg);
        // Old/partial settings JSON: missing fields take defaults.
        let partial: SessionConfig =
            serde_json::from_str(r#"{"decode":{"final_beam":2}}"#).unwrap();
        assert_eq!(partial.decode.final_beam, 2);
        assert_eq!(partial.vad, VadConfig::default());
    }
}
