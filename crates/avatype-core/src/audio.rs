//! Audio pipeline helpers: mono mixdown, resampling to 16 kHz, a bounded
//! ring buffer, energy-based silence detection and WAV IO for tests/CLI.
//! Platform capture (cpal on desktop, AudioRecord/AVAudioEngine on mobile)
//! lives in the shells and feeds this module.
//!
//! Robustness contract: malformed input (zero/absurd sample rates,
//! truncated or mislabelled WAV files, non-finite samples) is rejected
//! or neutralised here, never turned into a panic, an unbounded
//! allocation or silently wrong audio for the engine.

use std::io::Read;

pub const TARGET_RATE: u32 = 16_000;

/// Plausible capture/file sample-rate window. Outside it the input is
/// treated as corrupt rather than resampled (a zero rate used to make
/// the resampler compute an infinite output length).
pub const MIN_SAMPLE_RATE: u32 = 4_000;
pub const MAX_SAMPLE_RATE: u32 = 384_000;

pub fn valid_sample_rate(rate: u32) -> bool {
    (MIN_SAMPLE_RATE..=MAX_SAMPLE_RATE).contains(&rate)
}

/// Mix interleaved multi-channel samples down to mono.
/// `channels <= 1` (including a bogus 0 from a broken device config)
/// is treated as already-mono; a trailing partial frame is dropped.
pub fn to_mono(interleaved: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 {
        return interleaved.to_vec();
    }
    interleaved
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect()
}

/// Resample with anti-aliasing on the way down.
///
/// Downsampling (e.g. 48 kHz mic → 16 kHz) first low-pass filters each
/// output sample (windowed sinc), which attenuates
/// content above the new Nyquist instead of folding it back as alias
/// noise (plain linear interpolation kept e.g. a 12 kHz tone at full
/// amplitude, aliased to 4 kHz). Upsampling uses linear interpolation,
/// which is adequate for speech. Invalid rates return empty audio —
/// callers surface that as invalid-audio, never a crash/OOM.
pub fn resample(input: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if input.is_empty() || !valid_sample_rate(from_rate) || !valid_sample_rate(to_rate) {
        return Vec::new();
    }
    if from_rate == to_rate {
        return input.to_vec();
    }
    let ratio = from_rate as f64 / to_rate as f64;
    let out_len = (input.len() as f64 / ratio) as usize;
    let mut out = Vec::with_capacity(out_len);
    if ratio > 1.0 {
        // Decimation: windowed-sinc low-pass (cutoff at the output
        // Nyquist, Hann window, ±6 output periods) evaluated at each
        // output position. Edges renormalise over available taps.
        let half = 6.0 * ratio;
        for i in 0..out_len {
            let center = i as f64 * ratio;
            let first = (center - half).ceil().max(0.0) as usize;
            let last = ((center + half).floor() as usize).min(input.len() - 1);
            let mut sum = 0.0f64;
            let mut weight = 0.0f64;
            for (j, &sample) in input.iter().enumerate().take(last + 1).skip(first) {
                let x = (j as f64 - center) / ratio; // in output periods
                let sinc = if x.abs() < 1e-9 {
                    1.0
                } else {
                    (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x)
                };
                let hann = 0.5 + 0.5 * (std::f64::consts::PI * x / 6.0).cos();
                let w = sinc * hann;
                sum += sample as f64 * w;
                weight += w;
            }
            out.push(if weight.abs() > 1e-9 {
                (sum / weight) as f32
            } else {
                0.0
            });
        }
    } else {
        for i in 0..out_len {
            let pos = i as f64 * ratio;
            let idx = pos.floor() as usize;
            let frac = (pos - idx as f64) as f32;
            let a = input[idx.min(input.len() - 1)];
            let b = input[(idx + 1).min(input.len() - 1)];
            out.push(a + (b - a) * frac);
        }
    }
    out
}

/// Convert any capture format to what the engine wants: 16 kHz mono.
/// Invalid rate → empty (see [`resample`]).
pub fn to_engine_format(interleaved: &[f32], channels: usize, rate: u32) -> Vec<f32> {
    resample(&to_mono(interleaved, channels), rate, TARGET_RATE)
}

/// Fixed-capacity FIFO for streaming capture; oldest samples drop on
/// overflow instead of growing without limit during a long session.
/// Storage is allocated once at construction and never reallocates;
/// push/drain are O(n) in the samples moved, not in the capacity
/// (the previous Vec+drain design memmoved the whole buffer per push).
pub struct RingBuffer {
    buf: Vec<f32>,
    head: usize,
    len: usize,
}

impl RingBuffer {
    pub fn new(capacity_samples: usize) -> Self {
        Self {
            buf: vec![0.0; capacity_samples],
            head: 0,
            len: 0,
        }
    }
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }
    pub fn push(&mut self, samples: &[f32]) {
        let cap = self.buf.len();
        if cap == 0 {
            return;
        }
        // Only the newest `cap` samples can survive.
        let samples = if samples.len() > cap {
            &samples[samples.len() - cap..]
        } else {
            samples
        };
        for &s in samples {
            let tail = (self.head + self.len) % cap;
            self.buf[tail] = s;
            if self.len == cap {
                self.head = (self.head + 1) % cap;
            } else {
                self.len += 1;
            }
        }
    }
    pub fn drain(&mut self, n: usize) -> Vec<f32> {
        let cap = self.buf.len();
        let n = n.min(self.len);
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            out.push(self.buf[(self.head + i) % cap]);
        }
        if cap > 0 {
            self.head = (self.head + n) % cap;
        }
        self.len -= n;
        out
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn clear(&mut self) {
        self.head = 0;
        self.len = 0;
    }
}

/// RMS level; non-finite samples count as 0 so a glitching device
/// cannot poison level/silence logic with NaN.
pub fn rms_level(chunk: &[f32]) -> f32 {
    if chunk.is_empty() {
        return 0.0;
    }
    let sum: f32 = chunk
        .iter()
        .map(|s| if s.is_finite() { s * s } else { 0.0 })
        .sum();
    (sum / chunk.len() as f32).sqrt()
}

/// Simple energy gate used for UI level + end-of-utterance hints.
/// Real VAD is Silero inside the engine; this never gates recognition.
pub struct SilenceDetector {
    pub threshold_rms: f32,
    pub hangover_ms: u32,
    silent_ms: u64,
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
        if rms_level(chunk_16k) < self.threshold_rms {
            // u64 math: a huge chunk must not overflow the ms count.
            self.silent_ms = self
                .silent_ms
                .saturating_add(chunk_16k.len() as u64 * 1000 / TARGET_RATE as u64);
        } else {
            self.silent_ms = 0;
        }
        self.silent_ms >= self.hangover_ms as u64
    }
    pub fn reset(&mut self) {
        self.silent_ms = 0;
    }
}

/// Read a WAV file -> (mono f32 in [-1, 1], sample rate).
///
/// Accepts PCM integer (8/16/24/32-bit), IEEE float32, and
/// WAVE_FORMAT_EXTENSIBLE wrapping either, mono or multi-channel
/// (mixed down). Everything else — missing RIFF/WAVE magic, missing
/// or truncated fmt/data chunks, zero/absurd channels or sample rate,
/// compressed formats (µ-law, MP3-in-WAV, …), data before fmt — is a
/// typed error, never a guess: feeding mislabelled bytes to the
/// recognizer as if they were 16-bit mono was the old behaviour.
pub fn read_wav_pcm16(bytes: &[u8]) -> crate::Result<(Vec<f32>, u32)> {
    read_wav(bytes)
}

/// [`read_wav_pcm16`] under its honest name (it is not 16-bit-only).
pub fn read_wav(bytes: &[u8]) -> crate::Result<(Vec<f32>, u32)> {
    let err = |m: &str| crate::Error::InvalidAudio(format!("invalid WAV: {m}"));
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(err("missing RIFF/WAVE header"));
    }
    // (format tag, channels, rate, bits per sample)
    let mut fmt: Option<(u16, usize, u32, u16)> = None;
    let mut i = 12usize;
    while i + 8 <= bytes.len() {
        let id = &bytes[i..i + 4];
        let size = u32::from_le_bytes(bytes[i + 4..i + 8].try_into().unwrap()) as usize;
        let body_start = i + 8;
        // Streaming writers leave 0xFFFF_FFFF in the data size; treat
        // it as "to end of file". Any other overrun is truncation.
        let available = bytes.len() - body_start;
        let body_len = if id == b"data" && size == u32::MAX as usize {
            available
        } else if size > available {
            return Err(err("chunk extends past end of file (truncated)"));
        } else {
            size
        };
        let body = &bytes[body_start..body_start + body_len];
        match id {
            b"fmt " => {
                if body.len() < 16 {
                    return Err(err("fmt chunk too short"));
                }
                let mut format = u16::from_le_bytes(body[0..2].try_into().unwrap());
                let channels = u16::from_le_bytes(body[2..4].try_into().unwrap()) as usize;
                let rate = u32::from_le_bytes(body[4..8].try_into().unwrap());
                let bits = u16::from_le_bytes(body[14..16].try_into().unwrap());
                if format == 0xFFFE {
                    // WAVE_FORMAT_EXTENSIBLE: SubFormat GUID starts at
                    // offset 24; its first u16 is the real format tag.
                    if body.len() < 40 {
                        return Err(err("extensible fmt chunk too short"));
                    }
                    format = u16::from_le_bytes(body[24..26].try_into().unwrap());
                }
                if channels == 0 || channels > 32 {
                    return Err(err("implausible channel count"));
                }
                if !valid_sample_rate(rate) {
                    return Err(err("implausible sample rate"));
                }
                let supported = match format {
                    1 => matches!(bits, 8 | 16 | 24 | 32),
                    3 => bits == 32,
                    _ => false,
                };
                if !supported {
                    return Err(err(
                        "unsupported WAV encoding (need PCM 8/16/24/32 or float32)",
                    ));
                }
                fmt = Some((format, channels, rate, bits));
            }
            b"data" => {
                let Some((format, channels, rate, bits)) = fmt else {
                    return Err(err("data chunk before fmt chunk"));
                };
                let bytes_per_sample = (bits / 8) as usize;
                let frame = bytes_per_sample * channels;
                if !body.len().is_multiple_of(frame) {
                    return Err(err("data chunk is not a whole number of frames"));
                }
                let mut samples = Vec::with_capacity(body.len() / bytes_per_sample);
                for chunk in body.chunks_exact(bytes_per_sample) {
                    let v = match (format, bits) {
                        (1, 8) => (chunk[0] as f32 - 128.0) / 128.0,
                        (1, 16) => i16::from_le_bytes(chunk.try_into().unwrap()) as f32 / 32768.0,
                        (1, 24) => {
                            let raw = i32::from_le_bytes([0, chunk[0], chunk[1], chunk[2]]);
                            (raw >> 8) as f32 / 8_388_608.0
                        }
                        (1, 32) => {
                            i32::from_le_bytes(chunk.try_into().unwrap()) as f32 / 2_147_483_648.0
                        }
                        (3, 32) => f32::from_le_bytes(chunk.try_into().unwrap()),
                        _ => unreachable!("validated above"),
                    };
                    if !v.is_finite() {
                        return Err(err("non-finite float sample"));
                    }
                    samples.push(v.clamp(-1.0, 1.0));
                }
                if samples.is_empty() {
                    return Err(err("data chunk is empty"));
                }
                return Ok((to_mono(&samples, channels), rate));
            }
            _ => {}
        }
        // Chunks are word-aligned; checked arithmetic so a hostile
        // size cannot wrap the cursor back into the header.
        i = body_start
            .checked_add(body_len + (body_len % 2))
            .ok_or_else(|| err("chunk size overflow"))?;
    }
    Err(err("no data chunk"))
}

/// Streaming WAV reader: same accepted formats and validation as
/// [`read_wav`], but samples are pulled in bounded chunks from any
/// [`Read`] so a multi-hour WAV never sits in RAM whole. Header
/// chunks before `data` are skipped by reading through them (no
/// seek needed); the data chunk is then decoded frame by frame and
/// mixed down to mono. Pair with [`StreamingResampler`] for the
/// 16 kHz engine format.
pub struct WavStreamReader<R: Read> {
    reader: R,
    format: u16,
    channels: usize,
    rate: u32,
    bits: u16,
    /// Bytes left in the data chunk; `None` = streaming size
    /// 0xFFFF_FFFF, read to EOF (as [`read_wav`] treats it).
    remaining: Option<u64>,
    data_total: Option<u64>,
    /// Bytes of a partial frame carried between reads.
    carry: Vec<u8>,
    eof: bool,
}

fn wav_err(m: &str) -> crate::Error {
    crate::Error::InvalidAudio(format!("invalid WAV: {m}"))
}

impl<R: Read> WavStreamReader<R> {
    pub fn new(mut reader: R) -> crate::Result<Self> {
        let mut header = [0u8; 12];
        reader
            .read_exact(&mut header)
            .map_err(|_| wav_err("missing RIFF/WAVE header"))?;
        if &header[0..4] != b"RIFF" || &header[8..12] != b"WAVE" {
            return Err(wav_err("missing RIFF/WAVE header"));
        }
        let mut fmt: Option<(u16, usize, u32, u16)> = None;
        loop {
            let mut chunk_header = [0u8; 8];
            reader
                .read_exact(&mut chunk_header)
                .map_err(|_| wav_err("no data chunk"))?;
            let id = &chunk_header[0..4];
            let size = u32::from_le_bytes(chunk_header[4..8].try_into().unwrap()) as u64;
            if id == b"data" {
                let (format, channels, rate, bits) =
                    fmt.ok_or_else(|| wav_err("data chunk before fmt chunk"))?;
                if size == 0 {
                    return Err(wav_err("data chunk is empty"));
                }
                return Ok(Self {
                    reader,
                    format,
                    channels,
                    rate,
                    bits,
                    remaining: (size != u32::MAX as u64).then_some(size),
                    data_total: (size != u32::MAX as u64).then_some(size),
                    carry: Vec::new(),
                    eof: false,
                });
            }
            // Read this chunk's body (fmt is parsed; others skipped).
            // A hostile declared size cannot force a huge allocation:
            // bodies are consumed in bounded blocks, and fmt bodies
            // beyond a sane cap are rejected rather than buffered.
            let padded = size + (size % 2);
            if id == b"fmt " {
                if size < 16 {
                    return Err(wav_err("fmt chunk too short"));
                }
                if size > 4096 {
                    return Err(wav_err("fmt chunk implausibly large"));
                }
                let mut body = vec![0u8; padded as usize];
                reader
                    .read_exact(&mut body)
                    .map_err(|_| wav_err("chunk extends past end of file (truncated)"))?;
                let mut format = u16::from_le_bytes(body[0..2].try_into().unwrap());
                let channels = u16::from_le_bytes(body[2..4].try_into().unwrap()) as usize;
                let rate = u32::from_le_bytes(body[4..8].try_into().unwrap());
                let bits = u16::from_le_bytes(body[14..16].try_into().unwrap());
                if format == 0xFFFE {
                    if body.len() < 40 {
                        return Err(wav_err("extensible fmt chunk too short"));
                    }
                    format = u16::from_le_bytes(body[24..26].try_into().unwrap());
                }
                if channels == 0 || channels > 32 {
                    return Err(wav_err("implausible channel count"));
                }
                if !valid_sample_rate(rate) {
                    return Err(wav_err("implausible sample rate"));
                }
                let supported = match format {
                    1 => matches!(bits, 8 | 16 | 24 | 32),
                    3 => bits == 32,
                    _ => false,
                };
                if !supported {
                    return Err(wav_err(
                        "unsupported WAV encoding (need PCM 8/16/24/32 or float32)",
                    ));
                }
                fmt = Some((format, channels, rate, bits));
            } else {
                let mut left = padded;
                let mut sink = [0u8; 8192];
                while left > 0 {
                    let want = left.min(sink.len() as u64) as usize;
                    reader
                        .read_exact(&mut sink[..want])
                        .map_err(|_| wav_err("chunk extends past end of file (truncated)"))?;
                    left -= want as u64;
                }
            }
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.rate
    }

    pub fn channels(&self) -> usize {
        self.channels
    }

    /// Duration from the declared data-chunk size, when known
    /// (streaming-size WAVs report `None`).
    pub fn duration_ms(&self) -> Option<u64> {
        let frame = (self.bits / 8) as u64 * self.channels as u64;
        self.data_total
            .map(|bytes| bytes / frame * 1000 / self.rate as u64)
    }

    /// Next up-to-`max_frames` mono samples at the file's native
    /// rate; empty at end of the data chunk. A trailing partial
    /// frame or a data chunk shorter than declared is a typed
    /// error, matching [`read_wav`].
    pub fn next_mono(&mut self, max_frames: usize) -> crate::Result<Vec<f32>> {
        if self.eof || max_frames == 0 {
            return Ok(Vec::new());
        }
        let bytes_per_sample = (self.bits / 8) as usize;
        let frame = bytes_per_sample * self.channels;
        let want_bytes = max_frames.saturating_mul(frame);
        let mut buf = std::mem::take(&mut self.carry);
        while buf.len() < want_bytes {
            let room = want_bytes - buf.len();
            let allowed = match self.remaining {
                Some(left) => room.min(left as usize),
                None => room,
            };
            if allowed == 0 {
                break;
            }
            let start = buf.len();
            buf.resize(start + allowed, 0);
            match self.reader.read(&mut buf[start..]) {
                Ok(0) => {
                    buf.truncate(start);
                    break;
                }
                Ok(n) => {
                    buf.truncate(start + n);
                    if let Some(left) = &mut self.remaining {
                        *left -= n as u64;
                    }
                }
                Err(e) => return Err(crate::Error::Io(e)),
            }
        }
        let whole = buf.len() / frame * frame;
        if whole < buf.len() {
            // Partial frame: keep it for the next call unless the
            // data is truly over, in which case it is malformed.
            let data_over = self.remaining == Some(0);
            if data_over {
                return Err(wav_err("data chunk is not a whole number of frames"));
            }
            self.carry = buf.split_off(whole);
            if whole == 0 {
                // The underlying reader hit EOF mid-frame.
                if self.remaining.is_some_and(|left| left > 0) {
                    return Err(wav_err("chunk extends past end of file (truncated)"));
                }
                return Err(wav_err("data chunk is not a whole number of frames"));
            }
        }
        if whole == 0 {
            self.eof = true;
            if self.remaining.is_some_and(|left| left > 0) {
                return Err(wav_err("chunk extends past end of file (truncated)"));
            }
            return Ok(Vec::new());
        }
        if self.remaining == Some(0) && self.carry.is_empty() {
            self.eof = true;
        }
        let mut samples = Vec::with_capacity(whole / bytes_per_sample);
        for chunk in buf[..whole].chunks_exact(bytes_per_sample) {
            let v = match (self.format, self.bits) {
                (1, 8) => (chunk[0] as f32 - 128.0) / 128.0,
                (1, 16) => i16::from_le_bytes(chunk.try_into().unwrap()) as f32 / 32768.0,
                (1, 24) => {
                    let raw = i32::from_le_bytes([0, chunk[0], chunk[1], chunk[2]]);
                    (raw >> 8) as f32 / 8_388_608.0
                }
                (1, 32) => i32::from_le_bytes(chunk.try_into().unwrap()) as f32 / 2_147_483_648.0,
                (3, 32) => f32::from_le_bytes(chunk.try_into().unwrap()),
                _ => unreachable!("validated in new"),
            };
            if !v.is_finite() {
                return Err(wav_err("non-finite float sample"));
            }
            samples.push(v.clamp(-1.0, 1.0));
        }
        Ok(to_mono(&samples, self.channels))
    }
}

/// Streaming counterpart of [`resample`]: same windowed-sinc
/// decimation / linear interpolation math and output length, fed in
/// chunks. Only the kernel lookahead (a few dozen samples) is
/// buffered, so memory is independent of stream duration. Invalid
/// rates produce no output, mirroring [`resample`].
pub struct StreamingResampler {
    from_rate: u32,
    to_rate: u32,
    /// Buffered input; `buf[0]` is global input index `buf_start`.
    buf: Vec<f32>,
    buf_start: u64,
    total_in: u64,
    next_out: u64,
    finished: bool,
}

impl StreamingResampler {
    pub fn new(from_rate: u32, to_rate: u32) -> Self {
        Self {
            from_rate,
            to_rate,
            buf: Vec::new(),
            buf_start: 0,
            total_in: 0,
            next_out: 0,
            finished: false,
        }
    }

    fn valid(&self) -> bool {
        valid_sample_rate(self.from_rate) && valid_sample_rate(self.to_rate)
    }

    pub fn push(&mut self, input: &[f32]) -> Vec<f32> {
        if !self.valid() || self.finished {
            return Vec::new();
        }
        if self.from_rate == self.to_rate {
            self.total_in += input.len() as u64;
            self.next_out += input.len() as u64;
            return input.to_vec();
        }
        self.buf.extend_from_slice(input);
        self.total_in += input.len() as u64;
        self.emit(false)
    }

    /// Flush the tail (edge-renormalised like [`resample`]).
    pub fn finish(&mut self) -> Vec<f32> {
        if !self.valid() || self.finished {
            return Vec::new();
        }
        self.finished = true;
        if self.from_rate == self.to_rate {
            return Vec::new();
        }
        self.emit(true)
    }

    fn emit(&mut self, flush: bool) -> Vec<f32> {
        let ratio = self.from_rate as f64 / self.to_rate as f64;
        // Batch output length: floor(total_in / ratio).
        let out_total = (self.total_in as f64 / ratio) as u64;
        let mut out = Vec::new();
        while self.next_out < out_total {
            let i = self.next_out;
            if ratio > 1.0 {
                let center = i as f64 * ratio;
                let half = 6.0 * ratio;
                let last = (center + half).floor() as i64;
                if !flush && last >= self.total_in as i64 {
                    break; // kernel window not fully arrived yet
                }
                let first = (center - half).ceil().max(0.0) as u64;
                let last = (last.max(0) as u64).min(self.total_in.saturating_sub(1));
                let mut sum = 0.0f64;
                let mut weight = 0.0f64;
                for j in first..=last {
                    let sample = self.buf[(j - self.buf_start) as usize];
                    let x = (j as f64 - center) / ratio;
                    let sinc = if x.abs() < 1e-9 {
                        1.0
                    } else {
                        (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x)
                    };
                    let hann = 0.5 + 0.5 * (std::f64::consts::PI * x / 6.0).cos();
                    let w = sinc * hann;
                    sum += sample as f64 * w;
                    weight += w;
                }
                out.push(if weight.abs() > 1e-9 {
                    (sum / weight) as f32
                } else {
                    0.0
                });
            } else {
                let pos = i as f64 * ratio;
                let idx = pos.floor() as u64;
                if !flush && idx + 1 >= self.total_in {
                    break;
                }
                let frac = (pos - idx as f64) as f32;
                let a = self.buf[(idx.min(self.total_in - 1) - self.buf_start) as usize];
                let b = self.buf[((idx + 1).min(self.total_in - 1) - self.buf_start) as usize];
                out.push(a + (b - a) * frac);
            }
            self.next_out += 1;
        }
        // Drop input no future output can touch.
        let keep_from = if ratio > 1.0 {
            let center = self.next_out as f64 * ratio;
            ((center - 6.0 * ratio).ceil().max(0.0) as u64).min(self.total_in)
        } else {
            ((self.next_out as f64 * ratio).floor() as u64).min(self.total_in)
        };
        if keep_from > self.buf_start {
            let drop = (keep_from - self.buf_start) as usize;
            self.buf.drain(..drop.min(self.buf.len()));
            self.buf_start = keep_from;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mono_and_resample() {
        assert_eq!(to_mono(&[1.0, 0.0, 0.5, 0.5], 2), vec![0.5, 0.5]);
        assert_eq!(to_mono(&[1.0, 2.0], 0), vec![1.0, 2.0]);
        let out = resample(&vec![0.0; 48000], 48000, 16000);
        assert_eq!(out.len(), 16000);
        let out = to_engine_format(&vec![0.1; 96000], 2, 48000);
        assert_eq!(out.len(), 16000);
        // Constant signal survives decimation unchanged.
        let out = resample(&vec![0.25; 48000], 48000, 16000);
        assert!(out.iter().all(|v| (v - 0.25).abs() < 1e-6));
        // Upsampling keeps endpoints sane.
        let out = resample(&[0.0, 1.0], 8000, 16000);
        assert_eq!(out.len(), 4);
        assert!((out[2] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn invalid_rates_never_allocate_or_panic() {
        // Regression: rate 0 made out_len infinite (capacity overflow).
        assert!(resample(&[0.1; 100], 0, 16000).is_empty());
        assert!(resample(&[0.1; 100], 16000, 0).is_empty());
        assert!(resample(&[0.1; 100], u32::MAX, 16000).is_empty());
        assert!(resample(&[0.1; 100], 100, 16000).is_empty());
        assert!(to_engine_format(&[0.1; 100], 1, 0).is_empty());
    }

    #[test]
    fn downsampling_attenuates_above_nyquist() {
        // 12 kHz tone at 48 kHz sampling is above the 8 kHz Nyquist of
        // the 16 kHz target: anti-aliasing must attenuate it strongly
        // instead of aliasing it to 4 kHz at full amplitude.
        let input: Vec<f32> = (0..48000)
            .map(|i| (2.0 * std::f32::consts::PI * 12000.0 * i as f32 / 48000.0).sin())
            .collect();
        let out = resample(&input, 48000, 16000);
        assert!(
            rms_level(&out) < 0.2,
            "aliased tone too loud: rms {}",
            rms_level(&out)
        );
        // A 1 kHz tone (in band) passes through nearly intact.
        let input: Vec<f32> = (0..48000)
            .map(|i| (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / 48000.0).sin())
            .collect();
        let out = resample(&input, 48000, 16000);
        assert!(
            rms_level(&out) > 0.6,
            "in-band tone lost: {}",
            rms_level(&out)
        );
    }

    #[test]
    fn ring_buffer_bounds_and_wraps() {
        let mut rb = RingBuffer::new(4);
        rb.push(&[1.0, 2.0, 3.0]);
        rb.push(&[4.0, 5.0]);
        assert_eq!(rb.drain(10), vec![2.0, 3.0, 4.0, 5.0]);
        // Wrap-around keeps order; oversized push keeps newest.
        rb.push(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(rb.len(), 4);
        assert_eq!(rb.drain(2), vec![3.0, 4.0]);
        rb.push(&[7.0, 8.0, 9.0]);
        assert_eq!(rb.drain(10), vec![6.0, 7.0, 8.0, 9.0]);
        assert!(rb.is_empty());
        let mut zero = RingBuffer::new(0);
        zero.push(&[1.0]);
        assert!(zero.is_empty());
        assert_eq!(zero.drain(1), Vec::<f32>::new());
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
                                            // NaN samples must not reset silence forever.
        let mut sd = SilenceDetector::new(0.01, 100);
        assert!(sd.push(&vec![f32::NAN; 1600]));
    }

    fn wav(format: u16, channels: u16, rate: u32, bits: u16, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let byte_rate = rate
            .wrapping_mul(channels as u32)
            .wrapping_mul(bits as u32 / 8);
        let block_align = channels.wrapping_mul(bits / 8);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&format.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&byte_rate.to_le_bytes());
        out.extend_from_slice(&block_align.to_le_bytes());
        out.extend_from_slice(&bits.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(data);
        out
    }

    #[test]
    fn wav_accepts_pcm_variants() {
        // 16-bit stereo.
        let data: Vec<u8> = [16384i16, -16384, 32767, 0]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let (mono, rate) = read_wav(&wav(1, 2, 44100, 16, &data)).unwrap();
        assert_eq!(rate, 44100);
        assert_eq!(mono.len(), 2);
        assert!(mono[0].abs() < 1e-6 && (mono[1] - 0.5).abs() < 0.001);
        // 8-bit unsigned, 24-bit, float32.
        let (mono, _) = read_wav(&wav(1, 1, 16000, 8, &[128, 255, 0])).unwrap();
        assert_eq!(mono[0], 0.0);
        assert!(mono[1] > 0.99 && mono[2] == -1.0);
        let (mono, _) = read_wav(&wav(1, 1, 16000, 24, &[0xFF, 0xFF, 0x7F])).unwrap();
        assert!(mono[0] > 0.999);
        let data: Vec<u8> = [0.5f32, -0.25]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let (mono, _) = read_wav(&wav(3, 1, 16000, 32, &data)).unwrap();
        assert_eq!(mono, vec![0.5, -0.25]);
    }

    #[test]
    fn wav_rejects_malformed() {
        let good = wav(1, 1, 16000, 16, &[0, 0, 0, 0]);
        assert!(read_wav(&good).is_ok());
        // Not RIFF / not WAVE / empty.
        assert!(read_wav(b"").is_err());
        assert!(read_wav(b"RIFX....WAVE").is_err());
        let mut bad = good.clone();
        bad[8..12].copy_from_slice(b"AVI ");
        assert!(read_wav(&bad).is_err());
        // Zero channels / zero rate / absurd rate (old code: div-by-zero
        // downstream or silent mono misread).
        assert!(read_wav(&wav(1, 0, 16000, 16, &[0, 0])).is_err());
        assert!(read_wav(&wav(1, 1, 0, 16, &[0, 0])).is_err());
        assert!(read_wav(&wav(1, 1, u32::MAX, 16, &[0, 0])).is_err());
        // Compressed format (µ-law = 7) and wrong bit depth.
        assert!(read_wav(&wav(7, 1, 8000, 8, &[0, 0])).is_err());
        assert!(read_wav(&wav(1, 1, 16000, 12, &[0, 0])).is_err());
        // Truncated data chunk (declared longer than file).
        let mut trunc = wav(1, 1, 16000, 16, &[0, 0]);
        trunc.truncate(trunc.len() - 1);
        assert!(read_wav(&trunc).is_err());
        // Partial frame (3 bytes of 16-bit stereo).
        assert!(read_wav(&wav(1, 2, 16000, 16, &[0, 0, 0])).is_err());
        // Empty data.
        assert!(read_wav(&wav(1, 1, 16000, 16, &[])).is_err());
        // NaN float sample.
        let data = f32::NAN.to_le_bytes();
        assert!(read_wav(&wav(3, 1, 16000, 32, &data)).is_err());
        // Error is typed invalid-audio (code 7), not a generic message.
        assert_eq!(read_wav(b"junk").unwrap_err().code(), 7);
    }
    #[test]
    fn streaming_wav_matches_batch_reader() {
        // 16-bit stereo, odd frame count, pulled 3 frames at a time.
        let frames: Vec<i16> = (0..101).flat_map(|i| [i * 100, -i * 50]).collect();
        let data: Vec<u8> = frames.iter().flat_map(|v| v.to_le_bytes()).collect();
        let bytes = wav(1, 2, 44100, 16, &data);
        let (batch, rate) = read_wav(&bytes).unwrap();
        let mut reader = WavStreamReader::new(std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(reader.sample_rate(), rate);
        assert_eq!(reader.channels(), 2);
        let mut streamed = Vec::new();
        loop {
            let chunk = reader.next_mono(3).unwrap();
            if chunk.is_empty() {
                break;
            }
            assert!(chunk.len() <= 3);
            streamed.extend(chunk);
        }
        assert_eq!(streamed, batch);
        // Truncated data (declared longer than the stream) errors.
        let mut trunc = wav(1, 1, 16000, 16, &[0, 0, 0, 0]);
        trunc.truncate(trunc.len() - 3);
        let mut reader = WavStreamReader::new(std::io::Cursor::new(trunc)).unwrap();
        assert!(reader.next_mono(16).is_err() || reader.next_mono(16).is_err());
        // Malformed headers are rejected up front, typed as before.
        assert_eq!(
            WavStreamReader::new(std::io::Cursor::new(b"junk".to_vec()))
                .err()
                .unwrap()
                .code(),
            7
        );
    }

    #[test]
    fn streaming_resampler_matches_batch() {
        let input: Vec<f32> = (0..48_000)
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 48_000.0).sin() * 0.5)
            .collect();
        for (from, to, src) in [
            (48_000u32, 16_000u32, &input[..]),
            (8_000, 16_000, &input[..8_000]),
        ] {
            let batch = resample(src, from, to);
            let mut rs = StreamingResampler::new(from, to);
            let mut streamed = Vec::new();
            for chunk in src.chunks(997) {
                streamed.extend(rs.push(chunk));
            }
            streamed.extend(rs.finish());
            assert_eq!(streamed.len(), batch.len(), "{from}->{to} length");
            let max_diff = streamed
                .iter()
                .zip(&batch)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f32, f32::max);
            assert!(max_diff < 1e-6, "{from}->{to} max diff {max_diff}");
        }
        // Same-rate passthrough and invalid rates mirror `resample`.
        let mut rs = StreamingResampler::new(16_000, 16_000);
        assert_eq!(rs.push(&[0.1, 0.2]), vec![0.1, 0.2]);
        assert!(rs.finish().is_empty());
        let mut rs = StreamingResampler::new(0, 16_000);
        assert!(rs.push(&[0.1; 10]).is_empty());
        assert!(rs.finish().is_empty());
    }
}
