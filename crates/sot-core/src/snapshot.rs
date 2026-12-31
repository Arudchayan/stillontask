//! Serializable engine state for persistence between runs.

use serde::{Deserialize, Serialize};

use crate::time::DayKey;

/// Snapshot format version. [`crate::Engine::restore`] ignores snapshots with
/// any other version and starts fresh.
pub const SNAPSHOT_VERSION: u32 = 1;

/// Complete serializable engine state for the current logical day.
///
/// Only the current logical day is retained. That is enough for next-day
/// restarts: if the engine is restored on a later day, the first tick rolls
/// the day forward using the restored usage and sets `restart_pending` from
/// it before discarding it. Earlier days are never needed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineSnapshot {
    /// Snapshot format version, currently [`SNAPSHOT_VERSION`].
    pub version: u32,
    /// Logical day the state belongs to; `None` before the first tick.
    pub day: Option<DayKey>,
    /// Whether the last tick fell inside configured quiet hours. Preserved so
    /// `rule_status()` reports the same clamped level right after a restore.
    pub quiet_at_last_tick: bool,
    /// Effects emitted across all rules on [`Self::day`].
    pub effects_today: u16,
    /// True when the user stopped nudges for [`Self::day`].
    pub stop_for_today: bool,
    /// Per-rule state. Rules absent from the list start fresh on restore, and
    /// entries for rules no longer in the config are ignored.
    pub rules: Vec<RuleSnapshot>,
}

/// Per-rule state for the current logical day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleSnapshot {
    /// Rule id this state belongs to.
    pub rule_id: String,
    /// Seconds counted toward the rule's daily limit on this day.
    pub usage_sec: u32,
    /// Whether the 80 % warning has been resolved (emitted or consumed at level 0).
    pub warned_80: bool,
    /// Unix time at which the 80 % warning was actually emitted, if it was.
    pub warned_80_at: Option<i64>,
    /// Whether the five-minutes-left warning has been resolved (emitted or skipped).
    pub five_min_resolved: bool,
    /// Whether the limit-reached boundary has been resolved.
    pub limit_hit: bool,
    /// Effects emitted for this rule on this day.
    pub effects_emitted: u16,
    /// Snoozes granted for this rule on this day.
    pub snooze_count: u8,
    /// Unix time at which the current snooze expires.
    pub snooze_until: Option<i64>,
    /// Unix time until which non-boundary effects for this rule are on cooldown.
    pub cooldown_until: Option<i64>,
    /// Consecutive fast dismissals since the last recorded action.
    pub backoff_streak: u8,
    /// Level of the most recent effect emitted for this rule today.
    pub last_emitted_level: Option<u8>,
    /// Unix times of recent opens (within the rolling ten-minute window).
    pub open_times: Vec<i64>,
    /// Times the target was reopened after its limit was reached today.
    pub give_ins: u32,
    /// Whether the next-day restart nudge is waiting to be delivered.
    pub restart_pending: bool,
    /// Whether a reopen-after-limit nudge is waiting for a gate to clear.
    pub pending_reopen: bool,
    /// Whether a third-open check-in is waiting for a gate to clear.
    pub pending_third_open: bool,
    /// Whether the rule matched on the previous tick (false after restore of an
    /// older format, true when the target was being used at snapshot time).
    pub was_matching: bool,
}
