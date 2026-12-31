//! Deterministic 1 Hz rule engine. The semantics are documented on [`Engine`].

use crate::config::{Config, Rule};
use crate::observation::Observation;
use crate::snapshot::{EngineSnapshot, RuleSnapshot, SNAPSHOT_VERSION};
use crate::time::{DayKey, Now, weekday_of_day};

/// Maximum effects emitted for one rule in one logical day (alpha policy).
///
/// Applies to every level and includes boundary events.
pub const RULE_DAILY_CAP: u16 = 3;
/// Maximum effects emitted across all rules in one logical day (alpha policy).
pub const GLOBAL_DAILY_CAP: u16 = 6;
/// Maximum snoozes per rule per logical day.
pub const MAX_SNOOZES_PER_DAY: u8 = 2;
/// Longest snooze accepted, in minutes. Larger values are clamped to this.
pub const MAX_SNOOZE_MINUTES: u32 = 5;
/// Dismissals faster than this (milliseconds) count as reflex dismissals and
/// double the rule's cooldown.
pub const FAST_DISMISS_MS: u32 = 400;
/// Ceiling for a cooldown after fast-dismissal backoff, in seconds (2 hours).
pub const MAX_COOLDOWN_SEC: i64 = 7200;
/// `FiveMinLeft` is skipped when `Warning80` fired less than this many seconds
/// earlier (15 minutes).
pub const FIVE_MIN_SUPPRESS_WINDOW_SEC: i64 = 900;
/// Rolling window for the "third open in 10 minutes" check-in, in seconds.
pub const OPEN_WINDOW_SEC: i64 = 600;
/// Number of opens within [`OPEN_WINDOW_SEC`] that triggers `ThirdOpenIn10Min`.
pub const OPENS_FOR_CHECKIN: usize = 3;

/// Minimum daily limit for which `Warning80` can fire (20 minutes).
const WARNING_MIN_LIMIT_SEC: u32 = 20 * 60;
/// Remaining time at which `FiveMinLeft` comes due, in seconds.
const FIVE_MIN_LEFT_SEC: u32 = 5 * 60;

/// Trigger priority order, highest first. Ties between rules go to the rule
/// listed first in the configuration.
const PRIORITY_ORDER: [Trigger; 6] = [
    Trigger::LimitReached,
    Trigger::ReopenAfterLimit,
    Trigger::ThirdOpenIn10Min,
    Trigger::NextDayRestart,
    Trigger::FiveMinLeft,
    Trigger::Warning80,
];

/// A reason the engine wants to show a nudge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trigger {
    /// Usage reached 80 % of a daily limit of at least 20 minutes.
    Warning80,
    /// Five minutes remain on the daily limit.
    FiveMinLeft,
    /// Usage reached the daily limit for the first time today.
    LimitReached,
    /// The target was opened for the third time within ten minutes.
    ThirdOpenIn10Min,
    /// The target was opened again after its limit had been reached today.
    ReopenAfterLimit,
    /// First use on a day whose previous logical day was over the limit.
    NextDayRestart,
}

impl Trigger {
    /// Boundary triggers mark a one-shot usage crossing: `Warning80`,
    /// `FiveMinLeft` and `LimitReached`.
    ///
    /// Boundary triggers are exempt from the per-rule cooldown (both as a gate
    /// and as a cooldown they would start), but they still count toward the
    /// daily caps.
    pub fn is_boundary(self) -> bool {
        matches!(
            self,
            Trigger::Warning80 | Trigger::FiveMinLeft | Trigger::LimitReached
        )
    }
}

/// One nudge produced by a tick.
///
/// `level` is always in 1..=4: level 0 (Quiet) candidates never emit effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect {
    /// Rule that produced the effect.
    pub rule_id: String,
    /// Why the nudge is shown.
    pub trigger: Trigger,
    /// Tone level after escalation, per-trigger caps and quiet-hours clamp.
    pub level: u8,
}

/// User response to a shown nudge, recorded through [`Engine::record_action`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    /// "Back to it": resets the rule's fast-dismissal backoff.
    BackToIt,
    /// "Done for today": resets backoff and stops all nudges until the next
    /// logical day.
    DoneForToday,
    /// "5 more minutes" was chosen: resets backoff. Call [`Engine::snooze`] to
    /// actually start the snooze window.
    Snoozed,
}

/// Snapshot of one rule for UI and tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleStatus {
    /// Rule id.
    pub rule_id: String,
    /// Whether the rule is enabled in the configuration.
    pub enabled: bool,
    /// Current tone level: the rule's base level clamped to 0..=4 and, if the
    /// last tick fell inside configured quiet hours, to
    /// `quiet_hours.max_level`. 0 means Quiet. Before the first tick quiet
    /// hours are not applied.
    pub level: u8,
    /// Seconds counted toward today's budget.
    pub usage_sec: u32,
    /// Daily limit in seconds.
    pub limit_sec: u32,
    /// Seconds left before the limit; zero once the limit is reached.
    pub remaining_sec: u32,
    /// True once `usage_sec >= limit_sec`.
    pub over_limit: bool,
    /// Effects emitted for this rule today (0..=[`RULE_DAILY_CAP`]).
    pub effects_today: u16,
    /// Snoozes used today (0..=[`MAX_SNOOZES_PER_DAY`]).
    pub snoozes_used: u8,
    /// Unix time at which the active snooze expires, if any.
    pub snooze_until: Option<i64>,
    /// Times the target was opened again after its limit was reached today.
    pub give_ins: u32,
    /// True while a next-day restart nudge is waiting for its first match.
    pub next_day_restart_pending: bool,
}

#[derive(Debug, Clone)]
struct RuleState {
    usage_sec: u32,
    warned_80: bool,
    warned_80_at: Option<i64>,
    five_min_resolved: bool,
    limit_hit: bool,
    effects_emitted: u16,
    snooze_count: u8,
    snooze_until: Option<i64>,
    cooldown_until: Option<i64>,
    backoff_streak: u8,
    last_emitted_level: Option<u8>,
    open_times: Vec<i64>,
    give_ins: u32,
    restart_pending: bool,
    pending_reopen: bool,
    pending_third_open: bool,
    was_matching: bool,
}

impl RuleState {
    fn fresh(restart_pending: bool) -> Self {
        Self {
            usage_sec: 0,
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
            restart_pending,
            pending_reopen: false,
            pending_third_open: false,
            was_matching: false,
        }
    }

    fn to_snapshot(&self, rule_id: &str) -> RuleSnapshot {
        RuleSnapshot {
            rule_id: rule_id.to_string(),
            usage_sec: self.usage_sec,
            warned_80: self.warned_80,
            warned_80_at: self.warned_80_at,
            five_min_resolved: self.five_min_resolved,
            limit_hit: self.limit_hit,
            effects_emitted: self.effects_emitted,
            snooze_count: self.snooze_count,
            snooze_until: self.snooze_until,
            cooldown_until: self.cooldown_until,
            backoff_streak: self.backoff_streak,
            last_emitted_level: self.last_emitted_level,
            open_times: self.open_times.clone(),
            give_ins: self.give_ins,
            restart_pending: self.restart_pending,
            pending_reopen: self.pending_reopen,
            pending_third_open: self.pending_third_open,
            was_matching: self.was_matching,
        }
    }

    fn from_snapshot(snapshot: RuleSnapshot) -> Self {
        Self {
            usage_sec: snapshot.usage_sec,
            warned_80: snapshot.warned_80,
            warned_80_at: snapshot.warned_80_at,
            five_min_resolved: snapshot.five_min_resolved,
            limit_hit: snapshot.limit_hit,
            effects_emitted: snapshot.effects_emitted.min(RULE_DAILY_CAP),
            snooze_count: snapshot.snooze_count.min(MAX_SNOOZES_PER_DAY),
            snooze_until: snapshot.snooze_until,
            cooldown_until: snapshot.cooldown_until,
            backoff_streak: snapshot.backoff_streak,
            last_emitted_level: snapshot.last_emitted_level,
            open_times: snapshot.open_times,
            give_ins: snapshot.give_ins,
            restart_pending: snapshot.restart_pending,
            pending_reopen: snapshot.pending_reopen,
            pending_third_open: snapshot.pending_third_open,
            was_matching: snapshot.was_matching,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct GlobalState {
    effects_today: u16,
    stop_for_today: bool,
}

/// Pure rule engine.
///
/// # Semantics
///
/// * **Counting.** Each [`Engine::tick`] accounts exactly one second for every
///   enabled rule whose target matches the observation and whose weekday set
///   contains the weekday of the current logical day, and only when `active`
///   is true and an observation is present. Gaps between ticks are not
///   replayed. A site observation counts toward matching site/group rules and
///   toward matching app rules through `app_exe`.
/// * **Ticks are 1 Hz.** The caller ticks once per second; the engine derives
///   nothing from differences between `Now` values except cooldown, snooze and
///   recency comparisons.
/// * **Logical days.** Days roll over at `app.reset_hour` local time.
///   Weekday schedules, usage, caps and cooldowns follow the logical day.
/// * **Opens.** A rule *opens* on a tick where it matches after a tick where it
///   did not match. Idle ticks (`active == false`) close every open.
/// * **Triggers.** All triggers are evaluated on ticks where the rule matches.
///   * `Warning80` comes due on the first matching tick where a daily limit of
///     at least 20 minutes is at least 80 % used.
///   * `FiveMinLeft` comes due on the first matching tick where a limit longer
///     than 5 minutes has at most 5 minutes left. It is skipped for the day if
///     `Warning80` was emitted less than 15 minutes earlier. For a 20-25
///     minute limit the 5-minute mark comes first, and once `FiveMinLeft`
///     fires (or is otherwise resolved) the 80 % warning is skipped so the
///     user does not get two warnings a minute apart; for limits of 30-99
///     minutes the 80 % warning is recent enough to skip the 5-minute nudge.
///   * `LimitReached` comes due on the first matching tick where usage is at
///     least the limit.
///   * `ThirdOpenIn10Min` comes due when a new open is the third open within
///     the rolling ten-minute window. A fourth open in the same window does
///     not schedule another check-in.
///   * `ReopenAfterLimit` comes due when a new open happens after the day's
///     limit was already reached; every such open also increments the rule's
///     give-in counter.
///   * `NextDayRestart` comes due on the first matching tick of a day when the
///     immediately preceding logical day ended at or over its limit. A session
///     that continues across `reset_hour` counts as matching that tick.
/// * **Boundaries** (`Warning80`, `FiveMinLeft`, `LimitReached`) are one-shot
///   per rule and logical day. They ignore the per-rule cooldown and do not
///   start one. If a due trigger cannot be delivered in its tick (another
///   effect won the tick, an active snooze, stop for today or a cap), it stays
///   pending on later matching ticks; reopen and third-open events are dropped
///   as soon as the rule stops matching. Any due trigger whose computed level
///   is 0 (Quiet base level or quiet-hours clamp 0) is consumed silently: the
///   event is dropped and a boundary is marked resolved for the day, so neither
///   fires later when the level rises again.
/// * **At most one effect per tick.** Due candidates are considered in
///   priority order (`LimitReached` > `ReopenAfterLimit` > `ThirdOpenIn10Min` >
///   `NextDayRestart` > `FiveMinLeft` > `Warning80`), then in rule order.
/// * **Caps.** Every emitted effect counts toward both the per-rule daily cap
///   ([`RULE_DAILY_CAP`], 3) and the global daily cap ([`GLOBAL_DAILY_CAP`], 6),
///   boundary effects included. Caps reset at the logical day rollover.
/// * **Levels.** The base level is the rule's `level`. `ReopenAfterLimit`
///   escalates to `min(level + 1, ceiling)` when `escalate_on_reopen` is set;
///   `ThirdOpenIn10Min` is capped at 2; `NextDayRestart` is capped at 1 (a base
///   level of 0 stays 0); quiet hours clamp every level to `max_level`. A
///   level of 0 (Quiet) never produces an effect.
/// * **Cooldown.** Non-boundary effects require the rule's cooldown to have
///   elapsed and set a new cooldown based on the emitted level: 20 min (L1),
///   30 min (L2), 45 min (L3), 90 min (L4). Each consecutive fast dismissal
///   (< 400 ms) doubles the rule's cooldown, capped at two hours. A recorded
///   action resets the backoff streak.
/// * **Snooze.** Up to two snoozes per rule per day, each clamped to five
///   minutes. While a snooze is active no effect is emitted for that rule;
///   counting continues. Starting a snooze clears the rule's cooldown. When a
///   snooze ends while the rule is still matching and usage has reached the
///   limit, `ReopenAfterLimit` is armed even without a leave/re-enter, so
///   "5 more minutes" is followed by another nudge when it expires.
/// * **Stop for today.** Silences every effect until the next logical day;
///   counting and limit tracking continue, so an over-limit day still arms
///   `NextDayRestart`.
#[derive(Debug, Clone)]
pub struct Engine {
    config: Config,
    day: Option<DayKey>,
    global: GlobalState,
    rules: Vec<RuleState>,
    /// Whether the most recent tick fell inside configured quiet hours.
    last_quiet: bool,
}

impl Engine {
    /// Creates a fresh engine with no counted usage.
    pub fn new(config: Config) -> Self {
        let rules = config
            .rules
            .iter()
            .map(|_| RuleState::fresh(false))
            .collect();
        Self {
            config,
            day: None,
            global: GlobalState::default(),
            rules,
            last_quiet: false,
        }
    }

    /// Restores an engine from a [`EngineSnapshot`].
    ///
    /// Restoring is total and lenient: a snapshot with an unknown version
    /// yields a fresh engine; a snapshot without a day restores only a pre-tick
    /// "stop for today" flag; entries for unknown rule ids and duplicate
    /// entries are ignored; rules missing from the snapshot start fresh.
    /// Oversized counters are clamped to their caps, and a valid snapshot
    /// continues exactly as the original engine would have.
    pub fn restore(config: Config, snapshot: EngineSnapshot) -> Self {
        let mut engine = Self::new(config);
        if snapshot.version != SNAPSHOT_VERSION {
            return engine;
        }
        let Some(day) = snapshot.day else {
            // No tick has run yet; only a pre-tick "stop for today" can exist.
            engine.global.stop_for_today = snapshot.stop_for_today;
            return engine;
        };
        engine.day = Some(day);
        engine.last_quiet = snapshot.quiet_at_last_tick;
        engine.global = GlobalState {
            effects_today: snapshot.effects_today.min(GLOBAL_DAILY_CAP),
            stop_for_today: snapshot.stop_for_today,
        };
        let mut seen = vec![false; engine.rules.len()];
        for saved in snapshot.rules {
            let Some(index) = engine
                .config
                .rules
                .iter()
                .position(|rule| rule.id == saved.rule_id)
            else {
                continue;
            };
            if seen[index] {
                continue;
            }
            seen[index] = true;
            engine.rules[index] = RuleState::from_snapshot(saved);
        }
        engine
    }

    /// The configuration this engine runs.
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Captures the full engine state for persistence.
    pub fn snapshot(&self) -> EngineSnapshot {
        EngineSnapshot {
            version: SNAPSHOT_VERSION,
            day: self.day,
            quiet_at_last_tick: self.last_quiet,
            effects_today: self.global.effects_today,
            stop_for_today: self.global.stop_for_today,
            rules: self
                .config
                .rules
                .iter()
                .zip(&self.rules)
                .map(|(rule, state)| state.to_snapshot(&rule.id))
                .collect(),
        }
    }

    /// Advances the engine by one tick (one second of wall time).
    ///
    /// `observation` is the foreground sample for this second and `active` is
    /// true when the session is unlocked, not idle and not suspended. Returns
    /// the effect emitted by this tick, if any (never more than one).
    ///
    /// ```
    /// use sot_core::{Config, Engine, Now, Observation, Trigger};
    ///
    /// let config = Config::from_toml_str(r#"
    ///     schema = 1
    ///     [[rules]]
    ///     id = "x_5m"
    ///     target = { kind = "site", domain = "x.com" }
    ///     daily_limit_sec = 300
    /// "#).unwrap();
    /// let mut engine = Engine::new(config);
    /// let start = Now::at(2026, 1, 12, 10, 0, 0);
    /// let chrome_on_x = Observation::new("chrome.exe", Some("x.com"), false);
    /// let mut hits = Vec::new();
    /// for offset in 0..300 {
    ///     let now = Now::from_unix(start.unix() + offset, 0);
    ///     hits.extend(engine.tick(now, Some(&chrome_on_x), true));
    /// }
    /// assert_eq!(hits.len(), 1);
    /// assert_eq!(hits[0].trigger, Trigger::LimitReached);
    /// ```
    pub fn tick(
        &mut self,
        now: Now,
        observation: Option<&Observation>,
        active: bool,
    ) -> Vec<Effect> {
        let today = now.logical_day(self.config.app.reset_hour);
        self.roll_forward(today);
        let today = self.day.unwrap_or(today);
        let weekday = weekday_of_day(today);
        let in_quiet = self.in_quiet(now);
        let quiet_clamp = if in_quiet {
            self.config.app.quiet_hours.map(|quiet| quiet.max_level)
        } else {
            None
        };

        // Normalize once; the engine never trusts the caller to have done it.
        let normalized = if active {
            observation.map(|obs| Observation::new(&obs.app_exe, obs.site.as_deref(), obs.audible))
        } else {
            None
        };

        let count = self.config.rules.len();
        let mut matched = vec![false; count];
        let mut due = vec![[false; PRIORITY_ORDER.len()]; count];

        for index in 0..count {
            let rule = &self.config.rules[index];
            let state = &mut self.rules[index];

            let obs_matches = match &normalized {
                Some(obs) => {
                    rule.enabled
                        && rule.weekdays.contains(weekday)
                        && rule.target.matches(obs, &self.config.groups)
                }
                None => false,
            };
            matched[index] = obs_matches;
            let is_open = obs_matches && !state.was_matching;
            let snooze_expired = state.snooze_until.is_some_and(|until| now.unix() >= until);
            if snooze_expired {
                state.snooze_until = None;
            }
            let usage_before = state.usage_sec;
            let limit = rule.daily_limit_sec;

            let cutoff = now.unix().saturating_sub(OPEN_WINDOW_SEC);
            // A snooze that ends while the user is still on an over-limit target
            // counts as a reopen, even without a leave/re-enter in between. If the
            // limit boundary itself has not fired yet, let that fire first at this
            // tick instead of arming a reopen one second behind it.
            if snooze_expired && obs_matches && state.limit_hit && usage_before >= limit {
                state.pending_reopen = true;
            }
            if obs_matches {
                state.usage_sec = usage_before.saturating_add(1);
                if is_open {
                    state.open_times.retain(|&open| open >= cutoff);
                    state.open_times.push(now.unix());
                    if state.open_times.len() == OPENS_FOR_CHECKIN {
                        state.pending_third_open = true;
                    }
                    if usage_before >= limit {
                        state.give_ins = state.give_ins.saturating_add(1);
                        state.pending_reopen = true;
                    }
                }
            } else {
                // The episode ended: open-bound nudges no longer apply.
                state.pending_reopen = false;
                state.pending_third_open = false;
            }

            if !obs_matches {
                continue;
            }

            // 80 % warning: one-shot, only for limits of at least 20 minutes,
            // and skipped once the five-minutes-left notice has fired (for
            // 20–25 minute limits the 5-minute mark comes first and a warning
            // a minute or two later would just be noise).
            if !state.warned_80
                && !state.five_min_resolved
                && limit >= WARNING_MIN_LIMIT_SEC
                && u64::from(state.usage_sec) * 100 >= u64::from(limit) * 80
            {
                if level_for(rule, Trigger::Warning80, quiet_clamp) == 0 {
                    state.warned_80 = true;
                } else {
                    due[index][priority_slot(Trigger::Warning80)] = true;
                }
            }

            // Five minutes left: one-shot, skipped if Warning80 fired recently.
            if !state.five_min_resolved
                && limit > FIVE_MIN_LEFT_SEC
                && state.usage_sec.saturating_add(FIVE_MIN_LEFT_SEC) >= limit
            {
                let warning_recent = state
                    .warned_80_at
                    .is_some_and(|at| now.unix().saturating_sub(at) < FIVE_MIN_SUPPRESS_WINDOW_SEC);
                if warning_recent || level_for(rule, Trigger::FiveMinLeft, quiet_clamp) == 0 {
                    state.five_min_resolved = true;
                } else {
                    due[index][priority_slot(Trigger::FiveMinLeft)] = true;
                }
            }

            // Limit reached: one-shot boundary.
            if !state.limit_hit && state.usage_sec >= limit {
                if level_for(rule, Trigger::LimitReached, quiet_clamp) == 0 {
                    state.limit_hit = true;
                } else {
                    due[index][priority_slot(Trigger::LimitReached)] = true;
                }
            }

            // Pending event nudges. A level of 0 consumes them silently.
            if state.pending_third_open {
                if level_for(rule, Trigger::ThirdOpenIn10Min, quiet_clamp) == 0 {
                    state.pending_third_open = false;
                } else {
                    due[index][priority_slot(Trigger::ThirdOpenIn10Min)] = true;
                }
            }
            if state.pending_reopen {
                if level_for(rule, Trigger::ReopenAfterLimit, quiet_clamp) == 0 {
                    state.pending_reopen = false;
                } else {
                    due[index][priority_slot(Trigger::ReopenAfterLimit)] = true;
                }
            }
            if state.restart_pending {
                if level_for(rule, Trigger::NextDayRestart, quiet_clamp) == 0 {
                    state.restart_pending = false;
                } else {
                    due[index][priority_slot(Trigger::NextDayRestart)] = true;
                }
            }
        }

        let chosen = self.pick_effect(&due, &matched, now, quiet_clamp);
        let mut effects = Vec::new();
        if let Some((index, trigger, level)) = chosen {
            let state = &mut self.rules[index];
            state.effects_emitted = state.effects_emitted.saturating_add(1);
            self.global.effects_today = self.global.effects_today.saturating_add(1);
            state.last_emitted_level = Some(level);
            if !trigger.is_boundary() {
                let cooldown = effective_cooldown(level, state.backoff_streak);
                state.cooldown_until = Some(now.unix().saturating_add(cooldown));
            }
            match trigger {
                Trigger::Warning80 => {
                    state.warned_80 = true;
                    state.warned_80_at = Some(now.unix());
                }
                Trigger::FiveMinLeft => state.five_min_resolved = true,
                Trigger::LimitReached => state.limit_hit = true,
                Trigger::ThirdOpenIn10Min => state.pending_third_open = false,
                Trigger::ReopenAfterLimit => state.pending_reopen = false,
                Trigger::NextDayRestart => state.restart_pending = false,
            }
            effects.push(Effect {
                rule_id: self.config.rules[index].id.clone(),
                trigger,
                level,
            });
        }

        for (state, hit) in self.rules.iter_mut().zip(matched) {
            state.was_matching = hit;
        }
        self.last_quiet = in_quiet;
        effects
    }

    /// Starts a snooze for `rule_id`, returning whether it was granted.
    ///
    /// At most [`MAX_SNOOZES_PER_DAY`] snoozes are granted per rule per logical
    /// day, and each snooze lasts `minutes` clamped to [`MAX_SNOOZE_MINUTES`]
    /// (5). Returns false for an unknown rule, zero minutes, or once the daily
    /// allowance is used up. Snoozing suppresses every non-Quiet effect for
    /// the rule while counting continues; the snooze ends when `now.unix()`
    /// reaches its end time.
    pub fn snooze(&mut self, rule_id: &str, minutes: u32, now: Now) -> bool {
        if minutes == 0 {
            return false;
        }
        let Some(index) = self.rule_index(rule_id) else {
            return false;
        };
        let state = &mut self.rules[index];
        if state.snooze_count >= MAX_SNOOZES_PER_DAY {
            return false;
        }
        let minutes = minutes.min(MAX_SNOOZE_MINUTES);
        state.snooze_count += 1;
        // The post-snooze re-check must be able to fire when the snooze ends,
        // so the previous effect's cooldown does not carry across the pause.
        state.cooldown_until = None;
        state.snooze_until = Some(
            now.unix()
                .saturating_add(i64::from(minutes).saturating_mul(60)),
        );
        true
    }

    /// Silences every nudge until the next logical day.
    ///
    /// Usage keeps counting and limits keep being tracked, so an over-limit
    /// day still arms `NextDayRestart`. The flag clears when the tick's
    /// logical day advances past the current one.
    pub fn stop_for_today(&mut self) {
        self.global.stop_for_today = true;
    }

    /// Records how quickly the user dismissed the last nudge for `rule_id`.
    ///
    /// A dismissal faster than [`FAST_DISMISS_MS`] (400 ms) counts as a reflex
    /// dismissal: the rule's backoff streak grows by one and its cooldown is
    /// extended (from `now`) to the doubled duration, capped at
    /// [`MAX_COOLDOWN_SEC`]. Slower dismissals, unknown rules and rules that
    /// have not emitted an effect today return false and change nothing.
    pub fn record_dismiss(&mut self, rule_id: &str, latency_ms: u32, now: Now) -> bool {
        if latency_ms >= FAST_DISMISS_MS {
            return false;
        }
        let Some(index) = self.rule_index(rule_id) else {
            return false;
        };
        let state = &mut self.rules[index];
        let Some(level) = state.last_emitted_level else {
            return false;
        };
        state.backoff_streak = state.backoff_streak.saturating_add(1);
        let cooldown = now
            .unix()
            .saturating_add(effective_cooldown(level, state.backoff_streak));
        state.cooldown_until = Some(match state.cooldown_until {
            Some(existing) => existing.max(cooldown),
            None => cooldown,
        });
        true
    }

    /// Records a user action on the last nudge for `rule_id`.
    ///
    /// Any action resets the rule's fast-dismissal backoff streak.
    /// [`Action::DoneForToday`] additionally behaves like
    /// [`Engine::stop_for_today`]. Returns false for an unknown rule.
    pub fn record_action(&mut self, rule_id: &str, action: Action) -> bool {
        let Some(index) = self.rule_index(rule_id) else {
            return false;
        };
        self.rules[index].backoff_streak = 0;
        if action == Action::DoneForToday {
            self.global.stop_for_today = true;
        }
        true
    }

    /// Status of every rule, in configuration order.
    ///
    /// `level` reflects quiet hours as of the last tick (before the first tick
    /// quiet hours are not applied).
    pub fn rule_status(&self) -> Vec<RuleStatus> {
        let quiet_clamp = self.current_quiet_clamp();
        (0..self.config.rules.len())
            .map(|index| self.status_at(index, quiet_clamp))
            .collect()
    }

    /// Status of a single rule, or `None` when the id is unknown.
    pub fn rule_status_for(&self, rule_id: &str) -> Option<RuleStatus> {
        let index = self.rule_index(rule_id)?;
        let quiet_clamp = self.current_quiet_clamp();
        Some(self.status_at(index, quiet_clamp))
    }

    fn rule_index(&self, rule_id: &str) -> Option<usize> {
        self.config.rules.iter().position(|rule| rule.id == rule_id)
    }

    fn current_quiet_clamp(&self) -> Option<u8> {
        if self.last_quiet {
            self.config.app.quiet_hours.map(|quiet| quiet.max_level)
        } else {
            None
        }
    }

    fn in_quiet(&self, now: Now) -> bool {
        self.config
            .app
            .quiet_hours
            .is_some_and(|quiet| quiet.contains(now.minute_of_day()))
    }

    fn status_at(&self, index: usize, quiet_clamp: Option<u8>) -> RuleStatus {
        let rule = &self.config.rules[index];
        let state = &self.rules[index];
        let mut level = base_level(rule);
        if let Some(cap) = quiet_clamp {
            level = level.min(cap);
        }
        RuleStatus {
            rule_id: rule.id.clone(),
            enabled: rule.enabled,
            level,
            usage_sec: state.usage_sec,
            limit_sec: rule.daily_limit_sec,
            remaining_sec: rule.daily_limit_sec.saturating_sub(state.usage_sec),
            over_limit: state.usage_sec >= rule.daily_limit_sec,
            effects_today: state.effects_emitted,
            snoozes_used: state.snooze_count,
            snooze_until: state.snooze_until,
            give_ins: state.give_ins,
            next_day_restart_pending: state.restart_pending,
        }
    }

    /// Chooses at most one due and eligible effect.
    fn pick_effect(
        &self,
        due: &[[bool; PRIORITY_ORDER.len()]],
        matched: &[bool],
        now: Now,
        quiet_clamp: Option<u8>,
    ) -> Option<(usize, Trigger, u8)> {
        if self.global.stop_for_today || self.global.effects_today >= GLOBAL_DAILY_CAP {
            return None;
        }
        for (slot, &trigger) in PRIORITY_ORDER.iter().enumerate() {
            for index in 0..self.config.rules.len() {
                if !matched[index] || !due[index][slot] {
                    continue;
                }
                let rule = &self.config.rules[index];
                let state = &self.rules[index];
                if state.effects_emitted >= RULE_DAILY_CAP {
                    continue;
                }
                if state.snooze_until.is_some_and(|until| now.unix() < until) {
                    continue;
                }
                if !trigger.is_boundary()
                    && state.cooldown_until.is_some_and(|until| now.unix() < until)
                {
                    continue;
                }
                let level = level_for(rule, trigger, quiet_clamp);
                if level == 0 {
                    continue;
                }
                return Some((index, trigger, level));
            }
        }
        None
    }

    /// Rolls the day forward when `new_day` is later than the stored day.
    ///
    /// Only a contiguous next day can arm `NextDayRestart`; skipping one or
    /// more whole days means the previous day was not tracked. Backward jumps
    /// are ignored so a clock rollback cannot reopen a finalized day.
    fn roll_forward(&mut self, new_day: DayKey) {
        let Some(old_day) = self.day else {
            self.day = Some(new_day);
            return;
        };
        if new_day <= old_day {
            return;
        }
        let contiguous = old_day.checked_add(1) == Some(new_day);
        for (rule, state) in self.config.rules.iter().zip(self.rules.iter_mut()) {
            let restart_pending = contiguous && state.usage_sec >= rule.daily_limit_sec;
            let was_matching = state.was_matching;
            let mut fresh = RuleState::fresh(restart_pending);
            fresh.was_matching = was_matching;
            *state = fresh;
        }
        self.global = GlobalState::default();
        self.day = Some(new_day);
    }
}

/// Slot of a trigger in priority iteration order.
fn priority_slot(trigger: Trigger) -> usize {
    match trigger {
        Trigger::LimitReached => 0,
        Trigger::ReopenAfterLimit => 1,
        Trigger::ThirdOpenIn10Min => 2,
        Trigger::NextDayRestart => 3,
        Trigger::FiveMinLeft => 4,
        Trigger::Warning80 => 5,
    }
}

/// Base tone of a rule clamped to the supported 0..=4 range.
fn base_level(rule: &Rule) -> u8 {
    rule.level.min(4)
}

/// Computes the level of `trigger` for `rule`.
///
/// A base level of 0 (Quiet) always stays 0, and so does a quiet-hours clamp
/// of 0. Escalation only applies to `ReopenAfterLimit` when the rule opted in.
fn level_for(rule: &Rule, trigger: Trigger, quiet_clamp: Option<u8>) -> u8 {
    let base = base_level(rule);
    if base == 0 {
        return 0;
    }
    let mut level = base;
    match trigger {
        Trigger::ReopenAfterLimit if rule.escalate_on_reopen => {
            level = base
                .saturating_add(1)
                .min(rule.ceiling)
                .min(4)
                .max(base.min(4));
        }
        Trigger::ThirdOpenIn10Min => level = base.min(2),
        Trigger::NextDayRestart => level = base.min(1),
        _ => {}
    }
    if let Some(cap) = quiet_clamp {
        level = level.min(cap);
    }
    level
}

/// Base cooldown for a level: L1 20 min, L2 30 min, L3 45 min, L4 90 min.
fn base_cooldown(level: u8) -> i64 {
    match level {
        1 => 20 * 60,
        2 => 30 * 60,
        3 => 45 * 60,
        4 => 90 * 60,
        _ => 0,
    }
}

/// Cooldown after `backoff_streak` consecutive fast dismissals.
///
/// The base cooldown doubles per streak and is capped at [`MAX_COOLDOWN_SEC`].
fn effective_cooldown(level: u8, backoff_streak: u8) -> i64 {
    let mut cooldown = base_cooldown(level);
    for _ in 0..backoff_streak {
        cooldown = cooldown.saturating_mul(2).min(MAX_COOLDOWN_SEC);
    }
    cooldown.min(MAX_COOLDOWN_SEC)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::target::Target;

    #[test]
    fn cooldown_by_level() {
        assert_eq!(base_cooldown(0), 0);
        assert_eq!(base_cooldown(1), 1200);
        assert_eq!(base_cooldown(2), 1800);
        assert_eq!(base_cooldown(3), 2700);
        assert_eq!(base_cooldown(4), 5400);
        assert_eq!(base_cooldown(9), 0);
    }

    #[test]
    fn backoff_doubles_and_caps_at_two_hours() {
        assert_eq!(effective_cooldown(1, 0), 1200);
        assert_eq!(effective_cooldown(1, 1), 2400);
        assert_eq!(effective_cooldown(1, 2), 4800);
        assert_eq!(effective_cooldown(1, 3), 7200);
        assert_eq!(effective_cooldown(1, 4), 7200);
        assert_eq!(effective_cooldown(1, 255), 7200);
        assert_eq!(effective_cooldown(2, 1), 3600);
        assert_eq!(effective_cooldown(2, 2), 7200);
        assert_eq!(effective_cooldown(3, 1), 5400);
        assert_eq!(effective_cooldown(3, 2), 7200);
        assert_eq!(effective_cooldown(4, 1), 7200);
        assert_eq!(effective_cooldown(0, 3), 0);
    }

    #[test]
    fn priority_order_matches_documentation() {
        assert_eq!(
            PRIORITY_ORDER,
            [
                Trigger::LimitReached,
                Trigger::ReopenAfterLimit,
                Trigger::ThirdOpenIn10Min,
                Trigger::NextDayRestart,
                Trigger::FiveMinLeft,
                Trigger::Warning80,
            ]
        );
        for (slot, trigger) in PRIORITY_ORDER.iter().enumerate() {
            assert_eq!(priority_slot(*trigger), slot);
        }
        assert!(Trigger::Warning80.is_boundary());
        assert!(Trigger::FiveMinLeft.is_boundary());
        assert!(Trigger::LimitReached.is_boundary());
        assert!(!Trigger::ThirdOpenIn10Min.is_boundary());
        assert!(!Trigger::ReopenAfterLimit.is_boundary());
        assert!(!Trigger::NextDayRestart.is_boundary());
    }

    #[test]
    fn level_rules_for_escalation_caps_and_quiet_hours() {
        let rule = |level: u8, ceiling: u8, escalate: bool| Rule {
            id: "r".into(),
            target: Target::App {
                exe: "x.exe".into(),
            },
            daily_limit_sec: 60,
            weekdays: crate::time::Weekdays::ALL,
            level,
            ceiling,
            escalate_on_reopen: escalate,
            enabled: true,
        };
        let r = rule(1, 2, true);
        assert_eq!(level_for(&r, Trigger::Warning80, None), 1);
        assert_eq!(level_for(&r, Trigger::ReopenAfterLimit, None), 2);
        assert_eq!(level_for(&r, Trigger::ReopenAfterLimit, Some(1)), 1);
        assert_eq!(level_for(&r, Trigger::ReopenAfterLimit, Some(0)), 0);
        assert_eq!(
            level_for(&rule(1, 1, true), Trigger::ReopenAfterLimit, None),
            1
        );
        assert_eq!(
            level_for(&rule(1, 2, false), Trigger::ReopenAfterLimit, None),
            1
        );
        assert_eq!(
            level_for(&rule(3, 4, true), Trigger::ReopenAfterLimit, None),
            4
        );
        assert_eq!(
            level_for(&rule(3, 4, true), Trigger::ThirdOpenIn10Min, None),
            2
        );
        assert_eq!(
            level_for(&rule(3, 4, true), Trigger::NextDayRestart, None),
            1
        );
        assert_eq!(
            level_for(&rule(0, 4, true), Trigger::ReopenAfterLimit, None),
            0
        );
        assert_eq!(
            level_for(&rule(0, 4, true), Trigger::NextDayRestart, None),
            0
        );
        assert_eq!(level_for(&rule(9, 9, false), Trigger::Warning80, None), 4);
    }
}
