//! Shared helpers for integration tests: a fake UTC clock and a tiny harness.
//!
//! The fixed week is 2026-01-12 (Monday) through 2026-01-19 (Monday); `day`
//! arguments are days of January 2026.

#![allow(dead_code)]

use sot_core::{Config, Effect, Engine, Now, Observation, RuleStatus, Trigger};

/// Local wall clock (UTC offset 0) on the fixed test week.
pub fn now_at(day: u8, hour: u8, minute: u8, second: u8) -> Now {
    Now::at(2026, 1, day, hour, minute, second)
}

/// Parses a test configuration, panicking with the validation error if invalid.
pub fn cfg(toml: &str) -> Config {
    Config::from_toml_str(toml).expect("test config must be valid")
}

/// Parses a test configuration and asserts it is rejected.
pub fn cfg_err(toml: &str) -> sot_core::ConfigError {
    Config::from_toml_str(toml).expect_err("test config must be rejected")
}

/// A mutable engine plus fake clock, foreground observation and effect log.
pub struct Sim {
    pub engine: Engine,
    pub unix: i64,
    pub obs: Option<Observation>,
    pub active: bool,
    /// Every effect emitted so far, with the `unix` time of its tick.
    pub log: Vec<(i64, Effect)>,
}

impl Sim {
    /// Starts Monday 2026-01-12 at 10:00:00 with no observation, active.
    pub fn new(toml: &str) -> Self {
        Self::at(toml, now_at(12, 10, 0, 0))
    }

    /// Starts at `now` with no observation, active.
    pub fn at(toml: &str, now: Now) -> Self {
        Self::from_config(cfg(toml), now)
    }

    /// Starts from an already parsed [`Config`] at `now`.
    pub fn from_config(config: Config, now: Now) -> Self {
        Self {
            engine: Engine::new(config),
            unix: now.unix(),
            obs: None,
            active: true,
            log: Vec::new(),
        }
    }

    /// The clock reading the next [`Sim::tick`] will use.
    pub fn now(&self) -> Now {
        Now::from_unix(self.unix, 0)
    }

    /// Moves the clock to the given local wall time on the test week.
    pub fn set(&mut self, day: u8, hour: u8, minute: u8, second: u8) {
        self.unix = now_at(day, hour, minute, second).unix();
    }

    /// Foreground observation for an active session.
    pub fn watch(&mut self, exe: &str, site: Option<&str>) {
        self.obs = Some(Observation::new(exe, site, false));
        self.active = true;
    }

    /// Session becomes inactive (idle, locked or suspended); observation is kept.
    pub fn idle(&mut self) {
        self.active = false;
    }

    /// No foreground observation is reported.
    pub fn no_obs(&mut self) {
        self.obs = None;
    }

    /// Ticks once at the current clock and advances the clock by one second.
    pub fn tick(&mut self) -> Vec<Effect> {
        let now = self.now();
        let effects = self.engine.tick(now, self.obs.as_ref(), self.active);
        for effect in &effects {
            self.log.push((now.unix(), effect.clone()));
        }
        self.unix += 1;
        effects
    }

    /// Ticks `seconds` times and returns the effects emitted.
    pub fn run(&mut self, seconds: u32) -> Vec<Effect> {
        let mut effects = Vec::new();
        for _ in 0..seconds {
            effects.extend(self.tick());
        }
        effects
    }

    /// Like [`Sim::run`] but each effect is paired with its tick's `unix` time.
    pub fn run_timed(&mut self, seconds: u32) -> Vec<(i64, Effect)> {
        let before = self.log.len();
        self.run(seconds);
        self.log[before..].to_vec()
    }

    /// Grants a snooze at the current clock.
    pub fn snooze(&mut self, rule_id: &str, minutes: u32) -> bool {
        self.engine.snooze(rule_id, minutes, self.now())
    }

    /// Records a dismissal at the current clock.
    pub fn dismiss(&mut self, rule_id: &str, latency_ms: u32) -> bool {
        self.engine.record_dismiss(rule_id, latency_ms, self.now())
    }

    /// Status of one rule, panicking if the id is unknown.
    pub fn status(&self, rule_id: &str) -> RuleStatus {
        self.engine
            .rule_status_for(rule_id)
            .expect("rule must exist in the test config")
    }
}

/// Extracts triggers from effects in order.
pub fn triggers(effects: &[Effect]) -> Vec<Trigger> {
    effects.iter().map(|effect| effect.trigger).collect()
}

/// Extracts `(trigger, level)` pairs from effects in order.
pub fn trigger_levels(effects: &[Effect]) -> Vec<(Trigger, u8)> {
    effects
        .iter()
        .map(|effect| (effect.trigger, effect.level))
        .collect()
}

/// Extracts `(trigger, level)` pairs from timestamped effect logs.
pub fn timed_triggers(entries: &[(i64, Effect)]) -> Vec<(Trigger, u8)> {
    entries
        .iter()
        .map(|(_, effect)| (effect.trigger, effect.level))
        .collect()
}
