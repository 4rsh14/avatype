//! Code-switching preservation for mixed-language dictation (0.5.0).
//!
//! Honest boundary first: TinyASR recognizes in **exactly one
//! language per session** (see `crates/tinyasr`: `Session::new` /
//! `Transcription::new` take one language code and multi-language
//! requests are rejected). A multilingual pack such as `en-fa` means
//! the *pack* serves both languages across sessions — it does not
//! guarantee that one utterance mixing Persian and English will be
//! heard in both. Whether a `fa` session emits Latin technical terms
//! (API, Rust, GitHub) depends on that model's vocabulary and writing
//! rules; no mixed-utterance acoustic measurement exists in this repo
//! yet (benchmarks/codeswitch_synthetic.py is a synthetic
//! post-processing benchmark, explicitly not an acoustic claim).
//!
//! What this module *does* guarantee is the post-processing half:
//! mixed fa/en (or ar/en) text that recognition produced is preserved
//! as mixed. Nothing here forces a single language, transliterates,
//! or translates; Latin technical terms inside Persian text and
//! Persian terms inside English text survive normalization with
//! their script and canonical casing intact.

use serde::{Deserialize, Serialize};

use crate::text::{normalize_spacing_with, Dictionary};

/// Writing system of a character/run, for code-switch analysis.
/// `Neutral` covers spaces, punctuation and digits, which belong to
/// whichever language surrounds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Script {
    /// Arabic script (Persian, Arabic, Urdu, Kurdish, …).
    Arabic,
    Latin,
    /// Any other alphabetic script (Cyrillic, CJK, …).
    Other,
    Neutral,
}

pub fn char_script(c: char) -> Script {
    match c {
        // Arabic, Arabic Supplement/Extended, presentation forms.
        '\u{0600}'..='\u{06FF}'
        | '\u{0750}'..='\u{077F}'
        | '\u{08A0}'..='\u{08FF}'
        | '\u{FB50}'..='\u{FDFF}'
        | '\u{FE70}'..='\u{FEFF}' => Script::Arabic,
        'a'..='z' | 'A'..='Z' | '\u{00C0}'..='\u{024F}' => Script::Latin,
        _ if c.is_alphabetic() => Script::Other,
        _ => Script::Neutral,
    }
}

/// A maximal run of one script (neutral characters attach to the
/// preceding run, or form their own leading run).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segment {
    pub text: String,
    pub script: Script,
}

/// Split text into script runs. Concatenating the segment texts
/// reproduces the input exactly.
pub fn segment_text(text: &str) -> Vec<Segment> {
    let mut segments: Vec<Segment> = Vec::new();
    for c in text.chars() {
        let script = char_script(c);
        match segments.last_mut() {
            Some(last) if script == Script::Neutral || last.script == script => {
                last.text.push(c);
                if last.script == Script::Neutral && script != Script::Neutral {
                    last.script = script;
                }
            }
            _ => segments.push(Segment {
                text: c.to_string(),
                script,
            }),
        }
    }
    segments
}

/// How mixed a piece of text is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageMix {
    pub arabic_chars: usize,
    pub latin_chars: usize,
    pub other_chars: usize,
    /// True when at least two alphabetic scripts are present.
    pub mixed: bool,
    /// Script with the most alphabetic characters, if any.
    pub dominant: Option<Script>,
    /// Latin-script words, in order (technical terms live here).
    pub latin_terms: Vec<String>,
    /// Arabic-script words, in order.
    pub arabic_terms: Vec<String>,
}

fn terms_of(text: &str, script: Script) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '\u{200C}'))
        .filter(|w| !w.is_empty())
        .filter(|w| w.chars().any(|c| char_script(c) == script))
        .map(|w| w.to_string())
        .collect()
}

pub fn analyze_mix(text: &str) -> LanguageMix {
    let mut mix = LanguageMix::default();
    for c in text.chars() {
        match char_script(c) {
            Script::Arabic => mix.arabic_chars += 1,
            Script::Latin => mix.latin_chars += 1,
            Script::Other => mix.other_chars += 1,
            Script::Neutral => {}
        }
    }
    let present = [
        (Script::Arabic, mix.arabic_chars),
        (Script::Latin, mix.latin_chars),
        (Script::Other, mix.other_chars),
    ];
    mix.mixed = present.iter().filter(|(_, n)| *n > 0).count() >= 2;
    mix.dominant = present
        .iter()
        .filter(|(_, n)| *n > 0)
        .max_by_key(|(_, n)| *n)
        .map(|(s, _)| *s);
    mix.latin_terms = terms_of(text, Script::Latin);
    mix.arabic_terms = terms_of(text, Script::Arabic);
    mix
}

/// Canonical casing for unambiguous technical terms. Acronyms are
/// canonicalized in any context; product/language names only when
/// the surrounding text is mixed-script (so plain English "rust on
/// the gate" or "the python ate" is never rewritten), unless the
/// user adds them to their own dictionary/vocabulary.
const ACRONYMS: &[(&str, &str)] = &[
    ("api", "API"),
    ("sdk", "SDK"),
    ("cpu", "CPU"),
    ("gpu", "GPU"),
    ("url", "URL"),
    ("http", "HTTP"),
    ("https", "HTTPS"),
    ("json", "JSON"),
    ("sql", "SQL"),
    ("html", "HTML"),
    ("css", "CSS"),
    ("xml", "XML"),
    ("usb", "USB"),
    ("wifi", "Wi-Fi"),
    ("ios", "iOS"),
];

const MIXED_CONTEXT_TERMS: &[(&str, &str)] = &[
    ("github", "GitHub"),
    ("gitlab", "GitLab"),
    ("javascript", "JavaScript"),
    ("typescript", "TypeScript"),
    ("rust", "Rust"),
    ("python", "Python"),
    ("linux", "Linux"),
    ("android", "Android"),
    ("windows", "Windows"),
    ("macos", "macOS"),
    ("avatype", "AvaType"),
    ("tinyasr", "TinyASR"),
    ("docker", "Docker"),
    ("kubernetes", "Kubernetes"),
    ("telegram", "Telegram"),
];

fn canonicalize_terms(text: &str, mixed: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if word.is_empty() {
            return;
        }
        let lower = word.to_lowercase();
        let canonical = ACRONYMS
            .iter()
            .find(|(from, _)| *from == lower)
            .map(|(_, to)| *to)
            .or_else(|| {
                if mixed {
                    MIXED_CONTEXT_TERMS
                        .iter()
                        .find(|(from, _)| *from == lower)
                        .map(|(_, to)| *to)
                } else {
                    None
                }
            });
        match canonical {
            // Only recase when the input was not already a deliberate
            // mixed-case spelling (e.g. "GitHub" stays, "GITHUB" in a
            // shouty sentence stays too — we fix lowercase ASR output).
            Some(to) if word.chars().all(|c| !c.is_uppercase()) => out.push_str(to),
            _ => out.push_str(word),
        }
        word.clear();
    };
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

/// Insert a space at glued script boundaries («سلامAPI» → «سلام API»,
/// «helloدنیا» → «hello دنیا»). ZWNJ-joined Persian morphemes are
/// same-script and untouched; digits stay glued to either side
/// («نسخه2» / «v2» are not split).
fn space_script_boundaries(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev: Option<char> = None;
    for c in text.chars() {
        if let Some(p) = prev {
            let (ps, cs) = (char_script(p), char_script(c));
            let boundary = ps != cs
                && ps != Script::Neutral
                && cs != Script::Neutral
                && p.is_alphabetic()
                && c.is_alphabetic();
            if boundary && !out.ends_with(' ') {
                out.push(' ');
            }
        }
        out.push(c);
        prev = Some(c);
    }
    out
}

/// Bidi control characters are stripped: they are never dictated
/// content, and stray marks corrupt insertion into other apps.
/// ZWNJ/ZWJ are meaningful Persian orthography and are kept.
fn strip_bidi_controls(text: &str) -> String {
    text.chars()
        .filter(|c| {
            !matches!(
                c,
                '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
            )
        })
        .collect()
}

/// Language-aware post-processing that preserves code-switching:
/// dictionary first (user rules win), then fa/en spacing
/// normalization, script-boundary spacing and technical-term casing.
/// Mixed text stays mixed; nothing is translated or transliterated.
pub fn preserve_code_switch(text: &str, dictionary: &Dictionary) -> String {
    let text = strip_bidi_controls(text);
    let text = dictionary.apply(&text);
    let mixed = analyze_mix(&text).mixed;
    let text = canonicalize_terms(&text, mixed);
    let text = space_script_boundaries(&text);
    normalize_spacing_with(&text, !looks_arabic(&text))
}

/// Heuristic: Arabic-language (not Persian) Arabic-script text, via
/// Arabic-specific letters or common Arabic function words. Persian
/// is AvaType's first-class Arabic-script language, so ambiguous
/// text gets Persian normalization; clearly-Arabic text keeps ي/ك.
pub(crate) fn looks_arabic(text: &str) -> bool {
    if text
        .chars()
        .any(|c| matches!(c, 'ة' | 'ى' | 'إ' | 'أ' | 'ؤ' | 'ئ' | 'ٱ'))
    {
        return true;
    }
    const ARABIC_WORDS: &[&str] = &[
        "اليوم",
        "هذا",
        "هذه",
        "إلى",
        "على",
        "الذي",
        "التي",
        "استخدمت",
        "شكرا",
        "مرحبا",
        "كيف",
        "عندما",
        "لأن",
        "لكن",
        "أيضا",
        "جدا",
        "الآن",
    ];
    text.split(|c: char| !c.is_alphanumeric())
        .any(|w| ARABIC_WORDS.contains(&w))
}

/// Term-preservation measurement for benchmarks: how many of the
/// reference's Latin and Arabic-script terms survive (case-insensitively
/// for Latin) in the hypothesis. This measures post-processing
/// preservation on given text pairs; it is not an acoustic accuracy
/// metric.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PreservationReport {
    pub latin_total: usize,
    pub latin_preserved: usize,
    pub arabic_total: usize,
    pub arabic_preserved: usize,
}

impl PreservationReport {
    /// Preserved / total across both scripts (1.0 when no terms).
    pub fn ratio(&self) -> f64 {
        let total = self.latin_total + self.arabic_total;
        if total == 0 {
            1.0
        } else {
            (self.latin_preserved + self.arabic_preserved) as f64 / total as f64
        }
    }
}

pub fn term_preservation(reference: &str, hypothesis: &str) -> PreservationReport {
    let ref_mix = analyze_mix(reference);
    let hyp_mix = analyze_mix(hypothesis);
    let hyp_latin: Vec<String> = hyp_mix
        .latin_terms
        .iter()
        .map(|t| t.to_lowercase())
        .collect();
    PreservationReport {
        latin_total: ref_mix.latin_terms.len(),
        latin_preserved: ref_mix
            .latin_terms
            .iter()
            .filter(|t| hyp_latin.contains(&t.to_lowercase()))
            .count(),
        arabic_total: ref_mix.arabic_terms.len(),
        arabic_preserved: ref_mix
            .arabic_terms
            .iter()
            .filter(|t| hyp_mix.arabic_terms.contains(t))
            .count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dict(pairs: &[(&str, &str)]) -> Dictionary {
        Dictionary {
            replacements: pairs
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
        }
    }

    #[test]
    fn segments_roundtrip_and_classify() {
        let text = "سلام API دنیا، hello!";
        let segments = segment_text(text);
        assert_eq!(
            segments.iter().map(|s| s.text.as_str()).collect::<String>(),
            text
        );
        assert_eq!(segments[0].script, Script::Arabic);
        assert!(segments.iter().any(|s| s.script == Script::Latin));
        let mix = analyze_mix(text);
        assert!(mix.mixed);
        assert_eq!(mix.dominant, Some(Script::Arabic));
        assert_eq!(mix.latin_terms, vec!["API", "hello"]);
        assert!(!analyze_mix("فقط فارسی").mixed);
        assert!(!analyze_mix("only english").mixed);
        assert_eq!(analyze_mix("123 ...").dominant, None);
    }

    #[test]
    fn mixed_fa_en_preserved_in_one_sentence() {
        let out = preserve_code_switch(
            "امروز api رو با rust تست کردم و روی github پوش کردم",
            &Dictionary::default(),
        );
        assert_eq!(out, "امروز API رو با Rust تست کردم و روی GitHub پوش کردم");
        // Both scripts still present; nothing translated away.
        let mix = analyze_mix(&out);
        assert!(mix.mixed);
        assert!(out.contains("امروز") && out.contains("GitHub"));
    }

    #[test]
    fn latin_terms_inside_persian_and_vice_versa() {
        assert_eq!(
            preserve_code_switch("این کد در AvaType خوب کار می‌کند", &Dictionary::default()),
            "این کد در AvaType خوب کار می‌کند"
        );
        // Persian term inside English stays Persian (no translation).
        assert_eq!(
            preserve_code_switch("the word سلام means peace", &Dictionary::default()),
            "the word سلام means peace"
        );
        // Arabic-script (ar) + English mix is preserved too.
        let out = preserve_code_switch("استخدمت api اليوم", &Dictionary::default());
        assert_eq!(out, "استخدمت API اليوم");
    }

    #[test]
    fn plain_english_is_not_recased() {
        // Product names are only canonicalized in mixed context.
        assert_eq!(
            preserve_code_switch("rust on the gate and a python", &Dictionary::default()),
            "rust on the gate and a python"
        );
        // Acronyms canonicalize anywhere; deliberate casing is kept.
        assert_eq!(
            preserve_code_switch("the api and GITHUB page", &Dictionary::default()),
            "the API and GITHUB page"
        );
    }

    #[test]
    fn glued_script_boundaries_get_spaces_digits_do_not() {
        assert_eq!(
            preserve_code_switch("سلامAPI", &Dictionary::default()),
            "سلام API"
        );
        assert_eq!(
            preserve_code_switch("helloدنیا", &Dictionary::default()),
            "hello دنیا"
        );
        assert_eq!(
            preserve_code_switch("نسخه2 و v2", &Dictionary::default()),
            "نسخه2 و v2"
        );
    }

    #[test]
    fn fa_normalization_inside_mixed_text() {
        // Arabic ي/ك and ZWNJ spacing fixed, Latin side untouched.
        assert_eq!(
            preserve_code_switch("يك كتاب درباره Rust خواندم", &Dictionary::default()),
            "یک کتاب درباره Rust خواندم"
        );
        assert_eq!(
            preserve_code_switch("می‌ خواهم با AvaType تایپ کنم .", &Dictionary::default()),
            "می‌خواهم با AvaType تایپ کنم."
        );
    }

    #[test]
    fn dictionary_wins_and_bidi_controls_stripped() {
        let d = dict(&[("آواتایپ", "AvaType")]);
        assert_eq!(
            preserve_code_switch("آواتایپ خوب است", &d),
            "AvaType خوب است"
        );
        assert_eq!(
            preserve_code_switch("سلام\u{200F} دنیا\u{202E}", &Dictionary::default()),
            "سلام دنیا"
        );
        // ZWNJ is orthography, never stripped.
        assert!(preserve_code_switch("می‌خواهم", &Dictionary::default()).contains('\u{200C}'));
    }

    #[test]
    fn term_preservation_measurement() {
        let reference = "امروز API را با Rust تست کردم";
        let good = preserve_code_switch("امروز api را با rust تست کردم", &Dictionary::default());
        let report = term_preservation(reference, &good);
        assert_eq!(report.latin_total, 2);
        assert_eq!(report.latin_preserved, 2);
        assert_eq!(report.arabic_preserved, report.arabic_total);
        assert_eq!(report.ratio(), 1.0);
        // A hypothesis that translated/dropped terms scores lower.
        let bad = term_preservation(reference, "امروز تست کردم");
        assert_eq!(bad.latin_preserved, 0);
        assert!(bad.ratio() < 1.0);
    }
}
