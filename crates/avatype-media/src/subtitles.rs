//! Subtitle engine: integer-millisecond cue model, configurable
//! segmentation from word timings, SRT/WebVTT/TXT/JSON export and parsing.
//!
//! This module is deliberately dependency-light (serde only) and free of
//! filesystem/process access so it stays WASM-compatible; the browser
//! edition can reuse it unchanged (see docs/en/wasm-investigation.md).
//! The cue model carries speaker/formatting fields so an ASS/SSA writer
//! can be added later without a schema change.

use serde::{Deserialize, Serialize};

use crate::error::{MediaError, Result};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    pub id: u64,
    pub start_ms: u64,
    pub end_ms: u64,
    pub original: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translated: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    /// ASS-ready styling hook (style name); ignored by SRT/VTT writers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}

impl Cue {
    pub fn duration_ms(&self) -> u64 {
        self.end_ms.saturating_sub(self.start_ms)
    }
    /// Display text: translated when present and requested, else original.
    pub fn text(&self, prefer_translated: bool) -> &str {
        if prefer_translated {
            if let Some(t) = &self.translated {
                if !t.trim().is_empty() {
                    return t;
                }
            }
        }
        &self.original
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SubtitleDocument {
    pub language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translated_language: Option<String>,
    pub cues: Vec<Cue>,
}

impl SubtitleDocument {
    pub fn validate(&self) -> Result<()> {
        let mut prev_end = 0u64;
        let mut ids = std::collections::HashSet::new();
        for cue in &self.cues {
            if cue.end_ms <= cue.start_ms {
                return Err(MediaError::InvalidArgument(format!(
                    "cue {} end_ms {} <= start_ms {}",
                    cue.id, cue.end_ms, cue.start_ms
                )));
            }
            if cue.start_ms < prev_end {
                return Err(MediaError::InvalidArgument(format!(
                    "cue {} overlaps previous cue (start {} < prev end {})",
                    cue.id, cue.start_ms, prev_end
                )));
            }
            if !ids.insert(cue.id) {
                return Err(MediaError::InvalidArgument(format!(
                    "duplicate cue id {}",
                    cue.id
                )));
            }
            prev_end = cue.end_ms;
        }
        Ok(())
    }
}

/// One timed word fed to segmentation (from TinyASR word timings).
#[derive(Clone, Debug, PartialEq)]
pub struct TimedWord {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
    /// Written without a space before it (punctuation attachment).
    pub join: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    General,
    Movie,
    Education,
    ShortForm,
}

impl Profile {
    pub fn parse(s: &str) -> Result<Profile> {
        match s {
            "general" => Ok(Profile::General),
            "movie" => Ok(Profile::Movie),
            "education" => Ok(Profile::Education),
            "short_form" | "short-form" | "shortform" => Ok(Profile::ShortForm),
            other => Err(MediaError::InvalidArgument(format!(
                "unknown subtitle profile {other:?} (general|movie|education|short_form)"
            ))),
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Profile::General => "general",
            Profile::Movie => "movie",
            Profile::Education => "education",
            Profile::ShortForm => "short_form",
        }
    }
    pub fn config(&self) -> SegmentationConfig {
        match self {
            Profile::General => SegmentationConfig {
                max_chars_per_line: 42,
                max_lines: 2,
                max_duration_ms: 6_000,
                min_duration_ms: 900,
                max_cps: 20.0,
                silence_gap_ms: 700,
                break_on_sentence: true,
            },
            Profile::Movie => SegmentationConfig {
                max_chars_per_line: 42,
                max_lines: 2,
                max_duration_ms: 7_000,
                min_duration_ms: 1_000,
                max_cps: 17.0,
                silence_gap_ms: 600,
                break_on_sentence: true,
            },
            Profile::Education => SegmentationConfig {
                max_chars_per_line: 48,
                max_lines: 2,
                max_duration_ms: 8_000,
                min_duration_ms: 1_200,
                max_cps: 15.0,
                silence_gap_ms: 900,
                break_on_sentence: true,
            },
            Profile::ShortForm => SegmentationConfig {
                max_chars_per_line: 28,
                max_lines: 2,
                max_duration_ms: 3_500,
                min_duration_ms: 600,
                max_cps: 24.0,
                silence_gap_ms: 450,
                break_on_sentence: true,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SegmentationConfig {
    pub max_chars_per_line: usize,
    pub max_lines: usize,
    pub max_duration_ms: u64,
    pub min_duration_ms: u64,
    /// Max characters per second (reading speed).
    pub max_cps: f64,
    /// Silence gap that forces a cue break.
    pub silence_gap_ms: u64,
    pub break_on_sentence: bool,
}

fn ends_sentence(text: &str) -> bool {
    let t = text.trim_end();
    t.ends_with(['.', '!', '?', '…', '؟', '۔'])
        || t.ends_with(".\"")
        || t.ends_with("!\"")
        || t.ends_with("?\"")
        || t.ends_with(".)")
}

fn phrase_break(text: &str) -> bool {
    let t = text.trim_end();
    t.ends_with([',', ';', ':', '،', '؛', '—', '–'])
}

fn join_words(words: &[TimedWord]) -> String {
    let mut out = String::new();
    for w in words {
        if !out.is_empty() && !w.join {
            out.push(' ');
        }
        out.push_str(&w.text);
    }
    out.trim().to_string()
}

/// Segment timed words into cues. Breaks on sentence ends, silence gaps,
/// line-length/line-count, max duration and CPS; never overlaps cues and
/// extends short cues toward `min_duration_ms` without crossing the next
/// cue's start.
pub fn segment(words: &[TimedWord], cfg: &SegmentationConfig) -> Vec<Cue> {
    // Recognizer word times are not guaranteed ordered (parallel
    // segments, recovery merge); cue building must not depend on
    // input order or fail validation on out-of-order words.
    let mut words: Vec<&TimedWord> = words.iter().filter(|w| !w.text.trim().is_empty()).collect();
    words.sort_by_key(|w| (w.start_ms, w.end_ms));
    if words.is_empty() {
        return Vec::new();
    }
    let max_chars = cfg.max_chars_per_line * cfg.max_lines.max(1);
    let mut cues: Vec<Cue> = Vec::new();
    let mut cur: Vec<&TimedWord> = Vec::new();

    let flush = |cur: &mut Vec<&TimedWord>, cues: &mut Vec<Cue>| {
        if cur.is_empty() {
            return;
        }
        let start = cur.first().unwrap().start_ms;
        // Cue end is the latest word end, not the last word's: a
        // long word can outlast the words after it.
        let mut end = cur
            .iter()
            .map(|w| w.end_ms)
            .max()
            .unwrap_or(start)
            .max(start + 1);
        if end - start < cfg.min_duration_ms {
            end = start + cfg.min_duration_ms;
        }
        cues.push(Cue {
            id: cues.len() as u64 + 1,
            start_ms: start,
            end_ms: end,
            original: join_words(&cur.iter().map(|w| (*w).clone()).collect::<Vec<_>>()),
            translated: None,
            speaker: None,
            style: None,
        });
        cur.clear();
    };

    for (i, w) in words.iter().enumerate() {
        if !cur.is_empty() {
            let prev = cur.last().unwrap();
            let gap = w.start_ms.saturating_sub(prev.end_ms);
            let cur_text_len = join_words(&cur.iter().map(|x| (*x).clone()).collect::<Vec<_>>())
                .chars()
                .count();
            let would_len = cur_text_len + 1 + w.text.chars().count();
            let start = cur.first().unwrap().start_ms;
            let duration = w.end_ms.saturating_sub(start);
            let cps = would_len as f64 / (duration.max(1) as f64 / 1000.0);
            let sentence_break = cfg.break_on_sentence && ends_sentence(&prev.text);
            let hard = gap >= cfg.silence_gap_ms
                || sentence_break
                || would_len > max_chars
                || duration > cfg.max_duration_ms;
            // Soft break: reading speed too high and we are at a phrase
            // boundary (or the cue is already long enough to stand alone).
            let soft = cps > cfg.max_cps
                && (phrase_break(&prev.text) || prev.end_ms - start >= cfg.min_duration_ms);
            if hard || soft {
                flush(&mut cur, &mut cues);
            }
        }
        cur.push(w);
        let _ = i;
    }
    flush(&mut cur, &mut cues);

    // Post-merge implausibly short cues into the next cue when the
    // gap is small and the merged cue still fits the profile caps:
    // a 200 ms flash cue is unreadable, and merging preserves all
    // recognized content (nothing is deleted).
    let mut merged: Vec<Cue> = Vec::with_capacity(cues.len());
    for cue in cues {
        if let Some(prev) = merged.last_mut() {
            let prev: &mut Cue = prev;
            let gap = cue.start_ms.saturating_sub(prev.end_ms);
            let combined_chars = prev.original.chars().count() + 1 + cue.original.chars().count();
            if prev.duration_ms() < cfg.min_duration_ms
                && gap < cfg.silence_gap_ms
                && combined_chars <= max_chars
                && cue.end_ms.saturating_sub(prev.start_ms) <= cfg.max_duration_ms
            {
                if !prev.original.is_empty() {
                    prev.original.push(' ');
                }
                prev.original.push_str(&cue.original);
                prev.end_ms = cue.end_ms.max(prev.end_ms);
                continue;
            }
        }
        merged.push(cue);
    }
    let mut cues = merged;
    // Remove overlaps created by min-duration extension.
    for i in 0..cues.len().saturating_sub(1) {
        if cues[i].end_ms > cues[i + 1].start_ms {
            cues[i].end_ms = cues[i + 1].start_ms.max(cues[i].start_ms + 1);
        }
    }
    for (i, cue) in cues.iter_mut().enumerate() {
        cue.id = i as u64 + 1;
    }
    cues
}

/// Wrap cue text into at most `max_lines` lines of `max_chars` where
/// possible (word-boundary wrap; a single over-long word stays whole).
pub fn wrap_lines(text: &str, max_chars: usize, max_lines: usize) -> String {
    if max_chars == 0 || text.chars().count() <= max_chars {
        return text.to_string();
    }
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let cand_len = if line.is_empty() {
            word.chars().count()
        } else {
            line.chars().count() + 1 + word.chars().count()
        };
        if cand_len > max_chars && !line.is_empty() && lines.len() + 1 < max_lines.max(1) {
            lines.push(std::mem::take(&mut line));
            line = word.to_string();
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines.join("\n")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubtitleFormat {
    Srt,
    Vtt,
    Txt,
    Json,
}

impl SubtitleFormat {
    pub fn parse(s: &str) -> Result<SubtitleFormat> {
        match s.to_ascii_lowercase().as_str() {
            "srt" => Ok(SubtitleFormat::Srt),
            "vtt" | "webvtt" => Ok(SubtitleFormat::Vtt),
            "txt" | "text" => Ok(SubtitleFormat::Txt),
            "json" => Ok(SubtitleFormat::Json),
            other => Err(MediaError::UnsupportedFormat(format!(
                "unsupported subtitle format {other:?} (srt|vtt|txt|json; ass/ssa planned)"
            ))),
        }
    }
    pub fn extension(&self) -> &'static str {
        match self {
            SubtitleFormat::Srt => "srt",
            SubtitleFormat::Vtt => "vtt",
            SubtitleFormat::Txt => "txt",
            SubtitleFormat::Json => "json",
        }
    }
}

pub fn format_timestamp(ms: u64, vtt: bool) -> String {
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1000;
    let milli = ms % 1000;
    let sep = if vtt { '.' } else { ',' };
    format!("{h:02}:{m:02}:{s:02}{sep}{milli:03}")
}

pub fn parse_timestamp(s: &str) -> Result<u64> {
    let s = s.trim().replace(',', ".");
    let (hms, milli) = match s.split_once('.') {
        Some((a, b)) => {
            let mut b = b.to_string();
            while b.len() < 3 {
                b.push('0');
            }
            b.truncate(3);
            (
                a.to_string(),
                b.parse::<u64>().map_err(|_| bad_ts(s.clone()))?,
            )
        }
        None => (s.clone(), 0),
    };
    let parts: Vec<&str> = hms.split(':').collect();
    let nums: Vec<u64> = parts
        .iter()
        .map(|p| p.parse::<u64>().map_err(|_| bad_ts(s.clone())))
        .collect::<Result<Vec<_>>>()?;
    let secs = match nums.as_slice() {
        [h, m, sec] => h * 3600 + m * 60 + sec,
        [m, sec] => m * 60 + sec,
        _ => return Err(bad_ts(s)),
    };
    Ok(secs * 1000 + milli)
}

fn bad_ts(s: String) -> MediaError {
    MediaError::InvalidArgument(format!("invalid subtitle timestamp {s:?}"))
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ExportOptions {
    pub bilingual: bool,
    pub prefer_translated: bool,
    pub wrap_chars: usize,
    pub wrap_lines: usize,
}

fn cue_export_text(cue: &Cue, opts: &ExportOptions) -> String {
    let speaker_prefix = cue
        .speaker
        .as_ref()
        .map(|s| format!("{s}: "))
        .unwrap_or_default();
    let body = if opts.bilingual {
        match &cue.translated {
            Some(t) if !t.trim().is_empty() => format!("{}\n{}", cue.original, t),
            _ => cue.original.clone(),
        }
    } else {
        cue.text(opts.prefer_translated).to_string()
    };
    let wrapped = if opts.wrap_chars > 0 && !opts.bilingual {
        wrap_lines(&body, opts.wrap_chars, opts.wrap_lines.max(1))
    } else {
        body
    };
    format!("{speaker_prefix}{wrapped}")
}

pub fn export(
    doc: &SubtitleDocument,
    format: SubtitleFormat,
    opts: &ExportOptions,
) -> Result<String> {
    doc.validate()?;
    Ok(match format {
        SubtitleFormat::Srt => {
            let mut out = String::new();
            for (i, cue) in doc.cues.iter().enumerate() {
                out.push_str(&format!(
                    "{}\n{} --> {}\n{}\n\n",
                    i + 1,
                    format_timestamp(cue.start_ms, false),
                    format_timestamp(cue.end_ms, false),
                    cue_export_text(cue, opts)
                ));
            }
            out
        }
        SubtitleFormat::Vtt => {
            let mut out = String::from("WEBVTT\n\n");
            for cue in &doc.cues {
                out.push_str(&format!(
                    "{} --> {}\n{}\n\n",
                    format_timestamp(cue.start_ms, true),
                    format_timestamp(cue.end_ms, true),
                    cue_export_text(cue, opts)
                ));
            }
            out
        }
        SubtitleFormat::Txt => doc
            .cues
            .iter()
            .map(|c| cue_export_text(cue_plain(c), opts))
            .collect::<Vec<_>>()
            .join("\n"),
        SubtitleFormat::Json => serde_json::to_string_pretty(doc)?,
    })
}

fn cue_plain(c: &Cue) -> &Cue {
    c
}

pub fn parse(content: &str, format: SubtitleFormat, language: &str) -> Result<SubtitleDocument> {
    match format {
        SubtitleFormat::Json => {
            let doc: SubtitleDocument = serde_json::from_str(content)?;
            doc.validate()?;
            Ok(doc)
        }
        SubtitleFormat::Srt | SubtitleFormat::Vtt => parse_timed(content, language),
        SubtitleFormat::Txt => Err(MediaError::UnsupportedFormat(
            "plain TXT has no timestamps and cannot be parsed into cues".into(),
        )),
    }
}

fn parse_timed(content: &str, language: &str) -> Result<SubtitleDocument> {
    let normalized = content.replace("\r\n", "\n").replace('\r', "\n");
    let mut cues = Vec::new();
    for block in normalized.split("\n\n") {
        let block = block.trim();
        if block.is_empty() || block == "WEBVTT" || block.starts_with("WEBVTT\n") {
            continue;
        }
        if block.starts_with("NOTE") || block.starts_with("STYLE") || block.starts_with("REGION") {
            continue;
        }
        let mut lines = block.lines();
        let mut timing = None;
        let mut text_lines: Vec<&str> = Vec::new();
        for line in &mut lines {
            if line.contains("-->") {
                timing = Some(line.to_string());
                text_lines = lines.collect();
                break;
            }
            // SRT index line or VTT cue identifier: skip.
        }
        let Some(timing) = timing else { continue };
        let (a, b) = timing
            .split_once("-->")
            .ok_or_else(|| MediaError::InvalidArgument(format!("bad timing line {timing:?}")))?;
        let start_ms = parse_timestamp(a)?;
        // VTT timing may carry cue settings after the end time.
        let end_token = b.split_whitespace().next().unwrap_or("");
        let end_ms = parse_timestamp(end_token)?;
        let text = text_lines.join("\n").trim().to_string();
        if text.is_empty() {
            continue;
        }
        cues.push(Cue {
            id: cues.len() as u64 + 1,
            start_ms,
            end_ms,
            original: text,
            translated: None,
            speaker: None,
            style: None,
        });
    }
    if cues.is_empty() {
        return Err(MediaError::InvalidArgument(
            "no subtitle cues found in input".into(),
        ));
    }
    let doc = SubtitleDocument {
        language: language.to_string(),
        translated_language: None,
        cues,
    };
    doc.validate()?;
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(text: &str, start: u64, end: u64) -> TimedWord {
        TimedWord {
            text: text.into(),
            start_ms: start,
            end_ms: end,
            join: false,
        }
    }

    #[test]
    fn segments_on_sentence_and_silence() {
        let words = vec![
            w("Hello", 0, 400),
            w("world.", 450, 900),
            w("Next", 3000, 3400),
            w("sentence", 3450, 3900),
        ];
        let cues = segment(&words, &Profile::General.config());
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].original, "Hello world.");
        assert!(cues[0].end_ms <= cues[1].start_ms);
    }

    #[test]
    fn persian_rtl_and_mixed_fa_en_round_trip() {
        let doc = SubtitleDocument {
            language: "fa".into(),
            translated_language: Some("en".into()),
            cues: vec![
                Cue {
                    id: 1,
                    start_ms: 0,
                    end_ms: 2000,
                    original: "سلام دنیا، این یک تست است.".into(),
                    translated: Some("Hello world, this is a test.".into()),
                    speaker: None,
                    style: None,
                },
                Cue {
                    id: 2,
                    start_ms: 2500,
                    end_ms: 4500,
                    original: "می‌خواهم AvaType را امتحان کنم".into(),
                    translated: None,
                    speaker: Some("عرشیا".into()),
                    style: None,
                },
            ],
        };
        let srt = export(&doc, SubtitleFormat::Srt, &ExportOptions::default()).unwrap();
        assert!(srt.contains("00:00:00,000 --> 00:00:02,000"));
        assert!(srt.contains("سلام دنیا"));
        let parsed = parse(&srt, SubtitleFormat::Srt, "fa").unwrap();
        assert_eq!(parsed.cues.len(), 2);
        assert_eq!(parsed.cues[1].start_ms, 2500);
        let vtt = export(
            &doc,
            SubtitleFormat::Vtt,
            &ExportOptions {
                bilingual: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(vtt.starts_with("WEBVTT"));
        assert!(vtt.contains("Hello world"));
        let json = export(&doc, SubtitleFormat::Json, &ExportOptions::default()).unwrap();
        let back = parse(&json, SubtitleFormat::Json, "fa").unwrap();
        assert_eq!(
            back.cues[0].translated.as_deref(),
            Some("Hello world, this is a test.")
        );
    }

    #[test]
    fn timestamps_and_overlap_validation() {
        assert_eq!(parse_timestamp("01:02:03,456").unwrap(), 3_723_456);
        assert_eq!(parse_timestamp("02:03.5").unwrap(), 123_500);
        assert_eq!(format_timestamp(3_723_456, true), "01:02:03.456");
        let bad = SubtitleDocument {
            language: "en".into(),
            translated_language: None,
            cues: vec![
                Cue {
                    id: 1,
                    start_ms: 0,
                    end_ms: 2000,
                    original: "a".into(),
                    translated: None,
                    speaker: None,
                    style: None,
                },
                Cue {
                    id: 2,
                    start_ms: 1000,
                    end_ms: 3000,
                    original: "b".into(),
                    translated: None,
                    speaker: None,
                    style: None,
                },
            ],
        };
        assert!(bad.validate().is_err());
    }

    #[test]
    fn segment_sorts_words_and_merges_flash_cues() {
        let cfg = Profile::General.config();
        // Out-of-order words, one long word outlasting the next,
        // and a flash cue that must merge instead of flashing.
        let words = vec![
            TimedWord {
                text: "world.".into(),
                start_ms: 900,
                end_ms: 1400,
                join: false,
            },
            TimedWord {
                text: "hello".into(),
                start_ms: 0,
                end_ms: 2000,
                join: false,
            },
            TimedWord {
                text: "again".into(),
                start_ms: 1600,
                end_ms: 1900,
                join: false,
            },
            TimedWord {
                text: "now.".into(),
                start_ms: 2100,
                end_ms: 2400,
                join: false,
            },
        ];
        let cues = segment(&words, &cfg);
        assert!(cues.iter().all(|c| c.end_ms > c.start_ms), "{cues:?}");
        assert!(
            cues.windows(2).all(|w| w[0].end_ms <= w[1].start_ms),
            "{cues:?}"
        );
        let text: Vec<&str> = cues.iter().map(|c| c.original.as_str()).collect();
        assert!(text.join(" ").contains("hello"), "{text:?}");
        assert!(text.join(" ").contains("now."), "{text:?}");
        // No cue is a sub-minimum flash when a merge was possible.
        assert!(
            cues.iter()
                .all(|c| c.duration_ms() >= cfg.min_duration_ms || cues.len() == 1),
            "{cues:?}"
        );
    }

    #[test]
    fn short_form_profile_breaks_earlier() {
        let words: Vec<TimedWord> = (0..20).map(|i| w("word", i * 300, i * 300 + 250)).collect();
        let general = segment(&words, &Profile::General.config());
        let short = segment(&words, &Profile::ShortForm.config());
        assert!(short.len() >= general.len());
        assert!(short.iter().all(|c| c.duration_ms() <= 3_500 + 600));
    }
}
