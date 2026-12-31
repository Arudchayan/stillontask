//! Mapping between the validated `sot-core` config and the Settings window
//! model, plus validated atomic saving.
//!
//! `to_model` projects a [`Config`] into the editable [`SettingsModel`] shown
//! by the Settings window. `from_model` validates the edited model, resolves
//! generated rule ids, preserves the read-only `[groups]` table from the base
//! config, and runs the result through `Config::from_toml_str` as the final
//! schema check. `save_to_path` writes the canonical TOML atomically, and
//! `apply_save` is the callback body used by the tray runtime.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;
use std::path::Path;

use sot_core::{
    AppConfig, CONFIG_SCHEMA, Config, QuietHours, Rule, Target, Weekdays, normalize_domain,
    normalize_exe,
};
use sot_surface_windows::{SettingsModel, SettingsRule, SettingsTargetKind};

/// Maximum rule id length in bytes (matches `sot-core` validation).
const MAX_RULE_ID_LEN: usize = 64;
/// Maximum daily limit in minutes accepted from the Settings UI.
pub const MAX_LIMIT_MIN: u32 = 720;
/// Quiet-hours window shown in the model when quiet hours are disabled.
const DEFAULT_QUIET_START_MIN: u16 = 22 * 60;
const DEFAULT_QUIET_END_MIN: u16 = 7 * 60;
const DEFAULT_QUIET_MAX_LEVEL: u8 = 1;

/// Converts a stored daily limit in seconds to whole minutes for the UI.
///
/// Rounds to the nearest minute, halves up (`(sec + 30) / 60`), and never
/// returns less than 1 minute even for a sub-minute stored limit.
pub fn limit_min_from_sec(daily_limit_sec: u32) -> u32 {
    let rounded = (u64::from(daily_limit_sec) + 30) / 60;
    u32::try_from(rounded.max(1)).unwrap_or(u32::MAX)
}

/// Projects a validated config into the editable Settings window model.
///
/// `group_names` is sorted (the `[groups]` keys are a `BTreeMap`). Rules keep
/// config order. When quiet hours are off, the model carries a 22:00–07:00
/// default window at max level 1 so enabling the toggle produces a valid
/// window without further edits.
pub fn to_model(config: &Config, autostart: bool) -> SettingsModel {
    let (quiet_hours_enabled, quiet_start_min, quiet_end_min, quiet_max_level) =
        match config.app.quiet_hours {
            Some(quiet) => (true, quiet.start_min, quiet.end_min, quiet.max_level),
            None => (
                false,
                DEFAULT_QUIET_START_MIN,
                DEFAULT_QUIET_END_MIN,
                DEFAULT_QUIET_MAX_LEVEL,
            ),
        };
    SettingsModel {
        autostart,
        reset_hour: config.app.reset_hour,
        idle_threshold_sec: config.app.idle_threshold_sec,
        default_level: config.app.level,
        quiet_hours_enabled,
        quiet_start_min,
        quiet_end_min,
        quiet_max_level,
        group_names: config.groups.keys().cloned().collect(),
        rules: config.rules.iter().map(rule_to_model).collect(),
    }
}

fn rule_to_model(rule: &Rule) -> SettingsRule {
    let (target_kind, target_value) = match &rule.target {
        Target::App { exe } => (SettingsTargetKind::App, exe.clone()),
        Target::Site { domain } => (SettingsTargetKind::Site, domain.clone()),
        Target::Group { name } => (SettingsTargetKind::Group, name.clone()),
    };
    SettingsRule {
        id: rule.id.clone(),
        target_kind,
        target_value,
        limit_min: limit_min_from_sec(rule.daily_limit_sec),
        weekday_mask: rule.weekdays.to_mask(),
        level: rule.level,
        ceiling: rule.ceiling,
        escalate_on_reopen: rule.escalate_on_reopen,
        enabled: rule.enabled,
    }
}

/// Validates an edited model and builds a new config on top of `base`.
///
/// `base.groups` is preserved as-is (groups are read-only in the Settings
/// window). App fields, quiet hours and rules come from `model`. Rule ids:
/// blank ids are replaced with a unique slug derived from the target
/// kind+value plus a numeric suffix; non-blank ids must be 1..=64 bytes with
/// no whitespace or control characters and must be unique. `limit_min` must be
/// 1..=720; `weekday_mask` must be in `1..=0x7f`; rule levels must be 0..=4
/// and `ceiling` is clamped into `level..=4`. Group targets must name an
/// existing group in `base.groups`.
///
/// The built config is serialized and parsed back with `Config::from_toml_str`
/// as the final validation step, so a successful return always matches what
/// will be written to disk.
pub fn from_model(base: &Config, model: &SettingsModel) -> Result<Config, String> {
    if model.reset_hour > 23 {
        return Err(format!(
            "Reset hour must be between 0 and 23 (got {}).",
            model.reset_hour
        ));
    }
    if !(1..=3600).contains(&model.idle_threshold_sec) {
        return Err(format!(
            "Idle threshold must be between 1 and 3600 seconds (got {}).",
            model.idle_threshold_sec
        ));
    }
    if model.default_level > 4 {
        return Err(format!(
            "Default level must be between 0 and 4 (got {}).",
            model.default_level
        ));
    }
    if model.quiet_max_level > 4 {
        return Err(format!(
            "Quiet-hours max level must be between 0 and 4 (got {}).",
            model.quiet_max_level
        ));
    }
    let quiet_hours = if model.quiet_hours_enabled {
        if model.quiet_start_min > 1439 || model.quiet_end_min > 1439 {
            return Err("Quiet-hours times must be between 00:00 and 23:59.".to_owned());
        }
        if model.quiet_start_min == model.quiet_end_min {
            return Err("Quiet-hours start and end must differ.".to_owned());
        }
        Some(QuietHours {
            start_min: model.quiet_start_min,
            end_min: model.quiet_end_min,
            max_level: model.quiet_max_level,
        })
    } else {
        None
    };

    // Resolve explicit ids first so generated ids never steal one that a later
    // rule already claims.
    let mut ids: Vec<Option<String>> = Vec::with_capacity(model.rules.len());
    let mut used_ids: BTreeSet<String> = BTreeSet::new();
    for (index, rule) in model.rules.iter().enumerate() {
        let number = index + 1;
        if rule.id.trim().is_empty() {
            ids.push(None);
            continue;
        }
        validate_rule_id(&rule.id).map_err(|message| format!("Rule {number}: {message}"))?;
        if !used_ids.insert(rule.id.clone()) {
            return Err(format!("Rule {number}: duplicate id \"{}\".", rule.id));
        }
        ids.push(Some(rule.id.clone()));
    }
    for (index, rule) in model.rules.iter().enumerate() {
        if ids[index].is_none() {
            ids[index] = Some(generate_rule_id(rule, &mut used_ids));
        }
    }

    let mut rules = Vec::with_capacity(model.rules.len());
    for (index, rule) in model.rules.iter().enumerate() {
        let number = index + 1;
        let id = ids[index].clone().expect("every rule id is resolved");
        let target_value = rule.target_value.trim();
        if target_value.is_empty() {
            return Err(format!("Rule {number}: a target is required."));
        }
        let target = match rule.target_kind {
            SettingsTargetKind::App => {
                let exe = normalize_exe(target_value);
                if exe.is_empty() || exe == ".exe" || exe.chars().any(|c| c.is_control()) {
                    return Err(format!(
                        "Rule {number}: invalid app executable \"{target_value}\"."
                    ));
                }
                Target::App { exe }
            }
            SettingsTargetKind::Site => {
                let domain = normalize_domain(target_value);
                if !valid_domain(&domain) {
                    return Err(format!(
                        "Rule {number}: invalid site domain \"{target_value}\"."
                    ));
                }
                Target::Site { domain }
            }
            SettingsTargetKind::Group => {
                if !base.groups.contains_key(target_value) {
                    return Err(format!("Rule {number}: unknown group \"{target_value}\"."));
                }
                Target::Group {
                    name: target_value.to_owned(),
                }
            }
        };
        if !(1..=MAX_LIMIT_MIN).contains(&rule.limit_min) {
            return Err(format!(
                "Rule {number}: daily limit must be between 1 and {MAX_LIMIT_MIN} minutes."
            ));
        }
        if rule.level > 4 {
            return Err(format!(
                "Rule {number}: level must be between 0 and 4 (got {}).",
                rule.level
            ));
        }
        let weekdays = Weekdays::from_mask(rule.weekday_mask).ok_or_else(|| {
            format!("Rule {number}: select at least one weekday (mask must be 1–127).")
        })?;
        let ceiling = rule.ceiling.max(rule.level).min(4);
        rules.push(Rule {
            id,
            target,
            daily_limit_sec: rule.limit_min * 60,
            weekdays,
            level: rule.level,
            ceiling,
            escalate_on_reopen: rule.escalate_on_reopen,
            enabled: rule.enabled,
        });
    }

    let candidate = Config {
        schema: CONFIG_SCHEMA,
        app: AppConfig {
            reset_hour: model.reset_hour,
            idle_threshold_sec: model.idle_threshold_sec,
            level: model.default_level,
            quiet_hours,
        },
        groups: base.groups.clone(),
        rules,
    };
    // Final validation: serialize with the canonical writer and parse back
    // with the core validator so what we accept is exactly what reloads.
    let text = candidate
        .to_toml_string()
        .map_err(|err| format!("Could not serialize config: {err}"))?;
    Config::from_toml_str(&text).map_err(|err| format!("Invalid configuration: {err}"))
}

fn validate_rule_id(id: &str) -> Result<(), String> {
    if id.is_empty() {
        return Err("rule id must not be empty.".to_owned());
    }
    if id.len() > MAX_RULE_ID_LEN {
        return Err(format!(
            "rule id must be at most {MAX_RULE_ID_LEN} bytes (got {}).",
            id.len()
        ));
    }
    if id.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("rule id must not contain whitespace or control characters.".to_owned());
    }
    Ok(())
}

fn generate_rule_id(rule: &SettingsRule, used_ids: &mut BTreeSet<String>) -> String {
    let base = slug_for(rule);
    let mut candidate = base.clone();
    let mut suffix = 2u32;
    while used_ids.contains(&candidate) {
        let suffix_text = format!("-{suffix}");
        let max_base = MAX_RULE_ID_LEN.saturating_sub(suffix_text.len()).max(1);
        candidate = format!("{}{suffix_text}", truncate_slug(&base, max_base));
        suffix += 1;
    }
    used_ids.insert(candidate.clone());
    candidate
}

fn slug_for(rule: &SettingsRule) -> String {
    let kind = match rule.target_kind {
        SettingsTargetKind::App => "app",
        SettingsTargetKind::Site => "site",
        SettingsTargetKind::Group => "group",
    };
    let value_slug = slugify(&rule.target_value);
    let combined = if value_slug.is_empty() {
        kind.to_owned()
    } else {
        format!("{kind}-{value_slug}")
    };
    truncate_slug(&combined, MAX_RULE_ID_LEN)
}

fn slugify(value: &str) -> String {
    let mut out = String::new();
    let mut pending_dash = false;
    for ch in value.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_dash && !out.is_empty() {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
            pending_dash = false;
        } else if !out.is_empty() {
            pending_dash = true;
        }
    }
    out
}

fn truncate_slug(slug: &str, max_len: usize) -> String {
    let truncated: String = slug.chars().take(max_len).collect();
    let trimmed = truncated.trim_end_matches('-');
    if trimmed.is_empty() {
        "rule".chars().take(max_len).collect()
    } else {
        trimmed.to_owned()
    }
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

/// Validates `model`, writes the resulting config atomically to `path`, and
/// returns the validated config.
///
/// The temp file lives in the same directory as `path`, is fsynced, then
/// renamed over the target; parent directories are created as needed.
pub fn save_to_path(path: &Path, base: &Config, model: &SettingsModel) -> Result<Config, String> {
    let config = from_model(base, model)?;
    write_config_atomic(path, &config)?;
    Ok(config)
}

/// Writes `config` to `path` atomically (same-directory temp file, fsync,
/// rename). On failure the old file is left untouched and the temp file is
/// removed.
fn write_config_atomic(path: &Path, config: &Config) -> Result<(), String> {
    let text = config
        .to_toml_string()
        .map_err(|err| format!("Could not serialize config: {err}"))?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)
        .map_err(|err| format!("Could not create {}: {err}", parent.display()))?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("config.toml");
    let tmp = parent.join(format!(".{name}.tmp-{}", std::process::id()));
    let result = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    result.map_err(|err| {
        let _ = fs::remove_file(&tmp);
        format!("Could not write {}: {err}", path.display())
    })
}

/// Applies the requested autostart state only when it differs from `current`.
///
/// `set` receives `(enabled, exe_path)`. A change requested without an
/// executable path fails before `set` is called.
pub fn apply_autostart_change(
    current: bool,
    requested: bool,
    exe_path: Option<&Path>,
    set: impl FnOnce(bool, &str) -> Result<(), String>,
) -> Result<(), String> {
    if current == requested {
        return Ok(());
    }
    let exe = exe_path
        .map(|path| path.to_string_lossy().into_owned())
        .filter(|path| !path.trim().is_empty())
        .ok_or_else(|| {
            "Auto-start could not be updated: executable path unavailable.".to_owned()
        })?;
    set(requested, &exe)
}

/// Callback body for the Settings window's Save button.
///
/// Validates `model` against `base`, applies the requested autostart change
/// first when it differs from `current_autostart`, then atomically writes the
/// config to `path`. A validation or autostart failure returns before the
/// config file is touched.
pub fn apply_save(
    path: &Path,
    base: &Config,
    model: &SettingsModel,
    current_autostart: bool,
    exe_path: Option<&Path>,
) -> Result<Config, String> {
    // Validate before touching autostart so an invalid model changes nothing.
    let _ = from_model(base, model)?;
    apply_autostart_change(
        current_autostart,
        model.autostart,
        exe_path,
        |enabled, exe| {
            sot_platform_windows::autostart::set_autostart(enabled, exe)
                .map_err(|err| format!("Auto-start could not be updated: {err}"))
        },
    )?;
    save_to_path(path, base, model)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::default_config;
    use sot_core::Weekday;

    fn sample_config() -> Config {
        Config::from_toml_str(
            r#"
            schema = 1
            [app]
            reset_hour = 5
            idle_threshold_sec = 120
            level = 2
            [app.quiet_hours]
            start = "22:30"
            end = "07:00"
            max_level = 1
            [groups.social]
            domains = ["x.com", "twitter.com"]
            [groups.video]
            domains = ["youtube.com"]
            [[rules]]
            id = "social-30"
            target = { kind = "group", name = "social" }
            daily_limit_sec = 1800
            weekdays = ["mon", "fri"]
            level = 1
            ceiling = 3
            escalate_on_reopen = true
            enabled = true
            [[rules]]
            id = "app-discord"
            target = { kind = "app", exe = "discord.exe" }
            daily_limit_sec = 1200
            level = 2
            ceiling = 2
            enabled = false
            [[rules]]
            id = "site-youtube"
            target = { kind = "site", domain = "youtube.com" }
            daily_limit_sec = 2700
            level = 3
            ceiling = 4
        "#,
        )
        .expect("sample config")
    }

    fn base_rule() -> SettingsRule {
        SettingsRule {
            id: "rule-1".to_owned(),
            target_kind: SettingsTargetKind::Site,
            target_value: "x.com".to_owned(),
            limit_min: 30,
            weekday_mask: 0x7f,
            level: 1,
            ceiling: 1,
            escalate_on_reopen: false,
            enabled: true,
        }
    }

    fn model_for(base: &Config) -> SettingsModel {
        to_model(base, false)
    }

    #[test]
    fn model_round_trips_sample_and_default_configs() {
        let config = sample_config();
        let model = to_model(&config, true);
        assert!(model.autostart);
        assert_eq!(model.reset_hour, 5);
        assert_eq!(model.idle_threshold_sec, 120);
        assert_eq!(model.default_level, 2);
        assert!(model.quiet_hours_enabled);
        assert_eq!(model.quiet_start_min, 22 * 60 + 30);
        assert_eq!(model.quiet_end_min, 7 * 60);
        assert_eq!(model.quiet_max_level, 1);
        assert_eq!(model.group_names, ["social", "video"]);
        assert_eq!(model.rules.len(), 3);

        let social = &model.rules[0];
        assert_eq!(social.id, "social-30");
        assert_eq!(social.target_kind, SettingsTargetKind::Group);
        assert_eq!(social.target_value, "social");
        assert_eq!(social.limit_min, 30);
        assert_eq!(
            social.weekday_mask,
            (1 << Weekday::Mon.index()) | (1 << Weekday::Fri.index())
        );
        assert_eq!((social.level, social.ceiling), (1, 3));
        assert!(social.escalate_on_reopen);
        assert!(social.enabled);

        let app = &model.rules[1];
        assert_eq!(app.target_kind, SettingsTargetKind::App);
        assert_eq!(app.target_value, "discord.exe");
        assert_eq!(app.limit_min, 20);
        assert!(!app.enabled);

        let site = &model.rules[2];
        assert_eq!(site.target_kind, SettingsTargetKind::Site);
        assert_eq!(site.target_value, "youtube.com");
        assert_eq!(site.limit_min, 45);
        assert_eq!((site.level, site.ceiling), (3, 4));

        assert_eq!(from_model(&config, &model).expect("rebuild"), config);

        // Quiet hours off: the model exposes a usable default window, and
        // rebuilding keeps quiet hours off and the config unchanged.
        let default = default_config();
        let model = to_model(&default, false);
        assert!(!model.autostart);
        assert!(!model.quiet_hours_enabled);
        assert_ne!(model.quiet_start_min, model.quiet_end_min);
        assert_eq!(model.quiet_max_level, DEFAULT_QUIET_MAX_LEVEL);
        assert_eq!(model.group_names, ["social", "video"]);
        assert_eq!(from_model(&default, &model).expect("rebuild"), default);
    }

    #[test]
    fn limit_minutes_round_half_up_and_clamp_to_at_least_one() {
        assert_eq!(limit_min_from_sec(0), 1);
        assert_eq!(limit_min_from_sec(30), 1);
        assert_eq!(limit_min_from_sec(60), 1);
        assert_eq!(limit_min_from_sec(89), 1);
        assert_eq!(limit_min_from_sec(90), 2);
        assert_eq!(limit_min_from_sec(149), 2);
        assert_eq!(limit_min_from_sec(150), 3);
        assert_eq!(limit_min_from_sec(1799), 30);
        assert_eq!(limit_min_from_sec(1800), 30);
        assert_eq!(limit_min_from_sec(u32::MAX), 71_582_788);

        let base = default_config();
        for (limit_min, expected_sec) in [(1, 60), (30, 1800), (MAX_LIMIT_MIN, 43_200)] {
            let mut model = model_for(&base);
            model.rules = vec![SettingsRule {
                limit_min,
                ..base_rule()
            }];
            let rebuilt = from_model(&base, &model).expect("valid limit");
            assert_eq!(rebuilt.rules[0].daily_limit_sec, expected_sec);
        }
        for bad in [0, MAX_LIMIT_MIN + 1] {
            let mut model = model_for(&base);
            model.rules = vec![SettingsRule {
                limit_min: bad,
                ..base_rule()
            }];
            assert!(from_model(&base, &model).is_err(), "limit_min {bad}");
        }
    }

    #[test]
    fn empty_ids_generate_unique_slugs_avoiding_explicit_ids() {
        let base = default_config();
        let mut model = model_for(&base);
        model.rules = vec![
            SettingsRule {
                id: String::new(),
                target_kind: SettingsTargetKind::App,
                target_value: "  Discord.EXE  ".to_owned(),
                ..base_rule()
            },
            SettingsRule {
                id: "   ".to_owned(),
                target_kind: SettingsTargetKind::App,
                target_value: "Discord.EXE".to_owned(),
                ..base_rule()
            },
            SettingsRule {
                id: "site-x-com".to_owned(),
                target_kind: SettingsTargetKind::Site,
                target_value: "x.com".to_owned(),
                ..base_rule()
            },
            SettingsRule {
                id: String::new(),
                target_kind: SettingsTargetKind::Site,
                target_value: "x.com".to_owned(),
                ..base_rule()
            },
            SettingsRule {
                id: String::new(),
                target_kind: SettingsTargetKind::Group,
                target_value: "social".to_owned(),
                ..base_rule()
            },
        ];
        let rebuilt = from_model(&base, &model).expect("generate ids");
        let ids: Vec<&str> = rebuilt.rules.iter().map(|rule| rule.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "app-discord-exe",
                "app-discord-exe-2",
                "site-x-com",
                "site-x-com-2",
                "group-social"
            ]
        );
        let unique: BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(unique.len(), ids.len());
        for id in &ids {
            assert!(!id.is_empty() && id.len() <= MAX_RULE_ID_LEN);
            assert!(
                id.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            );
        }
        // Round-trip keeps the generated ids and normalizes the targets.
        let model_again = to_model(&rebuilt, false);
        let ids_again: Vec<&str> = model_again
            .rules
            .iter()
            .map(|rule| rule.id.as_str())
            .collect();
        assert_eq!(ids_again, ids);
        assert_eq!(
            rebuilt.rules[0].target,
            Target::App {
                exe: "discord.exe".into()
            }
        );
        assert_eq!(
            rebuilt.rules[4].target,
            Target::Group {
                name: "social".into()
            }
        );

        // Long/odd values still produce a valid bounded slug.
        model.rules = vec![SettingsRule {
            id: String::new(),
            target_kind: SettingsTargetKind::Site,
            target_value: format!("{}.example.com", "a".repeat(120)),
            ..base_rule()
        }];
        let rebuilt = from_model(&base, &model).expect("long slug");
        assert_eq!(rebuilt.rules[0].id.len(), MAX_RULE_ID_LEN);
        assert!(!rebuilt.rules[0].id.ends_with('-'));
    }

    #[test]
    fn invalid_fields_are_rejected_with_errors() {
        let base = default_config();
        let valid_rule = base_rule();

        type Case = (&'static str, Box<dyn Fn(&mut SettingsModel)>);
        let cases: Vec<Case> = vec![
            ("reset_hour", Box::new(|m| m.reset_hour = 24)),
            ("idle low", Box::new(|m| m.idle_threshold_sec = 0)),
            ("idle high", Box::new(|m| m.idle_threshold_sec = 3601)),
            ("default level", Box::new(|m| m.default_level = 5)),
            ("quiet max", Box::new(|m| m.quiet_max_level = 5)),
            (
                "quiet same",
                Box::new(|m| {
                    m.quiet_hours_enabled = true;
                    m.quiet_start_min = 60;
                    m.quiet_end_min = 60;
                }),
            ),
            (
                "quiet start range",
                Box::new(|m| {
                    m.quiet_hours_enabled = true;
                    m.quiet_start_min = 1440;
                    m.quiet_end_min = 60;
                }),
            ),
            (
                "quiet end range",
                Box::new(|m| {
                    m.quiet_hours_enabled = true;
                    m.quiet_start_min = 60;
                    m.quiet_end_min = 1440;
                }),
            ),
            (
                "weekday mask zero",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        weekday_mask: 0,
                        ..base_rule()
                    }]
                }),
            ),
            (
                "weekday mask high",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        weekday_mask: 128,
                        ..base_rule()
                    }]
                }),
            ),
            (
                "rule level",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        level: 5,
                        ..base_rule()
                    }]
                }),
            ),
            (
                "empty target",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        target_value: "   ".into(),
                        ..base_rule()
                    }]
                }),
            ),
            (
                "bad app",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        target_kind: SettingsTargetKind::App,
                        target_value: ".exe".into(),
                        ..base_rule()
                    }]
                }),
            ),
            (
                "bad site",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        target_value: "https://x.com".into(),
                        ..base_rule()
                    }]
                }),
            ),
            (
                "site space",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        target_value: "bad domain.com".into(),
                        ..base_rule()
                    }]
                }),
            ),
            (
                "unknown group",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        target_kind: SettingsTargetKind::Group,
                        target_value: "missing".into(),
                        ..base_rule()
                    }]
                }),
            ),
            (
                "duplicate id",
                Box::new(|m| {
                    m.rules = vec![
                        SettingsRule {
                            id: "same".into(),
                            ..base_rule()
                        },
                        SettingsRule {
                            id: "same".into(),
                            ..base_rule()
                        },
                    ]
                }),
            ),
            (
                "id whitespace",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        id: "bad id".into(),
                        ..base_rule()
                    }]
                }),
            ),
            (
                "id control",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        id: "bad\tid".into(),
                        ..base_rule()
                    }]
                }),
            ),
            (
                "id long",
                Box::new(|m| {
                    m.rules = vec![SettingsRule {
                        id: "a".repeat(65),
                        ..base_rule()
                    }]
                }),
            ),
        ];

        for (name, mutate) in cases {
            let mut model = model_for(&base);
            model.rules = vec![valid_rule.clone()];
            mutate(&mut model);
            let err = from_model(&base, &model).expect_err(name);
            assert!(!err.is_empty(), "{name}");
        }
    }

    #[test]
    fn ceiling_and_quiet_rules_follow_the_contract() {
        let base = default_config();
        let mut model = model_for(&base);
        model.quiet_hours_enabled = false;
        // Disabled quiet hours ignore out-of-range times.
        model.quiet_start_min = 2000;
        model.quiet_end_min = 2000;
        model.rules = vec![
            SettingsRule {
                level: 3,
                ceiling: 1,
                ..base_rule()
            },
            SettingsRule {
                id: "second".into(),
                level: 2,
                ceiling: 9,
                ..base_rule()
            },
        ];
        let rebuilt = from_model(&base, &model).expect("valid");
        assert_eq!(rebuilt.app.quiet_hours, None);
        assert_eq!(rebuilt.rules[0].ceiling, 3, "ceiling raised to level");
        assert_eq!(rebuilt.rules[1].ceiling, 4, "ceiling capped at 4");
        assert_eq!(rebuilt.groups, base.groups, "groups are preserved");

        // Enabled quiet hours serialize and parse back with exact minutes.
        model.quiet_hours_enabled = true;
        model.quiet_start_min = 9 * 60 + 5;
        model.quiet_end_min = 23 * 60 + 59;
        model.quiet_max_level = 0;
        let rebuilt = from_model(&base, &model).expect("quiet hours");
        assert_eq!(
            rebuilt.app.quiet_hours,
            Some(QuietHours {
                start_min: 545,
                end_min: 1439,
                max_level: 0,
            })
        );
    }

    #[test]
    fn save_to_path_writes_parseable_config_atomically() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("nested").join("config.toml");
        let base = sample_config();
        let mut model = to_model(&base, false);
        model.reset_hour = 6;
        model.quiet_hours_enabled = false;
        model.rules.push(SettingsRule {
            id: String::new(),
            target_kind: SettingsTargetKind::Site,
            target_value: "reddit.com".into(),
            limit_min: 15,
            weekday_mask: 0x1f,
            level: 0,
            ceiling: 4,
            escalate_on_reopen: true,
            enabled: false,
        });

        let saved = save_to_path(&path, &base, &model).expect("save");
        assert_eq!(saved.app.reset_hour, 6);
        assert_eq!(saved.app.quiet_hours, None);
        assert_eq!(saved.rules.len(), 4);
        assert_eq!(saved.rules[3].id, "site-reddit-com");
        assert_eq!(saved.rules[3].daily_limit_sec, 900);
        assert_eq!(saved.groups, base.groups);

        let text = fs::read_to_string(&path).expect("read saved");
        assert!(text.starts_with("# StillOnTask config (schema 1)"));
        let parsed = Config::from_toml_str(&text).expect("saved config parses");
        assert_eq!(parsed, saved);

        // No temp files are left behind in the target directory.
        let leftovers: Vec<String> = fs::read_dir(path.parent().expect("parent"))
            .expect("read dir")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");

        // Overwriting works and an invalid model leaves the old file intact.
        let mut invalid = model.clone();
        invalid.rules[0].weekday_mask = 0;
        let err = save_to_path(&path, &base, &invalid).expect_err("invalid model");
        assert!(err.contains("weekday"), "{err}");
        assert_eq!(fs::read_to_string(&path).expect("still there"), text);

        let mut updated = model.clone();
        updated.reset_hour = 7;
        let saved2 = save_to_path(&path, &saved, &updated).expect("overwrite");
        assert_eq!(saved2.app.reset_hour, 7);
        let parsed2 =
            Config::from_toml_str(&fs::read_to_string(&path).expect("read")).expect("parses");
        assert_eq!(parsed2, saved2);
    }

    #[test]
    fn apply_save_only_touches_autostart_when_requested_state_differs() {
        // Same state: closure is never called.
        let called = std::cell::Cell::new(false);
        apply_autostart_change(false, false, None, |_, _| {
            called.set(true);
            Ok(())
        })
        .expect("no change");
        apply_autostart_change(true, true, None, |_, _| {
            called.set(true);
            Ok(())
        })
        .expect("no change");
        assert!(!called.get());

        // Differing state: needs an executable path.
        assert!(apply_autostart_change(false, true, None, |_, _| Ok(())).is_err());
        assert!(
            apply_autostart_change(true, false, Some(Path::new("   ")), |_, _| Ok(())).is_err()
        );

        let seen = std::cell::RefCell::new(Vec::new());
        apply_autostart_change(
            false,
            true,
            Some(Path::new(r"C:\Apps\StillOnTask.exe")),
            |enabled, exe| {
                seen.borrow_mut().push((enabled, exe.to_owned()));
                Ok(())
            },
        )
        .expect("enable");
        apply_autostart_change(
            true,
            false,
            Some(Path::new(r"C:\Apps\StillOnTask.exe")),
            |enabled, exe| {
                seen.borrow_mut().push((enabled, exe.to_owned()));
                Err("registry denied".to_owned())
            },
        )
        .expect_err("error propagates");
        assert_eq!(
            seen.borrow().as_slice(),
            [
                (true, r"C:\Apps\StillOnTask.exe".to_owned()),
                (false, r"C:\Apps\StillOnTask.exe".to_owned()),
            ]
        );
    }

    #[test]
    fn apply_save_writes_when_autostart_matches_and_aborts_before_write_on_failure() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let base = sample_config();
        let model = to_model(&base, false);

        // Requesting a change without an exe path fails before touching disk.
        let mut changing = model.clone();
        changing.autostart = true;
        let err = apply_save(&path, &base, &changing, false, None).expect_err("no exe");
        assert!(err.contains("Auto-start"), "{err}");
        assert!(
            !path.exists(),
            "config must not be written on autostart failure"
        );

        // Same state writes the file without touching autostart.
        let saved = apply_save(&path, &base, &model, false, None).expect("save");
        assert_eq!(saved, base);
        let text = fs::read_to_string(&path).expect("written");
        assert_eq!(Config::from_toml_str(&text).expect("parse"), base);

        // Invalid model leaves the existing file unchanged.
        let mut invalid = model.clone();
        invalid.reset_hour = 99;
        assert!(apply_save(&path, &base, &invalid, false, None).is_err());
        assert_eq!(fs::read_to_string(&path).expect("unchanged"), text);
    }
}
