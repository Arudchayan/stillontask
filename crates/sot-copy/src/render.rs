//! Deterministic line selection and placeholder rendering.

use crate::builtin::BUILTIN_EN;
use crate::lint::{Violation, lint};
use crate::types::{CopyTrigger, Level, NudgeLine, RenderContext, Rendered};

/// How many trailing entries of the caller's `recent` list selection avoids.
pub const RECENT_EXCLUSION: usize = 2;

/// A nudge pack with validation, rendering and rotation built in.
///
/// The only pack constructible here is the built-in English alpha pack
/// ([`NudgeCopy::builtin_en`]). `sot-copy` keeps no global state: selection,
/// rotation and rendering depend only on the arguments passed in. Call
/// [`NudgeCopy::validate_builtin`] once (for example in a test) to lint it.
#[derive(Debug, Clone, Copy)]
pub struct NudgeCopy {
    lines: &'static [NudgeLine],
}

impl NudgeCopy {
    /// Returns the built-in English alpha pack.
    ///
    /// It contains Quiet, Gentle, Coach, restart and positive/win lines taken
    /// from (or adapted from) the project's starter copy library. Snarky,
    /// Savage and profanity are not included.
    pub fn builtin_en() -> Self {
        Self { lines: BUILTIN_EN }
    }

    /// Every line in the pack, in stable order.
    pub fn lines(&self) -> &'static [NudgeLine] {
        self.lines
    }

    /// Lints the pack; equivalent to [`lint`] on [`NudgeCopy::lines`].
    pub fn validate_builtin(&self) -> Result<(), Vec<Violation>> {
        lint(self.lines)
    }

    /// Renders one line for `level`, `trigger` and `ctx` using only lines
    /// tagged `any`.
    ///
    /// * Levels above 2 return `None`. Level 0 (Quiet) lines are factual
    ///   dashboard copy; the app does not show them as an interrupting card.
    /// * [`CopyTrigger::PositiveWin`] always draws from the level 1 win pool,
    ///   whatever valid level the caller passes: wins are delivered as a
    ///   Gentle-style note even when the base tone is Quiet or Coach.
    /// * Context-specific copy needs [`NudgeCopy::render_for_tags`]; `render`
    ///   never returns a `student`, `work`, `gamer` or `late_night` line.
    /// * `seed` drives a deterministic pick (splitmix64): the same arguments
    ///   always select the same line and produce the same text.
    /// * `recent` lists delivered ids oldest first. The final
    ///   [`RECENT_EXCLUSION`] entries are avoided while another candidate
    ///   exists. If every candidate is recent, the least recently delivered
    ///   one is chosen.
    /// * Returns `None` only when the level is invalid or no line matches.
    /// * If any placeholder in the selected template has no value in `ctx`,
    ///   `text` is the line's fallback as a whole and `used_fallback` is true.
    ///   The fallback still counts as a delivery of the selected `id`.
    pub fn render(
        &self,
        level: u8,
        trigger: CopyTrigger,
        ctx: &RenderContext,
        seed: u64,
        recent: &[&str],
    ) -> Option<Rendered> {
        self.render_for_tags(level, trigger, ctx, seed, recent, &[])
    }

    /// Like [`NudgeCopy::render`], with active local context tags.
    ///
    /// A line is eligible when it is tagged `any` or shares at least one tag
    /// with `tags` (`student`, `work`, `gamer`, `late_night`). An empty `tags`
    /// slice behaves exactly like [`NudgeCopy::render`]. Tags do not weight the
    /// draw; they only widen the pool.
    pub fn render_for_tags(
        &self,
        level: u8,
        trigger: CopyTrigger,
        ctx: &RenderContext,
        seed: u64,
        recent: &[&str],
        tags: &[&str],
    ) -> Option<Rendered> {
        let requested = Level::from_u8(level)?;
        let effective = if trigger == CopyTrigger::PositiveWin {
            Level::Gentle.as_u8()
        } else {
            requested.as_u8()
        };

        let candidates: Vec<usize> = self
            .lines
            .iter()
            .enumerate()
            .filter(|(_, line)| {
                line.level == effective
                    && line.triggers.contains(&trigger)
                    && (line.tags.contains(&"any")
                        || line.tags.iter().any(|tag| tags.contains(tag)))
            })
            .map(|(index, _)| index)
            .collect();
        if candidates.is_empty() {
            return None;
        }

        let line = &self.lines[self.pick(&candidates, seed, recent)];
        Some(match fill_template(line.template, ctx) {
            Some(text) => Rendered {
                id: line.id,
                text,
                used_fallback: false,
            },
            None => Rendered {
                id: line.id,
                text: line.fallback.to_owned(),
                used_fallback: true,
            },
        })
    }

    /// Picks one candidate index, avoiding the last [`RECENT_EXCLUSION`] ids
    /// when possible and relaxing to the least recently delivered candidate.
    fn pick(&self, candidates: &[usize], seed: u64, recent: &[&str]) -> usize {
        let tail = &recent[recent.len().saturating_sub(RECENT_EXCLUSION)..];
        let fresh: Vec<usize> = candidates
            .iter()
            .copied()
            .filter(|&index| !tail.contains(&self.lines[index].id))
            .collect();
        if !fresh.is_empty() {
            let choice = splitmix64(seed) % fresh.len() as u64;
            return fresh[choice as usize];
        }

        // Every candidate is in the recent tail (the pool has at most two
        // lines, or `recent` repeats ids). Prefer the candidate whose latest
        // delivery lies farthest back; ids are unique, so this is unambiguous.
        let mut best = candidates[0];
        let mut best_pos = recent_position(recent, self.lines[best].id);
        for &candidate in &candidates[1..] {
            let pos = recent_position(recent, self.lines[candidate].id);
            if pos < best_pos {
                best = candidate;
                best_pos = pos;
            }
        }
        best
    }
}

/// Position of the latest occurrence of `id` in `recent`; `0` when absent.
fn recent_position(recent: &[&str], id: &str) -> usize {
    recent.iter().rposition(|&entry| entry == id).unwrap_or(0)
}

/// One SplitMix64 step: a fast, well-mixed deterministic word for `seed`.
fn splitmix64(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Fills allowlisted `{slot}` placeholders from `ctx`.
///
/// Returns `None` if any placeholder has no value, or if the template contains
/// a stray brace. Built-in templates never contain stray braces or unknown
/// placeholders; those cases are rejected by [`crate::lint`].
fn fill_template(template: &str, ctx: &RenderContext) -> Option<String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let (literal, from_open) = rest.split_at(open);
        if literal.contains('}') {
            return None;
        }
        out.push_str(literal);
        let after_open = &from_open[1..];
        let close = after_open.find('}')?;
        let name = &after_open[..close];
        out.push_str(ctx.slot(name)?);
        rest = &after_open[close + 1..];
    }
    if rest.contains('}') {
        return None;
    }
    out.push_str(rest);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lint::ALLOWED_PLACEHOLDERS;

    fn full_context() -> RenderContext {
        RenderContext::new()
            .with_site("YouTube")
            .with_app("Discord")
            .with_task("the Q4 report")
            .with_used("42m")
            .with_limit("1h")
            .with_remaining("18m")
            .with_over("15m")
            .with_opens("3")
            .with_window("10")
            .with_minutes("14")
            .with_time("23:42")
            .with_focus_start("09:30")
            .with_focus_end("11:00")
            .with_nudge_count("2")
    }

    #[test]
    fn fill_template_replaces_every_allowed_slot() {
        let template = "{site}|{app}|{task}|{used}|{limit}|{remaining}|{over}|{opens}|{window}|{minutes}|{time}|{focus_start}|{focus_end}|{nudge_count}";
        let filled = fill_template(template, &full_context()).expect("all slots are present");
        assert_eq!(
            filled,
            "YouTube|Discord|the Q4 report|42m|1h|18m|15m|3|10|14|23:42|09:30|11:00|2"
        );
        assert_eq!(
            ALLOWED_PLACEHOLDERS.len(),
            14,
            "every allowed placeholder should be exercised above"
        );
    }

    #[test]
    fn fill_template_returns_none_for_missing_slot_without_partial_output() {
        let ctx = RenderContext::new().with_site("YouTube").with_used("42m");
        assert_eq!(fill_template("{site} is at {used} of {limit}.", &ctx), None);
    }

    #[test]
    fn fill_template_handles_plain_text_and_empty_values() {
        let ctx = RenderContext::new().with_site("");
        assert_eq!(
            fill_template("No slots here.", &ctx).as_deref(),
            Some("No slots here.")
        );
        assert_eq!(fill_template("{site}!", &ctx).as_deref(), Some("!"));
        assert_eq!(fill_template("", &ctx).as_deref(), Some(""));
    }

    #[test]
    fn fill_template_rejects_unknown_slot_and_stray_braces() {
        let ctx = full_context();
        assert_eq!(fill_template("{bogus}", &ctx), None);
        assert_eq!(fill_template("{site", &ctx), None);
        assert_eq!(fill_template("site}", &ctx), None);
        assert_eq!(fill_template("{site}}", &ctx), None);
        assert_eq!(fill_template("{{site}}", &ctx), None);
        assert_eq!(fill_template("{}", &ctx), None);
    }

    #[test]
    fn splitmix64_matches_known_vector_and_mixes() {
        assert_eq!(splitmix64(0), 0xE220_A839_7B1D_CDAF);
        let distinct: std::collections::HashSet<u64> = (0..64).map(splitmix64).collect();
        assert_eq!(distinct.len(), 64);
    }

    #[test]
    fn every_builtin_line_renders_and_falls_back_cleanly() {
        let ctx = full_context();
        for line in BUILTIN_EN {
            let filled = fill_template(line.template, &ctx)
                .unwrap_or_else(|| panic!("{} should fill with a full context", line.id));
            assert!(
                !filled.contains('{') && !filled.contains('}'),
                "{} left a brace behind: {filled}",
                line.id
            );
            let fallback = fill_template(line.template, &RenderContext::new());
            if line.template.contains('{') {
                assert_eq!(fallback, None, "{} must need slots", line.id);
            } else {
                assert_eq!(
                    fallback.as_deref(),
                    Some(line.template),
                    "{} has no slots",
                    line.id
                );
            }
        }
    }
}
