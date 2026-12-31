//! Pure attention engine for StillOnTask.
//!
//! `sot-core` is deterministic and side-effect free: it performs no OS calls,
//! no file or network I/O, reads no clock and contains no `unsafe` code. Time
//! enters only through caller-provided [`Now`] values and foreground activity
//! only through [`Observation`] values.
//!
//! The crate contains:
//!
//! * [`Config`]: the TOML rule subset (`schema = 1`), parsed and validated.
//! * [`Observation`], [`Target`], [`Group`]: normalized activity and matching.
//! * [`Engine`]: the 1 Hz accounting and nudge state machine.
//! * [`EngineSnapshot`]: serializable state for persistence.
//!
//! ```
//! use sot_core::{Config, Engine, Now, Observation, Trigger};
//!
//! let config = Config::from_toml_str(r#"
//!     schema = 1
//!     [[rules]]
//!     id = "social_30"
//!     target = { kind = "site", domain = "x.com" }
//!     daily_limit_sec = 1800
//! "#).unwrap();
//!
//! let mut engine = Engine::new(config);
//! let start = Now::at(2026, 1, 12, 10, 0, 0); // Monday 10:00 local
//! let obs = Observation::new("chrome.exe", Some("x.com"), false);
//! let mut triggers = Vec::new();
//! for sec in 0..1800 {
//!     let now = Now::from_unix(start.unix() + sec, 0);
//!     triggers.extend(engine.tick(now, Some(&obs), true).into_iter().map(|e| e.trigger));
//! }
//! assert_eq!(triggers, [Trigger::Warning80, Trigger::LimitReached]);
//! assert_eq!(engine.rule_status()[0].usage_sec, 1800);
//! ```
//!
//! # Accounting rules
//!
//! * One [`Engine::tick`] accounts exactly one second for every rule that is
//!   enabled, scheduled for the current logical day and matched by the
//!   observation, and only when the session is active and an observation is
//!   present. Gaps between ticks are never replayed.
//! * A browser observation with a `site` counts toward site and group rules
//!   for that domain *and* toward app rules for the foreground executable.
//! * At most one [`Effect`] is returned per tick, chosen by trigger priority
//!   (`LimitReached` > `ReopenAfterLimit` > `ThirdOpenIn10Min` >
//!   `NextDayRestart` > `FiveMinLeft` > `Warning80`), then rule order.
//! * Effects whose computed level is 0 (Quiet) are never emitted. Quiet hours
//!   clamp levels to `quiet_hours.max_level`; see [`Engine`] for the full
//!   state machine.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod config;
mod engine;
mod observation;
mod snapshot;
mod target;
mod time;

pub use config::{AppConfig, CONFIG_SCHEMA, Config, ConfigError, QuietHours, Rule};
pub use engine::{
    Action, Effect, Engine, FAST_DISMISS_MS, FIVE_MIN_SUPPRESS_WINDOW_SEC, GLOBAL_DAILY_CAP,
    MAX_COOLDOWN_SEC, MAX_SNOOZE_MINUTES, MAX_SNOOZES_PER_DAY, OPEN_WINDOW_SEC, OPENS_FOR_CHECKIN,
    RULE_DAILY_CAP, RuleStatus, Trigger,
};
pub use observation::{Observation, normalize_domain, normalize_exe};
pub use snapshot::{EngineSnapshot, RuleSnapshot, SNAPSHOT_VERSION};
pub use target::{Group, Groups, Target};
pub use time::{DayKey, LocalDateTime, Now, Weekday, Weekdays, day_label, weekday_of_day};
