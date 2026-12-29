//! Long-recording core logic (0.5.0): chunked/streaming transcript
//! merging, pause/resume + interruption recovery, bounded audio
//! chunking and temp-file lifecycle.
//!
//! Pure logic only — microphone capture, audio focus and the removal
//! of Android's 120 s recorder cap live in the shells (another
//! phase). What core guarantees here, unit-tested:
//!
//! - **Bounded memory**: the audio chunker never holds more than
//!   `chunk + overlap` samples after a push; the transcript merger
//!   buffers at most a configured number of out-of-order chunks /
//!   bytes and emits committed segments incrementally, keeping only
//!   a small token tail for de-duplication. A multi-hour recording
//!   does not grow core memory with its length.
//! - **No duplicated or missing words at chunk boundaries**: chunks
//!   recognized with audio overlap repeat the overlap words; the
//!   merger drops the longest repeated prefix (fa and en, tolerant of
//!   punctuation/casing/ي-ك/ZWNJ variation).
//! - **Ordering**: out-of-order chunks are buffered until contiguous;
//!   duplicates are ignored; a gap that exceeds the buffer bound is
//!   an explicit error, and `force_flush` reports skipped indices
//!   instead of silently losing them.
//! - **Interruption recovery**: the session state machine models
//!   pause/resume and interruption (call, audio-focus loss) and can
//!   snapshot/restore its full state (including buffered chunks) as
//!   serde JSON for the shell to persist.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

// ---- transcript chunks + merger ---------------------------------------

/// One recognized chunk of a long recording. `index` is the chunk's
/// position in the recording (0-based, gapless in a healthy stream);
/// timestamps are seconds from recording start.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranscriptChunk {
    pub index: u64,
    pub start_s: f32,
    pub end_s: f32,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct MergerConfig {
    /// Max out-of-order chunks held waiting for predecessors.
    pub max_buffered_chunks: usize,
    /// Max total bytes of buffered chunk text.
    pub max_buffered_bytes: usize,
    /// Longest boundary overlap (tokens) considered for dedup.
    pub max_overlap_tokens: usize,
}

impl Default for MergerConfig {
    fn default() -> Self {
        Self {
            max_buffered_chunks: 8,
            max_buffered_bytes: 256 * 1024,
            max_overlap_tokens: 16,
        }
    }
}

/// What one `push` did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergeOutcome {
    /// Newly committed text segments, in order. The caller appends
    /// them to the transcript (join with a space); core does not
    /// retain them.
    pub committed: Vec<String>,
    /// Chunk was already committed/buffered and was ignored.
    pub duplicate: bool,
    pub buffered_chunks: usize,
    pub buffered_bytes: usize,
}

/// Serializable merger state for interruption recovery.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MergerSnapshot {
    pub next_index: u64,
    pub tail_tokens: Vec<String>,
    pub pending: Vec<TranscriptChunk>,
    pub committed_chunks: u64,
}

#[derive(Clone, Debug)]
pub struct ChunkMerger {
    config: MergerConfig,
    next_index: u64,
    pending: BTreeMap<u64, TranscriptChunk>,
    buffered_bytes: usize,
    /// Last committed tokens (bounded by max_overlap_tokens), the
    /// only committed text retained, for boundary dedup.
    tail_tokens: Vec<String>,
    committed_chunks: u64,
}

impl ChunkMerger {
    pub fn new(config: MergerConfig) -> Self {
        Self {
            config,
            next_index: 0,
            pending: BTreeMap::new(),
            buffered_bytes: 0,
            tail_tokens: Vec::new(),
            committed_chunks: 0,
        }
    }

    pub fn next_index(&self) -> u64 {
        self.next_index
    }
    pub fn buffered_chunks(&self) -> usize {
        self.pending.len()
    }
    pub fn buffered_bytes(&self) -> usize {
        self.buffered_bytes
    }
    pub fn committed_chunks(&self) -> u64 {
        self.committed_chunks
    }

    /// Push one recognized chunk. Commits every chunk that becomes
    /// contiguous, de-duplicating boundary overlap. Errors with
    /// [`Error::InvalidArgument`] when the out-of-order buffer bound
    /// would be exceeded (a predecessor is presumably lost; the
    /// caller may then [`Self::force_flush`]).
    pub fn push(&mut self, chunk: TranscriptChunk) -> Result<MergeOutcome> {
        if chunk.index < self.next_index || self.pending.contains_key(&chunk.index) {
            return Ok(MergeOutcome {
                committed: Vec::new(),
                duplicate: true,
                buffered_chunks: self.pending.len(),
                buffered_bytes: self.buffered_bytes,
            });
        }
        if chunk.index > self.next_index
            && (self.pending.len() + 1 > self.config.max_buffered_chunks
                || self.buffered_bytes + chunk.text.len() > self.config.max_buffered_bytes)
        {
            return Err(Error::InvalidArgument(format!(
                "chunk buffer bound exceeded waiting for chunk {} (buffered {} chunks / {} bytes); \
                 predecessor lost or buffer too small",
                self.next_index,
                self.pending.len(),
                self.buffered_bytes
            )));
        }
        self.buffered_bytes += chunk.text.len();
        self.pending.insert(chunk.index, chunk);
        let committed = self.commit_contiguous();
        Ok(MergeOutcome {
            committed,
            duplicate: false,
            buffered_chunks: self.pending.len(),
            buffered_bytes: self.buffered_bytes,
        })
    }

    fn commit_contiguous(&mut self) -> Vec<String> {
        let mut committed = Vec::new();
        while let Some(chunk) = self.pending.remove(&self.next_index) {
            self.buffered_bytes -= chunk.text.len();
            self.next_index += 1;
            self.committed_chunks += 1;
            let segment = self.dedup_segment(&chunk.text);
            if !segment.is_empty() {
                committed.push(segment);
            }
        }
        committed
    }

    /// Drop the longest prefix of `text` that repeats the committed
    /// tail, then extend the tail with what remains.
    fn dedup_segment(&mut self, text: &str) -> String {
        let tokens: Vec<&str> = text.split_whitespace().collect();
        if tokens.is_empty() {
            return String::new();
        }
        let max_overlap = self
            .config
            .max_overlap_tokens
            .min(self.tail_tokens.len())
            .min(tokens.len());
        let mut overlap = 0;
        for candidate in (1..=max_overlap).rev() {
            let tail = &self.tail_tokens[self.tail_tokens.len() - candidate..];
            let head = &tokens[..candidate];
            if tail
                .iter()
                .zip(head.iter())
                .all(|(a, b)| normalize_token(a) == normalize_token(b))
            {
                overlap = candidate;
                break;
            }
        }
        let kept = &tokens[overlap..];
        let segment = kept.join(" ");
        // Refresh the bounded tail.
        let mut new_tail: Vec<String> = self.tail_tokens.clone();
        new_tail.extend(kept.iter().map(|t| t.to_string()));
        let keep_from = new_tail
            .len()
            .saturating_sub(self.config.max_overlap_tokens);
        self.tail_tokens = new_tail.split_off(keep_from);
        segment
    }

    /// Commit everything buffered, in index order, skipping gaps.
    /// Returns committed segments and the skipped chunk indices, so
    /// missing audio is reported, never silently swallowed. Used at
    /// stop time and after a lost predecessor.
    pub fn force_flush(&mut self) -> (Vec<String>, Vec<u64>) {
        let mut committed = Vec::new();
        let mut skipped = Vec::new();
        let indices: Vec<u64> = self.pending.keys().copied().collect();
        for index in indices {
            while self.next_index < index {
                skipped.push(self.next_index);
                self.next_index += 1;
            }
            committed.extend(self.commit_contiguous());
        }
        (committed, skipped)
    }

    pub fn snapshot(&self) -> MergerSnapshot {
        MergerSnapshot {
            next_index: self.next_index,
            tail_tokens: self.tail_tokens.clone(),
            pending: self.pending.values().cloned().collect(),
            committed_chunks: self.committed_chunks,
        }
    }

    pub fn restore(config: MergerConfig, snapshot: MergerSnapshot) -> Self {
        let buffered_bytes = snapshot.pending.iter().map(|c| c.text.len()).sum();
        Self {
            config,
            next_index: snapshot.next_index,
            pending: snapshot.pending.into_iter().map(|c| (c.index, c)).collect(),
            buffered_bytes,
            tail_tokens: snapshot.tail_tokens,
            committed_chunks: snapshot.committed_chunks,
        }
    }
}

/// Join committed segments into display text (spacing-normalized).
pub fn join_segments(segments: &[String]) -> String {
    crate::text::normalize_spacing(&segments.join(" "))
}

/// Comparison form for boundary dedup: lowercase Latin, strip
/// surrounding punctuation, unify ي/ك, drop ZWNJ.
fn normalize_token(token: &str) -> String {
    token
        .trim_matches(|c: char| c.is_ascii_punctuation() || "،؟؛«»…".contains(c))
        .chars()
        .filter(|c| *c != '\u{200C}')
        .map(|c| match c {
            '\u{064A}' => '\u{06CC}',
            '\u{0643}' => '\u{06A9}',
            other => other,
        })
        .collect::<String>()
        .to_lowercase()
}

// ---- bounded audio chunker ---------------------------------------------

/// Splits a sample stream into fixed chunks with retained overlap
/// (streaming recognizers re-hear the overlap; the transcript merger
/// above removes the repeated words). Internal buffering is bounded
/// by `chunk_samples + overlap_samples` regardless of stream length.
#[derive(Clone, Debug)]
pub struct AudioChunker {
    chunk_samples: usize,
    overlap_samples: usize,
    buffer: Vec<f32>,
    emitted: u64,
}

impl AudioChunker {
    /// `chunk_samples` e.g. 16_000*20 for 20 s chunks at 16 kHz;
    /// `overlap_samples` must be smaller than the chunk.
    pub fn new(chunk_samples: usize, overlap_samples: usize) -> Result<Self> {
        if chunk_samples == 0 || overlap_samples >= chunk_samples {
            return Err(Error::InvalidArgument(format!(
                "invalid chunking: chunk {chunk_samples}, overlap {overlap_samples}"
            )));
        }
        Ok(Self {
            chunk_samples,
            overlap_samples,
            buffer: Vec::with_capacity(chunk_samples + overlap_samples),
            emitted: 0,
        })
    }

    pub fn buffered_samples(&self) -> usize {
        self.buffer.len()
    }
    pub fn emitted_chunks(&self) -> u64 {
        self.emitted
    }
    /// Hard upper bound on internal buffering after any push.
    pub fn max_buffered_samples(&self) -> usize {
        self.chunk_samples + self.overlap_samples
    }

    /// Push samples; returns every completed chunk (each exactly
    /// `chunk_samples` long, consecutive chunks sharing the overlap).
    pub fn push(&mut self, samples: &[f32]) -> Vec<Vec<f32>> {
        let mut out = Vec::new();
        let mut rest = samples;
        while !rest.is_empty() {
            let want = self.chunk_samples - self.buffer.len().min(self.chunk_samples);
            let take = want.min(rest.len());
            self.buffer.extend_from_slice(&rest[..take]);
            rest = &rest[take..];
            if self.buffer.len() >= self.chunk_samples {
                out.push(self.buffer[..self.chunk_samples].to_vec());
                self.emitted += 1;
                // Retain only the overlap tail for the next chunk.
                let keep_from = self.chunk_samples - self.overlap_samples;
                self.buffer.drain(..keep_from);
            }
        }
        out
    }

    /// Final partial chunk at stop time (may be empty). Clears the
    /// buffer; the overlap tail is included so no audio is lost.
    pub fn finish(&mut self) -> Vec<f32> {
        let tail = std::mem::take(&mut self.buffer);
        if !tail.is_empty() {
            self.emitted += 1;
        }
        tail
    }
}

// ---- session state machine ---------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LongRecordingState {
    Idle,
    Recording,
    Paused,
    /// Interrupted by the platform (call, audio-focus loss, …).
    /// Buffered/committed work is retained for recovery.
    Interrupted,
    Finalizing,
    Done,
    Failed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LongRecordingEvent {
    Start,
    Pause,
    Resume,
    Interrupt,
    /// Platform interruption ended; lands in Paused so resuming is
    /// always an explicit user/shell decision, never a surprise
    /// hot mic.
    Recover,
    Stop,
    Finalized,
    Fail,
    Cancel,
    Reset,
}

impl LongRecordingState {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            LongRecordingState::Done | LongRecordingState::Failed | LongRecordingState::Cancelled
        )
    }
    pub fn as_str(self) -> &'static str {
        match self {
            LongRecordingState::Idle => "idle",
            LongRecordingState::Recording => "recording",
            LongRecordingState::Paused => "paused",
            LongRecordingState::Interrupted => "interrupted",
            LongRecordingState::Finalizing => "finalizing",
            LongRecordingState::Done => "done",
            LongRecordingState::Failed => "failed",
            LongRecordingState::Cancelled => "cancelled",
        }
    }
}

/// Legal transitions. `Err` leaves state unchanged.
pub fn long_recording_transition(
    state: LongRecordingState,
    event: LongRecordingEvent,
) -> Result<LongRecordingState> {
    use LongRecordingEvent as E;
    use LongRecordingState as S;
    let next = match (state, event) {
        (S::Idle, E::Start) => S::Recording,
        (s, E::Start) if s.is_terminal() => S::Recording,
        (S::Recording, E::Pause) => S::Paused,
        (S::Paused, E::Resume) => S::Recording,
        (S::Recording | S::Paused, E::Interrupt) => S::Interrupted,
        (S::Interrupted, E::Recover) => S::Paused,
        (S::Recording | S::Paused | S::Interrupted, E::Stop) => S::Finalizing,
        (S::Finalizing, E::Finalized) => S::Done,
        (S::Recording | S::Paused | S::Interrupted | S::Finalizing, E::Fail) => S::Failed,
        (S::Recording | S::Paused | S::Interrupted, E::Cancel) => S::Cancelled,
        (s, E::Reset) if s.is_terminal() || s == S::Idle => S::Idle,
        _ => {
            return Err(Error::InvalidArgument(format!(
                "invalid long-recording transition: {} + {event:?}",
                state.as_str()
            )))
        }
    };
    Ok(next)
}

/// Full recoverable session snapshot (persist as JSON in the shell).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LongRecordingSnapshot {
    pub state: LongRecordingState,
    pub merger: MergerSnapshot,
    /// Committed segments so far, as retained by the caller. Core
    /// does not retain them in memory; the snapshot carries them so
    /// an interrupted session can be restored whole. Shells that
    /// stream segments to disk may store an empty vec plus their own
    /// file reference in `temp_files`.
    pub committed_segments: Vec<String>,
    pub elapsed_ms: u64,
    pub temp_files: Vec<String>,
}

/// A long-recording session: state machine + chunk merger, with
/// chunks accepted only while actually recording.
#[derive(Clone, Debug)]
pub struct LongRecordingSession {
    state: LongRecordingState,
    merger: ChunkMerger,
    committed_segments: Vec<String>,
    elapsed_ms: u64,
    temp_files: Vec<String>,
}

impl LongRecordingSession {
    pub fn new(config: MergerConfig) -> Self {
        Self {
            state: LongRecordingState::Idle,
            merger: ChunkMerger::new(config),
            committed_segments: Vec::new(),
            elapsed_ms: 0,
            temp_files: Vec::new(),
        }
    }

    pub fn state(&self) -> LongRecordingState {
        self.state
    }
    pub fn committed_segments(&self) -> &[String] {
        &self.committed_segments
    }
    pub fn transcript(&self) -> String {
        join_segments(&self.committed_segments)
    }
    pub fn set_elapsed_ms(&mut self, elapsed_ms: u64) {
        self.elapsed_ms = elapsed_ms;
    }
    pub fn register_temp_file(&mut self, path: impl Into<String>) {
        self.temp_files.push(path.into());
    }

    pub fn apply(&mut self, event: LongRecordingEvent) -> Result<LongRecordingState> {
        self.state = long_recording_transition(self.state, event)?;
        if event == LongRecordingEvent::Start {
            // Fresh session: no residue from a previous recording.
            let config = self.merger.config.clone();
            self.merger = ChunkMerger::new(config);
            self.committed_segments.clear();
            self.elapsed_ms = 0;
            self.temp_files.clear();
        }
        Ok(self.state)
    }

    /// Accept a recognized chunk (Recording only; paused/interrupted
    /// sessions reject so audio is never silently attributed to the
    /// wrong span). Committed segments accumulate in the session;
    /// shells streaming to disk can drain them with
    /// [`Self::drain_committed`].
    pub fn push_chunk(&mut self, chunk: TranscriptChunk) -> Result<MergeOutcome> {
        if self.state != LongRecordingState::Recording {
            return Err(Error::InvalidArgument(format!(
                "cannot accept chunks while {}",
                self.state.as_str()
            )));
        }
        let outcome = self.merger.push(chunk)?;
        self.committed_segments
            .extend(outcome.committed.iter().cloned());
        Ok(outcome)
    }

    /// Take committed segments out (bounded-memory streaming to
    /// disk/UI); the merger's dedup tail is unaffected.
    pub fn drain_committed(&mut self) -> Vec<String> {
        std::mem::take(&mut self.committed_segments)
    }

    /// Stop → flush buffered chunks (reporting gaps) → Done.
    /// Returns skipped chunk indices.
    pub fn stop_and_finalize(&mut self) -> Result<Vec<u64>> {
        self.apply(LongRecordingEvent::Stop)?;
        let (committed, skipped) = self.merger.force_flush();
        self.committed_segments.extend(committed);
        self.apply(LongRecordingEvent::Finalized)?;
        Ok(skipped)
    }

    pub fn snapshot(&self) -> LongRecordingSnapshot {
        LongRecordingSnapshot {
            state: self.state,
            merger: self.merger.snapshot(),
            committed_segments: self.committed_segments.clone(),
            elapsed_ms: self.elapsed_ms,
            temp_files: self.temp_files.clone(),
        }
    }

    /// Restore after interruption/process death. A session snapshot
    /// taken while Recording restores as Interrupted (the mic is not
    /// running anymore; recovery must be explicit), never as a
    /// silently-resumed Recording.
    pub fn restore(config: MergerConfig, snapshot: LongRecordingSnapshot) -> Self {
        let state = match snapshot.state {
            LongRecordingState::Recording | LongRecordingState::Finalizing => {
                LongRecordingState::Interrupted
            }
            other => other,
        };
        Self {
            state,
            merger: ChunkMerger::restore(config, snapshot.merger),
            committed_segments: snapshot.committed_segments,
            elapsed_ms: snapshot.elapsed_ms,
            temp_files: snapshot.temp_files,
        }
    }
}

// ---- temp-file lifecycle ------------------------------------------------

/// Temp chunk files for one session inside a shell-owned directory.
/// Naming: `avatype-longrec-<session>-chunk-<index>.wav.part` while
/// writing, renamed to `.wav` when complete. Cleanup only ever
/// touches files matching this session's prefix; symlinks are
/// unlinked, never followed.
#[derive(Clone, Debug)]
pub struct TempChunkStore {
    dir: PathBuf,
    session_id: String,
}

impl TempChunkStore {
    pub fn new(dir: PathBuf, session_id: &str) -> Result<Self> {
        if session_id.is_empty()
            || session_id.len() > 64
            || !session_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err(Error::InvalidArgument(format!(
                "unsafe session id {session_id:?}"
            )));
        }
        Ok(Self {
            dir,
            session_id: session_id.to_string(),
        })
    }

    fn prefix(&self) -> String {
        format!("avatype-longrec-{}-chunk-", self.session_id)
    }

    pub fn part_path(&self, index: u64) -> PathBuf {
        self.dir.join(format!("{}{index}.wav.part", self.prefix()))
    }
    pub fn final_path(&self, index: u64) -> PathBuf {
        self.dir.join(format!("{}{index}.wav", self.prefix()))
    }

    /// Atomically mark a chunk file complete (rename .part → .wav).
    pub fn finalize_chunk(&self, index: u64) -> Result<PathBuf> {
        let (part, fin) = (self.part_path(index), self.final_path(index));
        if std::fs::symlink_metadata(&part)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            return Err(Error::InvalidArgument(format!(
                "refusing to finalize symlinked temp file {}",
                part.display()
            )));
        }
        std::fs::rename(&part, &fin)?;
        Ok(fin)
    }

    /// This session's temp files currently on disk, sorted.
    pub fn list_files(&self) -> Result<Vec<PathBuf>> {
        list_prefixed(&self.dir, &self.prefix())
    }

    /// Remove every temp file of this session. Returns removed paths.
    pub fn cleanup(&self) -> Result<Vec<PathBuf>> {
        let mut removed = Vec::new();
        for path in self.list_files()? {
            std::fs::remove_file(&path)?;
            removed.push(path);
        }
        Ok(removed)
    }
}

fn list_prefixed(dir: &Path, prefix: &str) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
        Err(e) => return Err(Error::Io(e)),
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with(prefix) {
            out.push(entry.path());
        }
    }
    out.sort();
    Ok(out)
}

/// Orphaned long-recording temp files from any session (e.g. after
/// process death), for shell startup cleanup prompts. Listing only;
/// deletion stays an explicit shell decision.
pub fn list_orphan_temp_files(dir: &Path) -> Result<Vec<PathBuf>> {
    list_prefixed(dir, "avatype-longrec-")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(index: u64, text: &str) -> TranscriptChunk {
        TranscriptChunk {
            index,
            start_s: index as f32 * 20.0,
            end_s: index as f32 * 20.0 + 22.0,
            text: text.to_string(),
        }
    }

    #[test]
    fn boundary_dedup_english() {
        let mut m = ChunkMerger::new(MergerConfig::default());
        let a = m.push(chunk(0, "the quick brown fox jumps")).unwrap();
        assert_eq!(a.committed, vec!["the quick brown fox jumps"]);
        // Overlap repeats "brown fox jumps" (with casing/punctuation).
        let b = m
            .push(chunk(1, "Brown fox jumps, over the lazy dog"))
            .unwrap();
        assert_eq!(b.committed, vec!["over the lazy dog"]);
        assert_eq!(
            join_segments(&[a.committed, b.committed].concat()),
            "the quick brown fox jumps over the lazy dog"
        );
    }

    #[test]
    fn boundary_dedup_persian() {
        let mut m = ChunkMerger::new(MergerConfig::default());
        m.push(chunk(0, "امروز می‌خواهم با AvaType تایپ کنم"))
            .unwrap();
        // Overlap with Arabic ي/ك spellings and no ZWNJ: still deduped.
        let out = m
            .push(chunk(1, "با AvaType تايپ كنم و بعد گزارش را بفرستم"))
            .unwrap();
        assert_eq!(out.committed, vec!["و بعد گزارش را بفرستم"]);
        // No overlap: nothing dropped.
        let out = m.push(chunk(2, "فردا دوباره ادامه می‌دهیم")).unwrap();
        assert_eq!(out.committed, vec!["فردا دوباره ادامه می‌دهیم"]);
    }

    #[test]
    fn out_of_order_duplicates_and_gaps() {
        let mut m = ChunkMerger::new(MergerConfig::default());
        // Chunk 1 arrives first: buffered, nothing committed.
        let out = m.push(chunk(1, "second part here")).unwrap();
        assert!(out.committed.is_empty());
        assert_eq!(out.buffered_chunks, 1);
        // Duplicate of buffered chunk ignored.
        assert!(m.push(chunk(1, "second part here")).unwrap().duplicate);
        // Chunk 0 unblocks both, in order.
        let out = m.push(chunk(0, "first part")).unwrap();
        assert_eq!(out.committed, vec!["first part", "second part here"]);
        // Duplicate of committed chunk ignored.
        assert!(m.push(chunk(0, "first part")).unwrap().duplicate);
        // Gap: chunk 3 without 2; force_flush reports the skip.
        m.push(chunk(3, "fourth")).unwrap();
        let (committed, skipped) = m.force_flush();
        assert_eq!(committed, vec!["fourth"]);
        assert_eq!(skipped, vec![2]);
    }

    #[test]
    fn merger_memory_bound_enforced() {
        let config = MergerConfig {
            max_buffered_chunks: 2,
            max_buffered_bytes: 1024,
            max_overlap_tokens: 4,
        };
        let mut m = ChunkMerger::new(config);
        m.push(chunk(1, "one")).unwrap();
        m.push(chunk(2, "two")).unwrap();
        // Third out-of-order chunk exceeds the bound: explicit error.
        assert!(m.push(chunk(3, "three")).is_err());
        assert_eq!(m.buffered_chunks(), 2);
        // Tail stays bounded however much is committed.
        let mut m = ChunkMerger::new(MergerConfig {
            max_overlap_tokens: 3,
            ..MergerConfig::default()
        });
        for i in 0..100u64 {
            m.push(chunk(i, &format!("word{i} alpha beta gamma delta")))
                .unwrap();
        }
        assert!(m.snapshot().tail_tokens.len() <= 3);
        assert_eq!(m.committed_chunks(), 100);
    }

    #[test]
    fn audio_chunker_bounded_with_overlap() {
        let mut c = AudioChunker::new(10, 3).unwrap();
        let samples: Vec<f32> = (0..95).map(|i| i as f32).collect();
        let mut chunks = Vec::new();
        // Feed in irregular pieces; bound must hold after every push.
        for piece in samples.chunks(7) {
            chunks.extend(c.push(piece));
            assert!(c.buffered_samples() <= c.max_buffered_samples());
            assert!(c.buffered_samples() < 10, "only overlap+partial retained");
        }
        assert!(chunks.iter().all(|ch| ch.len() == 10));
        // Consecutive chunks share exactly the 3-sample overlap.
        for pair in chunks.windows(2) {
            assert_eq!(&pair[0][7..], &pair[1][..3]);
        }
        // Coverage: first sample 0, stride 7, last chunk + finish
        // reach the final sample with no gap.
        let tail = c.finish();
        assert_eq!(chunks[0][0], 0.0);
        assert_eq!(chunks[1][0], 7.0);
        assert_eq!(*tail.last().unwrap(), 94.0);
        assert!(AudioChunker::new(10, 10).is_err());
        assert!(AudioChunker::new(0, 0).is_err());
    }

    #[test]
    fn session_pause_resume_interrupt_recover() {
        let mut s = LongRecordingSession::new(MergerConfig::default());
        assert!(s.push_chunk(chunk(0, "too early")).is_err());
        s.apply(LongRecordingEvent::Start).unwrap();
        s.push_chunk(chunk(0, "سلام دنیا")).unwrap();
        s.apply(LongRecordingEvent::Pause).unwrap();
        assert!(s.push_chunk(chunk(1, "while paused")).is_err());
        s.apply(LongRecordingEvent::Resume).unwrap();
        s.push_chunk(chunk(1, "دنیا امروز خوب است")).unwrap();
        // Interruption: chunks rejected until explicit recover+resume.
        s.apply(LongRecordingEvent::Interrupt).unwrap();
        assert!(s.push_chunk(chunk(2, "during call")).is_err());
        s.apply(LongRecordingEvent::Recover).unwrap();
        assert_eq!(s.state(), LongRecordingState::Paused);
        s.apply(LongRecordingEvent::Resume).unwrap();
        s.push_chunk(chunk(2, "ادامه می‌دهیم")).unwrap();
        let skipped = s.stop_and_finalize().unwrap();
        assert!(skipped.is_empty());
        assert_eq!(s.state(), LongRecordingState::Done);
        assert_eq!(s.transcript(), "سلام دنیا امروز خوب است ادامه می‌دهیم");
        // Restart from terminal clears residue.
        s.apply(LongRecordingEvent::Start).unwrap();
        assert!(s.committed_segments().is_empty());
    }

    #[test]
    fn invalid_transitions_rejected() {
        let mut s = LongRecordingSession::new(MergerConfig::default());
        for event in [
            LongRecordingEvent::Pause,
            LongRecordingEvent::Resume,
            LongRecordingEvent::Recover,
            LongRecordingEvent::Stop,
            LongRecordingEvent::Finalized,
        ] {
            assert!(s.apply(event).is_err(), "{event:?} from idle");
            assert_eq!(s.state(), LongRecordingState::Idle);
        }
    }

    #[test]
    fn snapshot_restore_recovers_interrupted_session() {
        let mut s = LongRecordingSession::new(MergerConfig::default());
        s.apply(LongRecordingEvent::Start).unwrap();
        s.push_chunk(chunk(0, "first words here")).unwrap();
        s.push_chunk(chunk(2, "third chunk buffered")).unwrap();
        s.set_elapsed_ms(65_000);
        s.register_temp_file("avatype-longrec-s1-chunk-0.wav");
        let snapshot = s.snapshot();
        // JSON roundtrip, as a shell would persist it.
        let json = serde_json::to_string(&snapshot).unwrap();
        let restored_snapshot: LongRecordingSnapshot = serde_json::from_str(&json).unwrap();
        let mut restored =
            LongRecordingSession::restore(MergerConfig::default(), restored_snapshot);
        // Was Recording at snapshot: restores Interrupted, not hot mic.
        assert_eq!(restored.state(), LongRecordingState::Interrupted);
        restored.apply(LongRecordingEvent::Recover).unwrap();
        restored.apply(LongRecordingEvent::Resume).unwrap();
        // Missing chunk 1 arrives after recovery; order + dedup hold.
        restored.push_chunk(chunk(1, "words here second")).unwrap();
        assert_eq!(
            restored.transcript(),
            "first words here second third chunk buffered"
        );
    }

    #[test]
    fn temp_file_lifecycle() {
        let dir = std::env::temp_dir().join(format!(
            "avatype-longrec-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = TempChunkStore::new(dir.clone(), "session-1").unwrap();
        std::fs::write(store.part_path(0), b"audio0").unwrap();
        std::fs::write(store.part_path(1), b"audio1").unwrap();
        // Another session's file and an unrelated file: untouched.
        let other = TempChunkStore::new(dir.clone(), "session-2").unwrap();
        std::fs::write(other.part_path(0), b"other").unwrap();
        std::fs::write(dir.join("keep.txt"), b"keep").unwrap();

        let fin = store.finalize_chunk(0).unwrap();
        assert!(fin.exists() && !store.part_path(0).exists());
        assert_eq!(store.list_files().unwrap().len(), 2);
        assert_eq!(list_orphan_temp_files(&dir).unwrap().len(), 3);
        let removed = store.cleanup().unwrap();
        assert_eq!(removed.len(), 2);
        assert!(other.part_path(0).exists());
        assert!(dir.join("keep.txt").exists());
        // Unsafe session ids rejected (path traversal).
        assert!(TempChunkStore::new(dir.clone(), "../evil").is_err());
        assert!(TempChunkStore::new(dir.clone(), "").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
