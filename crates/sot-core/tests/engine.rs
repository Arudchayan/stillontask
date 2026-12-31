//! Deterministic behavior tests for the engine, driven by a fake clock.

mod common;

use common::{Sim, now_at};
use sot_core::{
    Action, Engine, EngineSnapshot, GLOBAL_DAILY_CAP, Now, Observation, RULE_DAILY_CAP,
    RuleSnapshot, SNAPSHOT_VERSION, Trigger,
};

/// Compact `(rule_id, trigger, level)` expectation.
fn exp(rule: &str, trigger: Trigger, level: u8) -> (String, Trigger, u8) {
    (rule.to_string(), trigger, level)
}

/// Compact `(rule_id, trigger, level, unix)` expectation.
fn exp_t(rule: &str, trigger: Trigger, level: u8, now: Now) -> (String, Trigger, u8, i64) {
    (rule.to_string(), trigger, level, now.unix())
}

fn summary(log: &[(i64, sot_core::Effect)]) -> Vec<(String, Trigger, u8)> {
    log.iter()
        .map(|(_, effect)| (effect.rule_id.clone(), effect.trigger, effect.level))
        .collect()
}

fn timed_summary(log: &[(i64, sot_core::Effect)]) -> Vec<(String, Trigger, u8, i64)> {
    log.iter()
        .map(|(at, effect)| (effect.rule_id.clone(), effect.trigger, effect.level, *at))
        .collect()
}

const DISCORD_60: &str = r#"
    schema = 1
    [[rules]]
    id = "r"
    target = { kind = "app", exe = "discord.exe" }
    daily_limit_sec = 60
"#;

const X_60: &str = r#"
    schema = 1
    [[rules]]
    id = "r"
    target = { kind = "site", domain = "x.com" }
    daily_limit_sec = 60
"#;

// ---------------------------------------------------------------------------
// Counting and matching
// ---------------------------------------------------------------------------

#[test]
fn counts_only_when_active_and_observed() {
    let mut sim = Sim::new(DISCORD_60);

    sim.watch("discord.exe", None);
    assert!(sim.run(5).is_empty());
    assert_eq!(sim.status("r").usage_sec, 5);

    // Idle/locked: observation is still reported but the session is inactive.
    sim.idle();
    assert!(sim.run(5).is_empty());
    assert_eq!(sim.status("r").usage_sec, 5);

    // Active session without a foreground observation counts nothing.
    sim.active = true;
    sim.no_obs();
    assert!(sim.run(5).is_empty());
    assert_eq!(sim.status("r").usage_sec, 5);

    // A bare executable name is normalized to `discord.exe` by Observation.
    sim.watch("discord", None);
    assert!(sim.run(10).is_empty());
    let status = sim.status("r");
    assert_eq!(status.usage_sec, 15);
    assert_eq!(status.limit_sec, 60);
    assert_eq!(status.remaining_sec, 45);
    assert!(!status.over_limit);
    assert_eq!(status.effects_today, 0);
    assert_eq!(status.level, 1);
    assert!(status.enabled);
    assert_eq!(status.give_ins, 0);

    let effects = sim.run(45);
    assert_eq!(effects.len(), 1);
    assert_eq!(effects[0].trigger, Trigger::LimitReached);
    let status = sim.status("r");
    assert_eq!(status.usage_sec, 60);
    assert_eq!(status.remaining_sec, 0);
    assert!(status.over_limit);
    assert_eq!(status.effects_today, 1);
    assert!(sim.engine.rule_status_for("missing").is_none());
}

#[test]
fn raw_struct_literal_observations_are_normalized_by_engine_and_matcher() {
    let config = common::cfg(
        r#"
        schema = 1
        [groups.social]
        domains = ["x.com"]
        [[rules]]
        id = "app_discord"
        target = { kind = "app", exe = "discord.exe" }
        daily_limit_sec = 600
        [[rules]]
        id = "site_x"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 600
        [[rules]]
        id = "group_social"
        target = { kind = "group", name = "social" }
        daily_limit_sec = 600
    "#,
    );
    let mut engine = Engine::new(config);
    let raw = Observation {
        app_exe: r"C:\Program Files\Discord\Discord.EXE".into(),
        site: Some("WWW.X.COM.".into()),
        audible: true,
    };

    // Direct matcher calls normalize both sides.
    let groups = &engine.config().groups;
    assert!(engine.config().rules[0].target.matches(&raw, groups));
    assert!(engine.config().rules[1].target.matches(&raw, groups));
    assert!(engine.config().rules[2].target.matches(&raw, groups));

    let now = now_at(12, 10, 0, 0);
    let effects = engine.tick(now, Some(&raw), true);
    assert!(effects.is_empty());

    // Audible is carried but does not change alpha accounting.
    let statuses = engine.rule_status();
    assert_eq!(statuses.len(), 3);
    assert_eq!(statuses[0].usage_sec, 1);
    assert_eq!(statuses[1].usage_sec, 1);
    assert_eq!(statuses[2].usage_sec, 1);
}

#[test]
fn browser_site_counts_site_group_and_host_app_once_each() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [groups.social]
        domains = ["x.com", "X.COM.", "twitter.com"]
        [[rules]]
        id = "site_x"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 600
        [[rules]]
        id = "group_social"
        target = { kind = "group", name = "social" }
        daily_limit_sec = 600
        [[rules]]
        id = "app_chrome"
        target = { kind = "app", exe = "chrome.exe" }
        daily_limit_sec = 600
        [[rules]]
        id = "app_discord"
        target = { kind = "app", exe = "discord.exe" }
        daily_limit_sec = 600
    "#,
    );
    assert_eq!(
        sim.engine.config().groups["social"].domains,
        ["x.com", "twitter.com"]
    );

    sim.watch("chrome.exe", Some("x.com"));
    sim.run(10);
    let usages = |sim: &Sim| -> Vec<u32> {
        sim.engine
            .rule_status()
            .iter()
            .map(|s| s.usage_sec)
            .collect()
    };
    assert_eq!(usages(&sim), [10, 10, 10, 0]);

    // A site observation also counts toward the browser app rule.
    sim.watch("chrome.exe", Some("youtube.com"));
    sim.run(3);
    assert_eq!(usages(&sim), [10, 10, 13, 0]);

    // Non-browser app: only its app rule counts.
    sim.watch("discord.exe", None);
    sim.run(7);
    assert_eq!(usages(&sim), [10, 10, 13, 7]);

    // Group matching covers every listed domain, normalized.
    sim.watch("CHROME.EXE", Some("WWW.Twitter.com."));
    sim.run(2);
    assert_eq!(usages(&sim), [10, 12, 15, 7]);
    assert!(sim.log.is_empty());
}

#[test]
fn day_resets_at_reset_hour_local_time() {
    // A tick sequence crossing 04:00 starts a new logical day.
    let mut sim = Sim::at(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
    "#,
        now_at(12, 3, 59, 58),
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.tick(); // 03:59:58
    assert_eq!(sim.status("r").usage_sec, 1);
    sim.tick(); // 03:59:59
    assert_eq!(sim.status("r").usage_sec, 2);
    sim.tick(); // 04:00:00 -> new logical day
    assert_eq!(sim.status("r").usage_sec, 1);
    assert_eq!(sim.now().unix(), now_at(12, 4, 0, 1).unix());

    // 60 seconds before midnight belongs to Sunday when reset_hour is 4:
    // usage built before 04:00 is discarded and does not trip the limit.
    let mut sim = Sim::at(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 120
    "#,
        now_at(12, 3, 59, 0),
    );
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.run(60).is_empty()); // 03:59:00..03:59:59: 60s on Sunday
    assert_eq!(sim.status("r").usage_sec, 60);
    assert!(sim.run(1).is_empty()); // 04:00:00: new logical day
    assert_eq!(sim.status("r").usage_sec, 1);
    assert_eq!(sim.now().unix(), now_at(12, 4, 0, 1).unix());
    assert!(sim.run(49).is_empty()); // usage 50 on Monday
    assert_eq!(sim.status("r").usage_sec, 50);
    assert!(sim.run(69).is_empty()); // usage 119
    let effects = sim.run(1); // usage 120
    assert_eq!(effects.len(), 1);
    assert_eq!(effects[0].trigger, Trigger::LimitReached);
}

#[test]
fn weekday_schedule_uses_the_logical_day() {
    let toml = r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        weekdays = ["mon", "tue", "wed", "thu", "fri"]
    "#;

    // Saturday daytime: logical Saturday, not scheduled.
    let mut sim = Sim::at(toml, now_at(17, 10, 0, 0));
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.run(120).is_empty());
    assert_eq!(sim.status("r").usage_sec, 0);

    // Sunday 03:00 is still logical Saturday.
    let mut sim = Sim::at(toml, now_at(18, 3, 0, 0));
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.run(30).is_empty());
    assert_eq!(sim.status("r").usage_sec, 0);

    // Saturday 03:00 is still logical Friday, which is scheduled.
    let mut sim = Sim::at(toml, now_at(17, 3, 0, 0));
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(10);
    assert_eq!(sim.status("r").usage_sec, 10);

    // 04:00 on Saturday starts logical Saturday and stops counting.
    sim.set(17, 4, 0, 0);
    sim.run(10);
    assert_eq!(sim.status("r").usage_sec, 0);

    // Monday counts again as a new logical day.
    let mut sim = Sim::at(toml, now_at(19, 10, 0, 0));
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(20);
    assert_eq!(sim.status("r").usage_sec, 20);
}

#[test]
fn disabled_rules_neither_count_nor_nudge() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "off"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        enabled = false
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.run(300).is_empty());
    let status = sim.status("off");
    assert!(!status.enabled);
    assert_eq!(status.usage_sec, 0);
    assert_eq!(status.effects_today, 0);
}

// ---------------------------------------------------------------------------
// Boundaries: Warning80, FiveMinLeft, LimitReached
// ---------------------------------------------------------------------------

#[test]
fn thirty_minute_limit_warns_at_80_percent_skips_five_min_and_hits_limit() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 1800
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    let start = now_at(12, 10, 0, 0).unix();

    assert!(sim.run(1439).is_empty());
    assert_eq!(sim.status("r").usage_sec, 1439);

    // 1440 / 1800 = 80 % exactly.
    let warn = sim.run_timed(1);
    assert_eq!(
        timed_summary(&warn),
        [exp_t("r", Trigger::Warning80, 1, now_at(12, 10, 23, 59))]
    );
    assert_eq!(warn[0].0, start + 1439);

    // 1500 / 1800 leaves 300 s: FiveMinLeft is skipped because Warning80
    // fired only 60 s earlier (at 10:23:59; the due tick is 10:24:59).
    assert!(sim.run(59).is_empty());
    assert_eq!(sim.status("r").usage_sec, 1499);
    assert!(sim.run_timed(1).is_empty());
    assert_eq!(sim.status("r").usage_sec, 1500);

    // Nothing else until the limit is reached at usage 1800.
    assert!(sim.run(299).is_empty());
    let limit = sim.run_timed(1);
    assert_eq!(
        timed_summary(&limit),
        [exp_t("r", Trigger::LimitReached, 1, now_at(12, 10, 29, 59))]
    );

    // Staying over the limit never repeats a boundary and FiveMinLeft stays
    // resolved (skipped).
    assert!(sim.run(600).is_empty());
    assert_eq!(
        summary(&sim.log),
        [
            exp("r", Trigger::Warning80, 1),
            exp("r", Trigger::LimitReached, 1),
        ]
    );
    let status = sim.status("r");
    assert_eq!(status.usage_sec, 2400);
    assert_eq!(status.effects_today, 2);
    assert!(status.over_limit);
    assert_eq!(status.remaining_sec, 0);
}

#[test]
fn warning80_requires_a_twenty_minute_limit() {
    // 1199 s (19:59): no Warning80; FiveMinLeft at usage 899; limit at 1199.
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 1199
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(1199);
    assert_eq!(
        timed_summary(&sim.log),
        [
            exp_t("r", Trigger::FiveMinLeft, 1, now_at(12, 10, 14, 58)),
            exp_t("r", Trigger::LimitReached, 1, now_at(12, 10, 19, 58)),
        ]
    );
}

#[test]
fn twenty_minute_limit_fires_five_min_then_limit_without_redundant_warning() {
    // With a 20-minute limit, "5 minutes left" (usage 900) comes before
    // "80 % used" (usage 960). Once FiveMinLeft has fired, Warning80 is skipped
    // so the user does not get two warnings a minute apart.
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 1200
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(1200);
    assert_eq!(
        timed_summary(&sim.log),
        [
            exp_t("r", Trigger::FiveMinLeft, 1, now_at(12, 10, 14, 59)),
            exp_t("r", Trigger::LimitReached, 1, now_at(12, 10, 19, 59)),
        ]
    );
    assert_eq!(sim.status("r").effects_today, 2);
}

#[test]
fn warning80_rounds_up_to_the_first_second_at_or_above_80_percent() {
    // 80 % of 3001 is 2400.8, so the warning fires at usage 2401.
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 3001
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(2400);
    assert!(sim.log.is_empty());
    let warn = sim.run_timed(1); // tick at 10:40:00 adds the 2401st second
    assert_eq!(
        timed_summary(&warn),
        [exp_t("r", Trigger::Warning80, 1, now_at(12, 10, 40, 0))]
    );
}

#[test]
fn five_min_left_fires_for_long_limits_and_is_skipped_at_899_seconds() {
    let long_limit = |limit: u32| {
        format!(
            "schema = 1\n[[rules]]\nid = \"r\"\ntarget = {{ kind = \"site\", domain = \"x.com\" }}\ndaily_limit_sec = {limit}\n"
        )
    };

    // 6000 s (100 min): Warning80 at 4800, FiveMinLeft at 5700 (900 s later).
    let mut sim = Sim::new(&long_limit(6000));
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(6000);
    assert_eq!(
        timed_summary(&sim.log),
        [
            exp_t("r", Trigger::Warning80, 1, now_at(12, 11, 19, 59)),
            exp_t("r", Trigger::FiveMinLeft, 1, now_at(12, 11, 34, 59)),
            exp_t("r", Trigger::LimitReached, 1, now_at(12, 11, 39, 59)),
        ]
    );

    // 5999 s: the gap is 899 s, which is less than 15 minutes, so it is skipped.
    let mut sim = Sim::new(&long_limit(5999));
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(5999);
    assert_eq!(
        timed_summary(&sim.log),
        [
            exp_t("r", Trigger::Warning80, 1, now_at(12, 11, 19, 59)),
            exp_t("r", Trigger::LimitReached, 1, now_at(12, 11, 39, 58)),
        ]
    );
}

#[test]
fn five_min_left_wins_the_same_tick_and_warning80_is_skipped() {
    // 1500 s: 80 % and "300 s left" both become true at usage 1200.
    // FiveMinLeft wins the tick; Warning80 is then skipped for the day.
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 1500
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(1500);
    assert_eq!(
        timed_summary(&sim.log),
        [
            exp_t("r", Trigger::FiveMinLeft, 1, now_at(12, 10, 19, 59)),
            exp_t("r", Trigger::LimitReached, 1, now_at(12, 10, 24, 59)),
        ]
    );
}

#[test]
fn limit_reached_is_one_shot_and_over_limit_keeps_counting() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.run_timed(60);
    assert_eq!(
        timed_summary(&effects),
        [exp_t("r", Trigger::LimitReached, 1, now_at(12, 10, 0, 59))]
    );
    // No Warning80 (limit < 20 min), no FiveMinLeft (limit <= 5 min).
    assert!(sim.run(300).is_empty());
    assert_eq!(sim.log.len(), 1);
    let status = sim.status("r");
    assert_eq!(status.usage_sec, 360);
    assert_eq!(status.effects_today, 1);
    assert!(status.over_limit);
    assert_eq!(status.remaining_sec, 0);
}

// ---------------------------------------------------------------------------
// Reopen, escalation, give-ins, caps, cooldowns, backoff
// ---------------------------------------------------------------------------

#[test]
fn reopen_after_limit_escalates_only_when_opted_in_and_capped_by_ceiling() {
    let toml = |level: u8, ceiling: u8, escalate: bool| {
        format!(
            r#"
            schema = 1
            [[rules]]
            id = "r"
            target = {{ kind = "site", domain = "x.com" }}
            daily_limit_sec = 60
            level = {level}
            ceiling = {ceiling}
            escalate_on_reopen = {escalate}
            "#
        )
    };

    // Drives one full day: limit -> reopen (effect 2) -> close/reopen (pending
    // while the cooldown of effect 2 runs) -> wait out the cooldown (effect 3,
    // reaching the cap) -> close/reopen (blocked by the cap, still counted as
    // a give-in). Returns the engine and the level of the reopen effect.
    let run_flow = |level: u8, ceiling: u8, escalate: bool| -> u8 {
        let mut sim = Sim::new(&toml(level, ceiling, escalate));
        sim.watch("chrome.exe", Some("x.com"));
        let first = sim.run_timed(60);
        assert_eq!(
            timed_summary(&first),
            [exp_t(
                "r",
                Trigger::LimitReached,
                level,
                now_at(12, 10, 0, 59)
            )]
        );

        // Close, then reopen: a new open after the limit. The first reopen is
        // not blocked by a cooldown because boundary effects do not start one.
        sim.no_obs();
        assert!(sim.tick().is_empty()); // 10:01:00
        sim.watch("chrome.exe", Some("x.com"));
        let reopened = sim.tick(); // 10:01:01, effect 2
        assert_eq!(reopened.len(), 1);
        assert_eq!(reopened[0].trigger, Trigger::ReopenAfterLimit);
        let reopen_level = reopened[0].level;
        let expected = if escalate {
            (level + 1).min(ceiling)
        } else {
            level
        };
        assert_eq!(reopen_level, expected, "level {level} ceiling {ceiling}");
        assert_eq!(sim.status("r").give_ins, 1);

        // Close and reopen again right away: the reopen stays pending and
        // waits for the cooldown of the first reopen while still matching.
        sim.no_obs();
        assert!(sim.tick().is_empty()); // 10:01:02
        sim.watch("chrome.exe", Some("x.com"));
        assert!(sim.tick().is_empty()); // 10:01:03, pending
        let cooldown_secs: i64 = match reopen_level {
            1 => 1200,
            2 => 1800,
            3 => 2700,
            _ => 5400,
        };
        let cooldown_end = now_at(12, 10, 1, 1).unix() + cooldown_secs;
        let now = sim.now().unix();
        assert_eq!(now, now_at(12, 10, 1, 4).unix());
        assert!(sim.run_timed((cooldown_end - now) as u32).is_empty());
        let third = sim.run_timed(1); // effect 3 at the cooldown boundary
        assert_eq!(
            timed_summary(&third),
            [exp_t(
                "r",
                Trigger::ReopenAfterLimit,
                reopen_level,
                Now::from_unix(cooldown_end, 0)
            )]
        );
        assert_eq!(sim.status("r").effects_today, 3);

        // Close and reopen once more: the cap blocks the effect, but the
        // give-in counter still records the reopen.
        sim.no_obs();
        assert!(sim.tick().is_empty());
        sim.watch("chrome.exe", Some("x.com"));
        assert!(sim.tick().is_empty());
        let status = sim.status("r");
        assert_eq!(status.give_ins, 3);
        assert_eq!(status.effects_today, 3);
        assert_eq!(status.effects_today, RULE_DAILY_CAP);
        assert_eq!(
            summary(&sim.log),
            [
                exp("r", Trigger::LimitReached, level),
                exp("r", Trigger::ReopenAfterLimit, reopen_level),
                exp("r", Trigger::ReopenAfterLimit, reopen_level),
            ]
        );
        assert!(sim.run(5000).is_empty(), "cap reached");
        reopen_level
    };

    // Opted in: base 1 -> reopen 2; base 2 -> reopen 3.
    assert_eq!(run_flow(1, 2, true), 2);
    assert_eq!(run_flow(2, 3, true), 3);
    // Opted out, or ceiling equal to base: reopen stays at the base level.
    assert_eq!(run_flow(1, 2, false), 1);
    assert_eq!(run_flow(1, 1, true), 1);
}

#[test]
fn quiet_level_zero_rules_observe_only() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [app]
        level = 0
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        ceiling = 2
        escalate_on_reopen = true
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.run(120).is_empty());
    let status = sim.status("r");
    assert_eq!(status.usage_sec, 120);
    assert_eq!(status.level, 0);
    assert!(status.over_limit);
    assert_eq!(status.effects_today, 0);
    assert_eq!(status.give_ins, 0);

    // Reopens after the limit are counted as give-ins but stay silent.
    sim.no_obs();
    sim.tick();
    sim.watch("chrome.exe", Some("x.com"));
    sim.tick();
    assert!(sim.log.is_empty());
    assert_eq!(sim.status("r").give_ins, 1);
    assert_eq!(sim.status("r").effects_today, 0);
}

#[test]
fn reopening_before_the_limit_is_not_a_give_in_or_a_reopen_nudge() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        ceiling = 2
        escalate_on_reopen = true
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(30);
    sim.no_obs();
    sim.tick();
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty());
    assert_eq!(sim.status("r").give_ins, 0);
    assert_eq!(sim.status("r").usage_sec, 31);
    assert!(sim.run(28).is_empty()); // usage 59
    let effects = sim.tick(); // usage 60
    assert_eq!(effects.len(), 1);
    assert_eq!(effects[0].trigger, Trigger::LimitReached);
    assert_eq!(sim.status("r").give_ins, 0);
    assert_eq!(sim.status("r").usage_sec, 60);
}

#[test]
fn cooldown_waits_between_non_boundary_nudges_per_level() {
    // Level -> cooldown: L1 20 min, L2 30 min, L3 45 min, L4 90 min.
    for (level, cooldown_secs) in [(1u8, 1200i64), (2, 1800), (3, 2700), (4, 5400)] {
        let mut sim = Sim::new(&format!(
            r#"
            schema = 1
            [[rules]]
            id = "r"
            target = {{ kind = "site", domain = "x.com" }}
            daily_limit_sec = 60
            level = {level}
            "#
        ));
        sim.watch("chrome.exe", Some("x.com"));
        sim.run(60); // LimitReached (boundary, starts no cooldown)
        sim.no_obs();
        sim.tick();
        sim.watch("chrome.exe", Some("x.com"));
        let reopen_at = sim.now().unix();
        let effects = sim.tick();
        assert_eq!(
            effects
                .iter()
                .map(|e| (e.trigger, e.level))
                .collect::<Vec<_>>(),
            [(Trigger::ReopenAfterLimit, level)],
            "level {level}"
        );

        // Close and reopen right away; the pending reopen has to wait for the
        // cooldown, which starts at the emitting tick.
        sim.no_obs();
        assert!(sim.tick().is_empty());
        sim.watch("chrome.exe", Some("x.com"));
        assert!(sim.tick().is_empty());
        let cooldown_end = reopen_at + cooldown_secs;
        let now = sim.now().unix();
        assert!(now < cooldown_end);
        // Everything strictly before cooldown_end is silent.
        let silent = (cooldown_end - now) as u32;
        assert!(sim.run_timed(silent).is_empty(), "level {level}");
        // The tick at cooldown_end emits the second reopen (third effect).
        let effects = sim.run_timed(1);
        assert_eq!(
            timed_summary(&effects),
            [exp_t(
                "r",
                Trigger::ReopenAfterLimit,
                level,
                Now::from_unix(cooldown_end, 0)
            )],
            "level {level}"
        );
        assert_eq!(sim.log.len(), 3);
        assert!(sim.run(5000).is_empty(), "cap reached for level {level}");
    }
}

#[test]
fn fast_dismissal_doubles_cooldown_and_is_capped_by_rule_cap() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // LimitReached at 10:00:59 (effect 1)

    sim.no_obs();
    sim.tick(); // 10:01:00
    sim.watch("chrome.exe", Some("x.com"));
    sim.watch("chrome.exe", Some("x.com"));
    let second = sim.tick(); // 10:01:01 (effect 2)
    assert_eq!(
        second.iter().map(|e| e.trigger).collect::<Vec<_>>(),
        [Trigger::ReopenAfterLimit]
    );
    // Cooldown from a level-1 effect is 20 minutes: 10:21:01.
    let reopen_at = now_at(12, 10, 1, 1).unix();
    assert_eq!(sim.now().unix(), reopen_at + 1);
    assert_eq!(
        sim.engine.snapshot().rules[0].cooldown_until,
        Some(reopen_at + 1200)
    );

    // Slow dismissal changes nothing and is ignored.
    assert!(!sim.dismiss("r", 400));
    assert!(!sim.dismiss("r", 5000));
    assert!(!sim.dismiss("unknown", 100));

    // Fast dismissal at 10:01:02 (399 ms) doubles the cooldown to 40 minutes
    // counted from the dismissal: 10:41:02.
    let dismiss_at = now_at(12, 10, 1, 2).unix();
    assert_eq!(sim.now().unix(), dismiss_at);
    assert!(sim.dismiss("r", 399));
    let doubled_end = dismiss_at + 2400;
    assert_eq!(
        sim.engine.snapshot().rules[0].cooldown_until,
        Some(doubled_end)
    );

    // A second fast dismissal (the clock has not moved) doubles again: 80 min
    // from 10:01:02.
    assert!(sim.dismiss("r", 0));
    let quadrupled_end = dismiss_at + 4800;
    assert_eq!(
        sim.engine.snapshot().rules[0].cooldown_until,
        Some(quadrupled_end)
    );

    // A third fast dismissal would be 8x = 160 min, capped at 2 h = 7200 s.
    assert!(sim.dismiss("r", 100));
    let hard_cap = dismiss_at + 7200;
    assert_eq!(
        sim.engine.snapshot().rules[0].cooldown_until,
        Some(hard_cap)
    );

    // Close and reopen; the third effect waits for the doubled cooldown.
    // 10:01:02 + 7200 s = 12:01:02.
    sim.no_obs();
    assert!(sim.tick().is_empty()); // close at 10:01:02
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // reopen at 10:01:03, pending
    let match_at = sim.now().unix();
    assert!(match_at < hard_cap);
    assert!(sim.run_timed((hard_cap - match_at) as u32).is_empty());
    let effects = sim.run_timed(1);
    assert_eq!(
        timed_summary(&effects),
        [exp_t(
            "r",
            Trigger::ReopenAfterLimit,
            1,
            Now::from_unix(hard_cap, 0)
        )]
    );
    assert_eq!(sim.log.len(), 3);
    assert!(sim.run(10_000).is_empty());
}

#[test]
fn actions_reset_backoff_for_future_cooldowns() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        ceiling = 2
        escalate_on_reopen = true
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // effect 1: LimitReached
    sim.no_obs();
    sim.tick();
    sim.watch("chrome.exe", Some("x.com"));
    let second = sim.tick(); // 10:01:01, effect 2
    assert_eq!(
        second.iter().map(|e| e.trigger).collect::<Vec<_>>(),
        [Trigger::ReopenAfterLimit]
    );

    // Fast dismissal doubles the cooldown to 40 minutes (streak 1).
    assert!(sim.dismiss("r", 100));
    assert_eq!(sim.engine.snapshot().rules[0].backoff_streak, 1);

    // Unknown rules are rejected.
    assert!(!sim.engine.record_action("nope", Action::BackToIt));
    assert!(!sim.engine.record_action("nope", Action::DoneForToday));

    // "Back to it" resets the backoff streak.
    assert!(sim.engine.record_action("r", Action::BackToIt));
    let snapshot = sim.engine.snapshot();
    assert_eq!(snapshot.rules[0].backoff_streak, 0);
    assert!(!snapshot.stop_for_today);

    // The pending second reopen still waits for the extended cooldown, then
    // emits with the un-doubled cooldown because the streak was reset.
    sim.no_obs();
    assert!(sim.tick().is_empty()); // close at 10:01:02
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // reopen at 10:01:03, pending
    let now = sim.now().unix();
    let extended_end = snapshot.rules[0].cooldown_until.unwrap();
    // Dismissed at 10:01:02 after a level-2 reopen: 2 * 30 min = 60 min.
    assert_eq!(extended_end, now_at(12, 10, 1, 2).unix() + 3600);
    assert!(sim.run_timed((extended_end - now) as u32).is_empty());
    let third = sim.run_timed(1);
    assert_eq!(
        timed_summary(&third),
        [exp_t(
            "r",
            Trigger::ReopenAfterLimit,
            2,
            Now::from_unix(extended_end, 0)
        )]
    );
    assert_eq!(
        sim.engine.snapshot().rules[0].cooldown_until,
        Some(extended_end + 1800),
        "level 2 cooldown without backoff"
    );

    // A fast dismissal after the third effect doubles from there again.
    let dismiss_at = sim.now().unix();
    assert!(sim.dismiss("r", 50));
    assert_eq!(
        sim.engine.snapshot().rules[0].cooldown_until,
        Some(dismiss_at + 3600)
    );
}

#[test]
fn record_dismiss_before_any_effect_is_ignored() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(10);
    assert!(!sim.dismiss("r", 100));
    assert!(!sim.dismiss("nope", 100));
    let snapshot = sim.engine.snapshot();
    assert_eq!(snapshot.rules[0].backoff_streak, 0);
    assert_eq!(snapshot.rules[0].cooldown_until, None);
}

// ---------------------------------------------------------------------------
// Snooze and stop for today
// ---------------------------------------------------------------------------

#[test]
fn snooze_allows_two_per_day_five_minutes_each() {
    let mut sim = Sim::new(X_60);
    assert!(!sim.snooze("nope", 5));
    assert!(!sim.snooze("r", 0));
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // LimitReached

    let now = sim.now().unix();
    assert!(sim.snooze("r", 30), "minutes are clamped to five");
    let status = sim.status("r");
    assert_eq!(status.snoozes_used, 1);
    assert_eq!(status.snooze_until, Some(now + 300));

    let now = sim.now().unix();
    assert!(sim.snooze("r", 5));
    let status = sim.status("r");
    assert_eq!(status.snoozes_used, 2);
    assert_eq!(status.snooze_until, Some(now + 300));

    // Third snooze of the day is ignored.
    assert!(!sim.snooze("r", 5));
    let status = sim.status("r");
    assert_eq!(status.snoozes_used, 2);
    assert_eq!(status.snooze_until, Some(now + 300));
}

#[test]
fn snooze_suppresses_reopen_and_fires_it_at_expiry_if_still_open() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // LimitReached at 10:00:59
    // Now 10:01:00.
    assert!(sim.snooze("r", 5)); // until 10:06:00
    assert_eq!(
        sim.status("r").snooze_until,
        Some(now_at(12, 10, 6, 0).unix())
    );

    // Close and reopen during the snooze: pending, but no effect.
    sim.no_obs();
    assert!(sim.tick().is_empty()); // 10:01:00
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // 10:01:01, pending reopen
    assert_eq!(sim.status("r").give_ins, 1);

    // 10:01:02 .. 10:05:59: still snoozed, usage keeps counting.
    assert_eq!(sim.status("r").usage_sec, 61);
    assert!(sim.run_timed(298).is_empty());
    assert_eq!(
        sim.status("r").snooze_until,
        Some(now_at(12, 10, 6, 0).unix())
    );
    assert_eq!(sim.status("r").usage_sec, 61 + 298);
    assert!(sim.engine.snapshot().rules[0].pending_reopen);

    // At 10:06:00 the snooze expires and the pending reopen fires.
    let effects = sim.run_timed(1);
    assert_eq!(
        timed_summary(&effects),
        [exp_t(
            "r",
            Trigger::ReopenAfterLimit,
            1,
            now_at(12, 10, 6, 0)
        )]
    );
    assert_eq!(sim.status("r").snooze_until, None);
    assert_eq!(sim.status("r").usage_sec, 61 + 299);
    assert_eq!(sim.log.len(), 2);
}

#[test]
fn snooze_started_at_limit_rearms_reopen_at_each_expiry() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // LimitReached at 10:00:59; now 10:01:00, usage 60
    assert!(sim.snooze("r", 5)); // until 10:06:00

    // Still on x.com the whole time: nothing fires while snoozed.
    assert!(sim.run_timed(300).is_empty()); // 10:01:00 .. 10:05:59, usage 360
    // Snooze expiry while still matching above the limit re-arms ReopenAfterLimit.
    let first = sim.run_timed(1); // 10:06:00, usage 361
    assert_eq!(
        timed_summary(&first),
        [exp_t(
            "r",
            Trigger::ReopenAfterLimit,
            1,
            now_at(12, 10, 6, 0)
        )]
    );
    assert_eq!(sim.status("r").effects_today, 2);

    // A second snooze (from the reopen nudge) clears the cooldown and fires again
    // when it expires; the third snooze of the day is refused.
    assert!(sim.snooze("r", 5)); // from 10:06:01 until 10:11:01
    assert!(sim.run_timed(300).is_empty()); // 10:06:01 .. 10:11:00
    let second = sim.run_timed(1); // 10:11:01
    assert_eq!(
        timed_summary(&second),
        [exp_t(
            "r",
            Trigger::ReopenAfterLimit,
            1,
            now_at(12, 10, 11, 1)
        )]
    );
    assert_eq!(sim.status("r").effects_today, 3);
    assert!(!sim.snooze("r", 5));
}

#[test]
fn boundary_due_during_snooze_waits_until_snooze_expiry() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(10); // usage 10 at 10:00:09, now 10:00:10
    assert!(sim.snooze("r", 5)); // until 10:05:10
    assert!(sim.run_timed(300).is_empty()); // 10:00:10 .. 10:05:09, usage 310
    assert_eq!(sim.status("r").usage_sec, 310);
    let effects = sim.run_timed(1); // 10:05:10
    assert_eq!(
        timed_summary(&effects),
        [exp_t("r", Trigger::LimitReached, 1, now_at(12, 10, 5, 10))]
    );
    assert_eq!(sim.status("r").usage_sec, 311);
    assert_eq!(sim.status("r").snooze_until, None);
    assert!(sim.run(100).is_empty(), "limit boundary fires only once");
}

#[test]
fn stop_for_today_silences_everything_until_next_logical_day() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(59); // 10:00:00 .. 10:00:58, usage 59
    assert_eq!(sim.status("r").usage_sec, 59);
    sim.engine.stop_for_today();
    assert!(sim.run(60).is_empty()); // 10:00:59 .. 10:01:58, usage 119
    assert_eq!(sim.status("r").usage_sec, 119);
    assert!(
        !sim.engine.snapshot().rules[0].limit_hit,
        "boundary stays pending"
    );

    // A reopen while stopped still counts as a give-in but emits nothing.
    sim.no_obs();
    assert!(sim.tick().is_empty()); // 10:01:59
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // 10:02:00, usage 120
    let status = sim.status("r");
    assert!(status.over_limit);
    assert_eq!(status.give_ins, 1);
    assert_eq!(status.effects_today, 0);
    assert_eq!(status.usage_sec, 120);
    assert!(sim.run(500).is_empty());

    // Next logical day: stop flag clears and the over-limit day arms a restart.
    sim.no_obs();
    sim.set(13, 9, 0, 0);
    assert!(sim.tick().is_empty()); // Tuesday 09:00:00, rollover only
    assert!(sim.status("r").next_day_restart_pending);
    assert!(!sim.engine.snapshot().stop_for_today);
    assert_eq!(sim.status("r").usage_sec, 0);
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.tick(); // Tuesday 09:00:01, first open
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.trigger, e.level))
            .collect::<Vec<_>>(),
        [(Trigger::NextDayRestart, 1)]
    );
    let status = sim.status("r");
    assert_eq!(status.usage_sec, 1);
    assert_eq!(status.effects_today, 1);
    assert_eq!(status.give_ins, 0);
    assert!(!status.next_day_restart_pending);
    assert_eq!(summary(&sim.log), [exp("r", Trigger::NextDayRestart, 1)]);
}

#[test]
fn done_for_today_action_stops_nudges_and_resets_backoff() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(10);
    assert!(sim.engine.record_action("r", Action::DoneForToday));
    let snapshot = sim.engine.snapshot();
    assert!(snapshot.stop_for_today);
    assert_eq!(snapshot.rules[0].backoff_streak, 0);
    assert!(sim.run(200).is_empty());
    assert_eq!(sim.status("r").usage_sec, 210);
    assert_eq!(sim.status("r").effects_today, 0);
}

#[test]
fn snoozed_action_resets_backoff_without_stopping_the_day() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60);
    sim.no_obs();
    sim.tick();
    sim.watch("chrome.exe", Some("x.com"));
    sim.tick(); // ReopenAfterLimit (effect 2), cooldown 20 min
    assert!(sim.dismiss("r", 100));
    assert_eq!(sim.engine.snapshot().rules[0].backoff_streak, 1);
    assert!(sim.engine.record_action("r", Action::Snoozed));
    let snapshot = sim.engine.snapshot();
    assert_eq!(snapshot.rules[0].backoff_streak, 0);
    assert!(!snapshot.stop_for_today);
}

// ---------------------------------------------------------------------------
// Next-day restart
// ---------------------------------------------------------------------------

#[test]
fn next_day_restart_is_capped_at_gentle_and_fires_once() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        level = 2
        ceiling = 3
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // Monday: LimitReached at level 2
    assert_eq!(sim.status("r").effects_today, 1);

    // Tuesday 09:00, nothing observed at first: rollover arms the restart.
    sim.no_obs();
    sim.set(13, 9, 0, 0);
    assert!(sim.tick().is_empty());
    let status = sim.status("r");
    assert!(status.next_day_restart_pending);
    assert_eq!(status.usage_sec, 0);

    // First open: NextDayRestart at level 1 (base 2 capped at Gentle).
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.tick();
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.trigger, e.level))
            .collect::<Vec<_>>(),
        [(Trigger::NextDayRestart, 1)]
    );
    assert!(!sim.status("r").next_day_restart_pending);

    // Later opens the same day do not repeat it (limit is far away).
    sim.no_obs();
    sim.tick();
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty());
    assert_eq!(
        summary(&sim.log),
        [
            exp("r", Trigger::LimitReached, 2),
            exp("r", Trigger::NextDayRestart, 1),
        ]
    );
}

#[test]
fn next_day_restart_requires_the_previous_day_to_be_over_limit() {
    // Previous day at 59 / 60: no restart.
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(59);
    sim.no_obs();
    sim.set(13, 9, 0, 0);
    sim.tick(); // rollover
    assert!(!sim.status("r").next_day_restart_pending);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty());
    assert!(sim.log.is_empty());
}

#[test]
fn next_day_restart_is_not_armed_when_a_whole_day_was_skipped() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // Monday over limit
    sim.no_obs();
    // Next tick is Wednesday: Tuesday was never tracked, so nothing is known
    // about the immediately preceding day.
    sim.set(14, 9, 0, 0);
    sim.tick();
    assert!(!sim.status("r").next_day_restart_pending);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty());
    assert_eq!(summary(&sim.log), [exp("r", Trigger::LimitReached, 1)]);
}

#[test]
fn next_day_restart_expires_if_the_next_day_is_not_used() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // Monday over limit
    sim.no_obs();
    sim.set(13, 9, 0, 0);
    sim.run(10); // Tuesday, rule never matches
    assert!(sim.status("r").next_day_restart_pending);
    sim.set(14, 9, 0, 0);
    sim.tick(); // Wednesday rollover: Tuesday usage was 0
    assert!(!sim.status("r").next_day_restart_pending);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty());
    assert_eq!(sim.log.len(), 1);
}

#[test]
fn next_day_restart_is_silent_for_quiet_base_rule() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        level = 0
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60);
    assert!(sim.log.is_empty());
    assert_eq!(sim.status("r").usage_sec, 60);

    sim.no_obs();
    sim.set(13, 9, 0, 0);
    sim.tick();
    assert!(sim.status("r").next_day_restart_pending);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty());
    assert!(
        !sim.status("r").next_day_restart_pending,
        "level 0 consumes the pending restart"
    );
    sim.no_obs();
    sim.tick();
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty());
    assert!(sim.log.is_empty());
}

#[test]
fn next_day_restart_in_quiet_hours_with_zero_clamp_is_consumed() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [app.quiet_hours]
        start = "22:30"
        end = "07:00"
        max_level = 0
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        level = 2
    "#,
    );
    // Monday 23:00 would be quiet; use Monday 10:00 instead so the limit
    // fires outside quiet hours.
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // LimitReached at level 2
    sim.no_obs();
    sim.set(13, 6, 0, 0); // Tuesday 06:00, still quiet (max_level 0)
    sim.tick(); // rollover: restart pending
    assert!(sim.status("r").next_day_restart_pending);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // first open in quiet hours: consumed at level 0
    let status = sim.status("r");
    assert!(!status.next_day_restart_pending);
    assert_eq!(status.level, 0);
    assert_eq!(status.effects_today, 0);

    // Later, outside quiet hours, the restart does not come back.
    sim.set(13, 8, 0, 0);
    assert!(sim.tick().is_empty());
    assert_eq!(sim.status("r").level, 2);
    assert!(sim.run(10).is_empty());
    assert_eq!(
        summary(&sim.log),
        [exp("r", Trigger::LimitReached, 2)],
        "nothing from the quiet-hours restart"
    );
}

#[test]
fn next_day_restart_fires_on_a_session_carried_across_reset_hour() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(70); // Monday 10:00:00 .. 10:01:09, limit hit, still matched
    sim.set(13, 4, 0, 0); // Tuesday 04:00:00, still the same observation
    let effects = sim
        .run_timed(1)
        .into_iter()
        .map(|(_, e)| e)
        .collect::<Vec<_>>();
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.trigger, e.level))
            .collect::<Vec<_>>(),
        [(Trigger::NextDayRestart, 1)]
    );
    let status = sim.status("r");
    assert_eq!(status.usage_sec, 1);
    assert!(!status.next_day_restart_pending);
    assert_eq!(sim.status("r").effects_today, 1);
}

// ---------------------------------------------------------------------------
// Third open in ten minutes
// ---------------------------------------------------------------------------

#[test]
fn third_open_in_ten_minutes_fires_only_on_the_third_open() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 3600
    "#,
    );
    // Open #1 at 10:00:00, #2 at 10:00:02, #3 at 10:00:04.
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty());
    sim.no_obs();
    assert!(sim.tick().is_empty());
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty());
    sim.no_obs();
    assert!(sim.tick().is_empty());
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.tick();
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.trigger, e.level))
            .collect::<Vec<_>>(),
        [(Trigger::ThirdOpenIn10Min, 1)]
    );
    // Emitted at the tick of the third open, 10:00:04.
    assert_eq!(sim.log.last().unwrap().0, now_at(12, 10, 0, 4).unix());
    let status = sim.status("r");
    assert_eq!(status.effects_today, 1);
    assert_eq!(status.give_ins, 0);

    // A fourth open within the window does not fire another check-in, and
    // staying open past the cooldown does not replay anything.
    sim.no_obs();
    assert!(sim.tick().is_empty()); // 10:00:05
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // 10:00:06, open #4
    assert!(sim.run(1500).is_empty());
    assert_eq!(sim.status("r").effects_today, 1);
}

#[test]
fn third_open_window_is_exactly_ten_minutes() {
    let toml = r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 3600
    "#;

    // Opens at 10:00:00, 10:03:00 and 10:10:00: span exactly 600 s -> fires.
    let mut sim = Sim::at(toml, now_at(12, 10, 0, 0));
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // #1 10:00:00
    sim.no_obs();
    sim.tick();
    sim.set(12, 10, 3, 0);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // #2 10:03:00
    sim.no_obs();
    sim.tick(); // 10:03:01
    sim.set(12, 10, 10, 0);
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.tick(); // #3 10:10:00
    assert_eq!(
        effects.iter().map(|e| e.trigger).collect::<Vec<_>>(),
        [Trigger::ThirdOpenIn10Min]
    );

    // Opens at 10:00:00, 10:03:00 and 10:10:01: the first open has left the
    // rolling window -> only two opens in the last ten minutes.
    let mut sim = Sim::at(toml, now_at(12, 10, 0, 0));
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // #1 10:00:00
    sim.no_obs();
    sim.tick();
    sim.set(12, 10, 3, 0);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // #2 10:03:00
    sim.no_obs();
    sim.tick();
    sim.set(12, 10, 10, 1);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // #3 10:10:01 -> #1 pruned
    assert!(sim.log.is_empty());
    // A fourth open at 10:10:03 makes three opens inside the window
    // (10:03:00, 10:10:01, 10:10:03).
    sim.no_obs();
    sim.tick(); // 10:10:02
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.tick(); // 10:10:03
    assert_eq!(
        effects.iter().map(|e| e.trigger).collect::<Vec<_>>(),
        [Trigger::ThirdOpenIn10Min]
    );
}

#[test]
fn third_open_is_capped_at_level_two() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 3600
        level = 3
        ceiling = 4
        escalate_on_reopen = true
    "#,
    );
    for _ in 0..2 {
        sim.watch("chrome.exe", Some("x.com"));
        sim.tick();
        sim.no_obs();
        sim.tick();
    }
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.tick();
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.trigger, e.level))
            .collect::<Vec<_>>(),
        [(Trigger::ThirdOpenIn10Min, 2)]
    );
}

#[test]
fn third_open_waits_for_cooldown_when_still_matching_and_is_dropped_on_close() {
    // A 60-minute limit so the limit boundary does not interfere with the
    // twenty-minute wait.
    let toml = r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 3600
    "#;
    // Restart on Tuesday sets a 20-minute cooldown; three quick opens follow.
    let mut sim = Sim::new(toml);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(3600); // Monday limit reached
    sim.no_obs();
    sim.set(13, 9, 0, 0);
    sim.tick(); // Tuesday 09:00:00 rollover
    sim.watch("chrome.exe", Some("x.com"));
    let restart = sim.tick(); // 09:00:01 NextDayRestart, cooldown until 09:20:01
    assert_eq!(restart.len(), 1);
    assert_eq!(restart[0].trigger, Trigger::NextDayRestart);

    // Open #2 at 09:00:03, open #3 at 09:00:05 (third open of the day).
    sim.no_obs();
    sim.tick(); // 09:00:02
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // 09:00:03
    sim.no_obs();
    sim.tick(); // 09:00:04
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // 09:00:05: pending check-in, blocked by cooldown
    let snapshot = sim.engine.snapshot();
    assert!(snapshot.rules[0].pending_third_open);

    // Stay matched until the cooldown ends; the check-in fires at 09:20:01.
    let now = sim.now().unix();
    let cooldown_end = now_at(13, 9, 20, 1).unix();
    assert!(sim.run_timed((cooldown_end - now) as u32).is_empty());
    let effects = sim.run_timed(1);
    assert_eq!(
        timed_summary(&effects),
        [exp_t(
            "r",
            Trigger::ThirdOpenIn10Min,
            1,
            now_at(13, 9, 20, 1)
        )]
    );
    assert_eq!(
        sim.status("r").effects_today,
        2,
        "restart + third-open check-in"
    );

    // If the target closes before the cooldown ends, the pending check-in is
    // dropped and is not delivered later.
    let mut sim = Sim::new(toml);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(3600);
    sim.no_obs();
    sim.set(13, 9, 0, 0);
    sim.tick();
    sim.watch("chrome.exe", Some("x.com"));
    sim.tick(); // 09:00:01 restart, cooldown until 09:20:01
    sim.no_obs();
    sim.tick();
    sim.watch("chrome.exe", Some("x.com"));
    sim.tick(); // #2 09:00:03
    sim.no_obs();
    sim.tick();
    sim.watch("chrome.exe", Some("x.com"));
    sim.tick(); // #3 09:00:05, pending
    assert!(sim.engine.snapshot().rules[0].pending_third_open);
    sim.no_obs();
    sim.tick(); // 09:00:06: closes, pending dropped
    assert!(!sim.engine.snapshot().rules[0].pending_third_open);
    sim.set(13, 9, 25, 0);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // new episode, only one open in window
    assert!(sim.run(100).is_empty());
    assert!(
        !sim.log
            .iter()
            .any(|(_, effect)| effect.trigger == Trigger::ThirdOpenIn10Min)
    );
    // Monday Warning80 + Monday LimitReached + Tuesday NextDayRestart.
    assert_eq!(sim.log.len(), 3);
}

// ---------------------------------------------------------------------------
// Priority, multi-rule accounting and quiet hours
// ---------------------------------------------------------------------------

#[test]
fn same_priority_ties_go_to_config_order_one_effect_per_tick() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "first"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        level = 1
        [[rules]]
        id = "second"
        target = { kind = "app", exe = "chrome.exe" }
        daily_limit_sec = 60
        level = 2
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.run_timed(61);
    assert_eq!(
        timed_summary(&effects),
        [
            exp_t("first", Trigger::LimitReached, 1, now_at(12, 10, 0, 59)),
            exp_t("second", Trigger::LimitReached, 2, now_at(12, 10, 1, 0)),
        ]
    );
    // Both rules accounted every second exactly once.
    let statuses = sim.engine.rule_status();
    assert_eq!(statuses[0].usage_sec, 61);
    assert_eq!(statuses[1].usage_sec, 61);
    assert_eq!(sim.status("first").effects_today, 1);
    assert_eq!(sim.status("second").effects_today, 1);
}

#[test]
fn limit_reached_outranks_reopen_and_losers_wait_for_the_next_tick() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "a"
        target = { kind = "group", name = "social" }
        daily_limit_sec = 60
        level = 1
        [[rules]]
        id = "b"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        level = 2
        [groups.social]
        domains = ["x.com"]
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    // Tick 60 (10:00:59): both limits due; config order gives it to "a".
    assert!(sim.run(60).len() == 1);
    // Tick 61 (10:01:00): close immediately so "b" stays due.
    sim.no_obs();
    assert!(sim.tick().is_empty());
    // Tick 62 (10:01:01): reopen. "a" has a pending reopen, "b" still has its
    // pending limit boundary. LimitReached outranks ReopenAfterLimit even
    // though "a" comes first in the config.
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.tick();
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.rule_id.as_str(), e.trigger, e.level))
            .collect::<Vec<_>>(),
        [("b", Trigger::LimitReached, 2)]
    );
    // Tick 63: "a" reopen wins the slot-1 tie by config order.
    let effects = sim.tick();
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.rule_id.as_str(), e.trigger, e.level))
            .collect::<Vec<_>>(),
        [("a", Trigger::ReopenAfterLimit, 1)]
    );
    // Tick 64: "b" reopen.
    let effects = sim.tick();
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.rule_id.as_str(), e.trigger, e.level))
            .collect::<Vec<_>>(),
        [("b", Trigger::ReopenAfterLimit, 2)]
    );
    assert_eq!(
        timed_summary(&sim.log),
        [
            exp_t("a", Trigger::LimitReached, 1, now_at(12, 10, 0, 59)),
            exp_t("b", Trigger::LimitReached, 2, now_at(12, 10, 1, 1)),
            exp_t("a", Trigger::ReopenAfterLimit, 1, now_at(12, 10, 1, 2)),
            exp_t("b", Trigger::ReopenAfterLimit, 2, now_at(12, 10, 1, 3)),
        ]
    );
    assert_eq!(sim.status("a").give_ins, 1);
    assert_eq!(sim.status("b").give_ins, 1);
    assert_eq!(sim.status("a").effects_today, 2);
    assert_eq!(sim.status("b").effects_today, 2);
}

#[test]
fn next_day_restart_outranks_five_min_left_across_rules() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "restart_rule"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        level = 1
        [[rules]]
        id = "boundary_rule"
        target = { kind = "app", exe = "chrome.exe" }
        daily_limit_sec = 301
        level = 1
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // Monday: boundary_rule FiveMinLeft at usage 1, restart_rule LimitReached at usage 60
    assert_eq!(
        summary(&sim.log),
        [
            exp("boundary_rule", Trigger::FiveMinLeft, 1),
            exp("restart_rule", Trigger::LimitReached, 1),
        ]
    );

    // Tuesday 09:00: reopen. Both restart_rule's NextDayRestart and
    // boundary_rule's FiveMinLeft are due on the same tick.
    sim.no_obs();
    sim.set(13, 9, 0, 0);
    sim.tick(); // rollover at 09:00:00
    sim.watch("chrome.exe", Some("x.com"));
    let first = sim.tick(); // 09:00:01
    let second = sim.tick(); // 09:00:02
    assert_eq!(
        first
            .iter()
            .map(|e| (e.rule_id.as_str(), e.trigger))
            .collect::<Vec<_>>(),
        [("restart_rule", Trigger::NextDayRestart)]
    );
    assert_eq!(
        second
            .iter()
            .map(|e| (e.rule_id.as_str(), e.trigger))
            .collect::<Vec<_>>(),
        [("boundary_rule", Trigger::FiveMinLeft)]
    );
    assert_eq!(sim.status("restart_rule").usage_sec, 2);
    assert_eq!(sim.status("boundary_rule").usage_sec, 2);
}

#[test]
fn global_daily_cap_limits_effects_across_rules() {
    // Six rules each with a 60 s limit all match chrome on x.com. All six hit
    // their limits on the same tick, then deliver one per tick until the
    // global cap of 6 is reached.
    let mut toml = String::from("schema = 1\n");
    for index in 0..8 {
        toml.push_str(&format!(
            "[[rules]]\nid = \"r{index}\"\ntarget = {{ kind = \"site\", domain = \"x.com\" }}\ndaily_limit_sec = 60\n"
        ));
    }
    let mut sim = Sim::new(&toml);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(100);
    assert_eq!(sim.log.len(), GLOBAL_DAILY_CAP as usize);
    let statuses = sim.engine.rule_status();
    for status in &statuses {
        assert!(status.effects_today <= RULE_DAILY_CAP);
        assert_eq!(status.usage_sec, 100);
    }
    let emitted: Vec<&str> = sim.log.iter().map(|(_, e)| e.rule_id.as_str()).collect();
    assert_eq!(emitted, ["r0", "r1", "r2", "r3", "r4", "r5"]);
    assert_eq!(statuses[6].effects_today, 0);
    assert_eq!(statuses[7].effects_today, 0);
    // Exactly one effect per tick, on consecutive ticks.
    for pair in sim.log.windows(2) {
        assert_eq!(pair[1].0, pair[0].0 + 1);
    }
}

#[test]
fn escalation_view_uses_ceiling_and_quiet_hours_clamp_all_triggers() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [app]
        level = 2
        [app.quiet_hours]
        start = "22:30"
        end = "07:00"
        max_level = 1
        [groups.social]
        domains = ["x.com"]
        [[rules]]
        id = "r"
        target = { kind = "group", name = "social" }
        daily_limit_sec = 300
        level = 2
        ceiling = 3
        escalate_on_reopen = true
    "#,
    );
    // Start 22:26:00 so the limit (usage 300) lands at 22:30:59, inside quiet hours.
    sim.set(12, 22, 26, 0);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.run(240).is_empty()); // 22:26:00 .. 22:29:59
    assert_eq!(sim.status("r").level, 2, "22:29:59 is not quiet yet");
    assert!(sim.run(59).is_empty()); // 22:30:00 .. 22:30:58
    assert_eq!(sim.status("r").usage_sec, 299);
    assert_eq!(
        sim.status("r").level,
        1,
        "status reflects the quiet-hours clamp"
    );

    // 22:30:59: limit reached inside quiet hours -> clamped from 2 to 1.
    let effects = sim.run_timed(1);
    assert_eq!(
        timed_summary(&effects),
        [exp_t("r", Trigger::LimitReached, 1, now_at(12, 22, 30, 59))]
    );
    let status = sim.status("r");
    assert_eq!(status.level, 1);
    assert!(status.over_limit);

    // Reopen inside quiet hours: raw escalation 2 -> 3 is clamped to 1.
    sim.no_obs();
    assert!(sim.tick().is_empty()); // 22:31:00
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.tick(); // 22:31:01
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.trigger, e.level))
            .collect::<Vec<_>>(),
        [(Trigger::ReopenAfterLimit, 1)]
    );
    assert_eq!(sim.status("r").level, 1);

    // Still quiet at 06:59:59; quiet hours end at 07:00.
    sim.no_obs();
    assert!(sim.tick().is_empty()); // 22:31:02, closes
    sim.set(13, 6, 59, 59);
    assert!(sim.tick().is_empty()); // 06:59:59, rollover arms the restart
    assert!(sim.status("r").next_day_restart_pending);
    assert_eq!(sim.status("r").level, 1, "still quiet");
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.tick(); // 07:00:00
    assert_eq!(
        sim.status("r").level,
        2,
        "base level is visible after quiet hours"
    );
    // The new day has a pending restart because Monday was over limit; it is
    // outside quiet hours now and fires at level 1 (capped).
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.trigger, e.level))
            .collect::<Vec<_>>(),
        [(Trigger::NextDayRestart, 1)]
    );
    assert_eq!(
        summary(&sim.log),
        [
            exp("r", Trigger::LimitReached, 1),
            exp("r", Trigger::ReopenAfterLimit, 1),
            exp("r", Trigger::NextDayRestart, 1),
        ]
    );
}

#[test]
fn quiet_hours_zero_clamp_consumes_the_limit_boundary() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [app.quiet_hours]
        start = "10:00"
        end = "10:02"
        max_level = 0
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        level = 2
        ceiling = 3
        escalate_on_reopen = true
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    // 10:00:00 .. 10:00:59: limit reached at 10:00:59, inside quiet hours with
    // max_level 0 -> consumed silently.
    assert!(sim.run(60).is_empty());
    let status = sim.status("r");
    assert!(status.over_limit);
    assert_eq!(status.level, 0);
    assert_eq!(status.effects_today, 0);
    // 10:01:00 .. 10:01:59 still quiet; then 10:02:00 ends quiet hours.
    assert!(sim.run(60).is_empty()); // usage 120
    assert!(sim.tick().is_empty()); // 10:02:00, usage 121, not quiet
    assert_eq!(sim.status("r").level, 2, "base level after quiet hours");
    assert!(sim.log.is_empty(), "consumed boundary does not come back");

    // A reopen after quiet hours is a normal event at full (escalated) level.
    sim.no_obs();
    assert!(sim.tick().is_empty());
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.tick();
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.trigger, e.level))
            .collect::<Vec<_>>(),
        [(Trigger::ReopenAfterLimit, 3)]
    );
}

#[test]
fn quiet_hours_zero_clamp_consumes_pending_reopen_and_third_open() {
    // Quiet window 10:00-10:02 with max_level 0. Become over limit before the
    // window, then reopen inside it: the reopen event is consumed silently.
    let mut sim = Sim::new(
        r#"
        schema = 1
        [app.quiet_hours]
        start = "10:00"
        end = "10:05"
        max_level = 0
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        level = 1
    "#,
    );
    // Start before the quiet window: 09:59:00 .. 09:59:59 -> 60 s -> limit.
    sim.set(12, 9, 59, 0);
    sim.watch("chrome.exe", Some("x.com"));
    let limit = sim.run_timed(60);
    assert_eq!(
        timed_summary(&limit),
        [exp_t("r", Trigger::LimitReached, 1, now_at(12, 9, 59, 59))]
    );
    // Close at 10:00:00 (quiet) and reopen at 10:00:01 (quiet): silent.
    sim.no_obs();
    assert!(sim.tick().is_empty());
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty());
    let snapshot = sim.engine.snapshot();
    assert!(!snapshot.rules[0].pending_reopen);
    assert_eq!(sim.status("r").give_ins, 1);
    assert_eq!(snapshot.rules[0].effects_emitted, 1);

    // The same clamp consumes a third-open check-in that comes due inside the
    // quiet window: it does not linger and fire after 10:05.
    let mut sim = Sim::new(
        r#"
        schema = 1
        [app.quiet_hours]
        start = "10:00"
        end = "10:05"
        max_level = 0
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 3600
    "#,
    );
    sim.set(12, 9, 59, 0);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // #1 09:59:00
    sim.no_obs();
    assert!(sim.tick().is_empty()); // 09:59:01
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // #2 09:59:02
    sim.no_obs();
    sim.set(12, 10, 0, 0);
    sim.watch("chrome.exe", Some("x.com"));
    assert!(sim.tick().is_empty()); // #3 10:00:00, quiet: consumed at level 0
    assert!(!sim.engine.snapshot().rules[0].pending_third_open);
    assert!(sim.run(240).is_empty()); // 10:00:01 .. 10:04:00, still quiet
    assert!(sim.run(120).is_empty()); // 10:04:01 .. 10:06:00, quiet ends at 10:05
    assert!(sim.log.is_empty());
    assert_eq!(sim.status("r").effects_today, 0);
}

// ---------------------------------------------------------------------------
// Persistence and snapshots
// ---------------------------------------------------------------------------

#[test]
fn snapshot_round_trip_through_json_continues_identically() {
    let toml = r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 300
        ceiling = 2
        escalate_on_reopen = true
    "#;
    let mut sim = Sim::new(toml);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(300); // LimitReached (FiveMinLeft does not apply at exactly 300 s)
    assert!(sim.snooze("r", 5)); // snooze until 10:05:59
    sim.no_obs();
    sim.tick();
    sim.watch("chrome.exe", Some("x.com"));
    sim.tick(); // reopen during snooze: pending

    let snapshot = sim.engine.snapshot();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);
    assert_eq!(snapshot.day, Some(now_at(12, 10, 0, 0).logical_day(4)));
    let json = serde_json::to_string(&snapshot).unwrap();
    let decoded: EngineSnapshot = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, snapshot);

    let mut restored = Engine::restore(sim.engine.config().clone(), decoded);
    assert_eq!(restored.snapshot(), snapshot);
    assert_eq!(restored.rule_status(), sim.engine.rule_status());

    // Run both engines through identical ticks: expiry, escalated reopen, idle.
    let mut original_log = Vec::new();
    for _ in 0..400 {
        let now = sim.now();
        let a = sim.tick();
        let b = restored.tick(now, sim.obs.as_ref(), sim.active);
        assert_eq!(a, b);
        original_log.extend(a);
    }
    assert_eq!(original_log.len(), 1);
    assert_eq!(
        (original_log[0].trigger, original_log[0].level),
        (Trigger::ReopenAfterLimit, 2)
    );
    assert_eq!(restored.snapshot(), sim.engine.snapshot());
    assert_eq!(restored.rule_status(), sim.engine.rule_status());
}

#[test]
fn snapshot_before_first_tick_is_empty_and_restores_fresh() {
    let config = common::cfg(X_60);
    let engine = Engine::new(config.clone());
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);
    assert_eq!(snapshot.day, None);
    assert_eq!(snapshot.effects_today, 0);
    assert!(!snapshot.stop_for_today);
    assert_eq!(snapshot.rules.len(), 1);
    assert_eq!(snapshot.rules[0].usage_sec, 0);

    let mut restored = Engine::restore(config, snapshot);
    let obs = Observation::new("chrome.exe", Some("x.com"), false);
    let effects = restored.tick(now_at(12, 10, 0, 0), Some(&obs), true);
    assert!(effects.is_empty());
    assert_eq!(restored.rule_status()[0].usage_sec, 1);
}

#[test]
fn stop_for_today_before_first_tick_applies_and_survives_restore() {
    let config = common::cfg(X_60);
    let mut engine = Engine::new(config.clone());
    engine.stop_for_today();
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.day, None);
    assert!(snapshot.stop_for_today);

    let restored = Engine::restore(config, snapshot);
    assert!(restored.snapshot().stop_for_today);

    let mut sim = Sim::from_config(restored.config().clone(), now_at(12, 10, 0, 0));
    sim.engine = restored;
    sim.watch("chrome.exe", Some("x.com"));
    assert!(
        sim.run(60).is_empty(),
        "pre-tick stop silences the first day"
    );
    assert_eq!(sim.status("r").usage_sec, 60);

    // The flag clears at the next logical day.
    sim.no_obs();
    sim.set(13, 9, 0, 0);
    sim.tick();
    assert!(!sim.engine.snapshot().stop_for_today);
}

#[test]
fn idle_ticks_close_open_episodes() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // LimitReached

    // An idle second closes the episode even though the observation persists.
    sim.idle();
    assert!(sim.tick().is_empty());
    sim.active = true;
    let effects = sim.tick();
    assert_eq!(
        effects.iter().map(|e| e.trigger).collect::<Vec<_>>(),
        [Trigger::ReopenAfterLimit]
    );
    assert_eq!(sim.status("r").give_ins, 1);
}

#[test]
fn restore_carries_pending_restart_across_the_day_boundary() {
    let config = common::cfg(X_60);
    let mut sim = Sim::from_config(config.clone(), now_at(12, 10, 0, 0));
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // Monday limit reached
    let snapshot = sim.engine.snapshot();
    assert_eq!(snapshot.rules[0].usage_sec, 60);

    // The process restarts on Tuesday; its first tick is the first open.
    let mut restored = Engine::restore(config, snapshot);
    let obs = Observation::new("chrome.exe", Some("x.com"), false);
    let tuesday = now_at(13, 9, 0, 0);
    let effects = restored.tick(tuesday, Some(&obs), true);
    assert_eq!(
        effects
            .iter()
            .map(|e| (e.trigger, e.level))
            .collect::<Vec<_>>(),
        [(Trigger::NextDayRestart, 1)]
    );
    let status = &restored.rule_status()[0];
    assert_eq!(status.usage_sec, 1);
    assert_eq!(status.effects_today, 1);
    assert_eq!(status.give_ins, 0);
    assert!(!status.next_day_restart_pending);
}

#[test]
fn restore_keeps_an_open_episode_open() {
    let config = common::cfg(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
    "#,
    );
    let mut sim = Sim::from_config(config.clone(), now_at(12, 10, 0, 0));
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(65); // limit reached at second 60, still matched
    let snapshot = sim.engine.snapshot();
    assert!(snapshot.rules[0].was_matching);

    // Restoring mid-episode counts as a continuation, not as a new open.
    let mut restored = Engine::restore(config, snapshot);
    let obs = Observation::new("chrome.exe", Some("x.com"), false);
    assert!(restored.tick(sim.now(), Some(&obs), true).is_empty());
    assert_eq!(restored.rule_status()[0].give_ins, 0);
}

#[test]
fn restore_is_lenient_with_unknown_versions_missing_and_extra_rules() {
    let config = common::cfg(
        r#"
        schema = 1
        [[rules]]
        id = "a"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        [[rules]]
        id = "b"
        target = { kind = "site", domain = "youtube.com" }
        daily_limit_sec = 60
    "#,
    );
    let obs = Observation::new("chrome.exe", Some("x.com"), false);
    let now = now_at(12, 10, 0, 0);

    // Unknown version: fresh engine.
    let mut snapshot = Engine::new(config.clone()).snapshot();
    snapshot.version = SNAPSHOT_VERSION + 1;
    snapshot.day = Some(now.logical_day(4));
    snapshot.rules[0].usage_sec = 500;
    let mut engine = Engine::restore(config.clone(), snapshot.clone());
    assert_eq!(engine.snapshot().day, None);
    engine.tick(now, Some(&obs), true);
    assert_eq!(engine.rule_status()[0].usage_sec, 1);

    // No day: fresh engine.
    snapshot.version = SNAPSHOT_VERSION;
    snapshot.day = None;
    let mut engine = Engine::restore(config.clone(), snapshot.clone());
    engine.tick(now, Some(&obs), true);
    assert_eq!(engine.rule_status()[0].usage_sec, 1);

    // Unknown rules are ignored; missing rules start fresh; duplicates keep
    // the first entry; oversized global counters clamp to the cap.
    let saved = |id: &str, usage: u32| RuleSnapshot {
        rule_id: id.to_string(),
        usage_sec: usage,
        warned_80: false,
        warned_80_at: None,
        five_min_resolved: false,
        limit_hit: false,
        effects_emitted: 0,
        snooze_count: 0,
        snooze_until: None,
        cooldown_until: None,
        backoff_streak: 0,
        last_emitted_level: None,
        open_times: Vec::new(),
        give_ins: 0,
        restart_pending: false,
        pending_reopen: false,
        pending_third_open: false,
        was_matching: false,
    };
    let snapshot = EngineSnapshot {
        version: SNAPSHOT_VERSION,
        day: Some(now.logical_day(4)),
        quiet_at_last_tick: false,
        effects_today: 99,
        stop_for_today: false,
        rules: vec![saved("ghost", 777), saved("a", 30), saved("a", 50)],
    };
    let mut engine = Engine::restore(config.clone(), snapshot);
    let restored = engine.snapshot();
    assert_eq!(restored.effects_today, GLOBAL_DAILY_CAP);
    assert_eq!(restored.rules.len(), 2);
    assert_eq!(restored.rules[0].usage_sec, 30, "first duplicate wins");
    assert_eq!(restored.rules[1].usage_sec, 0, "missing rule starts fresh");
    // The global cap was already reached, so nothing can fire today.
    let mut sim = Sim::from_config(config.clone(), now);
    sim.engine = engine;
    sim.obs = Some(obs.clone());
    assert!(sim.run(200).is_empty());
    engine = sim.engine;
    assert_eq!(engine.rule_status()[0].usage_sec, 230);

    // Restoring garbage values never panics.
    let garbage = EngineSnapshot {
        version: SNAPSHOT_VERSION,
        day: Some(i64::MAX),
        quiet_at_last_tick: true,
        effects_today: u16::MAX,
        stop_for_today: true,
        rules: vec![RuleSnapshot {
            rule_id: "a".to_string(),
            usage_sec: u32::MAX,
            warned_80: false,
            warned_80_at: Some(i64::MIN),
            five_min_resolved: false,
            limit_hit: false,
            effects_emitted: u16::MAX,
            snooze_count: u8::MAX,
            snooze_until: Some(i64::MAX),
            cooldown_until: Some(i64::MAX),
            backoff_streak: u8::MAX,
            last_emitted_level: Some(255),
            open_times: vec![i64::MIN, i64::MAX, 0],
            give_ins: u32::MAX,
            restart_pending: true,
            pending_reopen: true,
            pending_third_open: true,
            was_matching: true,
        }],
    };
    let mut engine = Engine::restore(config, garbage);
    let future = now_at(19, 10, 0, 0);
    let _ = engine.tick(future, Some(&obs), true);
    let _ = engine.record_dismiss("a", 10, future);
    let _ = engine.snapshot();
}

// ---------------------------------------------------------------------------
// Tick contract edge cases
// ---------------------------------------------------------------------------

#[test]
fn effects_are_never_emitted_more_than_once_per_tick() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "a"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        [[rules]]
        id = "b"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        [[rules]]
        id = "c"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    for _ in 0..100 {
        assert!(sim.tick().len() <= 1);
    }
    assert_eq!(sim.log.len(), 3);
}

#[test]
fn boundary_pending_after_tie_fires_on_next_matching_tick() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "a"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        [[rules]]
        id = "b"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    // Tick 60: a fires, b stays pending. Tick 61: b fires.
    let effects = sim.run_timed(61);
    assert_eq!(
        timed_summary(&effects),
        [
            exp_t("a", Trigger::LimitReached, 1, now_at(12, 10, 0, 59)),
            exp_t("b", Trigger::LimitReached, 1, now_at(12, 10, 1, 0)),
        ]
    );
}

#[test]
fn clock_rollback_does_not_reset_the_logical_day() {
    let mut sim = Sim::new(X_60);
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(60); // LimitReached, logical Monday
    let before = sim.status("r");
    assert_eq!(before.usage_sec, 60);
    // Clock jumps back before the limit; the engine keeps counting forward in
    // the already-started day and does not replay the boundary.
    sim.set(12, 9, 0, 0);
    assert!(sim.tick().is_empty());
    let after = sim.status("r");
    assert_eq!(after.usage_sec, 61);
    assert_eq!(after.effects_today, 1);
    assert!(after.over_limit);
}

#[test]
fn effects_carry_the_rule_id_trigger_and_level() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "social_30"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        level = 2
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    let effects = sim.run(60);
    assert_eq!(effects.len(), 1);
    assert_eq!(
        effects[0],
        sot_core::Effect {
            rule_id: "social_30".to_string(),
            trigger: Trigger::LimitReached,
            level: 2,
        }
    );
}

#[test]
fn config_accessor_and_status_list_order() {
    let mut sim = Sim::new(
        r#"
        schema = 1
        [[rules]]
        id = "z_last"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        [[rules]]
        id = "a_first"
        target = { kind = "app", exe = "chrome.exe" }
        daily_limit_sec = 120
    "#,
    );
    sim.watch("chrome.exe", Some("x.com"));
    sim.run(20);
    let statuses = sim.engine.rule_status();
    assert_eq!(statuses.len(), 2);
    assert_eq!(statuses[0].rule_id, "z_last");
    assert_eq!(statuses[1].rule_id, "a_first");
    assert_eq!((statuses[0].usage_sec, statuses[0].remaining_sec), (20, 40));
    assert_eq!(
        (statuses[1].usage_sec, statuses[1].remaining_sec),
        (20, 100)
    );
    assert_eq!(sim.engine.config().rules.len(), 2);
    assert_eq!(
        sim.engine.rule_status_for("a_first").unwrap().limit_sec,
        120
    );
}
