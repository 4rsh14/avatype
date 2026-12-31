//! Prefix-diff text synchronization for streaming dictation (0.5.5).
//!
//! Streaming recognition revises its hypothesis: partial words change,
//! committed words should not, and the final pass may rewrite the
//! tail. Writing the whole hypothesis into the editor on every update
//! flickers, breaks IME composing regions, moves the cursor and can
//! clobber text the user typed mid-dictation. This module is the pure
//! logic layer shells use instead:
//!
//! - [`diff_update`] computes the minimal single-range replacement
//!   (common prefix / common suffix) turning the displayed text into
//!   the new hypothesis, with cut points snapped to grapheme-cluster
//!   boundaries so a combining mark, ZWNJ-joined Persian morpheme,
//!   emoji modifier or CRLF pair is never split.
//! - [`TextSynchronizer`] tracks committed vs provisional text, a
//!   monotonic revision counter (stale hypotheses are ignored),
//!   duplicate suppression, and — when the shell reports what the
//!   editor actually contains — user-edit detection with a safe
//!   fallback decision. Recognized text is never silently discarded:
//!   every fallback carries the text the shell must still deliver.
//!
//! Offsets in [`TextUpdate`] are given in three units because shells
//! disagree: Unicode scalar values (`char`, Rust/Kotlin code points),
//! UTF-8 bytes (Rust slicing) and UTF-16 code units (Android
//! `Editable`, JavaScript). All offsets are relative to the start of
//! the dictation region the synchronizer manages, in logical order —
//! RTL text needs no special casing here because editors store
//! logical order; bidi rendering is the editor's job.

use serde::{Deserialize, Serialize};

/// One minimal range replacement: delete `delete_*` at `*_start`, then
/// insert `insert` there. Applying it to the old text yields exactly
/// the new text (see [`apply_update`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextUpdate {
    /// Start of the replaced range, in Unicode scalar values.
    pub char_start: usize,
    /// Length of the replaced range, in Unicode scalar values.
    pub delete_chars: usize,
    /// Start of the replaced range, in UTF-8 bytes.
    pub byte_start: usize,
    /// Length of the replaced range, in UTF-8 bytes.
    pub delete_bytes: usize,
    /// Start of the replaced range, in UTF-16 code units (Android).
    pub utf16_start: usize,
    /// Length of the replaced range, in UTF-16 code units.
    pub delete_utf16: usize,
    /// Text to insert at the start offset (may be empty: pure delete).
    pub insert: String,
}

impl TextUpdate {
    /// UTF-16 length of [`Self::insert`] (Android cursor placement).
    pub fn insert_utf16_len(&self) -> usize {
        self.insert.encode_utf16().count()
    }
    pub fn is_noop(&self) -> bool {
        self.delete_chars == 0 && self.insert.is_empty()
    }
}

/// Is there a grapheme-cluster boundary immediately before `chars[i]`
/// (i.e. may a replacement range start or end there)? Conservative
/// approximation of UAX #29 covering the cases dictation text hits:
/// combining marks (incl. Arabic harakat), variation selectors, emoji
/// skin-tone modifiers, ZWJ/ZWNJ joining on both sides (Persian
/// «می‌خواهم» must not split at the ZWNJ), regional-indicator flag
/// pairs and CRLF. Erring towards "no boundary" only ever widens a
/// replacement range by a cluster; it never corrupts text.
pub fn is_grapheme_boundary(chars: &[char], i: usize) -> bool {
    if i == 0 || i >= chars.len() {
        return true;
    }
    let prev = chars[i - 1];
    let cur = chars[i];
    if prev == '\r' && cur == '\n' {
        return false;
    }
    // Joiners glue both neighbours: no cut before or after ZWJ/ZWNJ.
    if matches!(prev, '\u{200C}' | '\u{200D}') || matches!(cur, '\u{200C}' | '\u{200D}') {
        return false;
    }
    if is_extend(cur) {
        return false;
    }
    // Regional indicators pair up into flags: cut only after an even
    // run of them.
    if is_regional_indicator(prev) && is_regional_indicator(cur) {
        let run = chars[..i]
            .iter()
            .rev()
            .take_while(|c| is_regional_indicator(**c))
            .count();
        return run % 2 == 0;
    }
    true
}

fn is_regional_indicator(c: char) -> bool {
    ('\u{1F1E6}'..='\u{1F1FF}').contains(&c)
}

/// Combining / extend characters that must stay with their base:
/// general combining blocks, Arabic-script harakat and Quranic marks,
/// Hebrew points, Indic vowel signs (common blocks), variation
/// selectors and emoji modifiers.
fn is_extend(c: char) -> bool {
    matches!(c,
        '\u{0300}'..='\u{036F}'   // combining diacriticals
        | '\u{0483}'..='\u{0489}' // Cyrillic combining
        | '\u{0591}'..='\u{05BD}' | '\u{05BF}' | '\u{05C1}'..='\u{05C2}'
        | '\u{05C4}'..='\u{05C7}' // Hebrew points
        | '\u{0610}'..='\u{061A}' // Arabic signs
        | '\u{064B}'..='\u{065F}' // Arabic harakat
        | '\u{0670}'              // Arabic superscript alef
        | '\u{06D6}'..='\u{06DC}' | '\u{06DF}'..='\u{06E4}'
        | '\u{06E7}'..='\u{06E8}' | '\u{06EA}'..='\u{06ED}' // Quranic marks
        | '\u{0711}' | '\u{0730}'..='\u{074A}' // Syriac
        | '\u{07A6}'..='\u{07B0}' // Thaana vowel signs
        | '\u{0816}'..='\u{0819}' | '\u{081B}'..='\u{0823}'
        | '\u{0825}'..='\u{0827}' | '\u{0829}'..='\u{082D}' // Samaritan
        | '\u{0859}'..='\u{085B}' // Mandaic
        | '\u{08E3}'..='\u{0902}' // Arabic extended / Devanagari signs
        | '\u{093A}' | '\u{093C}' | '\u{0941}'..='\u{0948}'
        | '\u{094D}' | '\u{0951}'..='\u{0957}' | '\u{0962}'..='\u{0963}'
        | '\u{0981}' | '\u{09BC}' | '\u{09C1}'..='\u{09C4}' | '\u{09CD}'
        | '\u{09E2}'..='\u{09E3}' // Bengali signs
        | '\u{0A01}'..='\u{0A02}' | '\u{0A3C}' | '\u{0A41}'..='\u{0A42}'
        | '\u{0A47}'..='\u{0A48}' | '\u{0A4B}'..='\u{0A4D}' | '\u{0A51}'
        | '\u{0A70}'..='\u{0A71}' | '\u{0A75}' // Gurmukhi
        | '\u{0A81}'..='\u{0A82}' | '\u{0ABC}' | '\u{0AC1}'..='\u{0AC5}'
        | '\u{0AC7}'..='\u{0AC8}' | '\u{0ACD}' | '\u{0AE2}'..='\u{0AE3}'
        | '\u{0B01}' | '\u{0B3C}' | '\u{0B3F}' | '\u{0B41}'..='\u{0B44}'
        | '\u{0B4D}' | '\u{0B56}' | '\u{0B62}'..='\u{0B63}' // Oriya
        | '\u{0B82}' | '\u{0BC0}' | '\u{0BCD}' // Tamil
        | '\u{0C3E}'..='\u{0C40}' | '\u{0C46}'..='\u{0C48}'
        | '\u{0C4A}'..='\u{0C4D}' | '\u{0C55}'..='\u{0C56}'
        | '\u{0C62}'..='\u{0C63}' // Telugu
        | '\u{0C81}' | '\u{0CBC}' | '\u{0CBF}' | '\u{0CC6}'
        | '\u{0CCC}'..='\u{0CCD}' | '\u{0CE2}'..='\u{0CE3}' // Kannada
        | '\u{0D01}' | '\u{0D41}'..='\u{0D44}' | '\u{0D4D}'
        | '\u{0D62}'..='\u{0D63}' // Malayalam
        | '\u{0DCA}' | '\u{0DD2}'..='\u{0DD4}' | '\u{0DD6}' // Sinhala
        | '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' // Thai
        | '\u{0EB1}' | '\u{0EB4}'..='\u{0EB9}' | '\u{0EBB}'..='\u{0EBC}'
        | '\u{0EC8}'..='\u{0ECD}' // Lao
        | '\u{0F18}'..='\u{0F19}' | '\u{0F35}' | '\u{0F37}' | '\u{0F39}'
        | '\u{0F71}'..='\u{0F7E}' | '\u{0F80}'..='\u{0F84}'
        | '\u{0F86}'..='\u{0F87}' | '\u{0F8D}'..='\u{0F97}'
        | '\u{0F99}'..='\u{0FBC}' | '\u{0FC6}' // Tibetan
        | '\u{102D}'..='\u{1030}' | '\u{1032}'..='\u{1037}'
        | '\u{1039}'..='\u{103A}' | '\u{103D}'..='\u{103E}' // Myanmar
        | '\u{17B4}'..='\u{17B5}' | '\u{17B7}'..='\u{17BD}' | '\u{17C6}'
        | '\u{17C9}'..='\u{17D3}' | '\u{17DD}' // Khmer
        | '\u{180B}'..='\u{180E}' // Mongolian free variation selectors
        | '\u{18A9}'
        | '\u{1920}'..='\u{1922}' | '\u{1927}'..='\u{1928}' | '\u{1932}'
        | '\u{1939}'..='\u{193B}' // Limbu
        | '\u{1A17}'..='\u{1A18}' | '\u{1A1B}' | '\u{1A56}'
        | '\u{1A58}'..='\u{1A5E}' | '\u{1A60}' | '\u{1A62}'
        | '\u{1A65}'..='\u{1A6C}' | '\u{1A73}'..='\u{1A7C}' | '\u{1A7F}'
        | '\u{1AB0}'..='\u{1ABE}' // combining diacriticals extended
        | '\u{1B00}'..='\u{1B03}' | '\u{1B34}' | '\u{1B36}'..='\u{1B3A}'
        | '\u{1B3C}' | '\u{1B42}' // Balinese
        | '\u{1B6B}'..='\u{1B73}' // Sundanese
        | '\u{1B80}'..='\u{1B81}' | '\u{1BA2}'..='\u{1BA5}'
        | '\u{1BA8}'..='\u{1BA9}' | '\u{1BAB}' // Lepcha
        | '\u{1BE6}' | '\u{1BE8}'..='\u{1BE9}' | '\u{1BED}'
        | '\u{1BEF}'..='\u{1BF1}' // Batak
        | '\u{1C2C}'..='\u{1C33}' | '\u{1C36}'..='\u{1C37}' // Ol Chiki
        | '\u{1CD0}'..='\u{1CD2}' | '\u{1CD4}'..='\u{1CE0}'
        | '\u{1CE2}'..='\u{1CE8}' | '\u{1CED}' | '\u{1CF4}'
        | '\u{1CF8}'..='\u{1CF9}' // Vedic
        | '\u{1DC0}'..='\u{1DF5}' | '\u{1DFC}'..='\u{1DFF}'
        | '\u{20D0}'..='\u{20F0}' // combining marks for symbols
        | '\u{2CEF}'..='\u{2CF1}' | '\u{2D7F}'
        | '\u{2DE0}'..='\u{2DFF}' // Cyrillic extended combining
        | '\u{302A}'..='\u{302D}' | '\u{3099}'..='\u{309A}'
        | '\u{A66F}'..='\u{A672}' | '\u{A674}'..='\u{A67D}' | '\u{A69E}'..='\u{A69F}'
        | '\u{A6F0}'..='\u{A6F1}'
        | '\u{A802}' | '\u{A806}' | '\u{A80B}' | '\u{A825}'..='\u{A826}'
        | '\u{A8C4}' | '\u{A8E0}'..='\u{A8F1}'
        | '\u{A926}'..='\u{A92D}' | '\u{A947}'..='\u{A951}'
        | '\u{A980}'..='\u{A982}' | '\u{A9B3}' | '\u{A9B6}'..='\u{A9B9}'
        | '\u{A9BC}' | '\u{A9E5}'
        | '\u{AA29}'..='\u{AA2E}' | '\u{AA31}'..='\u{AA32}'
        | '\u{AA35}'..='\u{AA36}' | '\u{AA43}' | '\u{AA4C}'
        | '\u{AA7C}'
        | '\u{AAB0}' | '\u{AAB2}'..='\u{AAB4}' | '\u{AAB7}'..='\u{AAB8}'
        | '\u{AABE}'..='\u{AABF}' | '\u{AAC1}'
        | '\u{AAEC}'..='\u{AAED}' | '\u{AAF6}'
        | '\u{ABE5}' | '\u{ABE8}' | '\u{ABED}'
        | '\u{FB1E}'
        | '\u{FE00}'..='\u{FE0F}' // variation selectors
        | '\u{FE20}'..='\u{FE2F}' // combining half marks
        | '\u{101FD}' | '\u{102E0}' | '\u{10376}'..='\u{1037A}'
        | '\u{10A01}'..='\u{10A03}' | '\u{10A05}'..='\u{10A06}' | '\u{10A0C}'..='\u{10A0F}'
        | '\u{10A38}'..='\u{10A3A}' | '\u{10A3F}' | '\u{10AE5}'..='\u{10AE6}'
        | '\u{11001}' | '\u{11038}'..='\u{11046}' | '\u{1107F}'..='\u{11081}'
        | '\u{110B3}'..='\u{110B6}' | '\u{110B9}'..='\u{110BA}'
        | '\u{11100}'..='\u{11102}' | '\u{11127}'..='\u{1112B}' | '\u{1112D}'..='\u{11134}'
        | '\u{11173}' | '\u{11180}'..='\u{11181}' | '\u{111B6}'..='\u{111BE}'
        | '\u{111CA}'..='\u{111CC}'
        | '\u{1122F}'..='\u{11231}' | '\u{11234}'
        | '\u{112DF}' | '\u{112E3}'..='\u{112EA}'
        | '\u{11300}'..='\u{11301}' | '\u{1133C}' | '\u{11340}'
        | '\u{11366}'..='\u{1136C}' | '\u{11370}'..='\u{11374}'
        | '\u{11438}'..='\u{1143F}' | '\u{11442}'..='\u{11444}' | '\u{11446}'
        | '\u{114B3}'..='\u{114B8}' | '\u{114BA}' | '\u{114BF}'..='\u{114C0}'
        | '\u{114C2}'..='\u{114C3}'
        | '\u{115B2}'..='\u{115B5}' | '\u{115BC}'..='\u{115BD}' | '\u{115BF}'..='\u{115C0}'
        | '\u{115DC}'..='\u{115DD}'
        | '\u{11633}'..='\u{1163A}' | '\u{1163D}' | '\u{1163F}'..='\u{11640}'
        | '\u{116AB}' | '\u{116AD}' | '\u{116B0}'..='\u{116B5}' | '\u{116B7}'
        | '\u{1171D}'..='\u{1171F}' | '\u{11722}'..='\u{11725}' | '\u{11727}'..='\u{1172B}'
        | '\u{11C30}'..='\u{11C36}' | '\u{11C38}'..='\u{11C3D}' | '\u{11C3F}'
        | '\u{11C92}'..='\u{11CA7}' | '\u{11CAA}'..='\u{11CB0}' | '\u{11CB2}'..='\u{11CB3}'
        | '\u{11CB5}'..='\u{11CB6}'
        | '\u{16AF0}'..='\u{16AF4}' | '\u{16B30}'..='\u{16B36}'
        | '\u{16F8F}'..='\u{16F92}'
        | '\u{1BC9D}'..='\u{1BC9E}'
        | '\u{1D167}'..='\u{1D169}' | '\u{1D173}'..='\u{1D182}'
        | '\u{1D185}'..='\u{1D18B}' | '\u{1D1AA}'..='\u{1D1AD}'
        | '\u{1D242}'..='\u{1D244}'
        | '\u{1DA00}'..='\u{1DA36}' | '\u{1DA3B}'..='\u{1DA6C}'
        | '\u{1DA75}' | '\u{1DA84}' | '\u{1DA9B}'..='\u{1DA9F}'
        | '\u{1DAA1}'..='\u{1DAAF}'
        | '\u{1E000}'..='\u{1E006}' | '\u{1E008}'..='\u{1E018}'
        | '\u{1E01B}'..='\u{1E021}' | '\u{1E023}'..='\u{1E024}'
        | '\u{1E026}'..='\u{1E02A}'
        | '\u{1F3FB}'..='\u{1F3FF}' // emoji skin-tone modifiers
        | '\u{E0100}'..='\u{E01EF}' // variation selectors supplement
    )
}

/// Minimal single-range update turning `old` into `new`, or `None`
/// when they are identical. Common prefix and suffix are kept; the
/// cut points are then moved outward (prefix shrinks, suffix shrinks)
/// until both lie on grapheme boundaries in both strings, so the
/// replaced range never starts or ends inside a cluster.
pub fn diff_update(old: &str, new: &str) -> Option<TextUpdate> {
    if old == new {
        return None;
    }
    let old_chars: Vec<char> = old.chars().collect();
    let new_chars: Vec<char> = new.chars().collect();
    let max_prefix = old_chars.len().min(new_chars.len());
    let mut prefix = 0;
    while prefix < max_prefix && old_chars[prefix] == new_chars[prefix] {
        prefix += 1;
    }
    let max_suffix = (old_chars.len() - prefix).min(new_chars.len() - prefix);
    let mut suffix = 0;
    while suffix < max_suffix
        && old_chars[old_chars.len() - 1 - suffix] == new_chars[new_chars.len() - 1 - suffix]
    {
        suffix += 1;
    }
    // Snap cut points to grapheme boundaries in both strings.
    while prefix > 0
        && !(is_grapheme_boundary(&old_chars, prefix) && is_grapheme_boundary(&new_chars, prefix))
    {
        prefix -= 1;
    }
    while suffix > 0 {
        let old_cut = old_chars.len() - suffix;
        let new_cut = new_chars.len() - suffix;
        if is_grapheme_boundary(&old_chars, old_cut) && is_grapheme_boundary(&new_chars, new_cut) {
            break;
        }
        suffix -= 1;
    }
    let delete_chars = old_chars.len() - prefix - suffix;
    let insert: String = new_chars[prefix..new_chars.len() - suffix].iter().collect();
    let byte_start: usize = old_chars[..prefix].iter().map(|c| c.len_utf8()).sum();
    let delete_bytes: usize = old_chars[prefix..prefix + delete_chars]
        .iter()
        .map(|c| c.len_utf8())
        .sum();
    let utf16_start: usize = old_chars[..prefix].iter().map(|c| c.len_utf16()).sum();
    let delete_utf16: usize = old_chars[prefix..prefix + delete_chars]
        .iter()
        .map(|c| c.len_utf16())
        .sum();
    Some(TextUpdate {
        char_start: prefix,
        delete_chars,
        byte_start,
        delete_bytes,
        utf16_start,
        delete_utf16,
        insert,
    })
}

/// Apply a [`TextUpdate`] to `old`. Returns `None` if the update does
/// not fit `old` (out of range or not on char boundaries) — shells
/// must treat that as "editor diverged" and fall back, never guess.
pub fn apply_update(old: &str, update: &TextUpdate) -> Option<String> {
    let end = update.byte_start.checked_add(update.delete_bytes)?;
    if end > old.len() || !old.is_char_boundary(update.byte_start) || !old.is_char_boundary(end) {
        return None;
    }
    let mut out = String::with_capacity(old.len() - update.delete_bytes + update.insert.len());
    out.push_str(&old[..update.byte_start]);
    out.push_str(&update.insert);
    out.push_str(&old[end..]);
    Some(out)
}

/// What kind of hypothesis the recognizer produced. `text` passed to
/// the synchronizer is always the full region text so far (committed
/// prefix plus provisional tail), never just the delta — shells build
/// it from `Event::Commit/Partial/Replace` exactly as the FFI stream
/// already does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HypothesisKind {
    /// Provisional: may be revised by the next hypothesis.
    Partial,
    /// Everything up to here is final; later partials extend it.
    Commit,
    /// Final pass result for the whole region; may revise the tail.
    Final,
    /// Whole-region replacement (decoder `Replace` event).
    Replace,
}

/// How the editor's actual region text compares to what the
/// synchronizer last wrote ([`TextSynchronizer::check_editor`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "check", rename_all = "snake_case")]
pub enum EditorCheck {
    /// Editor holds exactly what we wrote (cursor moves land here).
    InSync,
    /// User typed after the region; `suffix` is theirs and protected.
    UserAppended { suffix: String },
    /// User typed before the region; `prefix` is theirs and protected.
    UserPrepended { prefix: String },
    /// User edited inside the region (or deleted part/all of it).
    /// Rewriting it would destroy their edit: freeze the region.
    UserEditedInside,
    /// Editor region is empty while we believe it holds text: the
    /// editor was cleared or focus moved to a new field.
    EditorCleared,
}

/// Why a fallback was chosen instead of a minimal update.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FallbackReason {
    /// User edited inside the managed region.
    UserEdit,
    /// Editor was cleared / focus lost; region no longer exists.
    EditorLost,
    /// A partial revised already-committed text (decoder contract
    /// violation or final-pass rewrite delivered as partial).
    CommittedDiverged,
}

/// What the shell must do with a hypothesis. Serialized form is the
/// FFI/JNI contract (see `avatype-ffi` docs).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum SyncDecision {
    /// Hypothesis identical to what is displayed (duplicate partial,
    /// or commit/final confirming the displayed text). Do nothing.
    /// `committed` reports whether the text is now fully committed.
    NoChange { revision: u64, committed: bool },
    /// Apply this single range replacement to the region.
    Update { revision: u64, update: TextUpdate },
    /// A hypothesis with an old revision arrived late; ignore it.
    StaleIgnored { revision: u64 },
    /// Minimal update is unsafe. `text` is the full hypothesis the
    /// shell must still deliver (never silently dropped):
    /// - `UserEdit`: region is frozen; show `text` in preview and
    ///   append the final remainder as a new insertion at the end.
    /// - `EditorLost`: insert `text` as a fresh region.
    /// - `CommittedDiverged`: replace the whole region with `text`.
    Fallback {
        revision: u64,
        reason: FallbackReason,
        text: String,
    },
    /// Region is frozen after a user edit; this is a provisional
    /// hypothesis for preview only, do not write it to the editor.
    FrozenPreview { revision: u64, text: String },
    /// Region is frozen and dictation finished: append `text` (the
    /// part of the final transcript not already in the editor) as a
    /// new insertion after the frozen region.
    AppendNew { revision: u64, text: String },
}

impl SyncDecision {
    pub fn revision(&self) -> u64 {
        match self {
            SyncDecision::NoChange { revision, .. }
            | SyncDecision::Update { revision, .. }
            | SyncDecision::StaleIgnored { revision }
            | SyncDecision::Fallback { revision, .. }
            | SyncDecision::FrozenPreview { revision, .. }
            | SyncDecision::AppendNew { revision, .. } => *revision,
        }
    }
}

/// Stateful synchronizer for one dictation region in one editor.
/// Create one per dictation session (or per editor field); discard it
/// when the editor/focus changes.
#[derive(Clone, Debug, Default)]
pub struct TextSynchronizer {
    /// Text the editor region is believed to hold (our last write,
    /// plus any protected user prefix/suffix adopted since).
    displayed: String,
    /// Committed prefix of the hypothesis (never revised by partials).
    committed: String,
    /// User text adopted before/after the region; preserved verbatim
    /// around every update so we never delete what the user typed.
    protected_prefix: String,
    protected_suffix: String,
    revision: u64,
    frozen: bool,
}

impl TextSynchronizer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start managing a region that already contains `existing`
    /// (e.g. continuing dictation after existing text the shell
    /// includes in the region). It counts as committed.
    pub fn with_existing(existing: &str) -> Self {
        Self {
            displayed: existing.to_string(),
            committed: existing.to_string(),
            ..Self::default()
        }
    }

    pub fn displayed_text(&self) -> &str {
        &self.displayed
    }
    pub fn committed_text(&self) -> &str {
        &self.committed
    }
    /// Provisional (not-yet-committed) tail currently displayed,
    /// without protected user text.
    pub fn provisional_text(&self) -> &str {
        let core = self.core_displayed();
        core.strip_prefix(self.committed.as_str()).unwrap_or(core)
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn is_frozen(&self) -> bool {
        self.frozen
    }

    fn core_displayed(&self) -> &str {
        let without_prefix = self
            .displayed
            .strip_prefix(self.protected_prefix.as_str())
            .unwrap_or(&self.displayed);
        without_prefix
            .strip_suffix(self.protected_suffix.as_str())
            .unwrap_or(without_prefix)
    }

    /// Compare the editor's actual region text with our last write.
    /// Pure: does not change state. Shells call this (or pass the
    /// text to [`Self::apply`]) before applying an update whenever
    /// the user could have typed or moved to another field.
    pub fn check_editor(&self, actual: &str) -> EditorCheck {
        if actual == self.displayed {
            return EditorCheck::InSync;
        }
        if actual.is_empty() && !self.displayed.is_empty() {
            return EditorCheck::EditorCleared;
        }
        if let Some(suffix) = actual.strip_prefix(self.displayed.as_str()) {
            if !suffix.is_empty() {
                return EditorCheck::UserAppended {
                    suffix: suffix.to_string(),
                };
            }
        }
        if let Some(prefix) = actual.strip_suffix(self.displayed.as_str()) {
            if !prefix.is_empty() && !self.displayed.is_empty() {
                return EditorCheck::UserPrepended {
                    prefix: prefix.to_string(),
                };
            }
        }
        EditorCheck::UserEditedInside
    }

    /// Feed one hypothesis. `editor_actual`, when the shell can read
    /// the region back, is checked first: user appends/prepends are
    /// adopted as protected text, an inside edit freezes the region,
    /// a cleared editor restarts it. Pass `None` only when the shell
    /// owns the region exclusively (e.g. its own preview field).
    pub fn apply(
        &mut self,
        kind: HypothesisKind,
        text: &str,
        editor_actual: Option<&str>,
    ) -> SyncDecision {
        self.revision += 1;
        self.apply_inner(kind, text, editor_actual)
    }

    /// Like [`Self::apply`] with a caller-supplied revision (e.g. a
    /// sequence number from an async recognizer): a revision that is
    /// not newer than the last applied one is ignored as stale, so
    /// out-of-order partials can never rewind the editor.
    pub fn apply_revisioned(
        &mut self,
        revision: u64,
        kind: HypothesisKind,
        text: &str,
        editor_actual: Option<&str>,
    ) -> SyncDecision {
        if revision <= self.revision {
            return SyncDecision::StaleIgnored {
                revision: self.revision,
            };
        }
        self.revision = revision;
        self.apply_inner(kind, text, editor_actual)
    }

    fn apply_inner(
        &mut self,
        kind: HypothesisKind,
        text: &str,
        editor_actual: Option<&str>,
    ) -> SyncDecision {
        let revision = self.revision;
        if let Some(actual) = editor_actual {
            match self.check_editor(actual) {
                EditorCheck::InSync => {}
                EditorCheck::UserAppended { suffix } => {
                    self.protected_suffix.push_str(&suffix);
                    self.displayed = actual.to_string();
                }
                EditorCheck::UserPrepended { prefix } => {
                    self.protected_prefix = format!("{prefix}{}", self.protected_prefix);
                    self.displayed = actual.to_string();
                }
                EditorCheck::EditorCleared => {
                    // Region is gone: restart cleanly and hand the
                    // hypothesis back for fresh insertion.
                    self.displayed.clear();
                    self.committed.clear();
                    self.protected_prefix.clear();
                    self.protected_suffix.clear();
                    self.frozen = false;
                    if matches!(kind, HypothesisKind::Commit | HypothesisKind::Final) {
                        self.committed = text.to_string();
                    }
                    self.displayed = text.to_string();
                    return SyncDecision::Fallback {
                        revision,
                        reason: FallbackReason::EditorLost,
                        text: text.to_string(),
                    };
                }
                EditorCheck::UserEditedInside => {
                    self.frozen = true;
                    self.displayed = actual.to_string();
                }
            }
        }
        if self.frozen {
            return match kind {
                HypothesisKind::Partial => SyncDecision::FrozenPreview {
                    revision,
                    text: text.to_string(),
                },
                _ => {
                    // Deliver only what is not already in the editor:
                    // the final text minus the committed prefix the
                    // user kept. If it diverged entirely, deliver it
                    // whole — duplication beats silent loss, and the
                    // shell shows it as a new insertion the user sees.
                    let remainder = text
                        .strip_prefix(self.committed.as_str())
                        .filter(|_| !self.committed.is_empty())
                        .unwrap_or(text);
                    SyncDecision::AppendNew {
                        revision,
                        text: remainder.to_string(),
                    }
                }
            };
        }
        // A partial must extend the committed prefix; anything else
        // means committed text was revised. Final/Replace may do so.
        if kind == HypothesisKind::Partial
            && !self.committed.is_empty()
            && !text.starts_with(self.committed.as_str())
        {
            self.displayed = format!("{}{text}{}", self.protected_prefix, self.protected_suffix);
            return SyncDecision::Fallback {
                revision,
                reason: FallbackReason::CommittedDiverged,
                text: text.to_string(),
            };
        }
        if matches!(kind, HypothesisKind::Commit | HypothesisKind::Final) {
            self.committed = text.to_string();
        }
        if kind == HypothesisKind::Replace {
            self.committed = text.to_string();
        }
        let target = format!("{}{text}{}", self.protected_prefix, self.protected_suffix);
        match diff_update(&self.displayed, &target) {
            None => SyncDecision::NoChange {
                revision,
                committed: self.committed == text,
            },
            Some(update) => {
                self.displayed = target;
                SyncDecision::Update { revision, update }
            }
        }
    }

    /// Forget everything (new editor, new dictation). Revision keeps
    /// increasing so stale hypotheses from the old session stay stale.
    pub fn reset(&mut self) {
        self.displayed.clear();
        self.committed.clear();
        self.protected_prefix.clear();
        self.protected_suffix.clear();
        self.frozen = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply_ok(old: &str, new: &str) -> TextUpdate {
        let u = diff_update(old, new).expect("diff");
        assert_eq!(
            apply_update(old, &u).as_deref(),
            Some(new),
            "{old:?} -> {new:?}"
        );
        u
    }

    #[test]
    fn diff_minimal_prefix_suffix() {
        // Append only.
        let u = apply_ok("سلام دنیا", "سلام دنیا!");
        assert_eq!(
            (u.char_start, u.delete_chars, u.insert.as_str()),
            (9, 0, "!")
        );
        // Middle word revised, common suffix kept.
        let u = apply_ok("من به مدرسه می‌روم", "من به دانشگاه می‌روم");
        // مدرسه/دانشگاه share the final ه: minimal diff keeps it.
        assert_eq!(u.insert, "دانشگا");
        assert_eq!(u.delete_chars, "مدرس".chars().count());
        // Pure deletion, pure insertion, empty sides.
        apply_ok("abcdef", "abef");
        apply_ok("", "سلام");
        apply_ok("سلام", "");
        assert!(diff_update("same", "same").is_none());
        assert!(diff_update("", "").is_none());
    }

    #[test]
    fn diff_offsets_all_units() {
        // «سلام» = 4 chars / 8 UTF-8 bytes / 4 UTF-16 units; emoji is
        // 1 char / 4 bytes / 2 UTF-16 units.
        let u = apply_ok("سلام 😀 دنیا", "سلام 😃 دنیا");
        assert_eq!(u.char_start, 5);
        assert_eq!(u.byte_start, "سلام ".len());
        assert_eq!(u.utf16_start, 5);
        assert_eq!(u.delete_utf16, 2);
        assert_eq!(u.insert_utf16_len(), 2);
    }

    #[test]
    fn diff_never_splits_grapheme_clusters() {
        // Combining acute: e + U+0301 -> e + U+0300 must replace the
        // whole cluster, not just the mark.
        let u = apply_ok("cafe\u{301}", "cafe\u{300}");
        assert_eq!(u.char_start, 3);
        assert_eq!(u.delete_chars, 2);
        // Arabic harakat stay with their letter: the cut lands after
        // a complete letter+harakat cluster, never inside one.
        let old = "سَلَام";
        let u = apply_ok(old, "سَلَم");
        let old_chars: Vec<char> = old.chars().collect();
        assert!(is_grapheme_boundary(&old_chars, u.char_start));
        assert!(is_grapheme_boundary(
            &old_chars,
            u.char_start + u.delete_chars
        ));
        assert!(!is_grapheme_boundary(&old_chars, 1)); // before fatha
                                                       // ZWNJ: می‌خواهم -> می‌خواهیم cut must not land at the ZWNJ.
        let old = "می‌خواهم بروم";
        let new = "می‌خواهیم برویم";
        let u = apply_ok(old, new);
        let old_chars: Vec<char> = old.chars().collect();
        assert!(is_grapheme_boundary(&old_chars, u.char_start));
        assert!(is_grapheme_boundary(
            &old_chars,
            u.char_start + u.delete_chars
        ));
        // Skin tone modifier and flag pairs.
        let u = apply_ok("ok 👍🏽!", "ok 👍🏿!");
        assert_eq!(u.delete_chars, 2);
        apply_ok("پرچم 🇮🇷 است", "پرچم 🇮🇶 است");
        // CRLF not split.
        apply_ok("a\r\nb", "a\r\nc");
        let u = apply_ok("a\r\n", "a\n");
        assert_eq!(u.char_start, 1);
    }

    #[test]
    fn diff_mixed_fa_en_and_duplicates() {
        // Repeated words: suffix matching must not eat the wrong copy.
        apply_ok("سلام سلام سلام", "سلام سلام");
        apply_ok("سلام سلام", "سلام سلام سلام");
        apply_ok("با Rust و Python کار می‌کنم", "با Rust و Go کار می‌کنم");
        apply_ok("نسخه 0.5.3 منتشر شد", "نسخه 0.5.4 منتشر شد");
        // RTL + embedded LTR technical term revised in place.
        let u = apply_ok("این تابع async است", "این تابع sync است");
        assert_eq!(u.insert, "");
        assert_eq!(u.delete_chars, 1);
    }

    #[test]
    fn partial_commit_final_flow() {
        let mut s = TextSynchronizer::new();
        let mut editor = String::new();
        let step = |s: &mut TextSynchronizer, kind, text: &str, editor: &mut String| {
            match s.apply(kind, text, Some(editor.as_str())) {
                SyncDecision::Update { update, .. } => {
                    *editor = apply_update(editor, &update).unwrap();
                }
                SyncDecision::NoChange { .. } => {}
                other => panic!("unexpected {other:?}"),
            }
            assert_eq!(editor, text);
        };
        step(&mut s, HypothesisKind::Partial, "سلام", &mut editor);
        step(&mut s, HypothesisKind::Partial, "سلام دنیا", &mut editor);
        // Duplicate partial: no change, no flicker.
        assert!(matches!(
            s.apply(HypothesisKind::Partial, "سلام دنیا", Some(&editor)),
            SyncDecision::NoChange { .. }
        ));
        step(&mut s, HypothesisKind::Commit, "سلام دنیا.", &mut editor);
        assert_eq!(s.committed_text(), "سلام دنیا.");
        assert_eq!(s.provisional_text(), "");
        step(
            &mut s,
            HypothesisKind::Partial,
            "سلام دنیا. چطوری",
            &mut editor,
        );
        assert_eq!(s.provisional_text(), " چطوری");
        // Final pass revises the provisional tail only.
        step(
            &mut s,
            HypothesisKind::Final,
            "سلام دنیا. چطوری؟",
            &mut editor,
        );
        assert_eq!(s.committed_text(), "سلام دنیا. چطوری؟");
    }

    #[test]
    fn stale_revisions_ignored() {
        let mut s = TextSynchronizer::new();
        assert!(matches!(
            s.apply_revisioned(5, HypothesisKind::Partial, "سلام", None),
            SyncDecision::Update { .. }
        ));
        assert!(matches!(
            s.apply_revisioned(5, HypothesisKind::Partial, "سلام دنیا", None),
            SyncDecision::StaleIgnored { .. }
        ));
        assert!(matches!(
            s.apply_revisioned(3, HypothesisKind::Final, "خداحافظ", None),
            SyncDecision::StaleIgnored { .. }
        ));
        assert_eq!(s.displayed_text(), "سلام");
        assert!(matches!(
            s.apply_revisioned(6, HypothesisKind::Final, "سلام.", None),
            SyncDecision::Update { .. }
        ));
    }

    #[test]
    fn user_append_and_prepend_are_protected() {
        let mut s = TextSynchronizer::new();
        s.apply(HypothesisKind::Partial, "سلام دنیا", None);
        // User typed "!" after the region; next partial must keep it.
        let d = s.apply(HypothesisKind::Partial, "سلام دنیا خوب", Some("سلام دنیا!"));
        let SyncDecision::Update { update, .. } = d else {
            panic!("{d:?}")
        };
        assert_eq!(
            apply_update("سلام دنیا!", &update).as_deref(),
            Some("سلام دنیا خوب!")
        );
        // User prepended a greeting before the region.
        let d = s.apply(
            HypothesisKind::Final,
            "سلام دنیا خوب.",
            Some("هی! سلام دنیا خوب!"),
        );
        let SyncDecision::Update { update, .. } = d else {
            panic!("{d:?}")
        };
        assert_eq!(
            apply_update("هی! سلام دنیا خوب!", &update).as_deref(),
            Some("هی! سلام دنیا خوب.!")
        );
    }

    #[test]
    fn user_edit_inside_freezes_and_final_is_not_lost() {
        let mut s = TextSynchronizer::new();
        s.apply(HypothesisKind::Commit, "سلام دنیا.", None);
        s.apply(HypothesisKind::Partial, "سلام دنیا. من خوبم", None);
        // User corrected a word inside the region.
        let d = s.apply(
            HypothesisKind::Partial,
            "سلام دنیا. من خوبم و خوشحالم",
            Some("سلام رفیق. من خوبم"),
        );
        assert!(matches!(d, SyncDecision::FrozenPreview { .. }), "{d:?}");
        assert!(s.is_frozen());
        // Final: only the part beyond the committed prefix is appended
        // as a new insertion; the user's edit stays untouched.
        let d = s.apply(HypothesisKind::Final, "سلام دنیا. من خوبم و خوشحالم.", None);
        assert_eq!(
            d,
            SyncDecision::AppendNew {
                revision: s.revision(),
                text: " من خوبم و خوشحالم.".to_string()
            }
        );
    }

    #[test]
    fn editor_cleared_restarts_region() {
        let mut s = TextSynchronizer::new();
        s.apply(HypothesisKind::Partial, "سلام دنیا", None);
        let d = s.apply(HypothesisKind::Partial, "سلام دنیا خوب", Some(""));
        assert!(matches!(
            d,
            SyncDecision::Fallback {
                reason: FallbackReason::EditorLost,
                ..
            }
        ));
        assert_eq!(s.displayed_text(), "سلام دنیا خوب");
        // And synchronization continues from the fresh region.
        assert!(matches!(
            s.apply(HypothesisKind::Final, "سلام دنیا خوب.", Some("سلام دنیا خوب")),
            SyncDecision::Update { .. }
        ));
    }

    #[test]
    fn partial_revising_committed_is_fallback_not_silent() {
        let mut s = TextSynchronizer::new();
        s.apply(HypothesisKind::Commit, "سلام دنیا.", None);
        let d = s.apply(HypothesisKind::Partial, "خداحافظ دنیا. من", None);
        assert!(matches!(
            d,
            SyncDecision::Fallback {
                reason: FallbackReason::CommittedDiverged,
                ..
            }
        ));
        // Replace (decoder Replace event) may revise committed text.
        let mut s = TextSynchronizer::new();
        s.apply(HypothesisKind::Commit, "سلام دنیا.", None);
        assert!(matches!(
            s.apply(HypothesisKind::Replace, "سلام رفیق.", None),
            SyncDecision::Update { .. }
        ));
        assert_eq!(s.committed_text(), "سلام رفیق.");
    }

    #[test]
    fn check_editor_classification() {
        let mut s = TextSynchronizer::new();
        s.apply(HypothesisKind::Partial, "سلام", None);
        assert_eq!(s.check_editor("سلام"), EditorCheck::InSync);
        assert_eq!(
            s.check_editor("سلام!"),
            EditorCheck::UserAppended { suffix: "!".into() }
        );
        assert_eq!(
            s.check_editor("هی سلام"),
            EditorCheck::UserPrepended {
                prefix: "هی ".into()
            }
        );
        assert_eq!(s.check_editor("سلا"), EditorCheck::UserEditedInside);
        assert_eq!(s.check_editor(""), EditorCheck::EditorCleared);
        // Empty region: anything typed is an append, not an edit.
        let s = TextSynchronizer::new();
        assert_eq!(
            s.check_editor("سلام"),
            EditorCheck::UserAppended {
                suffix: "سلام".into()
            }
        );
    }

    #[test]
    fn decision_json_shape_is_stable() {
        // The FFI/JNI contract: shells parse this JSON.
        let d = SyncDecision::Update {
            revision: 7,
            update: diff_update("سلام", "سلام دنیا").unwrap(),
        };
        let json = serde_json::to_value(&d).unwrap();
        assert_eq!(json["action"], "update");
        assert_eq!(json["revision"], 7);
        assert_eq!(json["update"]["insert"], " دنیا");
        assert_eq!(json["update"]["utf16_start"], 4);
    }
}
