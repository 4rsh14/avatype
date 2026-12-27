//! Audio pipeline helpers: mono mixdown, resampling to 16 kHz, a bounded
//! ring buffer, energy-based silence detection and WAV IO for tests/CLI.
//! Platform capture (cpal on desktop, AudioRecord/AVAudioEngine on mobile)
//! lives in the shells and feeds this module.

pub const TARGET_RATE: u32 = 16_000;

/// Mix interleaved multi-channel samples down to mono.
pub fn to_mono(interleaved: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 {
        return interleaved.to_vec();
    }
    interleaved
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect()
}

/// Linear-interpolation resampler. Adequate for speech dictation input;
/// shells with a better platform resampler may use it instead.
pub fn resample(input: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if from_rate == to_rate || input.is_empty() {
        return input.to_vec();
    }
    let ratio = from_rate as f64 / to_rate as f64;
    let out_len = (input.len() as f64 / ratio) as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos.floor() as usize;
        let frac = (pos - idx as f64) as f32;
        let a = input[idx.min(input.len() - 1)];
        let b = input[(idx + 1).min(input.len() - 1)];
        out.push(a + (b - a) * frac);
    }
    out
}

/// Convert any capture format to what the engine wants: 16 kHz mono.
pub fn to_engine_format(interleaved: &[f32], channels: usize, rate: u32) -> Vec<f32> {
    resample(&to_mono(interleaved, channels), rate, TARGET_RATE)
}

/// Bounded FIFO for streaming capture; oldest samples drop on overflow
/// instead of growing without limit during a long session.
pub struct RingBuffer {
    buf: Vec<f32>,
    capacity: usize,
}

impl RingBuffer {
    pub fn new(capacity_samples: usize) -> Self {
        Self {
            buf: Vec::new(),
            capacity: capacity_samples,
        }
    }
    pub fn push(&mut self, samples: &[f32]) {
        self.buf.extend_from_slice(samples);
        if self.buf.len() > self.capacity {
            let drop = self.buf.len() - self.capacity;
            self.buf.drain(..drop);
        }
    }
    pub fn drain(&mut self, n: usize) -> Vec<f32> {
        let n = n.min(self.buf.len());
        self.buf.drain(..n).collect()
    }
    pub fn len(&self) -> usize {
        self.buf.len()
    }
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }
    pub fn clear(&mut self) {
        self.buf.clear();
    }
}

/// Simple energy gate used for UI level + end-of-utterance hints.
/// Real VAD is Silero inside the engine; this never gates recognition.
pub struct SilenceDetector {
    pub threshold_rms: f32,
    pub hangover_ms: u32,
    silent_ms: u32,
}

impl SilenceDetector {
    pub fn new(threshold_rms: f32, hangover_ms: u32) -> Self {
        Self {
            threshold_rms,
            hangover_ms,
            silent_ms: 0,
        }
    }
    /// Feed a chunk; returns true once silence has lasted past hangover.
    pub fn push(&mut self, chunk_16k: &[f32]) -> bool {
        let rms =
            (chunk_16k.iter().map(|s| s * s).sum::<f32>() / chunk_16k.len().max(1) as f32).sqrt();
        if rms < self.threshold_rms {
            self.silent_ms += (chunk_16k.len() as u32 * 1000) / TARGET_RATE;
        } else {
            self.silent_ms = 0;
        }
        self.silent_ms >= self.hangover_ms
    }
    pub fn reset(&mut self) {
        self.silent_ms = 0;
    }
}

pub fn rms_level(chunk: &[f32]) -> f32 {
    (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len().max(1) as f32).sqrt()
}

/// Read a 16-bit PCM WAV (mono or stereo) -> (mono f32, sample rate).
pub fn read_wav_pcm16(bytes: &[u8]) -> crate::Result<(Vec<f32>, u32)> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" {
        return Err("not a WAV file".into());
    }
    let mut channels = 1usize;
    let mut rate = TARGET_RATE;
    let mut i = 12;
    while i + 8 <= bytes.len() {
        let id = &bytes[i..i + 4];
        let size = u32::from_le_bytes(bytes[i + 4..i + 8].try_into().unwrap()) as usize;
        let body = &bytes[i + 8..(i + 8 + size).min(bytes.len())];
        match id {
            b"fmt " if body.len() >= 16 => {
                channels = u16::from_le_bytes(body[2..4].try_into().unwrap()) as usize;
                rate = u32::from_le_bytes(body[4..8].try_into().unwrap());
            }
            b"data" => {
                #[allow(clippy::chunks_exact_to_as_chunks)]
                let samples: Vec<f32> = body
                    .chunks_exact(2)
                    .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
                    .collect();
                return Ok((to_mono(&samples, channels), rate));
            }
            _ => {}
        }
        i += 8 + size + (size % 2);
    }
    Err("WAV has no data chunk".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mono_and_resample() {
        assert_eq!(to_mono(&[1.0, 0.0, 0.5, 0.5], 2), vec![0.5, 0.5]);
        let out = resample(&vec![0.0; 48000], 48000, 16000);
        assert_eq!(out.len(), 16000);
        let out = to_engine_format(&vec![0.1; 96000], 2, 48000);
        assert_eq!(out.len(), 16000);
    }

    #[test]
    fn ring_buffer_bounds() {
        let mut rb = RingBuffer::new(4);
        rb.push(&[1.0, 2.0, 3.0]);
        rb.push(&[4.0, 5.0]);
        assert_eq!(rb.drain(10), vec![2.0, 3.0, 4.0, 5.0]);
    }

    #[test]
    fn silence_detector_hangover() {
        let mut sd = SilenceDetector::new(0.01, 500);
        assert!(!sd.push(&vec![0.5; 1600])); // loud
        assert!(!sd.push(&vec![0.0; 1600])); // 100ms silence
        for _ in 0..4 {
            sd.push(&vec![0.0; 1600]);
        }
        assert!(sd.push(&vec![0.0; 1600])); // >=500ms
    }
}
