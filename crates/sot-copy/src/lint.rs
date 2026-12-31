//! Validation and content-safety lint for nudge packs.

use std::collections::HashSet;
use std::fmt;

use crate::types::{MAX_LINE_CHARS, NudgeLine};

/// Placeholders a template may use; every other `{token}` is a lint error.
///
/// The list matches the slots on [`crate::RenderContext`]. `{game}` from the
/// full design's 15-slot list is deliberately absent from the slim alpha.
pub const ALLOWED_PLACEHOLDERS: &[&str] = &[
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
];

/// Banned terms, scanned case-insensitively as plain substrings.
///
/// The list is small on purpose: character labels, addiction and diagnosis
/// language, and self-harm terms from the tone guide. Because matching is by
/// substring, short terms also catch longer words that contain them (`addict`
/// catches `addicted` and `addiction`; `fat` would also match `father`).
/// Slurs are forbidden by the tone guide and human review, not enumerated here.
pub const BANNED_TERMS: &[&str] = &[
    "kill yourself",
    "hate you",
    "what's wrong with you",
    "no willpower",
    "you need therapy",
    "you should be ashamed",
    "procrastinator",
    "worthless",
    "addicted",
    "addict",
    "lazy",
    "stupid",
    "idiot",
    "pathetic",
    "failure",
    "fat",
    "ugly",
    "insane",
    "crazy",
    "bipolar",
    "adhd",
    "ocd",
    "suicide",
    "self-harm",
    "kys",
];

/// Link markers rejected in templates and fallbacks (case-insensitive substrings).
const LINK_MARKERS: &[&str] = &["http", "www."];

/// Machine-readable reason a line failed [`lint`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ViolationCode {
    /// The line id is empty or whitespace-only.
    EmptyId,
    /// Another line already uses this id.
    DuplicateId,
    /// The level is outside `0..=2`.
    InvalidLevel,
    /// The template is empty or whitespace-only.
    EmptyTemplate,
    /// The fallback is empty or whitespace-only.
    EmptyFallback,
    /// The template or fallback exceeds [`MAX_LINE_CHARS`].
    LineTooLong,
    /// The template or fallback starts or ends with whitespace.
    EdgeWhitespace,
    /// The template or fallback contains a control, bidi or zero-width character.
    ControlChar,
    /// The template has an unmatched or nested brace.
    StrayBrace,
    /// The template uses a `{token}` outside [`ALLOWED_PLACEHOLDERS`].
    UnknownPlaceholder,
    /// The fallback contains a placeholder or brace.
    FallbackPlaceholder,
    /// The template or fallback contains a term from [`BANNED_TERMS`].
    BannedTerm,
    /// The template or fallback contains a link marker (`http` or `www.`).
    Link,
}

impl ViolationCode {
    /// Stable snake_case code for assertions and reports.
    pub const fn as_str(self) -> &'static str {
        match self {
            ViolationCode::EmptyId => "empty_id",
            ViolationCode::DuplicateId => "duplicate_id",
            ViolationCode::InvalidLevel => "invalid_level",
            ViolationCode::EmptyTemplate => "empty_template",
            ViolationCode::EmptyFallback => "empty_fallback",
            ViolationCode::LineTooLong => "line_too_long",
            ViolationCode::EdgeWhitespace => "edge_whitespace",
            ViolationCode::ControlChar => "control_char",
            ViolationCode::StrayBrace => "stray_brace",
            ViolationCode::UnknownPlaceholder => "unknown_placeholder",
            ViolationCode::FallbackPlaceholder => "fallback_placeholder",
            ViolationCode::BannedTerm => "banned_term",
            ViolationCode::Link => "link",
        }
    }
}

/// One lint failure, tied to the line that caused it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// Id of the offending line.
    pub line_id: &'static str,
    /// What failed.
    pub code: ViolationCode,
    /// Short human-readable detail, naming the offending term or token when useful.
    pub detail: String,
}

impl Violation {
    fn new(line_id: &'static str, code: ViolationCode, detail: impl Into<String>) -> Self {
        Self {
            line_id,
            code,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} ({})",
            self.line_id,
            self.detail,
            self.code.as_str()
        )
    }
}

/// Validates a pack of lines and returns every violation found.
///
/// Every line is checked for:
///
/// * a non-empty, unique id;
/// * a level in `0..=2`;
/// * a non-empty template and fallback, each at most [`MAX_LINE_CHARS`] characters,
///   without leading or trailing whitespace, control/bidi/zero-width characters,
///   banned terms or link markers;
/// * template braces that are balanced and non-nested, with every `{name}` in
///   [`ALLOWED_PLACEHOLDERS`];
/// * a fallback that contains no placeholder and no brace.
///
/// Tag and trigger choices are not linted here: triggers are typed and tags are
/// advisory context fit.
pub fn lint(lines: &[NudgeLine]) -> Result<(), Vec<Violation>> {
    let mut violations = Vec::new();
    let mut seen = HashSet::with_capacity(lines.len());
    for line in lines {
        lint_line(line, &mut seen, &mut violations);
    }
    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations)
    }
}

fn lint_line(line: &NudgeLine, seen: &mut HashSet<&'static str>, out: &mut Vec<Violation>) {
    let id = line.id;

    if id.trim().is_empty() {
        out.push(Violation::new(id, ViolationCode::EmptyId, "id is empty"));
    } else if !seen.insert(id) {
        out.push(Violation::new(
            id,
            ViolationCode::DuplicateId,
            format!("id `{id}` is already used"),
        ));
    }

    if line.level > 2 {
        out.push(Violation::new(
            id,
            ViolationCode::InvalidLevel,
            format!("level {} is outside 0..=2", line.level),
        ));
    }

    let template = line.template;
    if template.trim().is_empty() {
        out.push(Violation::new(
            id,
            ViolationCode::EmptyTemplate,
            "template is empty",
        ));
    } else {
        check_text(out, id, "template", template);
    }
    match scan_placeholders(template) {
        Ok(names) => {
            for name in names {
                if !ALLOWED_PLACEHOLDERS.contains(&name) {
                    out.push(Violation::new(
                        id,
                        ViolationCode::UnknownPlaceholder,
                        format!("placeholder `{{{name}}}` is not allowed"),
                    ));
                }
            }
        }
        Err(detail) => out.push(Violation::new(
            id,
            ViolationCode::StrayBrace,
            format!("template: {detail}"),
        )),
    }

    let fallback = line.fallback;
    if fallback.trim().is_empty() {
        out.push(Violation::new(
            id,
            ViolationCode::EmptyFallback,
            "fallback is empty",
        ));
    } else {
        check_text(out, id, "fallback", fallback);
        if fallback.contains('{') || fallback.contains('}') {
            out.push(Violation::new(
                id,
                ViolationCode::FallbackPlaceholder,
                "fallback must not contain placeholders or braces",
            ));
        }
    }
}

fn check_text(out: &mut Vec<Violation>, id: &'static str, kind: &str, text: &str) {
    let chars = text.chars().count();
    if chars > MAX_LINE_CHARS {
        out.push(Violation::new(
            id,
            ViolationCode::LineTooLong,
            format!("{kind} is {chars} chars; max is {MAX_LINE_CHARS}"),
        ));
    }
    if let Some(c) = text.chars().find(|c| is_forbidden_char(*c)) {
        out.push(Violation::new(
            id,
            ViolationCode::ControlChar,
            format!("{kind} contains forbidden character U+{:04X}", u32::from(c)),
        ));
    }
    let lowercase = text.to_lowercase();
    if let Some(term) = BANNED_TERMS
        .iter()
        .copied()
        .find(|term| lowercase.contains(*term))
    {
        out.push(Violation::new(
            id,
            ViolationCode::BannedTerm,
            format!("{kind} contains banned term `{term}`"),
        ));
    }
    if let Some(marker) = LINK_MARKERS
        .iter()
        .copied()
        .find(|marker| lowercase.contains(*marker))
    {
        out.push(Violation::new(
            id,
            ViolationCode::Link,
            format!("{kind} contains link marker `{marker}`"),
        ));
    }
    if text != text.trim() {
        out.push(Violation::new(
            id,
            ViolationCode::EdgeWhitespace,
            format!("{kind} has leading or trailing whitespace"),
        ));
    }
}

/// Returns the raw `{...}` contents in order, or a description of the first
/// structural brace error. Names are not checked against the allowlist here.
fn scan_placeholders(text: &str) -> Result<Vec<&str>, &'static str> {
    let mut names = Vec::new();
    let mut rest = text;
    loop {
        let Some(open) = rest.find('{') else {
            if rest.contains('}') {
                return Err("stray closing brace");
            }
            return Ok(names);
        };
        let (before, from_open) = rest.split_at(open);
        if before.contains('}') {
            return Err("stray closing brace");
        }
        let after_open = &from_open[1..];
        let Some(close) = after_open.find('}') else {
            return Err("unclosed placeholder");
        };
        let inner = &after_open[..close];
        if inner.contains('{') {
            return Err("nested placeholder brace");
        }
        names.push(inner);
        rest = &after_open[close + 1..];
    }
}

fn is_forbidden_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{FEFF}'
        )
}
