//! Text post-processing: custom dictionary replacements and Persian /
//! mixed fa-en spacing normalization. Recognition already returns
//! punctuation and capitalization; this layer only applies user rules
//! plus conservative, reversible spacing fixes.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Dictionary {
    /// (spoken form, written form), applied longest-first, whole-phrase.
    pub replacements: Vec<(String, String)>,
}

/// A character that glues a phrase to its surroundings: letters,
/// digits, underscore, and ZWNJ (U+200C joins Persian morphemes, so
/// «خواهم» inside «می‌خواهم» is not a whole word). A dictionary
/// phrase only matches when neither neighbour is a glue character —
/// the old substring replace rewrote inside unrelated words
/// («تایپ» also fired inside «تایپیست»).
fn is_glue(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '\u{200C}'
}

impl Dictionary {
    /// Single left-to-right pass, longest match wins at each position,
    /// whole-phrase boundaries only. Replacement output is never
    /// rescanned, so rules cannot cascade into each other's output.
    pub fn apply(&self, text: &str) -> String {
        let mut pairs: Vec<&(String, String)> = self
            .replacements
            .iter()
            .filter(|(from, _)| !from.is_empty())
            .collect();
        pairs.sort_by_key(|(from, _)| std::cmp::Reverse(from.chars().count()));
        if pairs.is_empty() {
            return text.to_string();
        }
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        let mut out = String::with_capacity(text.len());
        let mut i = 0usize; // byte index into text
        let mut ci = 0usize; // index into chars
        while ci < chars.len() {
            let prev_glue = out.chars().last().map(is_glue).unwrap_or(false);
            let mut matched = false;
            if !prev_glue {
                for (from, to) in &pairs {
                    if text[i..].starts_with(from.as_str()) {
                        let after = text[i + from.len()..].chars().next();
                        if after.map(is_glue).unwrap_or(false) {
                            continue;
                        }
                        out.push_str(to);
                        i += from.len();
                        while ci < chars.len() && chars[ci].0 < i {
                            ci += 1;
                        }
                        matched = true;
                        break;
                    }
                }
            }
            if !matched {
                let (byte, c) = chars[ci];
                debug_assert_eq!(byte, i);
                out.push(c);
                i += c.len_utf8();
                ci += 1;
            }
        }
        out
    }

    /// Phrases to bias recognition toward (engine context phrases).
    pub fn context_phrases(&self) -> Vec<String> {
        self.replacements.iter().map(|(_, to)| to.clone()).collect()
    }
}

/// Normalize spacing/characters that dictation commonly gets wrong in
/// fa/en mixes. Conservative and meaning-preserving:
/// - Arabic ي/ك become Persian ی/ک (ASR engines emit both for fa).
/// - No space before punctuation (.,!?;:،؟؛), single spaces elsewhere.
/// - A space after sentence punctuation when a letter follows
///   («سلام.دنیا» → «سلام. دنیا»), but never inside decimals (3.14).
/// - Spaces around ZWNJ are removed and repeated ZWNJ collapsed
///   («می‌ خواهم» / «می ‌خواهم» → «می‌خواهم»); ZWNJ itself is kept.
/// - No space just inside «» quotes.
pub fn normalize_spacing(text: &str) -> String {
    normalize_spacing_with(text, true)
}

/// [`normalize_spacing`] with the Persian ي/ك→ی/ک conversion optional.
/// Arabic-language text keeps its own ي/ك spelling (conversion is a
/// Persian orthography fix, not a universal Arabic-script one).
pub fn normalize_spacing_with(text: &str, persian_letters: bool) -> String {
    // Character-level fixes first.
    let mut stage = String::with_capacity(text.len());
    let mut prev_zwnj = false;
    for c in text.chars() {
        let c = match c {
            '\u{064A}' if persian_letters => '\u{06CC}', // ي -> ی
            '\u{0643}' if persian_letters => '\u{06A9}', // ك -> ک
            other => other,
        };
        if c == '\u{200C}' {
            if prev_zwnj {
                continue;
            }
            // Drop a space immediately before ZWNJ.
            if stage.ends_with(' ') {
                stage.pop();
            }
            prev_zwnj = true;
        } else if c == ' ' && prev_zwnj {
            continue; // space immediately after ZWNJ
        } else {
            prev_zwnj = false;
        }
        stage.push(c);
    }

    let chars: Vec<char> = stage.chars().collect();
    let mut out = String::with_capacity(stage.len());
    for (idx, &c) in chars.iter().enumerate() {
        let next = chars.get(idx + 1).copied();
        if c == ' ' {
            match next {
                // No space before punctuation or closing quote.
                Some(n) if ".,!?;:،؟؛»…".contains(n) => continue,
                Some(' ') => continue,
                // No space just after an opening quote.
                _ if out.ends_with('«') => continue,
                _ => out.push(' '),
            }
        } else {
            out.push(c);
            // Space after sentence punctuation before a letter,
            // unless this is a decimal/abbreviation-like digit.digit.
            if ".,!?;:،؟؛".contains(c) {
                if let Some(n) = next {
                    let prev = out.chars().rev().nth(1);
                    let decimal = c == '.'
                        && prev.map(|p| p.is_ascii_digit()).unwrap_or(false)
                        && n.is_ascii_digit();
                    // Only before Arabic-script letters or after
                    // Persian punctuation: "example.com" must survive.
                    let fa_context = "،؟؛".contains(c) || ('\u{0600}'..='\u{06FF}').contains(&n);
                    if n.is_alphabetic() && !decimal && fa_context {
                        out.push(' ');
                    }
                }
            }
        }
    }
    out.trim().to_string()
}

/// True if the text is predominantly right-to-left (Persian/Arabic).
pub fn is_rtl(text: &str) -> bool {
    let rtl = text
        .chars()
        .filter(|c| ('\u{0600}'..='\u{06FF}').contains(c))
        .count();
    let ltr = text.chars().filter(|c| c.is_ascii_alphabetic()).count();
    rtl > ltr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionary_whole_phrase_only() {
        let d = Dictionary {
            replacements: vec![
                ("آواتایپ".into(), "AvaType".into()),
                ("تایپ".into(), "type".into()),
            ],
        };
        // Longest match wins: آواتایپ is not broken into آوا+type.
        assert_eq!(d.apply("آواتایپ خوب است"), "AvaType خوب است");
        assert_eq!(d.apply("تایپ کن"), "type کن");
        // Regression (A14): substring inside a longer word must not fire.
        assert_eq!(d.apply("تایپیست آمد"), "تایپیست آمد");
        assert_eq!(d.apply("این تایپ‌ها"), "این تایپ‌ها"); // ZWNJ-glued
                                                         // Punctuation boundaries do fire.
        assert_eq!(d.apply("گفت: تایپ!"), "گفت: type!");
        // Latin whole-word too.
        let d = Dictionary {
            replacements: vec![("cat".into(), "dog".into())],
        };
        assert_eq!(d.apply("cat category cat."), "dog category dog.");
        // No cascading: replacement output is not rescanned.
        let d = Dictionary {
            replacements: vec![("a".into(), "b".into()), ("b".into(), "c".into())],
        };
        assert_eq!(d.apply("a b"), "b c");
    }

    #[test]
    fn persian_spacing_and_zwnj() {
        assert_eq!(normalize_spacing("سلام ،  دنیا !"), "سلام، دنیا!");
        // ZWNJ: spaces around it removed, ZWNJ preserved.
        assert_eq!(normalize_spacing("می‌ خواهم بروم"), "می‌خواهم بروم");
        assert_eq!(normalize_spacing("می ‌خواهم"), "می‌خواهم");
        assert_eq!(normalize_spacing("نمی‌خواهم"), "نمی‌خواهم");
        assert_eq!(normalize_spacing("کتاب‌ ها"), "کتاب‌ها");
        // Arabic letterforms from ASR become Persian.
        assert_eq!(normalize_spacing("يك كتاب"), "یک کتاب");
        // Sentence punctuation gains a following space; decimals don't.
        assert_eq!(normalize_spacing("سلام.دنیا"), "سلام. دنیا");
        assert_eq!(normalize_spacing("قیمت 3.14 است"), "قیمت 3.14 است");
        assert_eq!(normalize_spacing("example.com"), "example.com");
        // Quotes hug their contents.
        assert_eq!(normalize_spacing("گفت « سلام »"), "گفت «سلام»");
        // Mixed fa/en keeps both sides intact.
        assert_eq!(
            normalize_spacing("با AvaType تایپ می‌کنم ."),
            "با AvaType تایپ می‌کنم."
        );
        assert!(is_rtl("سلام دنیا hello"));
        assert!(!is_rtl("hello world سلام"));
    }
}
