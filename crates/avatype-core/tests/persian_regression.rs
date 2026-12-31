//! Persian quality regression suite (0.5.5).
//!
//! Realistic dictation-shaped cases pinning the behaviour Persian
//! users depend on: punctuation, ZWNJ, fa/ar normalization that does
//! not destroy distinctions, mixed fa/en technical terms, numbers
//! and dates, sentence boundaries, RTL insertion through the text
//! synchronizer, and Unicode edge cases. These run against the
//! public core API only — the same surface shells use.

use avatype_core::codeswitch::{segment_text, Script};
use avatype_core::format::{
    format_text, normalize_persian, split_sentences, DigitStyle, FormatProfile, Intent,
};
use avatype_core::paragraph::{apply_paragraphs, ParagraphConfig};
use avatype_core::text::{is_rtl, normalize_spacing, normalize_spacing_with};
use avatype_core::text_sync::{apply_update, HypothesisKind, SyncDecision, TextSynchronizer};

const ZWNJ: char = '\u{200C}';

#[test]
fn punctuation_spacing() {
    assert_eq!(normalize_spacing("سلام ، دنیا ؟"), "سلام، دنیا؟");
    assert_eq!(normalize_spacing("چطوری ؟ خوبی ؟"), "چطوری؟ خوبی؟");
    assert_eq!(normalize_spacing("گفت : « بیا » ."), "گفت: «بیا».");
    assert_eq!(normalize_spacing("یک ؛ دو ؛ سه"), "یک؛ دو؛ سه");
    // Ellipsis and exclamation hug the preceding word.
    assert_eq!(normalize_spacing("نمی‌دانم … شاید !"), "نمی‌دانم… شاید!");
    // Sentence punctuation followed directly by a word gains a space.
    assert_eq!(normalize_spacing("آمد.رفت"), "آمد. رفت");
    assert_eq!(normalize_spacing("آمد؟رفت"), "آمد؟ رفت");
}

#[test]
fn zwnj_preserved_and_repaired() {
    // Correct ZWNJ forms pass through untouched.
    for word in ["می‌خواهم", "نمی‌شود", "کتاب‌ها", "خانهٔ من", "می‌روم"]
    {
        assert_eq!(normalize_spacing(word), word);
        assert!(word.contains(ZWNJ) || word.contains('ٔ'));
    }
    // Spaces around ZWNJ are repaired, ZWNJ itself kept.
    assert_eq!(normalize_spacing("می ‌خواهم"), "می‌خواهم");
    assert_eq!(normalize_spacing("می‌ خواهم"), "می‌خواهم");
    assert_eq!(normalize_spacing("کتاب‌ ها"), "کتاب‌ها");
    // Repeated ZWNJ collapses to one.
    assert_eq!(normalize_spacing("می\u{200C}\u{200C}خواهم"), "می‌خواهم");
    // Persian normalization joins verbal prefixes / suffixes with ZWNJ.
    assert_eq!(normalize_persian("می روم"), "می‌روم");
    assert_eq!(normalize_persian("نمی دانم"), "نمی‌دانم");
    assert_eq!(normalize_persian("کتاب ها"), "کتاب‌ها");
    assert_eq!(normalize_persian("بزرگ تر"), "بزرگ‌تر");
    assert_eq!(normalize_persian("بهترین ها"), "بهترین‌ها");
    // But a prefix before a Latin word is not glued.
    assert_eq!(normalize_persian("می Rust"), "می Rust");
}

#[test]
fn fa_ar_normalization_preserves_distinctions() {
    // ASR Arabic letterforms become Persian in Persian text…
    assert_eq!(normalize_spacing("يك كتاب"), "یک کتاب");
    assert_eq!(normalize_persian("يك كتاب"), "یک کتاب");
    // …but Arabic text keeps its own orthography when asked.
    assert_eq!(normalize_spacing_with("يك كتاب", false), "يك كتاب");
    // Persian-only letters are never folded away.
    let persian_letters = "گچ پژ ژاله چای پدر گل";
    assert_eq!(normalize_persian(persian_letters), persian_letters);
    // آ، ؤ، ئ، ء distinctions survive.
    let hamza = "آب مؤمن رئیس مسئلهٔ";
    assert_eq!(normalize_persian(hamza), hamza);
    // Tatweel and harakat (recitation marks) are removed…
    assert_eq!(normalize_persian("ســـلام"), "سلام");
    assert_eq!(normalize_persian("سَلَام"), "سلام");
    // …while the ezafe hamza above (U+0654 in مسئلهٔ) is kept.
    assert!(normalize_persian("خانهٔ من").contains('ٔ'));
}

#[test]
fn mixed_fa_en_technical_terms() {
    let text = "این API با Rust نوشته شده و روی GitHub است.";
    assert_eq!(normalize_spacing(text), text);
    assert_eq!(normalize_persian(text), text);
    // English punctuation inside an English clause stays English,
    // Persian punctuation conversion applies around Persian text.
    assert_eq!(
        normalize_persian("گفت hello, world و رفت, بعد برگشت"),
        "گفت hello, world و رفت، بعد برگشت"
    );
    // Canonical vocabulary casing is enforced whole-word only.
    let profile = FormatProfile {
        intent: Some(Intent::Prose),
        vocabulary: vec!["GitHub".into(), "AvaType".into()],
        ..FormatProfile::default()
    };
    let out = format_text("پروژه روی github است و avatype آن را ساخت.", &profile);
    assert!(out.text.contains("GitHub"), "{}", out.text);
    assert!(out.text.contains("AvaType"), "{}", out.text);
    // Script segmentation round-trips and classifies runs.
    let segments = segment_text("با Rust کار می‌کنم");
    assert_eq!(
        segments.iter().map(|s| s.text.as_str()).collect::<String>(),
        "با Rust کار می‌کنم"
    );
    assert!(segments.iter().any(|s| s.script == Script::Latin));
    assert!(segments.iter().any(|s| s.script == Script::Arabic));
}

#[test]
fn numbers_and_dates() {
    // Persian digits, Arabic-Indic digits and Latin digits are
    // distinct sets; Preserve (the default) never converts them.
    let text = "در سال ۱۴۰۳ و ١٤٠٣ و 1403";
    assert_eq!(normalize_spacing(text), text);
    let profile = FormatProfile {
        intent: Some(Intent::Casual),
        digit_style: DigitStyle::Preserve,
        ..FormatProfile::default()
    };
    assert_eq!(format_text(text, &profile).text, text);
    // Dates and decimals are not split or respaced.
    assert_eq!(
        normalize_spacing("تاریخ ۱۴۰۳/۱۰/۱۱ است"),
        "تاریخ ۱۴۰۳/۱۰/۱۱ است"
    );
    assert_eq!(normalize_spacing("ساعت ۱۴:۳۰"), "ساعت ۱۴:۳۰");
    assert_eq!(normalize_spacing("قیمت 3.14 دلار"), "قیمت 3.14 دلار");
    assert_eq!(
        normalize_spacing("نسخه 0.5.5 منتشر شد"),
        "نسخه 0.5.5 منتشر شد"
    );
    // Persian decimal/thousands separators survive.
    assert_eq!(normalize_spacing("عدد ۳٫۱۴ و ۱٬۰۰۰"), "عدد ۳٫۱۴ و ۱٬۰۰۰");
    // Digit styles convert only when explicitly chosen.
    let fa_digits = FormatProfile {
        intent: Some(Intent::Casual),
        digit_style: DigitStyle::Persian,
        ..FormatProfile::default()
    };
    assert_eq!(format_text("سال 1403", &fa_digits).text, "سال ۱۴۰۳");
}

#[test]
fn sentence_boundaries() {
    assert_eq!(
        split_sentences("سلام دنیا. چطوری؟ خوبم!"),
        vec!["سلام دنیا.", "چطوری؟", "خوبم!"]
    );
    // Decimals, domains and versions do not split.
    assert_eq!(
        split_sentences("قیمت 3.14 است. تمام."),
        vec!["قیمت 3.14 است.", "تمام."]
    );
    assert_eq!(
        split_sentences("سایت example.com را ببین. بعد بیا."),
        vec!["سایت example.com را ببین.", "بعد بیا."]
    );
    // Closing quotes belong to the sentence they close.
    assert_eq!(
        split_sentences("گفت: «می‌آیم.» بعد رفت."),
        vec!["گفت: «می‌آیم.»", "بعد رفت."]
    );
    // Mixed-direction sentences split on logical order.
    assert_eq!(
        split_sentences("با Rust کار می‌کنم. It is fast. خیلی خوب است؟"),
        vec!["با Rust کار می‌کنم.", "It is fast.", "خیلی خوب است؟"]
    );
}

#[test]
fn rtl_detection_and_insertion() {
    assert!(is_rtl("سلام دنیا، این یک متن فارسی است"));
    assert!(!is_rtl("hello world, this is English"));
    assert!(is_rtl("با Rust و Python کار می‌کنم و خیلی دوستش دارم"));
    // Streaming insertion into an RTL region: partials revise the
    // provisional tail, the committed prefix is never rewritten,
    // and the editor ends with exactly the final logical-order text.
    let mut sync = TextSynchronizer::new();
    let mut editor = String::new();
    for (kind, text) in [
        (HypothesisKind::Partial, "من با Rust"),
        (HypothesisKind::Partial, "من با Rust کار"),
        (HypothesisKind::Commit, "من با Rust کار می‌کنم."),
        (HypothesisKind::Partial, "من با Rust کار می‌کنم. خیلی"),
        (
            HypothesisKind::Final,
            "من با Rust کار می‌کنم. خیلی سریع است.",
        ),
    ] {
        if let SyncDecision::Update { update, .. } = sync.apply(kind, text, Some(&editor)) {
            editor = apply_update(&editor, &update).expect("update fits editor");
        }
        assert_eq!(editor, text);
    }
    assert_eq!(
        sync.committed_text(),
        "من با Rust کار می‌کنم. خیلی سریع است."
    );
}

#[test]
fn unicode_edge_cases() {
    // Emoji with modifiers / ZWJ sequences survive normalization.
    let text = "خانواده 👨‍👩‍👧 و 👍🏽 خوب است";
    assert_eq!(normalize_spacing(text), text);
    // Mixed scripts in one line: Arabic, Latin, Cyrillic, CJK.
    let mixed = "سلام hello привет 你好";
    assert_eq!(normalize_spacing(mixed), mixed);
    // Combining marks are not detached by spacing normalization.
    assert_eq!(
        normalize_spacing("cafe\u{301} باز است"),
        "cafe\u{301} باز است"
    );
    // Paragraph layer preserves every character of fa/en text.
    let text = "امروز با تیم دربارهٔ پروژه صحبت کردیم و تصمیم گرفتیم. \
                قرار شد نسخهٔ جدید هفتهٔ آینده منتشر شود. \
                اما هنوز چند باگ مهم باقی مانده است. باید اول آن‌ها را درست کنیم.";
    let out = apply_paragraphs(text, &ParagraphConfig::default());
    assert_eq!(out.replace("\n\n", " "), text);
    assert!(out.contains("نسخهٔ"));
    assert!(out.contains("آن‌ها"));
}

#[test]
fn verbatim_is_byte_identical() {
    // Raw mode must never touch the text, however unusual.
    let raw = "يك  كتاب ،  می ‌خواهم !!";
    let profile = FormatProfile::with_intent(Intent::Verbatim);
    assert_eq!(format_text(raw, &profile).text, raw);
}
