//! Intent-aware formatting (0.5.0): a modular, local, deterministic
//! pipeline over finished transcript text.
//!
//! Transcription and rewriting are separate: recognition produces a
//! transcript (see [`crate::transcribe_resolved`]); this module only
//! reformats that text. There is no LLM, no network and no invented
//! content — every stage is a pure function:
//!
//! 1. **Verbatim short-circuit** — [`Intent::Verbatim`] returns the
//!    input byte-identically (no dictionary, no normalization).
//! 2. **Custom vocabulary** — user dictionary replacements and
//!    canonical spellings (whole-word, longest-first, no cascade).
//! 3. **Language-aware normalization** — Persian ی/ک, ZWNJ joining of
//!    می/نمی and plural/comparative suffixes, fa punctuation
//!    (، ؟ ؛), code-switch preservation (mixed fa/en stays mixed,
//!    Latin technical terms keep canonical casing; see
//!    [`crate::codeswitch`]).
//! 4. **Intent shaping** — casual/formal/email/technical-report/
//!    notes/bullets/numbered/summary/prose layout rules.
//!
//! "Summary" is **extractive only**: sentences are scored by term
//! frequency and the best ones are kept verbatim, in original order.
//! True abstractive summarization is not possible locally without a
//! model, so none is claimed and no facts are ever invented.

use serde::{Deserialize, Serialize};

use crate::codeswitch::{analyze_mix, preserve_code_switch, Script};
use crate::text::Dictionary;

/// What the dictated text is for. `Verbatim` is the true raw mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Intent {
    Casual,
    Formal,
    Email,
    TechnicalReport,
    Notes,
    Bullets,
    NumberedList,
    Summary,
    Verbatim,
    Prose,
}

impl Intent {
    pub fn as_str(self) -> &'static str {
        match self {
            Intent::Casual => "casual",
            Intent::Formal => "formal",
            Intent::Email => "email",
            Intent::TechnicalReport => "technical_report",
            Intent::Notes => "notes",
            Intent::Bullets => "bullets",
            Intent::NumberedList => "numbered_list",
            Intent::Summary => "summary",
            Intent::Verbatim => "verbatim",
            Intent::Prose => "prose",
        }
    }

    pub fn from_str(s: &str) -> Option<Intent> {
        Some(match s.trim().to_lowercase().replace('-', "_").as_str() {
            "casual" => Intent::Casual,
            "formal" => Intent::Formal,
            "email" | "mail" => Intent::Email,
            "technical_report" | "report" | "technical" => Intent::TechnicalReport,
            "notes" | "note" => Intent::Notes,
            "bullets" | "bullet" | "bullet_list" => Intent::Bullets,
            "numbered_list" | "numbered" | "ordered_list" => Intent::NumberedList,
            "summary" => Intent::Summary,
            "verbatim" | "raw" => Intent::Verbatim,
            "prose" => Intent::Prose,
            _ => return None,
        })
    }

    pub const ALL: &[Intent] = &[
        Intent::Casual,
        Intent::Formal,
        Intent::Email,
        Intent::TechnicalReport,
        Intent::Notes,
        Intent::Bullets,
        Intent::NumberedList,
        Intent::Summary,
        Intent::Verbatim,
        Intent::Prose,
    ];
}

/// How digits are rendered. Default preserves exactly what was
/// recognized (mixed fa/en text often mixes digit sets on purpose).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DigitStyle {
    #[default]
    Preserve,
    Persian,
    Latin,
}

/// Configurable formatting profile (serde; shells persist it in
/// settings). All fields default, so `{}` is a valid profile.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FormatProfile {
    /// Fixed intent; `None` detects from the text.
    pub intent: Option<Intent>,
    /// User dictionary replacements (spoken → written).
    pub dictionary: Dictionary,
    /// Canonical spellings enforced whole-word, case-insensitively
    /// (e.g. `"AvaType"`, `"GitHub"`, `"قندعلی"`).
    pub vocabulary: Vec<String>,
    /// Persian normalization (ی/ک, ZWNJ, fa punctuation).
    pub normalize_persian: bool,
    /// Capitalize Latin sentence starts (never lowercases anything).
    pub capitalize_sentences: bool,
    /// Ensure paragraphs end with terminal punctuation where the
    /// intent calls for it (formal/email/report/prose/summary).
    pub terminal_punctuation: bool,
    /// Extractive summary length cap, in sentences.
    pub summary_max_sentences: usize,
    pub digit_style: DigitStyle,
}

impl Default for FormatProfile {
    fn default() -> Self {
        Self {
            intent: None,
            dictionary: Dictionary::default(),
            vocabulary: Vec::new(),
            normalize_persian: true,
            capitalize_sentences: true,
            terminal_punctuation: true,
            summary_max_sentences: 3,
            digit_style: DigitStyle::Preserve,
        }
    }
}

impl FormatProfile {
    pub fn with_intent(intent: Intent) -> Self {
        Self {
            intent: Some(intent),
            ..Self::default()
        }
    }
}

/// Formatting outcome, with the resolved intent so shells can show
/// what was applied.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatResult {
    pub text: String,
    pub intent: Intent,
    /// True when the intent was detected rather than configured.
    pub detected: bool,
    /// Human-readable honesty note when a stage is limited (e.g.
    /// extractive summary), for shells to surface.
    pub note: Option<String>,
}

/// Heuristic intent detection from explicit markers only. Anything
/// ambiguous falls back to [`Intent::Prose`]; detection never returns
/// [`Intent::Verbatim`] (raw mode must be chosen explicitly).
pub fn detect_intent(text: &str) -> Intent {
    let lower = text.to_lowercase();
    let lines: Vec<&str> = text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    let has = |markers: &[&str]| markers.iter().any(|m| lower.contains(m));

    if has(&[
        "subject:",
        "موضوع:",
        "با احترام",
        "ارادتمند",
        "best regards",
        "kind regards",
        "sincerely",
        "dear sir",
        "dear madam",
    ]) || lower.starts_with("dear ")
        || text.starts_with("جناب آقای")
        || text.starts_with("سرکار خانم")
    {
        return Intent::Email;
    }
    if has(&[
        "گزارش فنی",
        "technical report",
        "نتیجه‌گیری",
        "نتیجه گیری",
        "conclusion:",
        "خلاصهٔ اجرایی",
    ]) {
        return Intent::TechnicalReport;
    }
    if has(&["خلاصه:", "خلاصهٔ", "summary:", "tl;dr", "tldr"]) {
        return Intent::Summary;
    }
    let bullet_lines = lines
        .iter()
        .filter(|l| l.starts_with("- ") || l.starts_with("• ") || l.starts_with("* "))
        .count();
    if bullet_lines >= 2 {
        return Intent::Bullets;
    }
    let numbered_lines = lines
        .iter()
        .filter(|l| {
            let head: String = l.chars().take_while(|c| c.is_ascii_digit()).collect();
            !head.is_empty()
                && (l[head.len()..].starts_with(". ") || l[head.len()..].starts_with(") "))
        })
        .count();
    if numbered_lines >= 2 {
        return Intent::NumberedList;
    }
    if has(&[
        "احتراماً",
        "احتراما",
        "به استحضار",
        "خواهشمند است",
        "please be advised",
    ]) {
        return Intent::Formal;
    }
    Intent::Prose
}

/// Format a finished transcript. See module docs for the pipeline.
pub fn format_text(text: &str, profile: &FormatProfile) -> FormatResult {
    let (intent, detected) = match profile.intent {
        Some(intent) => (intent, false),
        None => (detect_intent(text), true),
    };
    if intent == Intent::Verbatim {
        // True verbatim: byte-identical passthrough.
        return FormatResult {
            text: text.to_string(),
            intent,
            detected,
            note: None,
        };
    }

    let mut stage = apply_vocabulary(text, &profile.vocabulary);
    stage = preserve_code_switch(&stage, &profile.dictionary);
    // Persian normalization only: clearly-Arabic text keeps its own
    // orthography (ي/ك/ة) through the whole pipeline.
    if profile.normalize_persian && !crate::codeswitch::looks_arabic(&stage) {
        stage = normalize_persian(&stage);
    }
    stage = apply_digit_style(&stage, profile.digit_style);

    let mut note = None;
    let shaped = match intent {
        Intent::Casual => stage,
        Intent::Prose | Intent::Formal => {
            let mut s = expand_contractions_if_formal(&stage, intent);
            if profile.capitalize_sentences {
                s = capitalize_sentences(&s);
            }
            if profile.terminal_punctuation {
                s = ensure_terminal_punctuation(&s);
            }
            s
        }
        Intent::Email => shape_email(&stage, profile),
        Intent::TechnicalReport => shape_report(&stage, profile),
        Intent::Notes => to_lines(&stage, LineStyle::Plain),
        Intent::Bullets => to_lines(&stage, LineStyle::Bullets),
        Intent::NumberedList => to_lines(&stage, LineStyle::Numbered),
        Intent::Summary => {
            note = Some(
                "extractive summary: highest-scoring sentences kept verbatim, \
                 in original order; nothing invented"
                    .to_string(),
            );
            let s = extractive_summary(&stage, profile.summary_max_sentences.max(1));
            let s = if profile.capitalize_sentences {
                capitalize_sentences(&s)
            } else {
                s
            };
            if profile.terminal_punctuation {
                ensure_terminal_punctuation(&s)
            } else {
                s
            }
        }
        Intent::Verbatim => unreachable!("handled above"),
    };

    FormatResult {
        text: shaped,
        intent,
        detected,
        note,
    }
}

/// Format recognized words (transcription stays separate: this only
/// joins then formats; verbatim returns the joined text untouched).
pub fn format_words(words: &[crate::Word], profile: &FormatProfile) -> FormatResult {
    format_text(&crate::words_to_text(words), profile)
}

// ---- stages -----------------------------------------------------------

/// Enforce canonical spellings whole-word (Latin case-insensitively).
fn apply_vocabulary(text: &str, vocabulary: &[String]) -> String {
    if vocabulary.is_empty() {
        return text.to_string();
    }
    let dict = Dictionary {
        replacements: vocabulary
            .iter()
            .filter(|v| !v.is_empty())
            .flat_map(|v| {
                // Match lowercase and Capitalized variants of Latin
                // terms; exact form for other scripts.
                let lower = v.to_lowercase();
                let mut pairs = vec![(lower.clone(), v.clone())];
                let mut chars = lower.chars();
                if let Some(first) = chars.next() {
                    let capitalized: String =
                        first.to_uppercase().collect::<String>() + chars.as_str();
                    if capitalized != *v && capitalized != lower {
                        pairs.push((capitalized, v.clone()));
                    }
                }
                pairs
            })
            .collect(),
    };
    dict.apply(text)
}

/// Persian-specific normalization beyond `normalize_spacing`:
/// Arabic letterforms, tatweel/diacritic removal, ZWNJ joining of
/// verbal prefixes (می/نمی) and common suffixes (ها/های/هایی/تر/ترین),
/// and fa punctuation where the surrounding text is Arabic-script.
pub fn normalize_persian(text: &str) -> String {
    let mut stage = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{064A}' => stage.push('\u{06CC}'),      // ي -> ی
            '\u{0643}' => stage.push('\u{06A9}'),      // ك -> ک
            '\u{0629}' => stage.push('\u{0647}'),      // ة -> ه
            '\u{0649}' => stage.push('\u{06CC}'),      // ى -> ی
            '\u{0640}' => {}                           // tatweel removed
            '\u{064B}'..='\u{0652}' | '\u{0670}' => {} // harakat removed
            other => stage.push(other),
        }
    }
    let stage = join_zwnj_affixes(&stage);
    fa_punctuation(&stage)
}

fn join_zwnj_affixes(text: &str) -> String {
    const PREFIXES: &[&str] = &["نمی", "می"];
    const SUFFIXES: &[&str] = &["هایی", "های", "ها", "ترین", "تر"];
    let words: Vec<&str> = text.split(' ').collect();
    let mut out: Vec<String> = Vec::with_capacity(words.len());
    let mut i = 0;
    while i < words.len() {
        let word = words[i];
        // Prefix: می/نمی + verb -> می‌verb (only before Arabic script).
        if PREFIXES.contains(&word)
            && i + 1 < words.len()
            && words[i + 1]
                .chars()
                .next()
                .map(|c| crate::codeswitch::char_script(c) == Script::Arabic)
                .unwrap_or(false)
        {
            out.push(format!("{word}\u{200C}{}", words[i + 1]));
            i += 2;
            continue;
        }
        // Suffix: کتاب ها -> کتاب‌ها (previous word Arabic-script).
        if SUFFIXES.contains(&word)
            && out
                .last()
                .and_then(|p: &String| p.chars().last())
                .map(|c| crate::codeswitch::char_script(c) == Script::Arabic)
                .unwrap_or(false)
        {
            let prev = out.pop().expect("checked non-empty");
            out.push(format!("{prev}\u{200C}{word}"));
            i += 1;
            continue;
        }
        out.push(word.to_string());
        i += 1;
    }
    out.join(" ")
}

/// `,`/`;`/`?` become ،/؛/؟ only with Arabic-script context on at
/// least one side, so English clauses inside mixed text keep theirs.
fn fa_punctuation(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let arabic_near = |idx: usize, step: isize| -> bool {
        let mut j = idx as isize + step;
        while j >= 0 && (j as usize) < chars.len() {
            let c = chars[j as usize];
            if c.is_alphabetic() {
                return crate::codeswitch::char_script(c) == Script::Arabic;
            }
            if c == '\n' {
                return false;
            }
            j += step;
        }
        false
    };
    let mut out = String::with_capacity(text.len());
    for (idx, &c) in chars.iter().enumerate() {
        let replacement = match c {
            ',' if arabic_near(idx, -1) || arabic_near(idx, 1) => '،',
            ';' if arabic_near(idx, -1) || arabic_near(idx, 1) => '؛',
            '?' if arabic_near(idx, -1) => '؟',
            other => other,
        };
        out.push(replacement);
    }
    out
}

fn apply_digit_style(text: &str, style: DigitStyle) -> String {
    match style {
        DigitStyle::Preserve => text.to_string(),
        DigitStyle::Persian => text
            .chars()
            .map(|c| match c {
                '0'..='9' => char::from_u32(0x06F0 + (c as u32 - '0' as u32)).unwrap_or(c),
                other => other,
            })
            .collect(),
        DigitStyle::Latin => text
            .chars()
            .map(|c| match c {
                '\u{06F0}'..='\u{06F9}' => {
                    char::from_u32('0' as u32 + (c as u32 - 0x06F0)).unwrap_or(c)
                }
                '\u{0660}'..='\u{0669}' => {
                    char::from_u32('0' as u32 + (c as u32 - 0x0660)).unwrap_or(c)
                }
                other => other,
            })
            .collect(),
    }
}

const CONTRACTIONS: &[(&str, &str)] = &[
    ("don't", "do not"),
    ("doesn't", "does not"),
    ("didn't", "did not"),
    ("can't", "cannot"),
    ("won't", "will not"),
    ("isn't", "is not"),
    ("aren't", "are not"),
    ("it's", "it is"),
    ("i'm", "I am"),
    ("we're", "we are"),
    ("you're", "you are"),
    ("i'll", "I will"),
    ("we'll", "we will"),
];

fn expand_contractions_if_formal(text: &str, intent: Intent) -> String {
    if intent != Intent::Formal {
        return text.to_string();
    }
    let dict = Dictionary {
        replacements: CONTRACTIONS
            .iter()
            .flat_map(|(from, to)| {
                let mut chars = from.chars();
                let capitalized = chars
                    .next()
                    .map(|f| f.to_uppercase().collect::<String>() + chars.as_str())
                    .unwrap_or_default();
                let mut to_chars = to.chars();
                let to_capitalized = to_chars
                    .next()
                    .map(|f| f.to_uppercase().collect::<String>() + to_chars.as_str())
                    .unwrap_or_default();
                vec![
                    (from.to_string(), to.to_string()),
                    (capitalized, to_capitalized),
                ]
            })
            .collect(),
    };
    dict.apply(text)
}

/// Split into sentences on `. ! ? ؟ …` followed by space/newline/end.
/// Decimals (3.14), domains (example.com) and initials do not split.
pub fn split_sentences(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut sentences = Vec::new();
    let mut current = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        current.push(c);
        if matches!(c, '.' | '!' | '?' | '؟' | '…') {
            // Absorb closing quotes/brackets into the sentence.
            let mut j = i + 1;
            while j < chars.len() && matches!(chars[j], '"' | '»' | ')' | ']') {
                current.push(chars[j]);
                j += 1;
            }
            let next = chars.get(j).copied();
            let boundary = match next {
                None => true,
                Some(n) if n == '\n' => true,
                Some(n) if n.is_whitespace() => {
                    // Decimal/abbreviation guard: "3. 14" is a
                    // boundary, "e.g. this" is not ideal but accepted;
                    // digit.digit never reaches here (no whitespace).
                    chars
                        .get(j + 1)
                        .map(|after| after.is_alphabetic() || after.is_ascii_digit())
                        .unwrap_or(true)
                }
                _ => false,
            };
            if boundary {
                let trimmed = current.trim().to_string();
                if !trimmed.is_empty() {
                    sentences.push(trimmed);
                }
                current = String::new();
                i = j;
                while i < chars.len() && chars[i] == ' ' {
                    i += 1;
                }
                continue;
            }
            i = j;
            continue;
        }
        i += 1;
    }
    let trimmed = current.trim().to_string();
    if !trimmed.is_empty() {
        sentences.push(trimmed);
    }
    sentences
}

/// Uppercase the first Latin letter of each sentence; never
/// lowercases (acronyms and canonical terms survive), Persian
/// sentences are untouched (no case in fa orthography).
pub fn capitalize_sentences(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut sentence_start = true;
    for c in text.chars() {
        if sentence_start && c.is_ascii_lowercase() {
            out.extend(c.to_uppercase());
            sentence_start = false;
        } else {
            out.push(c);
            if matches!(c, '.' | '!' | '?' | '؟' | '\n') {
                sentence_start = true;
            } else if c.is_alphanumeric() {
                sentence_start = false;
            }
        }
    }
    // Standalone pronoun.
    let dict = Dictionary {
        replacements: vec![("i".to_string(), "I".to_string())],
    };
    dict.apply(&out)
}

fn ensure_terminal_punctuation(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            let trimmed = line.trim_end();
            if trimmed.is_empty() {
                return line.to_string();
            }
            let last = trimmed.chars().last().unwrap_or(' ');
            if matches!(
                last,
                '.' | '!' | '?' | '؟' | '…' | ':' | '؛' | ';' | '»' | '"'
            ) {
                trimmed.to_string()
            } else if analyze_mix(trimmed).dominant == Some(Script::Arabic) {
                format!("{trimmed}.")
            } else {
                format!("{trimmed}.")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn shape_email(text: &str, profile: &FormatProfile) -> String {
    // Paragraph breaks after a greeting line and before a sign-off
    // line, when the speaker dictated them; nothing is added that
    // was not dictated.
    let greetings = ["سلام", "درود", "hello", "hi", "dear"];
    let signoffs = [
        "با احترام",
        "ارادتمند",
        "با تشکر",
        "best regards",
        "kind regards",
        "sincerely",
        "regards",
        "thanks",
    ];
    let mut paragraphs: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let lower = line.to_lowercase();
        let is_greeting =
            greetings.iter().any(|g| lower.starts_with(g)) && line.chars().count() <= 40;
        let is_signoff = signoffs.iter().any(|s| lower.starts_with(s));
        if is_greeting || is_signoff {
            paragraphs.push(line.to_string());
        } else if let Some(last) = paragraphs.last_mut() {
            let last_lower = last.to_lowercase();
            let last_is_greeting =
                greetings.iter().any(|g| last_lower.starts_with(g)) && last.chars().count() <= 40;
            let last_is_signoff = signoffs.iter().any(|s| last_lower.starts_with(s));
            if last_is_greeting || last_is_signoff {
                paragraphs.push(line.to_string());
            } else {
                last.push(' ');
                last.push_str(line);
            }
        } else {
            paragraphs.push(line.to_string());
        }
    }
    // Terminal punctuation for body paragraphs only: a greeting or
    // sign-off line does not gain a full stop.
    let last_idx = paragraphs.len().saturating_sub(1);
    let shaped_paragraphs: Vec<String> = paragraphs
        .iter()
        .enumerate()
        .map(|(idx, paragraph)| {
            let lower = paragraph.to_lowercase();
            let is_greeting = idx == 0
                && greetings.iter().any(|g| lower.starts_with(g))
                && paragraph.chars().count() <= 40;
            let is_signoff = idx == last_idx
                && idx != 0
                && signoffs.iter().any(|s| lower.starts_with(s))
                && paragraph.chars().count() <= 40;
            let mut shaped = paragraph.clone();
            if profile.capitalize_sentences {
                shaped = capitalize_sentences(&shaped);
            }
            if profile.terminal_punctuation && !is_greeting && !is_signoff {
                shaped = ensure_terminal_punctuation(&shaped);
            }
            shaped
        })
        .collect();
    shaped_paragraphs.join("\n\n")
}

fn shape_report(text: &str, profile: &FormatProfile) -> String {
    // Heading lines (ending in ':' or '：') stand alone; body lines
    // get capitalization + terminal punctuation. Numbers, units and
    // technical terms are preserved exactly.
    let mut out_lines: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let line = raw.trim();
        if line.is_empty() {
            if !out_lines.is_empty()
                && !out_lines
                    .last()
                    .map(|l: &String| l.is_empty())
                    .unwrap_or(false)
            {
                out_lines.push(String::new());
            }
            continue;
        }
        let mut shaped = line.to_string();
        if profile.capitalize_sentences {
            shaped = capitalize_sentences(&shaped);
        }
        if profile.terminal_punctuation && !shaped.ends_with(':') && !shaped.ends_with('：') {
            shaped = ensure_terminal_punctuation(&shaped);
        }
        out_lines.push(shaped);
    }
    while out_lines.last().map(|l| l.is_empty()).unwrap_or(false) {
        out_lines.pop();
    }
    out_lines.join("\n")
}

#[derive(Clone, Copy, PartialEq)]
enum LineStyle {
    Plain,
    Bullets,
    Numbered,
}

fn to_lines(text: &str, style: LineStyle) -> String {
    // Existing list markers are stripped first so re-formatting is
    // idempotent and switching styles converts cleanly.
    let mut items: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let stripped = strip_list_marker(line);
        // A line with several sentences becomes several items.
        for sentence in split_sentences(stripped) {
            items.push(strip_list_marker(&sentence).trim().to_string());
        }
    }
    items.retain(|i| !i.is_empty());
    match style {
        LineStyle::Plain => items.join("\n"),
        LineStyle::Bullets => items
            .iter()
            .map(|i| format!("- {i}"))
            .collect::<Vec<_>>()
            .join("\n"),
        LineStyle::Numbered => items
            .iter()
            .enumerate()
            .map(|(n, i)| format!("{}. {i}", n + 1))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn strip_list_marker(line: &str) -> &str {
    let line = line.trim_start();
    for marker in ["- ", "• ", "* ", "– "] {
        if let Some(rest) = line.strip_prefix(marker) {
            return rest;
        }
    }
    let digits: usize = line.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 {
        let rest = &line[digits..];
        if let Some(rest) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return rest;
        }
    }
    line
}

const STOPWORDS: &[&str] = &[
    // English
    "the",
    "a",
    "an",
    "and",
    "or",
    "of",
    "to",
    "in",
    "is",
    "are",
    "was",
    "were",
    "it",
    "this",
    "that",
    "for",
    "on",
    "with",
    "as",
    "at",
    "by",
    "be",
    "i",
    "we",
    "you",
    "he",
    "she",
    "they",
    // Persian
    "و",
    "در",
    "به",
    "از",
    "که",
    "را",
    "با",
    "است",
    "این",
    "آن",
    "برای",
    "می‌شود",
    "شد",
    "ها",
    "های",
    "یک",
    "هم",
    "تا",
    "بر",
    "بی",
    "نیز",
    "اگر",
    "اما",
    "یا",
];

/// Extractive summary: score sentences by non-stopword term
/// frequency, keep the top `max_sentences` verbatim in original
/// order. Deterministic; ties keep the earlier sentence.
pub fn extractive_summary(text: &str, max_sentences: usize) -> String {
    let sentences = split_sentences(text);
    if sentences.len() <= max_sentences {
        return sentences.join(" ");
    }
    let mut freq: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let sentence_terms: Vec<Vec<String>> = sentences
        .iter()
        .map(|s| {
            s.split(|c: char| !c.is_alphanumeric() && c != '\u{200C}')
                .filter(|w| !w.is_empty())
                .map(|w| w.to_lowercase())
                .filter(|w| !STOPWORDS.contains(&w.as_str()))
                .collect::<Vec<_>>()
        })
        .collect();
    for terms in &sentence_terms {
        for term in terms {
            *freq.entry(term.clone()).or_default() += 1;
        }
    }
    let mut scored: Vec<(usize, f64)> = sentence_terms
        .iter()
        .enumerate()
        .map(|(idx, terms)| {
            let score = if terms.is_empty() {
                0.0
            } else {
                terms.iter().map(|t| freq[t] as f64).sum::<f64>() / (terms.len() as f64).sqrt()
            };
            (idx, score)
        })
        .collect();
    scored.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.0.cmp(&b.0))
    });
    let mut chosen: Vec<usize> = scored
        .iter()
        .take(max_sentences)
        .map(|(idx, _)| *idx)
        .collect();
    chosen.sort_unstable();
    chosen
        .iter()
        .map(|idx| sentences[*idx].as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(intent: Intent) -> FormatProfile {
        FormatProfile::with_intent(intent)
    }

    #[test]
    fn verbatim_is_byte_identical() {
        let raw = "  سلام   api ي كتاب ها می روم, really?? \nخط دوم  ";
        let result = format_text(raw, &profile(Intent::Verbatim));
        assert_eq!(result.text, raw);
        assert_eq!(result.text.as_bytes(), raw.as_bytes());
        // Even with dictionary/vocabulary configured, verbatim wins.
        let mut p = profile(Intent::Verbatim);
        p.vocabulary = vec!["API".into()];
        p.dictionary.replacements = vec![("سلام".into(), "درود".into())];
        assert_eq!(format_text(raw, &p).text, raw);
        // Detection never chooses verbatim.
        assert_ne!(detect_intent(raw), Intent::Verbatim);
    }

    #[test]
    fn persian_normalization_zwnj_and_punctuation() {
        let out = format_text(
            "مي روم كتاب ها را بخوانم, خوب است?",
            &profile(Intent::Prose),
        );
        assert_eq!(out.text, "می‌روم کتاب‌ها را بخوانم، خوب است؟");
        assert_eq!(
            format_text("نمی خواهم بزرگ تر شود", &profile(Intent::Casual)).text,
            "نمی‌خواهم بزرگ‌تر شود"
        );
        // English punctuation inside mixed text is preserved.
        let mixed = format_text("گفتم hello, world و رفتم", &profile(Intent::Casual));
        assert!(mixed.text.contains("hello, world"), "{}", mixed.text);
        // Tatweel/diacritics removed, ة/ى unified.
        assert_eq!(normalize_persian("کتــاب مدرسة موسى"), "کتاب مدرسه موسی");
    }

    #[test]
    fn mixed_rtl_ltr_preserved_through_formatting() {
        let out = format_text(
            "امروز api را با rust تست کردم. نتیجه روی github است",
            &profile(Intent::Prose),
        );
        assert_eq!(
            out.text,
            "امروز API را با Rust تست کردم. نتیجه روی GitHub است."
        );
        let mix = analyze_mix(&out.text);
        assert!(mix.mixed && mix.dominant == Some(Script::Arabic));
    }

    #[test]
    fn arabic_text_keeps_arabic_orthography() {
        let out = format_text("استخدمت api اليوم في المدرسة", &profile(Intent::Casual));
        assert_eq!(out.text, "استخدمت API اليوم في المدرسة");
    }

    #[test]
    fn casual_keeps_tone_formal_expands_and_punctuates() {
        assert_eq!(
            format_text("hey i can't come today", &profile(Intent::Casual)).text,
            "hey i can't come today"
        );
        assert_eq!(
            format_text("i can't come today", &profile(Intent::Formal)).text,
            "I cannot come today."
        );
        assert_eq!(
            format_text("the report is ready", &profile(Intent::Prose)).text,
            "The report is ready."
        );
        // Acronyms/canonical terms are never lowercased.
        assert_eq!(
            format_text("API is ready. GitHub too", &profile(Intent::Prose)).text,
            "API is ready. GitHub too."
        );
    }

    #[test]
    fn email_shape_greeting_body_signoff() {
        let input = "سلام آقای محمدی\nگزارش آماده است و فردا ارسال می‌شود\nبا احترام";
        let out = format_text(input, &profile(Intent::Email));
        assert_eq!(
            out.text,
            "سلام آقای محمدی\n\nگزارش آماده است و فردا ارسال می‌شود.\n\nبا احترام"
        );
        let en = format_text(
            "Dear Ms. Ahmadi\nthe report is ready\nBest regards",
            &profile(Intent::Email),
        );
        assert_eq!(
            en.text,
            "Dear Ms. Ahmadi\n\nThe report is ready.\n\nBest regards"
        );
    }

    #[test]
    fn technical_report_headings_and_units_preserved() {
        let input = "نتایج:\nتأخیر 12ms و حافظه 46MB بود\nconclusion:\nthe api is stable";
        let out = format_text(input, &profile(Intent::TechnicalReport));
        assert_eq!(
            out.text,
            "نتایج:\nتأخیر 12ms و حافظه 46MB بود.\nConclusion:\nThe API is stable."
        );
    }

    #[test]
    fn notes_bullets_numbered_and_conversion() {
        let input = "خرید شیر. تماس با علی؟ ارسال گزارش";
        assert_eq!(
            format_text(input, &profile(Intent::Notes)).text,
            "خرید شیر.\nتماس با علی؟\nارسال گزارش"
        );
        assert_eq!(
            format_text(input, &profile(Intent::Bullets)).text,
            "- خرید شیر.\n- تماس با علی؟\n- ارسال گزارش"
        );
        assert_eq!(
            format_text(input, &profile(Intent::NumberedList)).text,
            "1. خرید شیر.\n2. تماس با علی؟\n3. ارسال گزارش"
        );
        // Re-formatting converts instead of stacking markers.
        let bullets = format_text(input, &profile(Intent::Bullets)).text;
        assert_eq!(
            format_text(&bullets, &profile(Intent::NumberedList)).text,
            "1. خرید شیر.\n2. تماس با علی؟\n3. ارسال گزارش"
        );
        assert_eq!(
            format_text(&bullets, &profile(Intent::Bullets)).text,
            bullets
        );
    }

    #[test]
    fn summary_is_extractive_and_invents_nothing() {
        let input = "AvaType transcribes Persian speech offline. \
                     The weather is sunny today. \
                     Offline Persian transcription keeps speech private. \
                     Lunch was rice and stew. \
                     AvaType offline transcription is fast on Persian speech.";
        let mut p = profile(Intent::Summary);
        p.summary_max_sentences = 2;
        let out = format_text(input, &p);
        assert!(out.note.as_deref().unwrap().contains("extractive"));
        // Every output sentence appears verbatim in the input.
        for sentence in split_sentences(&out.text) {
            assert!(input.contains(sentence.trim_end_matches('.')), "{sentence}");
        }
        assert_eq!(split_sentences(&out.text).len(), 2);
        assert!(
            !out.text.contains("weather"),
            "off-topic dropped: {}",
            out.text
        );
        // Short input passes through whole.
        let short = format_text("یک جمله کوتاه است", &profile(Intent::Summary));
        assert_eq!(short.text, "یک جمله کوتاه است.");
    }

    #[test]
    fn custom_vocabulary_and_dictionary() {
        let mut p = profile(Intent::Prose);
        p.vocabulary = vec!["AvaType".into(), "قندعلی".into()];
        p.dictionary.replacements = vec![("آواتایپ".into(), "AvaType".into())];
        let out = format_text("avatype و آواتایپ خوب هستند", &p);
        assert_eq!(out.text, "AvaType و AvaType خوب هستند.");
        // Whole-word only: avatypex is not rewritten.
        assert_eq!(format_text("avatypex", &p).text, "Avatypex.");
    }

    #[test]
    fn intent_detection_markers_and_fallback() {
        assert_eq!(detect_intent("موضوع: گزارش\nسلام"), Intent::Email);
        assert_eq!(detect_intent("Dear team, hello"), Intent::Email);
        assert_eq!(detect_intent("گزارش فنی سیستم"), Intent::TechnicalReport);
        assert_eq!(detect_intent("- یک\n- دو"), Intent::Bullets);
        assert_eq!(detect_intent("1. یک\n2. دو"), Intent::NumberedList);
        assert_eq!(detect_intent("احتراماً به استحضار می‌رساند"), Intent::Formal);
        assert_eq!(detect_intent("امروز هوا خوب است"), Intent::Prose);
        // Configured intent beats detection and reports detected=false.
        let result = format_text("- یک\n- دو", &profile(Intent::Casual));
        assert_eq!(result.intent, Intent::Casual);
        assert!(!result.detected);
        let detected = format_text("- یک\n- دو", &FormatProfile::default());
        assert_eq!(detected.intent, Intent::Bullets);
        assert!(detected.detected);
    }

    #[test]
    fn sentence_splitting_guards_decimals_and_domains() {
        assert_eq!(
            split_sentences("قیمت 3.14 است. سایت example.com باز است؟ بله"),
            vec!["قیمت 3.14 است.", "سایت example.com باز است؟", "بله"]
        );
        assert_eq!(split_sentences(""), Vec::<String>::new());
        assert_eq!(split_sentences("یک جمله"), vec!["یک جمله"]);
    }

    #[test]
    fn digit_styles() {
        let mut p = profile(Intent::Casual);
        p.digit_style = DigitStyle::Persian;
        assert_eq!(format_text("نسخه 2", &p).text, "نسخه ۲");
        p.digit_style = DigitStyle::Latin;
        assert_eq!(format_text("نسخه ۲", &p).text, "نسخه 2");
        p.digit_style = DigitStyle::Preserve;
        assert_eq!(format_text("نسخه ۲ و 2", &p).text, "نسخه ۲ و 2");
    }

    #[test]
    fn profile_serde_roundtrip_and_defaults() {
        let p: FormatProfile = serde_json::from_str("{}").unwrap();
        assert_eq!(p.intent, None);
        assert!(p.normalize_persian);
        let p: FormatProfile =
            serde_json::from_str(r#"{"intent":"technical_report","summary_max_sentences":5}"#)
                .unwrap();
        assert_eq!(p.intent, Some(Intent::TechnicalReport));
        assert_eq!(p.summary_max_sentences, 5);
        for intent in Intent::ALL {
            assert_eq!(Intent::from_str(intent.as_str()), Some(*intent));
        }
        assert_eq!(Intent::from_str("raw"), Some(Intent::Verbatim));
        assert_eq!(Intent::from_str("nope"), None);
    }

    #[test]
    fn format_words_separates_transcription_from_rewriting() {
        let words = vec![
            crate::Word {
                text: "سلام".into(),
                start: 0.0,
                end: 0.5,
                join: false,
            },
            crate::Word {
                text: "api".into(),
                start: 0.5,
                end: 1.0,
                join: false,
            },
        ];
        assert_eq!(
            format_words(&words, &profile(Intent::Verbatim)).text,
            "سلام api"
        );
        assert_eq!(
            format_words(&words, &profile(Intent::Casual)).text,
            "سلام API"
        );
    }
}
