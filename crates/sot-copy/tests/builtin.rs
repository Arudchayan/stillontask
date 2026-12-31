use std::collections::HashSet;

use sot_copy::{
    BANNED_TERMS, CopyTrigger, Level, MAX_LINE_CHARS, NudgeCopy, NudgeLine, RenderContext, lint,
};

fn copy() -> NudgeCopy {
    NudgeCopy::builtin_en()
}

fn is_win(line: &NudgeLine) -> bool {
    line.triggers.contains(&CopyTrigger::PositiveWin)
}

fn is_restart(line: &NudgeLine) -> bool {
    line.triggers.contains(&CopyTrigger::NextDayRestart)
}

fn is_any(line: &NudgeLine) -> bool {
    line.tags.contains(&"any")
}

fn full_context() -> RenderContext {
    RenderContext::new()
        .with_site("YouTube")
        .with_app("Steam")
        .with_task("the Q4 report")
        .with_used("24m")
        .with_limit("30m")
        .with_remaining("6m")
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
fn builtin_pack_passes_validation() {
    let pack = copy();
    assert_eq!(pack.validate_builtin(), Ok(()));
    assert_eq!(lint(pack.lines()), Ok(()));
}

#[test]
fn builtin_counts_meet_the_alpha_contract() {
    let lines = copy().lines();
    let quiet: Vec<&NudgeLine> = lines.iter().filter(|l| l.level == 0).collect();
    let wins: Vec<&NudgeLine> = lines.iter().filter(|l| is_win(l)).collect();
    let restarts: Vec<&NudgeLine> = lines.iter().filter(|l| is_restart(l)).collect();
    let gentle_standard: Vec<&NudgeLine> = lines
        .iter()
        .filter(|l| l.level == 1 && !is_win(l) && !is_restart(l))
        .collect();
    let coach_standard: Vec<&NudgeLine> = lines
        .iter()
        .filter(|l| l.level == 2 && !is_restart(l))
        .collect();
    let coach_restart: Vec<&NudgeLine> =
        restarts.iter().filter(|l| l.level == 2).copied().collect();
    let gentle_restart: Vec<&NudgeLine> =
        restarts.iter().filter(|l| l.level == 1).copied().collect();

    assert_eq!(quiet.len(), 6, "Quiet lines");
    assert!(quiet.len() >= 3);
    assert_eq!(gentle_standard.len(), 17, "Gentle standard lines");
    assert_eq!(gentle_restart.len(), 8, "Gentle restart lines");
    assert_eq!(coach_standard.len(), 18, "Coach standard lines");
    assert_eq!(coach_restart.len(), 2, "Coach restart lines");
    assert_eq!(wins.len(), 15, "positive/win lines");
    assert!(wins.len() >= 5);

    // Restart family: 8 Gentle + 2 Coach = 10 restart-pool lines, plus one
    // Quiet render-API line for NextDayRestart.
    let restart_pool = gentle_restart.len() + coach_restart.len();
    assert!(
        (8..=10).contains(&restart_pool),
        "restart pool: {restart_pool}"
    );
    assert_eq!(restarts.len(), 11);
    assert!(wins.iter().all(|l| l.level == Level::Gentle.as_u8()));
    assert!(restarts.iter().all(|l| is_any(l)));
    assert!(
        restarts
            .iter()
            .all(|l| l.triggers == [CopyTrigger::NextDayRestart])
    );
    assert!(quiet.iter().all(|l| is_any(l)));
    assert!(quiet.iter().all(|l| !is_win(l)));
    assert_eq!(quiet.iter().filter(|l| is_restart(l)).count(), 1);

    // 6 Quiet + 25 Gentle (17 standard + 8 restart) + 15 win + 20 Coach (18 standard + 2 restart)
    assert_eq!(lines.len(), 66);
    assert_eq!(lines.iter().filter(|l| l.level == 0).count(), 6);
    assert_eq!(lines.iter().filter(|l| l.level == 1).count(), 40);
    assert_eq!(lines.iter().filter(|l| l.level == 2).count(), 20);
}

#[test]
fn builtin_coverage_matrix_has_lines_for_every_alpha_cell() {
    let lines = copy().lines();
    for trigger in CopyTrigger::STANDARD {
        let quiet = lines
            .iter()
            .filter(|l| l.level == 0 && is_any(l) && l.triggers.contains(&trigger))
            .count();
        let gentle = lines
            .iter()
            .filter(|l| l.level == 1 && is_any(l) && l.triggers.contains(&trigger))
            .count();
        let coach = lines
            .iter()
            .filter(|l| l.level == 2 && is_any(l) && l.triggers.contains(&trigger))
            .count();
        assert!(quiet >= 1, "Quiet × {trigger:?}");
        assert!(gentle >= 2, "Gentle × {trigger:?} has {gentle}");
        assert!(coach >= 2, "Coach × {trigger:?} has {coach}");
    }

    let wins: Vec<&NudgeLine> = lines.iter().filter(|l| l.level == 1 && is_win(l)).collect();
    assert!(wins.len() >= 5);
    assert!(wins.iter().filter(|l| is_any(l)).count() >= 5);
    assert!(lines.iter().all(|l| l.level <= 2));
    for level in [Level::Gentle, Level::Coach] {
        assert!(
            lines
                .iter()
                .any(|l| l.level == level.as_u8()
                    && l.triggers.contains(&CopyTrigger::NextDayRestart))
        );
    }
}

#[test]
fn every_matrix_cell_draws_at_least_two_distinct_lines_over_seeds() {
    let pack = copy();
    let ctx = full_context();
    for level in [Level::Gentle, Level::Coach] {
        for trigger in CopyTrigger::STANDARD {
            let ids: HashSet<&str> = (0..128)
                .filter_map(|seed| pack.render(level.as_u8(), trigger, &ctx, seed, &[]))
                .map(|r| r.id)
                .collect();
            assert!(ids.len() >= 2, "{level:?} × {trigger:?} only drew {ids:?}");
        }
    }

    let quiet_ids: HashSet<&str> = CopyTrigger::STANDARD
        .iter()
        .filter_map(|&trigger| pack.render(0, trigger, &ctx, 0, &[]))
        .map(|r| r.id)
        .collect();
    assert_eq!(quiet_ids.len(), 6, "one distinct Quiet line per trigger");

    let mut win_ids: HashSet<&str> = HashSet::new();
    for level in [Level::Quiet, Level::Gentle, Level::Coach] {
        for seed in 0..128u64 {
            let rendered = pack
                .render(level.as_u8(), CopyTrigger::PositiveWin, &ctx, seed, &[])
                .expect("win lines exist at every valid level");
            win_ids.insert(rendered.id);
        }
    }
    assert!(win_ids.len() >= 5, "win ids: {win_ids:?}");
}

#[test]
fn builtin_ids_are_unique_and_match_their_level_prefix() {
    let lines = copy().lines();
    let mut ids = HashSet::new();
    for line in lines {
        assert!(ids.insert(line.id), "duplicate id {}", line.id);
        assert!(!line.id.is_empty());
        assert!(
            line.id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.'),
            "unexpected id characters in {}",
            line.id
        );
        assert_eq!(line.id.matches('.').count(), 2, "id shape: {}", line.id);
        let prefix = match line.level {
            0 => "quiet.",
            1 => "gentle.",
            2 => "coach.",
            other => panic!("unexpected level {other}"),
        };
        assert!(line.id.starts_with(prefix), "{} vs {prefix}", line.id);
        assert!(!line.triggers.is_empty(), "{} has no triggers", line.id);
        assert!(!line.tags.is_empty(), "{} has no tags", line.id);
        assert!(
            line.triggers.len() <= 6,
            "{} has too many triggers",
            line.id
        );
        let mut triggers = HashSet::new();
        for &trigger in line.triggers {
            assert!(triggers.insert(trigger), "{} repeats {trigger:?}", line.id);
        }
        for &tag in line.tags {
            assert!(
                ["any", "student", "work", "gamer", "late_night"].contains(&tag),
                "{} has unknown tag {tag:?}",
                line.id
            );
        }
    }
}

#[test]
fn builtin_templates_respect_hard_and_doc_level_caps() {
    for line in copy().lines() {
        let template_chars = line.template.chars().count();
        let fallback_chars = line.fallback.chars().count();
        assert!(
            template_chars <= MAX_LINE_CHARS,
            "{} template is {template_chars} chars",
            line.id
        );
        assert!(
            fallback_chars <= MAX_LINE_CHARS,
            "{} fallback is {fallback_chars} chars",
            line.id
        );

        // Doc §1.2 caps: Quiet 80, Gentle 110, Coach 140; win lines 160.
        let template_cap = if is_win(line) {
            160
        } else {
            match line.level {
                0 => 80,
                1 => 110,
                2 => 140,
                _ => 160,
            }
        };
        assert!(
            template_chars <= template_cap,
            "{} template is {template_chars} chars (cap {template_cap})",
            line.id
        );
    }
}

#[test]
fn builtin_fallbacks_are_nonempty_and_brace_free() {
    for line in copy().lines() {
        assert!(
            !line.fallback.trim().is_empty(),
            "{} empty fallback",
            line.id
        );
        assert!(
            !line.fallback.contains('{') && !line.fallback.contains('}'),
            "{} fallback has a brace: {}",
            line.id,
            line.fallback
        );
        // Every slot-free template uses the same text as its fallback.
        if !line.template.contains('{') {
            assert_eq!(line.fallback, line.template, "{}", line.id);
        }
    }
}

#[test]
fn builtin_has_no_banned_terms_links_controls_or_edge_whitespace() {
    let forbidden_char = |c: char| {
        c.is_control()
            || matches!(
                c,
                '\u{200B}'..='\u{200F}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2066}'..='\u{2069}'
                    | '\u{FEFF}'
            )
    };
    for line in copy().lines() {
        for text in [line.template, line.fallback] {
            let lower = text.to_lowercase();
            for term in BANNED_TERMS {
                assert!(
                    !lower.contains(term),
                    "{} contains banned term {term:?}: {text}",
                    line.id
                );
            }
            assert!(!lower.contains("http"), "{} links: {text}", line.id);
            assert!(!lower.contains("www."), "{} links: {text}", line.id);
            assert!(
                !text.chars().any(forbidden_char),
                "{} has a control/bidi/zero-width char: {text:?}",
                line.id
            );
            assert_eq!(text, text.trim(), "{} edge whitespace", line.id);
            assert!(!text.contains('\n') && !text.contains('\r') && !text.contains('\t'));
            assert!(
                text.is_ascii() || text.contains('—') || text.contains('–'),
                "{} has unexpected non-ASCII text: {text}",
                line.id
            );
        }
    }
}

#[test]
fn builtin_alpha_copy_has_no_exclamation_marks_hashtags_or_handles() {
    for line in copy().lines() {
        for text in [line.template, line.fallback] {
            assert!(!text.contains('!'), "{} exclamation: {text}", line.id);
            assert!(!text.contains('#'), "{} hashtag: {text}", line.id);
            assert!(!text.contains('@'), "{} handle: {text}", line.id);
            assert!(
                !text.contains('<') && !text.contains('>'),
                "{} html: {text}",
                line.id
            );
            assert!(!text.contains('*'), "{} markdown: {text}", line.id);
        }
    }
}

#[test]
fn builtin_context_lines_carry_their_context_tag() {
    for line in copy().lines() {
        let lower = format!("{} {}", line.template, line.fallback).to_lowercase();
        if lower.contains("exam") || lower.contains("semester") || lower.contains("thesis") {
            assert!(
                line.tags.contains(&"student"),
                "{} mentions school but is not tagged student",
                line.id
            );
        }
        if line.template.contains("{app}") {
            assert!(
                line.tags.contains(&"gamer"),
                "{} uses {{app}} but is not tagged gamer",
                line.id
            );
        }
        if lower.contains("focus block") || lower.contains("block complete") {
            assert!(
                line.tags.contains(&"work") || line.tags.contains(&"student"),
                "{} mentions a focus block without a work/student tag",
                line.id
            );
        }
    }
}

#[test]
fn builtin_has_no_snarky_savage_or_profane_ids() {
    for line in copy().lines() {
        for marker in ["snarky", "savage", "fuck", "shit", "damn", "hell"] {
            assert!(
                !line.id.contains(marker)
                    && !line.template.to_lowercase().contains(marker)
                    && !line.fallback.to_lowercase().contains(marker),
                "{} looks outside the alpha scope ({marker})",
                line.id
            );
        }
    }
}
