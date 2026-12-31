use std::collections::HashSet;

use sot_copy::{
    ALLOWED_PLACEHOLDERS, CopyTrigger, Level, NudgeCopy, NudgeLine, RECENT_EXCLUSION,
    RenderContext, Rendered,
};

fn pack() -> NudgeCopy {
    NudgeCopy::builtin_en()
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

fn line_by_id(id: &str) -> NudgeLine {
    *pack()
        .lines()
        .iter()
        .find(|line| line.id == id)
        .unwrap_or_else(|| panic!("no built-in line with id {id}"))
}

fn full_context_except(slot: &str) -> RenderContext {
    let mut ctx = full_context();
    match slot {
        "site" => ctx.site = None,
        "app" => ctx.app = None,
        "task" => ctx.task = None,
        "used" => ctx.used = None,
        "limit" => ctx.limit = None,
        "remaining" => ctx.remaining = None,
        "over" => ctx.over = None,
        "opens" => ctx.opens = None,
        "window" => ctx.window = None,
        "minutes" => ctx.minutes = None,
        "time" => ctx.time = None,
        "focus_start" => ctx.focus_start = None,
        "focus_end" => ctx.focus_end = None,
        "nudge_count" => ctx.nudge_count = None,
        other => panic!("unknown slot {other}"),
    }
    ctx
}

fn last_two<'a>(history: &'a [&'a str]) -> Vec<&'a str> {
    let start = history.len().saturating_sub(RECENT_EXCLUSION);
    history[start..].to_vec()
}

#[test]
fn context_builder_populates_all_slots() {
    let empty = RenderContext::new();
    assert_eq!(empty, RenderContext::default());
    assert!(empty.site.is_none() && empty.nudge_count.is_none());

    let ctx = RenderContext::new()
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
        .with_nudge_count("2");
    assert_eq!(ctx.site.as_deref(), Some("YouTube"));
    assert_eq!(ctx.app.as_deref(), Some("Discord"));
    assert_eq!(ctx.task.as_deref(), Some("the Q4 report"));
    assert_eq!(ctx.used.as_deref(), Some("42m"));
    assert_eq!(ctx.limit.as_deref(), Some("1h"));
    assert_eq!(ctx.remaining.as_deref(), Some("18m"));
    assert_eq!(ctx.over.as_deref(), Some("15m"));
    assert_eq!(ctx.opens.as_deref(), Some("3"));
    assert_eq!(ctx.window.as_deref(), Some("10"));
    assert_eq!(ctx.minutes.as_deref(), Some("14"));
    assert_eq!(ctx.time.as_deref(), Some("23:42"));
    assert_eq!(ctx.focus_start.as_deref(), Some("09:30"));
    assert_eq!(ctx.focus_end.as_deref(), Some("11:00"));
    assert_eq!(ctx.nudge_count.as_deref(), Some("2"));

    // Builders accept owned strings and the last call wins.
    let owned = RenderContext::new()
        .with_site("x.com")
        .with_site(String::from("YouTube"));
    assert_eq!(owned.site.as_deref(), Some("YouTube"));

    // Public fields can also be set directly.
    let mut direct = RenderContext::new();
    direct.task = Some("write the intro".to_owned());
    assert_eq!(direct.task.as_deref(), Some("write the intro"));
}

#[test]
fn render_fills_placeholders_exactly() {
    let ctx = RenderContext::new().with_site("YouTube").with_limit("1h");
    let rendered = pack()
        .render(
            2,
            CopyTrigger::NextDayRestart,
            &ctx,
            5,
            &["coach.restart.01"],
        )
        .expect("Coach restart has two lines");
    assert_eq!(rendered.id, "coach.restart.02");
    assert!(!rendered.used_fallback);
    assert_eq!(
        rendered.text,
        "YouTube opens with a fresh 1h today. What do you want finished before it runs down?"
    );

    let ctx = RenderContext::new()
        .with_task("the Q4 report")
        .with_site("YouTube");
    let rendered = pack()
        .render(
            2,
            CopyTrigger::NextDayRestart,
            &ctx,
            u64::MAX,
            &["coach.restart.02"],
        )
        .expect("Coach restart has two lines");
    assert_eq!(rendered.id, "coach.restart.01");
    assert!(!rendered.used_fallback);
    assert_eq!(
        rendered.text,
        "New day, clean slate. What's the one thing the Q4 report needs from you before YouTube gets a turn?"
    );
}

#[test]
fn render_missing_slot_uses_whole_fallback_without_partial_fill() {
    // The line needs {site} and {limit}; only {site} is present.
    let ctx = RenderContext::new().with_site("YouTube");
    let rendered = pack()
        .render(
            2,
            CopyTrigger::NextDayRestart,
            &ctx,
            0,
            &["coach.restart.01"],
        )
        .expect("Coach restart has two lines");
    assert_eq!(rendered.id, "coach.restart.02");
    assert!(rendered.used_fallback);
    assert_eq!(
        rendered.text,
        "Today opens with a fresh limit. What do you want finished before it runs down?"
    );
    assert!(!rendered.text.contains("YouTube"), "no partial fill");
    assert!(!rendered.text.contains('{') && !rendered.text.contains('}'));

    // The line needs {task} and {site}; only {task} is present.
    let ctx = RenderContext::new().with_task("the Q4 report");
    let rendered = pack()
        .render(
            2,
            CopyTrigger::NextDayRestart,
            &ctx,
            0,
            &["coach.restart.02"],
        )
        .expect("Coach restart has two lines");
    assert_eq!(rendered.id, "coach.restart.01");
    assert!(rendered.used_fallback);
    assert_eq!(rendered.text, line_by_id("coach.restart.01").fallback);
    assert!(!rendered.text.contains("Q4"), "no partial fill");
}

#[test]
fn render_treats_empty_string_slot_as_present() {
    let ctx = RenderContext::new().with_site("").with_limit("1h");
    let rendered = pack()
        .render(
            2,
            CopyTrigger::NextDayRestart,
            &ctx,
            0,
            &["coach.restart.01"],
        )
        .expect("Coach restart has two lines");
    assert_eq!(rendered.id, "coach.restart.02");
    assert!(!rendered.used_fallback);
    assert_eq!(
        rendered.text,
        " opens with a fresh 1h today. What do you want finished before it runs down?"
    );
}

#[test]
fn render_with_empty_context_falls_back_iff_template_has_slots() {
    let pack = pack();
    let ctx = RenderContext::new();
    for level in [0u8, 1, 2] {
        for trigger in CopyTrigger::ALL {
            for seed in 0..16u64 {
                let rendered = pack
                    .render(level, trigger, &ctx, seed, &[])
                    .expect("valid built-in cell");
                let line = line_by_id(rendered.id);
                let needs_slots = line.template.contains('{');
                assert_eq!(
                    rendered.used_fallback, needs_slots,
                    "{} seed {seed}",
                    rendered.id
                );
                if needs_slots {
                    assert_eq!(rendered.text, line.fallback);
                } else {
                    assert_eq!(rendered.text, line.template);
                }
                assert!(!rendered.text.contains('{') && !rendered.text.contains('}'));
            }
        }
    }
}

#[test]
fn render_with_full_context_never_falls_back() {
    let pack = pack();
    let ctx = full_context();
    for level in [0u8, 1, 2] {
        for trigger in CopyTrigger::ALL {
            for seed in 0..24u64 {
                let rendered = pack
                    .render(level, trigger, &ctx, seed, &[])
                    .expect("valid built-in cell");
                let line = line_by_id(rendered.id);
                assert!(
                    !rendered.used_fallback,
                    "{} fell back with a full context",
                    rendered.id
                );
                assert!(!rendered.text.contains('{') && !rendered.text.contains('}'));
                if line.template.contains('{') {
                    assert_ne!(rendered.text, line.template, "{}", rendered.id);
                }
            }
        }
    }
}

#[test]
fn render_falls_back_exactly_when_a_used_slot_is_missing() {
    let pack = pack();
    for &slot in ALLOWED_PLACEHOLDERS {
        let ctx = full_context_except(slot);
        let token = format!("{{{slot}}}");
        for level in [0u8, 1, 2] {
            for trigger in CopyTrigger::ALL {
                for seed in 0..24u64 {
                    let rendered = pack
                        .render(level, trigger, &ctx, seed, &[])
                        .expect("valid built-in cell");
                    let line = line_by_id(rendered.id);
                    if line.template.contains(&token) {
                        assert!(
                            rendered.used_fallback,
                            "{} uses {token} but did not fall back",
                            rendered.id
                        );
                        assert_eq!(rendered.text, line.fallback, "{}", rendered.id);
                        assert!(!rendered.text.contains(&token));
                    } else {
                        assert!(
                            !rendered.used_fallback,
                            "{} does not use {token} but fell back",
                            rendered.id
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn render_rejects_unknown_levels_and_never_returns_none_otherwise() {
    let pack = pack();
    let ctx = full_context();
    for level in [3u8, 4, 42, 255] {
        for trigger in CopyTrigger::ALL {
            for seed in 0..8u64 {
                assert_eq!(pack.render(level, trigger, &ctx, seed, &[]), None);
                assert_eq!(
                    pack.render_for_tags(level, trigger, &ctx, seed, &[], &["student"]),
                    None
                );
            }
        }
    }
    for level in [0u8, 1, 2] {
        for trigger in CopyTrigger::ALL {
            for seed in 0..8u64 {
                assert!(
                    pack.render(level, trigger, &ctx, seed, &[]).is_some(),
                    "level {level} trigger {trigger:?}"
                );
            }
        }
    }
    assert_eq!(Level::from_u8(0), Some(Level::Quiet));
    assert_eq!(Level::from_u8(1), Some(Level::Gentle));
    assert_eq!(Level::from_u8(2), Some(Level::Coach));
    for bad in 3u8..=255 {
        assert_eq!(Level::from_u8(bad), None);
    }
}

#[test]
fn render_positive_win_always_draws_from_level_one_win_lines() {
    let pack = pack();
    let ctx = full_context();
    for seed in 0..64u64 {
        let quiet = pack.render(0, CopyTrigger::PositiveWin, &ctx, seed, &[]);
        let gentle = pack.render(1, CopyTrigger::PositiveWin, &ctx, seed, &[]);
        let coach = pack.render(2, CopyTrigger::PositiveWin, &ctx, seed, &[]);
        assert_eq!(quiet, gentle, "seed {seed}");
        assert_eq!(gentle, coach, "seed {seed}");
        let rendered = gentle.expect("win lines exist");
        let line = line_by_id(rendered.id);
        assert_eq!(line.level, Level::Gentle.as_u8());
        assert_eq!(line.triggers, [CopyTrigger::PositiveWin]);
        assert!(rendered.id.starts_with("gentle.win."), "{}", rendered.id);
    }
    assert_eq!(pack.render(3, CopyTrigger::PositiveWin, &ctx, 0, &[]), None);
}

#[test]
fn render_standard_triggers_stay_at_the_requested_level() {
    let pack = pack();
    let ctx = full_context();
    for level in [0u8, 1, 2] {
        for trigger in CopyTrigger::STANDARD {
            for seed in 0..24u64 {
                let rendered = pack
                    .render(level, trigger, &ctx, seed, &[])
                    .expect("standard cell exists");
                let line = line_by_id(rendered.id);
                assert_eq!(line.level, level, "{}", rendered.id);
                assert!(line.triggers.contains(&trigger), "{}", rendered.id);
                assert!(line.tags.contains(&"any"), "{}", rendered.id);
                match level {
                    0 => assert!(rendered.id.starts_with("quiet.")),
                    1 => assert!(rendered.id.starts_with("gentle.")),
                    _ => assert!(rendered.id.starts_with("coach.")),
                }
            }
        }
    }
}

#[test]
fn render_is_deterministic_and_stateless() {
    let ctx = full_context();
    let cases = [
        (0u8, CopyTrigger::Warning80, 1u64, &["quiet.other"][..]),
        (
            1,
            CopyTrigger::ThirdOpenIn10Min,
            42,
            &["gentle.thirdopen.01", "gentle.any.01"][..],
        ),
        (
            2,
            CopyTrigger::ReopenAfterLimit,
            7,
            &["coach.reopen.01", "coach.reopen.02"][..],
        ),
        (
            1,
            CopyTrigger::PositiveWin,
            u64::MAX,
            &["gentle.win.03"][..],
        ),
    ];
    for (level, trigger, seed, recent) in cases {
        let first = pack()
            .render(level, trigger, &ctx, seed, recent)
            .expect("cell exists");
        // Render unrelated cells in between to catch any hidden global state.
        let _ = pack().render(2, CopyTrigger::LimitReached, &ctx, 999, &[]);
        let second = pack()
            .render(level, trigger, &ctx, seed, recent)
            .expect("cell exists");
        let third = NudgeCopy::builtin_en()
            .render(level, trigger, &ctx, seed, recent)
            .expect("cell exists");
        assert_eq!(first, second);
        assert_eq!(first, third);
    }
}

#[test]
fn render_seed_varies_choice_within_a_pool() {
    let pack = pack();
    let ctx = full_context();
    for (level, trigger, min_distinct) in [
        (1u8, CopyTrigger::ThirdOpenIn10Min, 3usize),
        (2, CopyTrigger::ThirdOpenIn10Min, 3),
        (1, CopyTrigger::PositiveWin, 5),
        (0, CopyTrigger::PositiveWin, 5),
        (2, CopyTrigger::ReopenAfterLimit, 4),
    ] {
        let ids: HashSet<&str> = (0..128u64)
            .map(|seed| {
                pack.render(level, trigger, &ctx, seed, &[])
                    .expect("cell exists")
                    .id
            })
            .collect();
        assert!(
            ids.len() >= min_distinct,
            "{level}/{trigger:?} only drew {ids:?}"
        );
    }
    // A single-line pool never varies, but stays deterministic.
    let ids: HashSet<&str> = (0..32u64)
        .map(|seed| {
            pack.render(0, CopyTrigger::Warning80, &ctx, seed, &[])
                .expect("quiet line exists")
                .id
        })
        .collect();
    assert_eq!(ids, HashSet::from(["quiet.warning80.01"]));
}

#[test]
fn render_rotation_avoids_the_last_two_delivered_ids() {
    let pack = pack();
    let ctx = full_context();
    let cells = [
        (1u8, CopyTrigger::Warning80),
        (1, CopyTrigger::LimitReached),
        (1, CopyTrigger::ThirdOpenIn10Min),
        (1, CopyTrigger::ReopenAfterLimit),
        (2, CopyTrigger::ThirdOpenIn10Min),
        (2, CopyTrigger::LimitReached),
        (2, CopyTrigger::ReopenAfterLimit),
        (1, CopyTrigger::PositiveWin),
    ];
    for (level, trigger) in cells {
        let effective_level = if trigger == CopyTrigger::PositiveWin {
            1
        } else {
            level
        };
        let pool_size = pack
            .lines()
            .iter()
            .filter(|line| {
                line.level == effective_level
                    && line.triggers.contains(&trigger)
                    && line.tags.contains(&"any")
            })
            .count();
        assert!(pool_size >= 3, "{level}/{trigger:?} pool is {pool_size}");

        let mut history: Vec<&str> = Vec::new();
        let mut seen: HashSet<&str> = HashSet::new();
        for step in 0..96u64 {
            let recent = last_two(&history);
            let seed = step
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                .wrapping_add(0xD1B5_4A32_D192_ED03);
            let rendered = pack
                .render(level, trigger, &ctx, seed, &recent)
                .expect("cell exists");
            assert!(
                !recent.contains(&rendered.id),
                "{level}/{trigger:?} repeated a recent id {} at step {step}",
                rendered.id
            );
            seen.insert(rendered.id);
            history.push(rendered.id);
        }
        assert_eq!(
            seen.len(),
            pool_size,
            "{level}/{trigger:?} did not rotate through its pool: {seen:?}"
        );
    }
}

#[test]
fn render_two_line_pool_alternates_and_relaxes_to_least_recent() {
    let pack = pack();
    let ctx = full_context();
    let mut history: Vec<&str> = Vec::new();
    for step in 0..40u64 {
        let recent = last_two(&history);
        let rendered = pack
            .render(2, CopyTrigger::NextDayRestart, &ctx, step, &recent)
            .expect("coach restart lines exist");
        if let Some(previous) = history.last() {
            assert_ne!(rendered.id, *previous, "immediate repeat at step {step}");
        }
        history.push(rendered.id);
    }
    let distinct: HashSet<&str> = history.iter().copied().collect();
    assert_eq!(
        distinct,
        HashSet::from(["coach.restart.01", "coach.restart.02"])
    );

    // Both lines are recent: pick the one delivered longer ago (oldest listed first).
    let rendered = pack
        .render(
            2,
            CopyTrigger::NextDayRestart,
            &ctx,
            99,
            &["coach.restart.01", "coach.restart.02"],
        )
        .expect("coach restart lines exist");
    assert_eq!(rendered.id, "coach.restart.01");

    let rendered = pack
        .render(
            2,
            CopyTrigger::NextDayRestart,
            &ctx,
            99,
            &["coach.restart.02", "coach.restart.01"],
        )
        .expect("coach restart lines exist");
    assert_eq!(rendered.id, "coach.restart.02");
}

#[test]
fn render_single_line_pool_relaxes_when_its_line_is_recent() {
    let ctx = full_context();
    for seed in [0u64, 1, u64::MAX] {
        let rendered = pack()
            .render(
                0,
                CopyTrigger::Warning80,
                &ctx,
                seed,
                &["quiet.warning80.01"],
            )
            .expect("quiet line exists");
        assert_eq!(rendered.id, "quiet.warning80.01");
        assert_eq!(
            rendered.text,
            "Quiet mode — YouTube: 24m of 30m used today. Dashboard only."
        );
        assert!(!rendered.used_fallback);
    }
}

#[test]
fn render_only_the_last_two_recent_entries_are_avoided() {
    let pack = pack();
    let ctx = full_context();
    // These two pool ids are followed by two unknown ids, so neither is recent.
    let recent = [
        "coach.thirdopen.01",
        "coach.thirdopen.02",
        "stale.id",
        "other.id",
    ];
    let ids: HashSet<&str> = (0..128u64)
        .map(|seed| {
            pack.render(2, CopyTrigger::ThirdOpenIn10Min, &ctx, seed, &recent)
                .expect("coach third-open lines exist")
                .id
        })
        .collect();
    assert!(ids.contains("coach.thirdopen.01"), "{ids:?}");
    assert!(ids.contains("coach.thirdopen.02"), "{ids:?}");
    assert_eq!(
        ids.len(),
        4,
        "all four any-tagged lines should be reachable"
    );

    // Unknown ids in recent never block real candidates or panic.
    let recent = ["nope", "also.nope"];
    let rendered = pack
        .render(2, CopyTrigger::ThirdOpenIn10Min, &ctx, 3, &recent)
        .expect("coach third-open lines exist");
    assert!(
        line_by_id(rendered.id)
            .triggers
            .contains(&CopyTrigger::ThirdOpenIn10Min)
    );
}

#[test]
fn render_for_tags_admits_only_matching_context_lines() {
    let pack = pack();
    let ctx = full_context();

    // Default render never surfaces context-tagged copy.
    for level in [1u8, 2] {
        for trigger in CopyTrigger::ALL {
            for seed in 0..32u64 {
                let rendered = pack
                    .render(level, trigger, &ctx, seed, &[])
                    .expect("cell exists");
                assert!(
                    line_by_id(rendered.id).tags.contains(&"any"),
                    "default render returned {}",
                    rendered.id
                );
            }
        }
    }
    // The same holds for a level 0 PositiveWin call.
    for seed in 0..32u64 {
        let rendered = pack
            .render(0, CopyTrigger::PositiveWin, &ctx, seed, &[])
            .expect("win lines exist");
        assert!(line_by_id(rendered.id).tags.contains(&"any"));
    }

    // student adds the exam copy without hiding the generic pool.
    let student: HashSet<&str> = (0..192u64)
        .filter_map(|seed| {
            pack.render_for_tags(1, CopyTrigger::Warning80, &ctx, seed, &[], &["student"])
        })
        .map(|r| r.id)
        .collect();
    assert!(student.contains("gentle.warning80.02"), "{student:?}");
    assert!(student.contains("gentle.warning80.01"), "{student:?}");
    for id in &student {
        let tags = line_by_id(id).tags;
        assert!(tags.contains(&"any") || tags.contains(&"student"), "{id}");
    }
    let student_coach: HashSet<&str> = (0..192u64)
        .filter_map(|seed| {
            pack.render_for_tags(2, CopyTrigger::LimitReached, &ctx, seed, &[], &["student"])
        })
        .map(|r| r.id)
        .collect();
    assert!(
        student_coach.contains("coach.limit.04"),
        "{student_coach:?}"
    );

    // gamer unlocks the gamer win line (W15, adapted to {app}).
    let gamer: HashSet<&str> = (0..192u64)
        .filter_map(|seed| {
            pack.render_for_tags(1, CopyTrigger::PositiveWin, &ctx, seed, &[], &["gamer"])
        })
        .map(|r| r.id)
        .collect();
    assert!(gamer.contains("gentle.win.05"), "{gamer:?}");
    assert_eq!(gamer.len(), 12, "11 generic win lines plus the gamer line");
    assert!(!gamer.contains("gentle.win.13"));
    assert!(!gamer.contains("gentle.win.14"));

    // work unlocks the focus-block win lines only.
    let work: HashSet<&str> = (0..192u64)
        .filter_map(|seed| {
            pack.render_for_tags(1, CopyTrigger::PositiveWin, &ctx, seed, &[], &["work"])
        })
        .map(|r| r.id)
        .collect();
    assert!(work.contains("gentle.win.14"), "{work:?}");
    assert!(work.contains("gentle.win.15"), "{work:?}");
    assert!(!work.contains("gentle.win.13"));
    assert!(!work.contains("gentle.win.05"));

    // student also unlocks the student win line and focus-block lines.
    let student_wins: HashSet<&str> = (0..256u64)
        .filter_map(|seed| {
            pack.render_for_tags(1, CopyTrigger::PositiveWin, &ctx, seed, &[], &["student"])
        })
        .map(|r| r.id)
        .collect();
    assert!(student_wins.contains("gentle.win.13"), "{student_wins:?}");
    assert!(student_wins.contains("gentle.win.14"), "{student_wins:?}");
    assert!(student_wins.contains("gentle.win.15"), "{student_wins:?}");
    assert!(!student_wins.contains("gentle.win.05"));

    // Empty or unknown tags behave exactly like render.
    for seed in 0..32u64 {
        let base = pack.render(1, CopyTrigger::Warning80, &ctx, seed, &[]);
        assert_eq!(
            base,
            pack.render_for_tags(1, CopyTrigger::Warning80, &ctx, seed, &[], &[])
        );
        assert_eq!(
            base,
            pack.render_for_tags(
                1,
                CopyTrigger::Warning80,
                &ctx,
                seed,
                &[],
                &["bogus", "late_night"]
            )
        );
    }
}

#[test]
fn render_fallback_counts_for_rotation() {
    let pack = pack();
    // Without task, coach limit lines that mention {task} fall back to their
    // fallback text, but they still rotate as delivered ids.
    let ctx = full_context_except("task");
    let mut history: Vec<&str> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut fallbacks = 0usize;
    let mut filled = 0usize;
    for step in 0..64u64 {
        let recent = last_two(&history);
        let rendered = pack
            .render(2, CopyTrigger::LimitReached, &ctx, step, &recent)
            .expect("coach limit lines exist");
        assert!(
            !recent.contains(&rendered.id),
            "step {step}: {}",
            rendered.id
        );
        let line = line_by_id(rendered.id);
        if line.template.contains("{task}") {
            assert!(rendered.used_fallback, "{}", rendered.id);
            assert_eq!(rendered.text, line.fallback);
            fallbacks += 1;
        } else {
            assert!(!rendered.used_fallback, "{}", rendered.id);
            filled += 1;
        }
        seen.insert(rendered.id);
        history.push(rendered.id);
    }
    assert!(fallbacks > 0 && filled > 0, "{fallbacks} / {filled}");
    assert_eq!(
        seen.len(),
        5,
        "whole any-tagged Coach limit pool rotates: {seen:?}"
    );
}

#[test]
fn render_no_panics_on_arbitrary_contexts_seeds_history_and_tags() {
    let pack = pack();
    let weird_values = [
        "",
        "{",
        "}",
        "{site}",
        "{{site}}",
        "line\nbreak",
        "tab\there",
        "\u{202E}rtl",
        "日本語",
        "YouTube",
        "a very long value that goes on and on and on and on",
    ];
    for (index, value) in weird_values.iter().enumerate() {
        let ctx = RenderContext {
            site: Some((*value).to_owned()),
            app: Some((*value).to_owned()),
            task: Some((*value).to_owned()),
            used: Some((*value).to_owned()),
            limit: Some((*value).to_owned()),
            remaining: Some((*value).to_owned()),
            over: Some((*value).to_owned()),
            opens: Some((*value).to_owned()),
            window: Some((*value).to_owned()),
            minutes: Some((*value).to_owned()),
            time: Some((*value).to_owned()),
            focus_start: Some((*value).to_owned()),
            focus_end: Some((*value).to_owned()),
            nudge_count: Some((*value).to_owned()),
        };
        let recent = [*value, "missing.id", "{site}"];
        let tags = [*value, "student", "gamer", "bogus"];
        for level in [0u8, 1, 2, 3, 255] {
            for trigger in CopyTrigger::ALL {
                for seed in [0u64, 1, 42, 0xDEAD_BEEF, u64::MAX] {
                    let rendered = pack.render_for_tags(level, trigger, &ctx, seed, &recent, &tags);
                    if level > 2 {
                        assert_eq!(rendered, None, "invalid level {level}");
                        continue;
                    }
                    let rendered: Rendered = rendered.expect("valid cell");
                    let line = line_by_id(rendered.id);
                    if rendered.used_fallback {
                        assert_eq!(rendered.text, line.fallback);
                        assert!(!rendered.text.contains('{') && !rendered.text.contains('}'));
                    }
                    // The plain render entry point must survive the same inputs.
                    let plain = pack
                        .render(level, trigger, &ctx, seed ^ index as u64, &recent)
                        .expect("valid cell");
                    assert!(line_by_id(plain.id).tags.contains(&"any"));
                }
            }
        }
    }
}
