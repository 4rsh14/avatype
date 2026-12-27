//! Text post-processing: custom dictionary replacements and Persian /
//! mixed fa-en spacing normalization. Recognition already returns
//! punctuation and capitalization; this layer only applies user rules.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Dictionary {
    /// (spoken form, written form), applied longest-first, whole-phrase.
    pub replacements: Vec<(String, String)>,
}

impl Dictionary {
    pub fn apply(&self, text: &str) -> String {
        let mut pairs: Vec<&(String, String)> = self.replacements.iter().collect();
        pairs.sort_by_key(|(from, _)| std::cmp::Reverse(from.chars().count()));
        let mut out = text.to_string();
        for (from, to) in pairs {
            if !from.is_empty() {
                out = out.replace(from.as_str(), to.as_str());
            }
        }
        out
    }

    /// Phrases to bias recognition toward (engine context phrases).
    pub fn context_phrases(&self) -> Vec<String> {
        self.replacements.iter().map(|(_, to)| to.clone()).collect()
    }
}

/// Normalize spacing that dictation commonly gets wrong in fa/en mixes:
/// no space before punctuation, single spaces, ZWNJ preserved.
pub fn normalize_spacing(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == ' ' {
            match chars.peek() {
                Some(n) if ".,!?;:،؟؛".contains(*n) => continue,
                Some(' ') => continue,
                _ => out.push(' '),
            }
        } else {
            out.push(c);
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
    fn dictionary_and_spacing() {
        let d = Dictionary {
            replacements: vec![
                ("آواتایپ".into(), "AvaType".into()),
                ("تایپ".into(), "type".into()),
            ],
        };
        // Longest match wins: آواتایپ is not broken into آوا+type.
        assert_eq!(d.apply("آواتایپ خوب است"), "AvaType خوب است");
        assert_eq!(normalize_spacing("سلام ،  دنیا !"), "سلام، دنیا!");
        assert!(is_rtl("سلام دنیا hello"));
        assert!(!is_rtl("hello world سلام"));
    }
}
