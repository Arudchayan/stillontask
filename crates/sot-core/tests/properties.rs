//! Property-based invariants for the engine, config parser and snapshots.

mod common;

use proptest::prelude::*;
use sot_core::{
    Action, Config, Effect, Engine, EngineSnapshot, GLOBAL_DAILY_CAP, Now, Observation,
    RULE_DAILY_CAP, RuleSnapshot, SNAPSHOT_VERSION, Trigger, normalize_domain, normalize_exe,
    weekday_of_day,
};

const PROP_CONFIG: &str = r#"
schema = 1

[app]
reset_hour = 4
level = 1

[app.quiet_hours]
start = "22:00"
end = "06:30"
max_level = 1

[groups.social]
domains = ["x.com", "reddit.com"]

[[rules]]
id = "social"
target = { kind = "group", name = "social" }
daily_limit_sec = 600
weekdays = ["mon", "tue", "wed", "thu", "fri"]

[[rules]]
id = "x_site"
target = { kind = "site", domain = "x.com" }
daily_limit_sec = 300
level = 2
ceiling = 3
escalate_on_reopen = true

[[rules]]
id = "chrome_app"
target = { kind = "app", exe = "chrome.exe" }
daily_limit_sec = 900

[[rules]]
id = "discord_app"
target = { kind = "app", exe = "discord.exe" }
daily_limit_sec = 60
level = 2
"#;

const RULE_IDS: [&str; 4] = ["social", "x_site", "chrome_app", "discord_app"];

fn prop_config() -> Config {
    Config::from_toml_str(PROP_CONFIG).expect("property config must be valid")
}

fn base_unix() -> i64 {
    common::now_at(12, 0, 0, 0).unix() // Monday 2026-01-12 00:00:00 UTC
}

/// Maps an index to a rule id; index 4 is an unknown rule.
fn rule_id(index: u8) -> &'static str {
    match index % 5 {
        0 => RULE_IDS[0],
        1 => RULE_IDS[1],
        2 => RULE_IDS[2],
        3 => RULE_IDS[3],
        _ => "ghost",
    }
}

/// Maps an index to a foreground observation (slot 0 is "nothing observed").
fn observation(index: u8) -> Option<Observation> {
    match index % 9 {
        0 => None,
        1 => Some(Observation::new("chrome.exe", Some("x.com"), false)),
        2 => Some(Observation::new("chrome.exe", Some("youtube.com"), false)),
        3 => Some(Observation::new("chrome.exe", Some("reddit.com"), false)),
        4 => Some(Observation::new("discord.exe", None, true)),
        5 => Some(Observation::new("notepad.exe", Some("x.com"), false)),
        6 => Some(Observation {
            app_exe: "CHROME.EXE".into(),
            site: Some("WWW.X.com.".into()),
            audible: false,
        }),
        7 => Some(Observation::new("chrome.exe", None, false)),
        _ => Some(Observation::new("other.exe", None, false)),
    }
}

fn trigger_slot(trigger: Trigger) -> usize {
    match trigger {
        Trigger::Warning80 => 0,
        Trigger::FiveMinLeft => 1,
        Trigger::LimitReached => 2,
        Trigger::ThirdOpenIn10Min => 3,
        Trigger::ReopenAfterLimit => 4,
        Trigger::NextDayRestart => 5,
    }
}

fn rule_index(id: &str) -> Option<usize> {
    RULE_IDS.iter().position(|candidate| *candidate == id)
}

#[derive(Debug, Clone)]
enum Op {
    Tick {
        active: bool,
        obs: u8,
        step_secs: i64,
    },
    Snooze {
        rule: u8,
        minutes: u8,
    },
    Dismiss {
        rule: u8,
        latency_ms: u16,
    },
    Action {
        rule: u8,
        action: u8,
    },
    Stop,
}

fn arb_op() -> impl Strategy<Value = Op> {
    prop_oneof![
        8 => (any::<bool>(), 0u8..9, 1i64..=180)
            .prop_map(|(active, obs, step_secs)| Op::Tick { active, obs, step_secs }),
        1 => (0u8..5, 0u8..8).prop_map(|(rule, minutes)| Op::Snooze { rule, minutes }),
        1 => (
            0u8..5,
            prop_oneof![Just(0u16), Just(100), Just(399), Just(400), Just(1000)]
        )
            .prop_map(|(rule, latency_ms)| Op::Dismiss { rule, latency_ms }),
        1 => (0u8..5, 0u8..3).prop_map(|(rule, action)| Op::Action { rule, action }),
        1 => Just(Op::Stop),
    ]
}

fn arb_ops(max_len: usize) -> impl Strategy<Value = Vec<Op>> {
    prop::collection::vec(arb_op(), 0..max_len)
}

/// Applies one operation at `now` to an engine and returns its effects plus
/// how far the clock should advance afterwards.
fn apply_op(engine: &mut Engine, op: &Op, now: Now) -> (Vec<Effect>, i64) {
    match op {
        Op::Tick {
            active,
            obs,
            step_secs,
        } => {
            let observation = observation(*obs);
            let effects = engine.tick(now, observation.as_ref(), *active);
            (effects, *step_secs)
        }
        Op::Snooze { rule, minutes } => {
            let _ = engine.snooze(rule_id(*rule), u32::from(*minutes), now);
            (Vec::new(), 0)
        }
        Op::Dismiss { rule, latency_ms } => {
            let _ = engine.record_dismiss(rule_id(*rule), u32::from(*latency_ms), now);
            (Vec::new(), 0)
        }
        Op::Action { rule, action } => {
            let action = match action % 3 {
                0 => Action::BackToIt,
                1 => Action::DoneForToday,
                _ => Action::Snoozed,
            };
            let _ = engine.record_action(rule_id(*rule), action);
            (Vec::new(), 0)
        }
        Op::Stop => {
            engine.stop_for_today();
            (Vec::new(), 0)
        }
    }
}

fn json_round_trip(snapshot: &EngineSnapshot) -> EngineSnapshot {
    let json = serde_json::to_string(snapshot).expect("snapshot must serialize");
    serde_json::from_str(&json).expect("snapshot must deserialize")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// Accounting is exact, caps hold, and every one-shot trigger fires at
    /// most once per rule and logical day.
    #[test]
    fn engine_invariants_hold_for_any_activity(
        ops in arb_ops(220),
        start_offset in 0i64..(7 * 86_400),
    ) {
        let config = prop_config();
        let reset_hour = config.app.reset_hour;
        let quiet = config.app.quiet_hours.expect("property config has quiet hours");
        let mut engine = Engine::new(config.clone());
        let mut unix = base_unix() + start_offset;

        let mut tracked_day: Option<i64> = None;
        let mut expected_usage = vec![0u32; RULE_IDS.len()];
        let mut effects_per_rule = vec![0u16; RULE_IDS.len()];
        let mut effects_total = 0u16;
        let mut once_seen = vec![[false; 6]; RULE_IDS.len()];
        let mut snoozed_grants = vec![0u8; RULE_IDS.len()];

        for op in &ops {
            match op {
                Op::Tick { active, obs, step_secs } => {
                    let now = Now::from_unix(unix, 0);
                    unix += step_secs;
                    let day = now.logical_day(reset_hour);
                    let rolled = tracked_day.is_some_and(|tracked| day > tracked);
                    if tracked_day.is_none() || rolled {
                        tracked_day = Some(day);
                        expected_usage.iter_mut().for_each(|count| *count = 0);
                        effects_per_rule.iter_mut().for_each(|count| *count = 0);
                        effects_total = 0;
                        once_seen.iter_mut().for_each(|seen| *seen = [false; 6]);
                        if rolled {
                            // Snoozes granted before the very first tick stay
                            // with the initial day; later rollovers reset them.
                            snoozed_grants.iter_mut().for_each(|count| *count = 0);
                        }
                    }
                    let weekday = weekday_of_day(tracked_day.expect("day was just set"));
                    let observation = observation(*obs);
                    let effects = engine.tick(now, observation.as_ref(), *active);
                    prop_assert!(effects.len() <= 1, "at most one effect per tick");

                    for (index, rule) in config.rules.iter().enumerate() {
                        let in_scope = rule.enabled
                            && rule.weekdays.contains(weekday)
                            && observation
                                .as_ref()
                                .is_some_and(|obs| rule.target.matches(obs, &config.groups));
                        if *active && in_scope {
                            expected_usage[index] += 1;
                        }
                    }

                    for effect in &effects {
                        let index = rule_index(&effect.rule_id).expect("effect names a configured rule");
                        prop_assert!((1..=4).contains(&effect.level), "quiet candidates never emit");
                        prop_assert!(
                            effects_per_rule[index] < RULE_DAILY_CAP,
                            "per-rule cap exceeded"
                        );
                        prop_assert!(effects_total < GLOBAL_DAILY_CAP, "global cap exceeded");
                        effects_per_rule[index] += 1;
                        effects_total += 1;

                        if quiet.contains(now.minute_of_day()) {
                            prop_assert!(
                                effect.level <= quiet.max_level,
                                "quiet hours must clamp emitted levels"
                            );
                        }
                        let slot = trigger_slot(effect.trigger);
                        match effect.trigger {
                            Trigger::Warning80
                            | Trigger::FiveMinLeft
                            | Trigger::LimitReached
                            | Trigger::NextDayRestart => {
                                prop_assert!(
                                    !once_seen[index][slot],
                                    "one-shot trigger fired twice: {:?} for {}",
                                    effect.trigger,
                                    effect.rule_id
                                );
                                once_seen[index][slot] = true;
                            }
                            Trigger::ThirdOpenIn10Min => {
                                prop_assert!(effect.level <= 2);
                            }
                            Trigger::ReopenAfterLimit => {}
                        }
                        if effect.trigger == Trigger::NextDayRestart {
                            prop_assert_eq!(effect.level, 1);
                        }
                    }

                    let statuses = engine.rule_status();
                    for (index, status) in statuses.iter().enumerate() {
                        prop_assert_eq!(status.usage_sec, expected_usage[index]);
                        prop_assert!(status.usage_sec <= expected_usage[index]);
                        prop_assert_eq!(status.effects_today, effects_per_rule[index]);
                        prop_assert!(status.effects_today <= RULE_DAILY_CAP);
                        prop_assert_eq!(
                            status.remaining_sec,
                            status.limit_sec.saturating_sub(status.usage_sec)
                        );
                        prop_assert_eq!(status.over_limit, status.usage_sec >= status.limit_sec);
                        prop_assert_eq!(status.snoozes_used, snoozed_grants[index]);
                    }
                    prop_assert!(effects_total <= GLOBAL_DAILY_CAP);
                }
                Op::Snooze { rule, minutes } => {
                    let now = Now::from_unix(unix, 0);
                    let id = rule_id(*rule);
                    let granted = engine.snooze(id, u32::from(*minutes), now);
                    let index = RULE_IDS.iter().position(|candidate| *candidate == id);
                    if index.is_none() || *minutes == 0 {
                        prop_assert!(!granted);
                    }
                    if granted {
                        let index = index.expect("granted snooze names a rule");
                        prop_assert!(*minutes <= 100);
                        snoozed_grants[index] += 1;
                        prop_assert!(snoozed_grants[index] <= 2);
                    }
                    let _ = now;
                }
                Op::Dismiss { rule, latency_ms } => {
                    let now = Now::from_unix(unix, 0);
                    let id = rule_id(*rule);
                    let accepted = engine.record_dismiss(id, u32::from(*latency_ms), now);
                    if id == "ghost" || *latency_ms >= 400 {
                        prop_assert!(!accepted);
                    }
                }
                Op::Action { rule, action } => {
                    let id = rule_id(*rule);
                    let action = match action % 3 {
                        0 => Action::BackToIt,
                        1 => Action::DoneForToday,
                        _ => Action::Snoozed,
                    };
                    let accepted = engine.record_action(id, action);
                    prop_assert_eq!(accepted, id != "ghost");
                }
                Op::Stop => {
                    engine.stop_for_today();
                }
            }
        }

        let snapshot = engine.snapshot();
        prop_assert_eq!(snapshot.effects_today, effects_total);
        let round_tripped = json_round_trip(&snapshot);
        prop_assert_eq!(&round_tripped, &snapshot);
        let mut restored = Engine::restore(config, round_tripped);
        prop_assert_eq!(restored.snapshot(), snapshot);
        prop_assert_eq!(restored.rule_status(), engine.rule_status());

        // Both engines continue identically for a few more seconds.
        let observation = observation(1);
        for _ in 0..30 {
            let now = Now::from_unix(unix, 0);
            prop_assert_eq!(
                engine.tick(now, observation.as_ref(), true),
                restored.tick(now, observation.as_ref(), true)
            );
            unix += 1;
        }
        prop_assert_eq!(restored.snapshot(), engine.snapshot());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Snapshot + restore at any point is indistinguishable from never having
    /// stopped, across ticks, actions, day rollovers and JSON round trips.
    #[test]
    fn restore_snapshot_continues_identically(
        ops in arb_ops(180),
        split_request in 0usize..=200,
        start_offset in 0i64..(7 * 86_400),
        restore_from_fresh in any::<bool>(),
    ) {
        let config = prop_config();
        let split = split_request.min(ops.len());
        let mut unix = base_unix() + start_offset;
        let mut engine_a = Engine::new(config.clone());
        let mut engine_b = if restore_from_fresh {
            let fresh = json_round_trip(&engine_a.snapshot());
            Engine::restore(config.clone(), fresh)
        } else {
            Engine::new(config.clone())
        };
        let mut synced = restore_from_fresh;

        for (index, op) in ops.iter().enumerate() {
            if index == split && !synced {
                let snapshot = json_round_trip(&engine_a.snapshot());
                engine_b = Engine::restore(config.clone(), snapshot);
                prop_assert_eq!(engine_a.snapshot(), engine_b.snapshot());
                prop_assert_eq!(engine_a.rule_status(), engine_b.rule_status());
                synced = true;
            }
            let now = Now::from_unix(unix, 0);
            let (effects_a, advance_a) = apply_op(&mut engine_a, op, now);
            let (effects_b, advance_b) = apply_op(&mut engine_b, op, now);
            unix += advance_a;
            prop_assert_eq!(advance_a, advance_b);
            prop_assert_eq!(&effects_a, &effects_b);
            prop_assert_eq!(engine_a.rule_status(), engine_b.rule_status());
            prop_assert_eq!(engine_a.snapshot(), engine_b.snapshot());
        }

        if !synced {
            let snapshot = json_round_trip(&engine_a.snapshot());
            engine_b = Engine::restore(config.clone(), snapshot);
        }
        prop_assert_eq!(engine_a.snapshot(), engine_b.snapshot());
        prop_assert_eq!(engine_a.rule_status(), engine_b.rule_status());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Arbitrary strings in observations never panic in normalization,
    /// matching or ticking, and the snapshot still round-trips.
    #[test]
    fn arbitrary_observations_and_strings_never_panic(
        exe in any::<String>(),
        site in prop::option::of(any::<String>()),
        audible in any::<bool>(),
        active in any::<bool>(),
        offset in 0i64..(7 * 86_400),
    ) {
        let config = prop_config();
        let mut engine = Engine::new(config);
        let raw = Observation { app_exe: exe, site, audible };
        let now = Now::from_unix(base_unix() + offset, 0);
        let effects = engine.tick(now, Some(&raw), active);
        prop_assert!(effects.len() <= 1);
        let normalized = Observation::new(&raw.app_exe, raw.site.as_deref(), raw.audible);
        for rule in &engine.config().rules {
            let _ = rule.target.matches(&raw, &engine.config().groups);
            let _ = rule.target.matches(&normalized, &engine.config().groups);
        }
        let _ = normalized.app_exe.len();
        let _ = normalize_exe(&raw.app_exe);
        let _ = normalize_domain(raw.site.as_deref().unwrap_or(""));
        let _ = engine.rule_status();
        prop_assert_eq!(json_round_trip(&engine.snapshot()), engine.snapshot());
    }

    /// The TOML config parser rejects or accepts arbitrary input, never panics.
    #[test]
    fn arbitrary_config_strings_never_panic(input in any::<String>()) {
        let _ = Config::from_toml_str(&input);
    }
}

fn arb_rule_snapshot() -> impl Strategy<Value = RuleSnapshot> {
    let head = (
        prop_oneof![
            Just("social".to_string()),
            Just("x_site".to_string()),
            Just("chrome_app".to_string()),
            Just("discord_app".to_string()),
            Just("ghost".to_string()),
        ],
        0u32..4000,
        any::<bool>(),
        prop::option::of(any::<i64>()),
        any::<bool>(),
        any::<bool>(),
    );
    let middle = (
        0u16..12,
        0u8..6,
        prop::option::of(any::<i64>()),
        prop::option::of(any::<i64>()),
        any::<u8>(),
        prop::option::of(any::<u8>()),
    );
    let tail = (
        prop::collection::vec(any::<i64>(), 0..6),
        0u32..10,
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
    );
    (head, middle, tail).prop_map(
        |(
            (rule_id, usage_sec, warned_80, warned_80_at, five_min_resolved, limit_hit),
            (
                effects_emitted,
                snooze_count,
                snooze_until,
                cooldown_until,
                backoff_streak,
                last_emitted_level,
            ),
            (
                open_times,
                give_ins,
                restart_pending,
                pending_reopen,
                pending_third_open,
                was_matching,
            ),
        )| RuleSnapshot {
            rule_id,
            usage_sec,
            warned_80,
            warned_80_at,
            five_min_resolved,
            limit_hit,
            effects_emitted,
            snooze_count,
            snooze_until,
            cooldown_until,
            backoff_streak,
            last_emitted_level,
            open_times,
            give_ins,
            restart_pending,
            pending_reopen,
            pending_third_open,
            was_matching,
        },
    )
}

fn arb_engine_snapshot() -> impl Strategy<Value = EngineSnapshot> {
    (
        0u32..3,
        prop::option::of(any::<i64>()),
        any::<bool>(),
        any::<u16>(),
        any::<bool>(),
        prop::collection::vec(arb_rule_snapshot(), 0..6),
    )
        .prop_map(
            |(version, day, quiet_at_last_tick, effects_today, stop_for_today, rules)| {
                EngineSnapshot {
                    version,
                    day,
                    quiet_at_last_tick,
                    effects_today,
                    stop_for_today,
                    rules,
                }
            },
        )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Restoring arbitrary snapshot values is total, keeps levels and caps
    /// sane, and the result can be snapshotted and restored again.
    #[test]
    fn arbitrary_snapshots_restore_totally(
        snapshot in arb_engine_snapshot(),
        active in any::<bool>(),
        obs_index in 0u8..9,
        offset in 0i64..(10 * 86_400),
    ) {
        let config = prop_config();
        let mut engine = Engine::restore(config.clone(), snapshot.clone());
        let restored = engine.snapshot();
        let expected_effects = if snapshot.version == SNAPSHOT_VERSION && snapshot.day.is_some() {
            snapshot.effects_today.min(GLOBAL_DAILY_CAP)
        } else {
            0
        };
        prop_assert_eq!(restored.effects_today, expected_effects);
        prop_assert!(restored.effects_today <= GLOBAL_DAILY_CAP);
        if snapshot.version != SNAPSHOT_VERSION || snapshot.day.is_none() {
            prop_assert_eq!(restored.day, None);
        }

        let base = base_unix() + offset;
        let observation = observation(obs_index);
        let mut last = Now::from_unix(base, 0);
        for step in 0..24i64 {
            last = Now::from_unix(base + step * 37, 0);
            let effects = engine.tick(last, observation.as_ref(), active);
            prop_assert!(effects.len() <= 1);
            for effect in &effects {
                prop_assert!((1..=4).contains(&effect.level));
            }
            let _ = engine.rule_status();
            let snapshot_after_tick = engine.snapshot();
            prop_assert!(snapshot_after_tick.effects_today <= GLOBAL_DAILY_CAP);
            for rule in &snapshot_after_tick.rules {
                prop_assert!(rule.effects_emitted <= RULE_DAILY_CAP);
            }
        }
        let _ = engine.snooze("x_site", 5, last);
        let _ = engine.record_action("x_site", Action::BackToIt);
        let _ = engine.record_dismiss("x_site", 10, last);
        let round = json_round_trip(&engine.snapshot());
        let again = Engine::restore(config, round.clone());
        prop_assert_eq!(again.snapshot(), round);
    }
}
