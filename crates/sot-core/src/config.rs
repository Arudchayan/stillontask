//! TOML configuration (schema 1): strict deserialization plus validation.
//!
//! Raw TOML is deserialized with `deny_unknown_fields` everywhere and then
//! compiled into validated, normalized types. Unknown keys, malformed syntax
//! and type errors surface as [`ConfigError::Toml`]; semantic problems get
//! their own typed variant.

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::observation::{normalize_domain, normalize_exe};
use crate::target::{Group, Groups, Target};
use crate::time::{Weekday, Weekdays, parse_hhmm};

/// The only configuration schema this crate understands.
pub const CONFIG_SCHEMA: u32 = 1;

const DEFAULT_RESET_HOUR: u8 = 4;
const DEFAULT_IDLE_THRESHOLD_SEC: u32 = 60;
const DEFAULT_APP_LEVEL: u8 = 1;
const DEFAULT_QUIET_MAX_LEVEL: u8 = 1;
const MIN_DAILY_LIMIT_SEC: u32 = 60;
const MAX_LEVEL: u8 = 4;
const MAX_IDLE_THRESHOLD_SEC: u32 = 3600;
const MAX_NAME_LEN: usize = 64;

/// Validated, immutable configuration.
///
/// Build one with [`Config::from_toml_str`] (or `str::parse`). All targets,
/// groups and domains are already normalized; all rules reference existing
/// groups and carry resolved levels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Always [`CONFIG_SCHEMA`].
    pub schema: u32,
    /// Application-wide defaults and policies.
    pub app: AppConfig,
    /// Named domain groups, keyed by group name.
    pub groups: Groups,
    /// Rules in declaration order (the tie-break order for same-priority effects).
    pub rules: Vec<Rule>,
}

/// Application-wide settings from `[app]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    /// Local hour (0..=23) at which the logical day rolls over. Default 4.
    pub reset_hour: u8,
    /// Idle threshold in seconds for the platform layer. Default 60.
    ///
    /// The engine itself receives an already-evaluated `active` flag; this
    /// value is carried for the host that samples idle time.
    pub idle_threshold_sec: u32,
    /// Default tone level (0..=4) for rules that do not set `level`. Default 1.
    pub level: u8,
    /// Optional quiet-hours window that clamps effect levels.
    pub quiet_hours: Option<QuietHours>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            reset_hour: DEFAULT_RESET_HOUR,
            idle_threshold_sec: DEFAULT_IDLE_THRESHOLD_SEC,
            level: DEFAULT_APP_LEVEL,
            quiet_hours: None,
        }
    }
}

/// Quiet-hours window in local wall-clock minutes.
///
/// The window may cross midnight (`start_min > end_min`, for example
/// 22:30–07:00). Inside it, effect levels are clamped to [`Self::max_level`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuietHours {
    /// Window start in minutes since midnight.
    pub start_min: u16,
    /// Window end in minutes since midnight (exclusive).
    pub end_min: u16,
    /// Highest level allowed inside the window (0..=4).
    pub max_level: u8,
}

impl QuietHours {
    /// Returns true when `minute_of_day` falls inside the window.
    ///
    /// Start is inclusive and end is exclusive, so 22:30–07:00 contains
    /// 22:30 and 06:59 but not 07:00. Values at or beyond 1440 wrap.
    pub fn contains(&self, minute_of_day: u16) -> bool {
        let minute = minute_of_day % 1440;
        if self.start_min < self.end_min {
            minute >= self.start_min && minute < self.end_min
        } else {
            minute >= self.start_min || minute < self.end_min
        }
    }
}

/// One validated rule from `[[rules]]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Unique, non-empty rule identifier.
    pub id: String,
    /// Normalized target this rule watches.
    pub target: Target,
    /// Daily budget in seconds (at least 60).
    pub daily_limit_sec: u32,
    /// Logical-day weekdays on which the rule is in scope. Default: all.
    pub weekdays: Weekdays,
    /// Base tone level (0..=4); 0 means Quiet (observe only).
    pub level: u8,
    /// Maximum level escalation may reach (at least `level`, at most 4).
    pub ceiling: u8,
    /// When true, a reopen after the limit escalates one level toward `ceiling`.
    pub escalate_on_reopen: bool,
    /// Disabled rules neither count nor nudge.
    pub enabled: bool,
}

impl Config {
    /// Parses and validates a TOML configuration document.
    ///
    /// ```
    /// use sot_core::{Config, Target, Weekdays};
    ///
    /// let config = Config::from_toml_str(r#"
    ///     schema = 1
    ///     [app]
    ///     reset_hour = 4
    ///     [groups.social]
    ///     domains = ["WWW.X.com."]
    ///     [[rules]]
    ///     id = "social_30"
    ///     target = { kind = "group", name = "social" }
    ///     daily_limit_sec = 1800
    /// "#).unwrap();
    /// assert_eq!(config.rules[0].weekdays, Weekdays::ALL);
    /// assert_eq!(config.rules[0].target, Target::Group { name: "social".into() });
    /// assert_eq!(config.groups["social"].domains, ["x.com"]);
    /// ```
    pub fn from_toml_str(input: &str) -> Result<Self, ConfigError> {
        let raw: RawConfig = toml::from_str(input)?;
        Self::compile(raw)
    }

    /// Serializes this configuration as canonical schema-1 TOML.
    ///
    /// The output starts with a generated header comment, uses the same wire
    /// shapes as [`Config::from_toml_str`] (weekdays as `"mon"`..`"sun"`,
    /// inline `target` tables, `[groups.<name>]`, `[[rules]]`), contains only
    /// integers and strings (no floats), and is deterministic: equal
    /// configurations produce identical text. Parsing the result with
    /// [`Config::from_toml_str`] yields an equal `Config`.
    pub fn to_toml_string(&self) -> Result<String, ConfigError> {
        let prefix = ConfigPrefix {
            schema: self.schema,
            app: AppWire {
                reset_hour: self.app.reset_hour,
                idle_threshold_sec: self.app.idle_threshold_sec,
                level: self.app.level,
                quiet_hours: self.app.quiet_hours.map(|quiet| QuietHoursWire {
                    start: format_hhmm(quiet.start_min),
                    end: format_hhmm(quiet.end_min),
                    max_level: quiet.max_level,
                }),
            },
            groups: self
                .groups
                .iter()
                .map(|(name, group)| {
                    (
                        name.as_str(),
                        GroupWire {
                            domains: &group.domains,
                        },
                    )
                })
                .collect(),
        };
        let prefix = toml::to_string_pretty(&prefix)?;

        let mut out = String::from(CONFIG_HEADER);
        out.push_str("\n\n");
        out.push_str(prefix.trim_end());
        out.push('\n');

        // Rules are written directly so `target` stays an inline table (the
        // serde TOML writer would otherwise emit a `[rules.target]` sub-table).
        for rule in &self.rules {
            out.push_str("\n[[rules]]\n");
            out.push_str(&format!("id = {}\n", toml_string_value(&rule.id)));
            out.push_str(&format!("target = {}\n", target_inline(&rule.target)));
            out.push_str(&format!("daily_limit_sec = {}\n", rule.daily_limit_sec));
            out.push_str(&format!("weekdays = {}\n", weekdays_array(rule.weekdays)));
            out.push_str(&format!("level = {}\n", rule.level));
            out.push_str(&format!("ceiling = {}\n", rule.ceiling));
            out.push_str(&format!(
                "escalate_on_reopen = {}\n",
                rule.escalate_on_reopen
            ));
            out.push_str(&format!("enabled = {}\n", rule.enabled));
        }
        Ok(out)
    }

    fn compile(raw: RawConfig) -> Result<Self, ConfigError> {
        if raw.schema != i64::from(CONFIG_SCHEMA) {
            return Err(ConfigError::UnsupportedSchema { found: raw.schema });
        }
        let app = compile_app(raw.app)?;
        let groups = compile_groups(raw.groups)?;
        let mut rules = Vec::with_capacity(raw.rules.len());
        let mut seen_ids = BTreeSet::new();
        for raw_rule in raw.rules {
            let rule = compile_rule(raw_rule, &app, &groups)?;
            if !seen_ids.insert(rule.id.clone()) {
                return Err(ConfigError::DuplicateRuleId { id: rule.id });
            }
            rules.push(rule);
        }
        Ok(Config {
            schema: CONFIG_SCHEMA,
            app,
            groups,
            rules,
        })
    }
}

impl FromStr for Config {
    type Err = ConfigError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::from_toml_str(input)
    }
}

/// Errors produced while parsing or validating a configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// TOML syntax, type, missing-field or unknown-field error.
    #[error("invalid TOML: {0}")]
    Toml(#[from] toml::de::Error),
    /// TOML serialization error.
    #[error("could not serialize config: {0}")]
    Serialize(#[from] toml::ser::Error),
    /// `schema` was present but not [`CONFIG_SCHEMA`].
    #[error("unsupported config schema {found}; expected {CONFIG_SCHEMA}")]
    UnsupportedSchema {
        /// The value found in the document.
        found: i64,
    },
    /// `app.reset_hour` outside 0..=23.
    #[error("app.reset_hour must be in 0..=23, got {value}")]
    InvalidResetHour {
        /// The offending value.
        value: i64,
    },
    /// `app.idle_threshold_sec` outside 1..=3600.
    #[error("app.idle_threshold_sec must be in 1..=3600, got {value}")]
    InvalidIdleThreshold {
        /// The offending value.
        value: i64,
    },
    /// `app.level` outside 0..=4.
    #[error("app.level must be in 0..=4, got {value}")]
    InvalidAppLevel {
        /// The offending value.
        value: i64,
    },
    /// `app.quiet_hours.start` or `.end` is not a valid `HH:MM` time.
    #[error("app.quiet_hours.{field} must be a valid HH:MM time, got {value:?}")]
    InvalidQuietHourTime {
        /// `"start"` or `"end"`.
        field: &'static str,
        /// The offending value.
        value: String,
    },
    /// `app.quiet_hours.start` equals `app.quiet_hours.end`.
    #[error("app.quiet_hours.start and end must differ")]
    QuietHoursEmpty,
    /// `app.quiet_hours.max_level` outside 0..=4.
    #[error("app.quiet_hours.max_level must be in 0..=4, got {value}")]
    InvalidQuietMaxLevel {
        /// The offending value.
        value: i64,
    },
    /// A group name is empty, too long, or contains whitespace/control characters.
    #[error("invalid group name {name:?}")]
    InvalidGroupName {
        /// The offending name.
        name: String,
    },
    /// A group lists no domains.
    #[error("group {group:?} must list at least one domain")]
    EmptyGroup {
        /// The group name.
        group: String,
    },
    /// A domain is empty or contains characters that are never part of a bare domain.
    #[error("invalid domain {value:?}")]
    InvalidDomain {
        /// The offending value.
        value: String,
    },
    /// An executable name is empty after normalization.
    #[error("invalid executable {value:?}")]
    InvalidExe {
        /// The offending value.
        value: String,
    },
    /// A rule id is empty, too long, or contains whitespace/control characters.
    #[error("invalid rule id {value:?}")]
    InvalidRuleId {
        /// The offending id.
        value: String,
    },
    /// Two rules share the same id.
    #[error("duplicate rule id {id:?}")]
    DuplicateRuleId {
        /// The duplicated id.
        id: String,
    },
    /// `daily_limit_sec` is below 60 seconds or above `u32::MAX`.
    #[error("rule {rule_id:?}: daily_limit_sec must be at least 60, got {value}")]
    InvalidDailyLimit {
        /// The rule id.
        rule_id: String,
        /// The offending value.
        value: i64,
    },
    /// A rule's `level` is outside 0..=4.
    #[error("rule {rule_id:?}: level must be in 0..=4, got {value}")]
    InvalidRuleLevel {
        /// The rule id.
        rule_id: String,
        /// The offending value.
        value: i64,
    },
    /// A rule's `ceiling` is outside 0..=4 or below its effective `level`.
    #[error("rule {rule_id:?}: ceiling {ceiling} must be in level..=4 (level is {level})")]
    InvalidRuleCeiling {
        /// The rule id.
        rule_id: String,
        /// The effective level of the rule.
        level: i64,
        /// The offending ceiling value.
        ceiling: i64,
    },
    /// `weekdays` was given as an empty list.
    #[error("rule {rule_id:?}: weekdays must not be empty when specified")]
    EmptyWeekdays {
        /// The rule id.
        rule_id: String,
    },
    /// A rule's group target names a group that is not defined.
    #[error("rule {rule_id:?}: unknown group {group:?}")]
    UnknownGroup {
        /// The rule id.
        rule_id: String,
        /// The referenced group name.
        group: String,
    },
}

fn compile_app(raw: RawApp) -> Result<AppConfig, ConfigError> {
    if !(0..=23).contains(&raw.reset_hour) {
        return Err(ConfigError::InvalidResetHour {
            value: raw.reset_hour,
        });
    }
    if !(1..=i64::from(MAX_IDLE_THRESHOLD_SEC)).contains(&raw.idle_threshold_sec) {
        return Err(ConfigError::InvalidIdleThreshold {
            value: raw.idle_threshold_sec,
        });
    }
    if !(0..=i64::from(MAX_LEVEL)).contains(&raw.level) {
        return Err(ConfigError::InvalidAppLevel { value: raw.level });
    }
    let quiet_hours = match raw.quiet_hours {
        None => None,
        Some(raw_quiet) => {
            let start =
                parse_hhmm(&raw_quiet.start).ok_or_else(|| ConfigError::InvalidQuietHourTime {
                    field: "start",
                    value: raw_quiet.start.clone(),
                })?;
            let end =
                parse_hhmm(&raw_quiet.end).ok_or_else(|| ConfigError::InvalidQuietHourTime {
                    field: "end",
                    value: raw_quiet.end.clone(),
                })?;
            if start == end {
                return Err(ConfigError::QuietHoursEmpty);
            }
            if !(0..=i64::from(MAX_LEVEL)).contains(&raw_quiet.max_level) {
                return Err(ConfigError::InvalidQuietMaxLevel {
                    value: raw_quiet.max_level,
                });
            }
            Some(QuietHours {
                start_min: start,
                end_min: end,
                max_level: raw_quiet.max_level as u8,
            })
        }
    };
    Ok(AppConfig {
        reset_hour: raw.reset_hour as u8,
        idle_threshold_sec: raw.idle_threshold_sec as u32,
        level: raw.level as u8,
        quiet_hours,
    })
}

fn compile_groups(raw: BTreeMap<String, RawGroup>) -> Result<Groups, ConfigError> {
    let mut groups = Groups::new();
    for (name, raw_group) in raw {
        if !valid_name(&name) {
            return Err(ConfigError::InvalidGroupName { name });
        }
        if raw_group.domains.is_empty() {
            return Err(ConfigError::EmptyGroup { group: name });
        }
        let mut domains: Vec<String> = Vec::with_capacity(raw_group.domains.len());
        for raw_domain in raw_group.domains {
            let domain = normalize_domain(&raw_domain);
            if !valid_domain(&domain) {
                return Err(ConfigError::InvalidDomain { value: raw_domain });
            }
            if !domains.contains(&domain) {
                domains.push(domain);
            }
        }
        groups.insert(name, Group { domains });
    }
    Ok(groups)
}

fn compile_rule(raw: RawRule, app: &AppConfig, groups: &Groups) -> Result<Rule, ConfigError> {
    if !valid_name(&raw.id) {
        return Err(ConfigError::InvalidRuleId { value: raw.id });
    }
    let rule_id = raw.id;

    let limit = raw.daily_limit_sec;
    if !(i64::from(MIN_DAILY_LIMIT_SEC)..=i64::from(u32::MAX)).contains(&limit) {
        return Err(ConfigError::InvalidDailyLimit {
            rule_id,
            value: limit,
        });
    }

    let level = match raw.level {
        None => app.level,
        Some(value) if (0..=i64::from(MAX_LEVEL)).contains(&value) => value as u8,
        Some(value) => return Err(ConfigError::InvalidRuleLevel { rule_id, value }),
    };

    let ceiling = match raw.ceiling {
        None => level,
        Some(value) if (i64::from(level)..=i64::from(MAX_LEVEL)).contains(&value) => value as u8,
        Some(value) => {
            return Err(ConfigError::InvalidRuleCeiling {
                rule_id,
                level: i64::from(level),
                ceiling: value,
            });
        }
    };

    let weekdays = match raw.weekdays {
        None => Weekdays::ALL,
        Some(days) if days.is_empty() => return Err(ConfigError::EmptyWeekdays { rule_id }),
        Some(days) => Weekdays::from_days(&days),
    };

    let target = match raw.target {
        Target::App { exe } => {
            let normalized = normalize_exe(&exe);
            if !valid_exe(&normalized) {
                return Err(ConfigError::InvalidExe { value: exe });
            }
            Target::App { exe: normalized }
        }
        Target::Site { domain } => {
            let normalized = normalize_domain(&domain);
            if !valid_domain(&normalized) {
                return Err(ConfigError::InvalidDomain { value: domain });
            }
            Target::Site { domain: normalized }
        }
        Target::Group { name } => {
            if !groups.contains_key(&name) {
                return Err(ConfigError::UnknownGroup {
                    rule_id,
                    group: name,
                });
            }
            Target::Group { name }
        }
    };

    Ok(Rule {
        id: rule_id,
        target,
        daily_limit_sec: limit as u32,
        weekdays,
        level,
        ceiling,
        escalate_on_reopen: raw.escalate_on_reopen,
        enabled: raw.enabled,
    })
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME_LEN
        && !name.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn valid_domain(domain: &str) -> bool {
    !domain.is_empty()
        && domain.len() <= 253
        && !domain.contains("..")
        && !domain.starts_with('-')
        && !domain.ends_with('-')
        && !domain.chars().any(|c| {
            c.is_whitespace() || c.is_control() || matches!(c, '/' | '\\' | ':' | '@' | '?' | '#')
        })
}

fn valid_exe(exe: &str) -> bool {
    !exe.is_empty() && exe != ".exe" && !exe.chars().any(|c| c.is_control())
}

/// Generated header comment at the top of serialized config files.
const CONFIG_HEADER: &str = "# StillOnTask config (schema 1) — rewritten by the Settings window; hand edits are kept until the next GUI save.";

/// Formats minutes since midnight as `HH:MM`.
fn format_hhmm(minute_of_day: u16) -> String {
    let minute = minute_of_day % 1440;
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// Encodes a string as a TOML value using the TOML writer's quoting rules.
fn toml_string_value(value: &str) -> String {
    toml::Value::String(value.to_owned()).to_string()
}

/// Formats one rule target as an inline TOML table.
fn target_inline(target: &Target) -> String {
    match target {
        Target::App { exe } => format!("{{ kind = \"app\", exe = {} }}", toml_string_value(exe)),
        Target::Site { domain } => format!(
            "{{ kind = \"site\", domain = {} }}",
            toml_string_value(domain)
        ),
        Target::Group { name } => {
            format!("{{ kind = \"group\", name = {} }}", toml_string_value(name))
        }
    }
}

/// Formats a weekday set as the explicit `["mon", …]` TOML list.
fn weekdays_array(weekdays: Weekdays) -> String {
    let names: Vec<&str> = weekdays.days().map(weekday_wire_name).collect();
    format!(
        "[{}]",
        names
            .iter()
            .map(|name| format!("\"{name}\""))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn weekday_wire_name(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "mon",
        Weekday::Tue => "tue",
        Weekday::Wed => "wed",
        Weekday::Thu => "thu",
        Weekday::Fri => "fri",
        Weekday::Sat => "sat",
        Weekday::Sun => "sun",
    }
}

/// Serde view of the root/`[app]`/`[groups.*]` parts of a config document.
#[derive(Serialize)]
struct ConfigPrefix<'a> {
    schema: u32,
    app: AppWire,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    groups: BTreeMap<&'a str, GroupWire<'a>>,
}

#[derive(Serialize)]
struct AppWire {
    reset_hour: u8,
    idle_threshold_sec: u32,
    level: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    quiet_hours: Option<QuietHoursWire>,
}

#[derive(Serialize)]
struct QuietHoursWire {
    start: String,
    end: String,
    max_level: u8,
}

#[derive(Serialize)]
struct GroupWire<'a> {
    domains: &'a [String],
}

fn default_true() -> bool {
    true
}

fn default_quiet_max_level() -> i64 {
    i64::from(DEFAULT_QUIET_MAX_LEVEL)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    schema: i64,
    #[serde(default)]
    app: RawApp,
    #[serde(default)]
    groups: BTreeMap<String, RawGroup>,
    #[serde(default)]
    rules: Vec<RawRule>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct RawApp {
    reset_hour: i64,
    idle_threshold_sec: i64,
    level: i64,
    quiet_hours: Option<RawQuietHours>,
}

impl Default for RawApp {
    fn default() -> Self {
        Self {
            reset_hour: i64::from(DEFAULT_RESET_HOUR),
            idle_threshold_sec: i64::from(DEFAULT_IDLE_THRESHOLD_SEC),
            level: i64::from(DEFAULT_APP_LEVEL),
            quiet_hours: None,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawQuietHours {
    start: String,
    end: String,
    #[serde(default = "default_quiet_max_level")]
    max_level: i64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGroup {
    domains: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRule {
    id: String,
    target: Target,
    daily_limit_sec: i64,
    #[serde(default)]
    weekdays: Option<Vec<Weekday>>,
    #[serde(default)]
    level: Option<i64>,
    #[serde(default)]
    ceiling: Option<i64>,
    #[serde(default)]
    escalate_on_reopen: bool,
    #[serde(default = "default_true")]
    enabled: bool,
}
