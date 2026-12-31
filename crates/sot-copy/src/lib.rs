//! Built-in English nudge copy for StillOnTask: render, rotate and lint.
//!
//! `sot-copy` is a pure library. It performs no OS calls, no file, network or
//! clock I/O, reads no randomness and contains no `unsafe` code. The caller
//! supplies the render context, the rotation seed and the list of recently
//! delivered ids.
//!
//! The slim alpha ships three tones: Quiet (0), Gentle (1) and Coach (2), plus
//! positive/win lines (drawn from level 1) and next-day restart lines. Snarky,
//! Savage, bleeped profanity and non-alpha triggers (overage, deep-work
//! breach, late night, vacation re-entry, ambient) are not part of this crate.
//!
//! * [`NudgeCopy::builtin_en`] returns the built-in pack.
//! * [`NudgeCopy::render`] selects a line by level and trigger, avoids the last
//!   two delivered ids, and fills allowlisted `{slot}` placeholders from a
//!   [`RenderContext`]; a missing slot renders the line's placeholder-free
//!   fallback as a whole.
//! * [`NudgeCopy::render_for_tags`] also admits context-tagged copy (`student`,
//!   `work`, `gamer`, `late_night`).
//! * [`lint`] validates any pack (ids, levels, lengths, placeholders,
//!   fallbacks, banned terms, control characters, links, whitespace);
//!   [`NudgeCopy::validate_builtin`] lints the built-in pack.
//!
//! ```
//! use sot_copy::{CopyTrigger, NudgeCopy, RenderContext};
//!
//! let copy = NudgeCopy::builtin_en();
//! assert!(copy.validate_builtin().is_ok());
//!
//! let ctx = RenderContext::new()
//!     .with_site("YouTube")
//!     .with_task("the Q4 report")
//!     .with_used("42m")
//!     .with_limit("1h")
//!     .with_remaining("18m")
//!     .with_nudge_count("1");
//! let line = copy
//!     .render(1, CopyTrigger::Warning80, &ctx, 7, &[])
//!     .expect("Gentle has warning lines");
//! assert!(!line.used_fallback);
//! assert!(!line.text.contains('{'));
//! ```
//!
//! Selection is deterministic: the same level, trigger, context, seed, recent
//! list and tags always produce the same line and text. The pack is static
//! data; the only dependency is `std`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod builtin;
mod lint;
mod render;
mod types;

pub use lint::{ALLOWED_PLACEHOLDERS, BANNED_TERMS, Violation, ViolationCode, lint};
pub use render::{NudgeCopy, RECENT_EXCLUSION};
pub use types::{CopyTrigger, Level, MAX_LINE_CHARS, NudgeLine, RenderContext, Rendered};
