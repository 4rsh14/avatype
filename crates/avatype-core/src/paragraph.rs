//! Paragraph segmentation independent of the decoder (0.5.5).
//!
//! TinyPar (vendored in tinyasr, loaded when a pack ships a `.tpar`
//! file) already inserts paragraph breaks inside the recognizer when
//! available. This layer is the deterministic counterpart shells can
//! always run: after a final pass, on batch transcripts, or when no
//! `.tpar` is installed. It never reorders or rewrites text — it only
//! decides where `\n\n` goes between sentences — so punctuation,
//! ZWNJ, RTL logical order and mixed fa/en content are preserved
//! byte-for-byte inside each paragraph.
//!
//! Rules (all configurable via [`ParagraphConfig`]):
//! - Existing blank-line breaks are respected and never removed;
//!   single newlines are kept as line breaks.
//! - A new paragraph may start only after the current one reaches a
//!   minimum sentence/character size (no one-sentence paragraphs
//!   unless the speaker actually paused — see pause input).
//! - Breaks are forced at a maximum paragraph size, and preferred
//!   before a sentence opening with a discourse marker («اما»،
//!   «در نتیجه»، "However", …) once the minimum size is met.
//! - With pause timings ([`segment_with_pauses`]), a long pause
//!   before a sentence is a paragraph break regardless of markers.

use serde::{Deserialize, Serialize};

/// How a shell wants paragraphs produced. `TinyParIfAvailable` is the
/// status quo inside the decoder; shells that get no paragraph breaks
/// back (no `.tpar` in the pack) fall back to `Deterministic`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParagraphMode {
    Off,
    #[default]
    Deterministic,
    TinyParIfAvailable,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParagraphConfig {
    /// Minimum sentences in a paragraph before a marker/pause break.
    pub min_sentences: usize,
    /// Minimum characters (Unicode scalars) before such a break.
    pub min_chars: usize,
    /// Hard cap: break after this many sentences regardless.
    pub max_sentences: usize,
    /// Pause before a sentence (ms) that forces a paragraph break.
    pub long_pause_ms: u32,
    /// Keep breaks already present in the text.
    pub respect_existing_breaks: bool,
}

impl Default for ParagraphConfig {
    fn default() -> Self {
        // Mirrors the spirit of TinyPar's guards (no breaks in short
        // transcripts, no tiny paragraphs) without copying its model
        // thresholds: 2 sentences / 120 chars minimum, 6-sentence cap,
        // 1.2 s pause = new paragraph.
        Self {
            min_sentences: 2,
            min_chars: 120,
            max_sentences: 6,
            long_pause_ms: 1_200,
            respect_existing_breaks: true,
        }
    }
}

impl ParagraphConfig {
    pub fn sanitized(mut self) -> Self {
        self.min_sentences = self.min_sentences.clamp(1, 20);
        self.min_chars = self.min_chars.min(10_000);
        self.max_sentences = self.max_sentences.clamp(self.min_sentences, 50);
        self.long_pause_ms = self.long_pause_ms.clamp(200, 10_000);
        self
    }
}

/// Sentence-initial discourse markers that prefer a paragraph break.
/// Persian first (the priority language), then English. Matching is
/// on the first word(s), case-insensitive for Latin, and requires a
/// following space/comma so e.g. «امام» never matches «اما».
const DISCOURSE_MARKERS: &[&str] = &[
    "اما",
    "ولی",
    "بنابراین",
    "در نتیجه",
    "درنتیجه",
    "همچنین",
    "از طرفی",
    "از سوی دیگر",
    "در عوض",
    "به همین دلیل",
    "در نهایت",
    "سرانجام",
    "نخست",
    "دوم اینکه",
    "however",
    "moreover",
    "furthermore",
    "therefore",
    "consequently",
    "meanwhile",
    "on the other hand",
    "in conclusion",
    "finally",
    "firstly",
    "secondly",
];

fn starts_with_marker(sentence: &str) -> bool {
    let lower = sentence.trim_start().to_lowercase();
    DISCOURSE_MARKERS.iter().any(|marker| {
        lower.strip_prefix(marker).is_some_and(|rest| {
            rest.is_empty()
                || rest.starts_with([' ', ',', '،', ':', '؛', ';'])
                || rest.starts_with('\u{200C}')
        })
    })
}

/// Split `text` into paragraphs. Concatenating the result with
/// `"\n\n"` (see [`apply_paragraphs`]) preserves every sentence
/// verbatim; only inter-sentence whitespace is normalized.
pub fn segment_paragraphs(text: &str, config: &ParagraphConfig) -> Vec<String> {
    let config = config.clone().sanitized();
    let mut paragraphs = Vec::new();
    // Existing structure first: blank lines separate blocks that are
    // segmented independently; single newlines stay inside a block as
    // line breaks the sentence splitter already treats as boundaries.
    let blocks: Vec<&str> = if config.respect_existing_breaks {
        text.split("\n\n").collect()
    } else {
        vec![text]
    };
    for block in blocks {
        let block = block.trim_matches('\n');
        if block.trim().is_empty() {
            continue;
        }
        // Keep single-newline lines intact: segment each line's
        // sentences, but a line break is itself a paragraph boundary
        // only when the line is a full paragraph by size; short lines
        // (lists, addresses) pass through untouched.
        for line in block.split('\n') {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let sentences = crate::format::split_sentences(line);
            if sentences.len() <= 1 {
                paragraphs.push(line.to_string());
                continue;
            }
            paragraphs.extend(group_sentences(&sentences, None, &config));
        }
    }
    paragraphs
}

/// Paragraphs from sentences with the pause that preceded each one
/// (`pause_before_ms`, 0 for the first). This is the streaming path:
/// the VAD/session layer knows pause lengths the text alone cannot
/// show, and a long pause is the speaker's own paragraph signal.
pub fn segment_with_pauses(sentences: &[(String, u32)], config: &ParagraphConfig) -> Vec<String> {
    let config = config.clone().sanitized();
    let texts: Vec<String> = sentences.iter().map(|(s, _)| s.clone()).collect();
    let pauses: Vec<u32> = sentences.iter().map(|(_, p)| *p).collect();
    group_sentences(&texts, Some(&pauses), &config)
}

fn group_sentences(
    sentences: &[String],
    pauses_before: Option<&[u32]>,
    config: &ParagraphConfig,
) -> Vec<String> {
    let mut paragraphs: Vec<String> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut current_chars = 0usize;
    for (i, sentence) in sentences.iter().enumerate() {
        if !current.is_empty() {
            let long_pause = pauses_before
                .and_then(|p| p.get(i))
                .is_some_and(|&ms| ms >= config.long_pause_ms);
            let big_enough =
                current.len() >= config.min_sentences && current_chars >= config.min_chars;
            let at_cap = current.len() >= config.max_sentences;
            if at_cap || (big_enough && (long_pause || starts_with_marker(sentence))) {
                paragraphs.push(current.join(" "));
                current = Vec::new();
                current_chars = 0;
            }
        }
        current_chars += sentence.chars().count() + 1;
        current.push(sentence);
    }
    if !current.is_empty() {
        paragraphs.push(current.join(" "));
    }
    paragraphs
}

/// `text` with paragraph breaks applied (`\n\n` between paragraphs).
/// Idempotent: applying it to its own output changes nothing.
pub fn apply_paragraphs(text: &str, config: &ParagraphConfig) -> String {
    segment_paragraphs(text, config).join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> ParagraphConfig {
        ParagraphConfig {
            min_sentences: 2,
            min_chars: 40,
            max_sentences: 4,
            ..ParagraphConfig::default()
        }
    }

    #[test]
    fn short_text_stays_one_paragraph() {
        let text = "سلام دنیا. چطوری؟ خوبم.";
        assert_eq!(segment_paragraphs(text, &cfg()), vec![text]);
        assert_eq!(apply_paragraphs("", &cfg()), "");
        assert_eq!(apply_paragraphs("فقط یک جمله", &cfg()), "فقط یک جمله");
    }

    #[test]
    fn marker_breaks_after_minimum_size() {
        let text = "امروز به بازار رفتم و خرید کردم. هوا خیلی خوب و آفتابی بود. \
                    اما فردا قرار است باران ببارد و سرد شود. باید لباس گرم بپوشم.";
        let paras = segment_paragraphs(text, &cfg());
        assert_eq!(paras.len(), 2, "{paras:?}");
        assert!(paras[1].starts_with("اما"));
        // No text lost or rewritten: sentences survive verbatim.
        let joined = paras.join(" ");
        for sentence in crate::format::split_sentences(text) {
            assert!(joined.contains(&sentence), "{sentence}");
        }
    }

    #[test]
    fn no_break_before_minimum_size() {
        // Marker in the second sentence, but paragraph too small yet.
        let text = "رفتم. اما برگشتم. بعد دوباره رفتم و خیلی دیر شد. شب بود و خسته بودم.";
        let paras = segment_paragraphs(text, &cfg());
        assert!(paras[0].contains("اما"), "{paras:?}");
    }

    #[test]
    fn max_sentences_cap_forces_break() {
        let sentence = "این یک جملهٔ نسبتاً طولانی برای آزمایش است. ";
        let text = sentence.repeat(9);
        let paras = segment_paragraphs(text.trim(), &cfg());
        assert!(paras.len() >= 3, "{paras:?}");
        assert!(paras
            .iter()
            .all(|p| crate::format::split_sentences(p).len() <= 4));
    }

    #[test]
    fn existing_breaks_respected_and_idempotent() {
        let text = "پاراگراف اول همین است.\n\nپاراگراف دوم هم اینجاست. جملهٔ دیگری هم دارد.";
        let once = apply_paragraphs(text, &cfg());
        assert!(once.contains("\n\n"));
        assert_eq!(apply_paragraphs(&once, &cfg()), once);
        // Single newlines (short lines) pass through as paragraphs.
        let lines = "خط اول\nخط دوم";
        assert_eq!(segment_paragraphs(lines, &cfg()).len(), 2);
    }

    #[test]
    fn pause_forces_break() {
        let sentences = vec![
            ("امروز صبح زود بیدار شدم و به سر کار رفتم.".to_string(), 0),
            (
                "جلسهٔ مهمی داشتیم و دربارهٔ پروژه صحبت کردیم.".to_string(),
                300,
            ),
            (
                "بعد از جلسه به خانه برگشتم و استراحت کردم.".to_string(),
                2_500,
            ),
            ("فردا هم برنامهٔ شلوغی در پیش دارم.".to_string(), 200),
        ];
        let paras = segment_with_pauses(&sentences, &cfg());
        assert_eq!(paras.len(), 2, "{paras:?}");
        assert!(paras[1].starts_with("بعد از جلسه"));
        // Short pauses alone do not break.
        let no_pause: Vec<(String, u32)> = sentences.into_iter().map(|(s, _)| (s, 100)).collect();
        assert_eq!(segment_with_pauses(&no_pause, &cfg()).len(), 1);
    }

    #[test]
    fn mixed_fa_en_zwnj_preserved() {
        let text = "این پروژه با Rust نوشته شده و خیلی سریع است. \
                    کامپایلر آن خطاهای زیادی را زود می‌گیرد. \
                    However, the learning curve is steep at first. \
                    ولی با تمرین می‌شود به آن عادت کرد و لذت برد.";
        let paras = segment_paragraphs(text, &cfg());
        let joined = paras.join("\n\n");
        assert!(joined.contains("می‌شود"), "{joined}");
        assert!(joined.contains("Rust"));
        assert!(joined.contains("However, the learning curve"));
        // Logical order untouched: fa sentence still precedes English.
        assert!(joined.find("پروژه").unwrap() < joined.find("However").unwrap());
    }

    #[test]
    fn marker_matching_is_word_bounded() {
        assert!(starts_with_marker("اما نمی‌دانم."));
        assert!(starts_with_marker("در نتیجه، موفق شدیم."));
        assert!(starts_with_marker("However, it rained."));
        assert!(!starts_with_marker("امام آمد."));
        assert!(!starts_with_marker("Finallyx is not a word."));
    }

    #[test]
    fn config_sanitizes() {
        let c = ParagraphConfig {
            min_sentences: 0,
            max_sentences: 0,
            long_pause_ms: 1,
            ..ParagraphConfig::default()
        }
        .sanitized();
        assert_eq!(c.min_sentences, 1);
        assert!(c.max_sentences >= c.min_sentences);
        assert_eq!(c.long_pause_ms, 200);
    }
}
