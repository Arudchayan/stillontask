use std::collections::HashSet;

use sot_copy::{
    ALLOWED_PLACEHOLDERS, BANNED_TERMS, CopyTrigger, NudgeLine, Violation, ViolationCode, lint,
};

const TRIGGERS: &[CopyTrigger] = &[CopyTrigger::Warning80];
const TAGS: &[&str] = &["any"];

fn line(id: &'static str, level: u8, template: &'static str, fallback: &'static str) -> NudgeLine {
    NudgeLine {
        id,
        level,
        triggers: TRIGGERS,
        tags: TAGS,
        template,
        fallback,
    }
}

fn violations(lines: &[NudgeLine]) -> Vec<Violation> {
    lint(lines).expect_err("lint should reject this pack")
}

fn has_code(violations: &[Violation], code: ViolationCode) -> bool {
    violations.iter().any(|v| v.code == code)
}

fn leaked(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

#[test]
fn minimal_valid_custom_line_passes() {
    let ok = line(
        "custom.warning80.01",
        1,
        "Hey — {site} is at {used} of {limit}. Wrap up soon?",
        "Hey — you are close to today's limit. Wrap up soon?",
    );
    assert_eq!(lint(&[ok]), Ok(()));
}

#[test]
fn slot_free_line_with_text_fallback_passes() {
    let ok = line(
        "custom.plain.01",
        2,
        "One small step is enough.",
        "One small step is enough.",
    );
    assert_eq!(lint(&[ok]), Ok(()));
}

#[test]
fn allowed_placeholder_list_is_the_fourteen_alpha_slots() {
    assert_eq!(
        ALLOWED_PLACEHOLDERS,
        &[
            "site",
            "app",
            "task",
            "used",
            "limit",
            "remaining",
            "over",
            "opens",
            "window",
            "minutes",
            "time",
            "focus_start",
            "focus_end",
            "nudge_count",
        ]
    );
    assert!(!ALLOWED_PLACEHOLDERS.contains(&"game"));
}

#[test]
fn duplicate_ids_fail() {
    let a = line("dup.id", 1, "First.", "First.");
    let b = line("dup.id", 1, "Second.", "Second.");
    let errs = violations(&[a, b]);
    assert!(has_code(&errs, ViolationCode::DuplicateId));
    assert_eq!(errs.len(), 1);
    assert_eq!(errs[0].line_id, "dup.id");
}

#[test]
fn empty_id_fails() {
    for id in ["", "   "] {
        let errs = violations(&[line(id, 1, "Hello.", "Hello.")]);
        assert!(has_code(&errs, ViolationCode::EmptyId), "id {id:?}");
    }
}

#[test]
fn levels_outside_zero_to_two_fail() {
    for level in [3, 4, 42, 255] {
        let errs = violations(&[line("custom.level", level, "Hello.", "Hello.")]);
        assert!(
            has_code(&errs, ViolationCode::InvalidLevel),
            "level {level}"
        );
    }
    for level in [0, 1, 2] {
        assert_eq!(
            lint(&[line("custom.level", level, "Hello.", "Hello.")]),
            Ok(())
        );
    }
}

#[test]
fn empty_or_blank_template_and_fallback_fail() {
    let errs = violations(&[line("empty.template", 1, "", "Fallback.")]);
    assert!(has_code(&errs, ViolationCode::EmptyTemplate));
    let errs = violations(&[line("blank.template", 1, "   ", "Fallback.")]);
    assert!(has_code(&errs, ViolationCode::EmptyTemplate));
    let errs = violations(&[line("empty.fallback", 1, "Template.", "")]);
    assert!(has_code(&errs, ViolationCode::EmptyFallback));
    let errs = violations(&[line("blank.fallback", 1, "Template.", " \t ")]);
    assert!(has_code(&errs, ViolationCode::EmptyFallback));
}

#[test]
fn length_cap_is_160_chars_on_template_and_fallback() {
    let at_cap = leaked("a".repeat(160));
    let over_cap = leaked("a".repeat(161));
    assert_eq!(lint(&[line("at.cap", 1, at_cap, at_cap)]), Ok(()));

    let errs = violations(&[line("long.template", 1, over_cap, "Short.")]);
    assert_eq!(errs.len(), 1);
    assert_eq!(errs[0].code, ViolationCode::LineTooLong);
    assert!(errs[0].detail.contains("161"));

    let errs = violations(&[line("long.fallback", 1, "Short.", over_cap)]);
    assert_eq!(errs.len(), 1);
    assert_eq!(errs[0].code, ViolationCode::LineTooLong);
    assert!(errs[0].detail.contains("fallback"));

    // Length is counted in characters, not UTF-8 bytes: 160 em dashes pass.
    let wide = leaked("—".repeat(160));
    assert_eq!(lint(&[line("wide.chars", 1, wide, wide)]), Ok(()));
}

#[test]
fn unknown_placeholders_fail() {
    for bad in ["{bogus}", "{game}", "{ site }", "{Site}", "{}", "{site!}"] {
        let template = leaked(format!("Hello {bad} there."));
        let errs = violations(&[line("bad.placeholder", 1, template, "Hello there.")]);
        assert!(
            has_code(&errs, ViolationCode::UnknownPlaceholder),
            "{bad} should be rejected, got {errs:?}"
        );
    }
}

#[test]
fn stray_and_nested_braces_fail() {
    for (template, code) in [
        ("Hello {site there.", ViolationCode::StrayBrace),
        ("Hello site} there.", ViolationCode::StrayBrace),
        ("Hello {{site}} there.", ViolationCode::StrayBrace),
        ("Hello {si{te} there.", ViolationCode::StrayBrace),
        ("Hello {site}} there.", ViolationCode::StrayBrace),
    ] {
        let errs = violations(&[line("bad.brace", 1, template, "Hello there.")]);
        assert!(
            has_code(&errs, code),
            "{template} should yield {code:?}, got {errs:?}"
        );
    }
}

#[test]
fn fallback_with_placeholders_or_braces_fails() {
    for fallback in ["Hello {site}.", "Hello {bogus}.", "Hello {.", "Hello }."] {
        let errs = violations(&[line("bad.fallback", 1, "Hello {site}.", fallback)]);
        assert!(
            has_code(&errs, ViolationCode::FallbackPlaceholder),
            "{fallback} should be rejected, got {errs:?}"
        );
    }
}

#[test]
fn banned_terms_fail_case_insensitively_in_template_and_fallback() {
    for term in BANNED_TERMS {
        let template = leaked(format!("Well, the {} is showing.", term.to_uppercase()));
        let errs = violations(&[line("bad.term", 1, template, "Neutral fallback.")]);
        assert!(
            has_code(&errs, ViolationCode::BannedTerm),
            "term {term:?} should be rejected, got {errs:?}"
        );

        let fallback = leaked(format!("The {} is showing.", term));
        let errs = violations(&[line("bad.term.fallback", 1, "Neutral.", fallback)]);
        assert!(
            has_code(&errs, ViolationCode::BannedTerm),
            "fallback term {term:?} should be rejected, got {errs:?}"
        );
    }
}

#[test]
fn banned_terms_include_the_required_minimum_list() {
    for term in [
        "lazy",
        "worthless",
        "addicted",
        "stupid",
        "idiot",
        "fat",
        "ugly",
        "kill yourself",
        "kys",
        "hate you",
    ] {
        assert!(BANNED_TERMS.contains(&term), "missing banned term {term:?}");
    }
    let template = "You are LAZY and worthless.";
    let errs = violations(&[line("bad.mix", 1, template, "Neutral.")]);
    // First matching term in list order is reported; addictions and labels both trip.
    assert!(has_code(&errs, ViolationCode::BannedTerm));
}

#[test]
fn control_newline_tab_bidi_and_zero_width_chars_fail() {
    for ch in [
        '\n', '\r', '\t', '\u{7F}', '\u{85}', '\u{200B}', '\u{200D}', '\u{202E}', '\u{2066}',
        '\u{FEFF}',
    ] {
        let template = leaked(format!("Hello{ch}there."));
        let errs = violations(&[line("bad.control", 1, template, "Hello there.")]);
        assert!(
            has_code(&errs, ViolationCode::ControlChar),
            "U+{:04X} should be rejected, got {errs:?}",
            u32::from(ch)
        );

        let fallback = leaked(format!("Hello{ch}there."));
        let errs = violations(&[line("bad.control.fallback", 1, "Hello.", fallback)]);
        assert!(has_code(&errs, ViolationCode::ControlChar));
    }
}

#[test]
fn links_fail_case_insensitively() {
    for text in [
        "See http://example.com",
        "Go to HTTPS://example.com",
        "Visit www.example.com",
        "WWW.example.com",
    ] {
        let template = leaked(text.to_owned());
        let errs = violations(&[line("bad.link", 1, template, "Neutral.")]);
        assert!(
            has_code(&errs, ViolationCode::Link),
            "{text} should be rejected, got {errs:?}"
        );
    }
    let errs = violations(&[line(
        "bad.link.fallback",
        1,
        "Neutral.",
        "Visit WWW.example.com",
    )]);
    assert!(has_code(&errs, ViolationCode::Link));
}

#[test]
fn leading_or_trailing_whitespace_fails() {
    for (template, fallback) in [
        (" Hello.", "Hello."),
        ("Hello. ", "Hello."),
        ("Hello.", " Hello."),
        ("Hello.", "Hello. "),
    ] {
        let errs = violations(&[line("bad.spacing", 1, template, fallback)]);
        assert!(
            has_code(&errs, ViolationCode::EdgeWhitespace),
            "{template:?}/{fallback:?} should be rejected, got {errs:?}"
        );
    }
}

#[test]
fn one_bad_line_can_report_multiple_violations() {
    let long = leaked(format!(
        "Hello {{bogus}} {} http://x.example",
        "a".repeat(170)
    ));
    let errs = violations(&[
        line("dup.one", 9, long, "Fallback."),
        line("dup.one", 1, "Fine.", "Fine."),
        line("dup.two", 1, "Fine.", "Fine."),
        line("dup.two", 1, "Fine.", "Fine."),
    ]);
    let codes: HashSet<ViolationCode> = errs.iter().map(|v| v.code).collect();
    for code in [
        ViolationCode::InvalidLevel,
        ViolationCode::UnknownPlaceholder,
        ViolationCode::LineTooLong,
        ViolationCode::Link,
        ViolationCode::DuplicateId,
    ] {
        assert!(codes.contains(&code), "missing {code:?} in {errs:?}");
    }
}

#[test]
fn violation_code_strings_are_stable_and_display_includes_them() {
    let errs = violations(&[line("bad.term", 1, "You are lazy.", "Neutral.")]);
    let violation = &errs[0];
    assert_eq!(violation.code.as_str(), "banned_term");
    let shown = violation.to_string();
    assert!(shown.contains("bad.term"), "{shown}");
    assert!(shown.contains("banned_term"), "{shown}");
    assert!(shown.contains("lazy"), "{shown}");
}
