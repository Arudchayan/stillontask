//! Configuration parsing, validation and target matching.

use sot_core::{
    Config, ConfigError, Group, Groups, Observation, QuietHours, Target, Weekday, Weekdays,
};

const EXAMPLE: &str = include_str!("../examples/social_30.toml");

fn cfg(toml: &str) -> Config {
    Config::from_toml_str(toml).expect("config should be valid")
}

fn err(toml: &str) -> ConfigError {
    Config::from_toml_str(toml).expect_err("config should be rejected")
}

fn assert_unknown_field(toml: &str, field: &str) {
    match err(toml) {
        ConfigError::Toml(inner) => {
            let message = inner.to_string();
            assert!(message.contains("unknown field"), "{toml}\n{message}");
            assert!(message.contains(field), "{toml}\n{message}");
        }
        other => panic!("expected TOML unknown-field error, got {other:?} for {toml}"),
    }
}

#[test]
fn example_config_parses_and_normalizes() {
    let config = cfg(EXAMPLE);
    assert_eq!(config.schema, 1);
    assert_eq!(config.app.reset_hour, 4);
    assert_eq!(config.app.idle_threshold_sec, 60);
    assert_eq!(config.app.level, 1);
    let quiet = config.app.quiet_hours.expect("quiet hours");
    assert_eq!(quiet.start_min, 22 * 60 + 30);
    assert_eq!(quiet.end_min, 7 * 60);
    assert_eq!(quiet.max_level, 1);

    assert_eq!(
        config.groups["social"].domains,
        ["x.com", "twitter.com", "reddit.com", "instagram.com"]
    );
    assert_eq!(config.groups.len(), 2);

    let ids: Vec<&str> = config.rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["social_30", "video_45_weekdays", "discord_20"]);

    let social = &config.rules[0];
    assert_eq!(
        social.target,
        Target::Group {
            name: "social".into()
        }
    );
    assert_eq!(social.daily_limit_sec, 1800);
    assert_eq!(social.level, 1);
    assert_eq!(social.ceiling, 2);
    assert!(social.escalate_on_reopen);
    assert!(social.enabled);
    assert_eq!(social.weekdays, Weekdays::ALL);

    let video = &config.rules[1];
    assert_eq!(
        video.target,
        Target::Group {
            name: "video".into()
        }
    );
    assert_eq!(video.daily_limit_sec, 2700);
    assert_eq!(video.level, 2);
    assert_eq!(video.ceiling, 2, "ceiling defaults to level");
    assert!(!video.escalate_on_reopen);
    for day in [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
    ] {
        assert!(video.weekdays.contains(day));
    }
    for day in [Weekday::Sat, Weekday::Sun] {
        assert!(!video.weekdays.contains(day));
    }

    let discord = &config.rules[2];
    assert_eq!(
        discord.target,
        Target::App {
            exe: "discord.exe".into()
        }
    );
    assert_eq!(discord.daily_limit_sec, 1200);
    assert_eq!(discord.level, 1);
    assert_eq!(discord.ceiling, 1);
    assert!(discord.enabled);
}

#[test]
fn minimal_config_uses_defaults() {
    let config = cfg("schema = 1");
    assert_eq!(config.schema, 1);
    assert_eq!(config.app.reset_hour, 4);
    assert_eq!(config.app.idle_threshold_sec, 60);
    assert_eq!(config.app.level, 1);
    assert_eq!(config.app.quiet_hours, None);
    assert!(config.groups.is_empty());
    assert!(config.rules.is_empty());
}

#[test]
fn rule_defaults_cascade_from_app() {
    let config = cfg(r#"
        schema = 1
        [app]
        level = 2
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
    "#);
    let rule = &config.rules[0];
    assert_eq!(rule.level, 2);
    assert_eq!(rule.ceiling, 2);
    assert_eq!(rule.weekdays, Weekdays::ALL);
    assert!(!rule.escalate_on_reopen);
    assert!(rule.enabled);
}

#[test]
fn rule_fields_normalize_targets_and_parse_schedules() {
    let config = cfg(r#"
        schema = 1
        [groups.social]
        domains = ["WWW.X.com.", "x.com", "  Reddit.COM  "]
        [[rules]]
        id = "a"
        target = { kind = "app", exe = "C:\\Program Files\\Discord\\Discord.EXE" }
        daily_limit_sec = 61
        weekdays = ["mon", "mon", "sun"]
        level = 0
        ceiling = 4
        escalate_on_reopen = true
        enabled = false
        [groups.other]
        domains = ["youtube.com"]
        [[rules]]
        id = "b"
        target = { kind = "site", domain = "WWW.YouTube.com." }
        daily_limit_sec = 62
        level = 4
    "#);
    assert_eq!(
        config.groups["social"].domains,
        ["x.com", "reddit.com"],
        "domains are normalized and deduplicated"
    );

    let a = &config.rules[0];
    assert_eq!(
        a.target,
        Target::App {
            exe: "discord.exe".into()
        }
    );
    assert_eq!(a.daily_limit_sec, 61);
    assert_eq!(a.level, 0);
    assert_eq!(a.ceiling, 4);
    assert!(a.escalate_on_reopen);
    assert!(!a.enabled);
    assert!(a.weekdays.contains(Weekday::Mon));
    assert!(a.weekdays.contains(Weekday::Sun));
    assert!(!a.weekdays.contains(Weekday::Tue));

    let b = &config.rules[1];
    assert_eq!(
        b.target,
        Target::Site {
            domain: "youtube.com".into()
        }
    );
    assert_eq!(b.daily_limit_sec, 62);
    assert_eq!(b.level, 4);
    assert_eq!(b.ceiling, 4);
}

#[test]
fn bare_exe_names_are_normalized_with_extension() {
    let config = cfg(r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "app", exe = "Notepad" }
        daily_limit_sec = 60
    "#);
    assert_eq!(
        config.rules[0].target,
        Target::App {
            exe: "notepad.exe".into()
        }
    );
}

#[test]
fn from_str_matches_from_toml_str() {
    let parsed: Config = "schema = 1\n[app]\nreset_hour = 5\n".parse().unwrap();
    assert_eq!(parsed, cfg("schema = 1\n[app]\nreset_hour = 5\n"));
}

#[test]
fn schema_is_required_and_must_be_one() {
    assert!(matches!(err(""), ConfigError::Toml(_)));
    assert!(matches!(err("[app]\nreset_hour = 4"), ConfigError::Toml(_)));
    assert!(matches!(err("schema = \"1\""), ConfigError::Toml(_)));
    for bad in ["0", "2", "-1", "999"] {
        match err(&format!("schema = {bad}")) {
            ConfigError::UnsupportedSchema { found } => {
                assert_eq!(found.to_string(), bad);
            }
            other => panic!("expected UnsupportedSchema for {bad}, got {other:?}"),
        }
    }
}

#[test]
fn toml_syntax_errors_are_reported_as_toml_errors() {
    assert!(matches!(err("schema = "), ConfigError::Toml(_)));
    assert!(matches!(
        err("schema = 1\nschema = 1"),
        ConfigError::Toml(_)
    ));
    assert!(matches!(err("schema = 1\nrules = 5"), ConfigError::Toml(_)));
}

#[test]
fn unknown_fields_are_rejected_everywhere() {
    assert_unknown_field("schema = 1\nfoo = 1", "foo");
    assert_unknown_field("schema = 1\n[app]\nfoo = 1", "foo");
    assert_unknown_field(
        "schema = 1\n[app.quiet_hours]\nstart = \"22:00\"\nend = \"07:00\"\nenabled = true",
        "enabled",
    );
    assert_unknown_field(
        "schema = 1\n[groups.social]\ndomains = [\"x.com\"]\nlabel = \"Social\"",
        "label",
    );
    assert_unknown_field(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        priority = 1
        "#,
        "priority",
    );
    assert_unknown_field(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com", exe = "chrome.exe" }
        daily_limit_sec = 60
        "#,
        "exe",
    );
    assert_unknown_field(
        r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "app", exe = "chrome.exe", name = "x" }
        daily_limit_sec = 60
        "#,
        "name",
    );
}

#[test]
fn missing_required_fields_are_rejected() {
    // Rule without target.
    assert!(matches!(
        err("schema = 1\n[[rules]]\nid = \"r\"\ndaily_limit_sec = 60"),
        ConfigError::Toml(_)
    ));
    // Rule without daily limit.
    assert!(matches!(
        err("schema = 1\n[[rules]]\nid = \"r\"\ntarget = { kind = \"site\", domain = \"x.com\" }"),
        ConfigError::Toml(_)
    ));
    // Rule without id.
    assert!(matches!(
        err(
            "schema = 1\n[[rules]]\ntarget = { kind = \"site\", domain = \"x.com\" }\ndaily_limit_sec = 60"
        ),
        ConfigError::Toml(_)
    ));
    // Group without domains.
    assert!(matches!(
        err("schema = 1\n[groups.social]\nlabel = \"Social\""),
        ConfigError::Toml(_)
    ));
    // Quiet hours without start or end.
    assert!(matches!(
        err("schema = 1\n[app.quiet_hours]\nstart = \"22:00\""),
        ConfigError::Toml(_)
    ));
    assert!(matches!(
        err("schema = 1\n[app.quiet_hours]\nend = \"07:00\""),
        ConfigError::Toml(_)
    ));
}

#[test]
fn app_ranges_are_validated() {
    assert_eq!(cfg("schema = 1\n[app]\nreset_hour = 0").app.reset_hour, 0);
    assert_eq!(cfg("schema = 1\n[app]\nreset_hour = 23").app.reset_hour, 23);
    for bad in ["-1", "24", "240"] {
        match err(&format!("schema = 1\n[app]\nreset_hour = {bad}")) {
            ConfigError::InvalidResetHour { value } => assert_eq!(value.to_string(), bad),
            other => panic!("reset_hour {bad}: {other:?}"),
        }
    }

    assert_eq!(
        cfg("schema = 1\n[app]\nidle_threshold_sec = 30")
            .app
            .idle_threshold_sec,
        30
    );
    assert_eq!(
        cfg("schema = 1\n[app]\nidle_threshold_sec = 3600")
            .app
            .idle_threshold_sec,
        3600
    );
    for bad in ["0", "-5", "3601"] {
        assert!(
            matches!(
                err(&format!("schema = 1\n[app]\nidle_threshold_sec = {bad}")),
                ConfigError::InvalidIdleThreshold { .. }
            ),
            "idle_threshold_sec {bad}"
        );
    }

    for level in 0..=4 {
        assert_eq!(
            cfg(&format!("schema = 1\n[app]\nlevel = {level}"))
                .app
                .level,
            level as u8
        );
    }
    for bad in ["-1", "5", "250"] {
        match err(&format!("schema = 1\n[app]\nlevel = {bad}")) {
            ConfigError::InvalidAppLevel { value } => assert_eq!(value.to_string(), bad),
            other => panic!("app.level {bad}: {other:?}"),
        }
    }
}

#[test]
fn quiet_hours_parse_validate_and_wrap_midnight() {
    let config = cfg(r#"
        schema = 1
        [app.quiet_hours]
        start = "22:30"
        end = "07:00"
    "#);
    let quiet = config.app.quiet_hours.unwrap();
    assert_eq!(
        quiet,
        QuietHours {
            start_min: 1350,
            end_min: 420,
            max_level: 1
        }
    );

    assert!(!quiet.contains(22 * 60 + 29));
    assert!(quiet.contains(22 * 60 + 30));
    assert!(quiet.contains(23 * 60 + 59));
    assert!(quiet.contains(0));
    assert!(quiet.contains(6 * 60 + 59));
    assert!(!quiet.contains(7 * 60));
    assert!(!quiet.contains(21 * 60));

    let daytime = cfg(r#"
        schema = 1
        [app.quiet_hours]
        start = "9:00"
        end = "17:00"
        max_level = 0
    "#)
    .app
    .quiet_hours
    .unwrap();
    assert_eq!(
        daytime,
        QuietHours {
            start_min: 540,
            end_min: 1020,
            max_level: 0
        }
    );
    assert!(!daytime.contains(539));
    assert!(daytime.contains(540));
    assert!(daytime.contains(1019));
    assert!(!daytime.contains(1020));

    for (start, end) in [("00:00", "00:00"), ("12:00", "12:00"), ("23:59", "23:59")] {
        assert!(
            matches!(
                err(&format!(
                    "schema = 1\n[app.quiet_hours]\nstart = \"{start}\"\nend = \"{end}\""
                )),
                ConfigError::QuietHoursEmpty
            ),
            "{start}..{end}"
        );
    }

    let bad_times = [
        "", "24:00", "22:60", "22:3", "123:00", "abc", "22-30", "-1:00",
    ];
    for bad in bad_times {
        match err(&format!(
            "schema = 1\n[app.quiet_hours]\nstart = \"{bad}\"\nend = \"07:00\""
        )) {
            ConfigError::InvalidQuietHourTime { field, value } => {
                assert_eq!(field, "start");
                assert_eq!(value, bad);
            }
            other => panic!("start {bad:?}: {other:?}"),
        }
        match err(&format!(
            "schema = 1\n[app.quiet_hours]\nstart = \"22:00\"\nend = \"{bad}\""
        )) {
            ConfigError::InvalidQuietHourTime { field, value } => {
                assert_eq!(field, "end");
                assert_eq!(value, bad);
            }
            other => panic!("end {bad:?}: {other:?}"),
        }
    }

    for bad in ["-1", "5", "100"] {
        assert!(
            matches!(
                err(&format!(
                    "schema = 1\n[app.quiet_hours]\nstart = \"22:00\"\nend = \"07:00\"\nmax_level = {bad}"
                )),
                ConfigError::InvalidQuietMaxLevel { .. }
            ),
            "max_level {bad}"
        );
    }
    for level in 0..=4 {
        let parsed = cfg(&format!(
            "schema = 1\n[app.quiet_hours]\nstart = \"22:00\"\nend = \"07:00\"\nmax_level = {level}"
        ));
        assert_eq!(parsed.app.quiet_hours.unwrap().max_level, level);
    }
}

#[test]
fn group_validation() {
    for bad_name in ["bad name", "tab\tname", ""] {
        let toml = format!("schema = 1\n[groups.\"{bad_name}\"]\ndomains = [\"x.com\"]");
        match err(&toml) {
            ConfigError::InvalidGroupName { name } => assert_eq!(name, bad_name),
            other => panic!("group name {bad_name:?}: {other:?}"),
        }
    }

    match err("schema = 1\n[groups.empty]\ndomains = []") {
        ConfigError::EmptyGroup { group } => assert_eq!(group, "empty"),
        other => panic!("empty group: {other:?}"),
    }

    for bad in [
        "",
        "   ",
        "bad domain.com",
        "https://x.com",
        "x.com/path",
        "x..com",
        "a@b.com",
        "-x.com",
        "x.com-",
    ] {
        let toml = format!("schema = 1\n[groups.g]\ndomains = [\"{bad}\"]");
        match err(&toml) {
            ConfigError::InvalidDomain { value } => assert_eq!(value, bad, "{toml}"),
            other => panic!("bad domain {bad:?}: {other:?}"),
        }
    }
}

#[test]
fn rule_id_validation_and_duplicates() {
    for bad in ["", " ", "two words", "tab\tid"] {
        let toml = format!(
            "schema = 1\n[[rules]]\nid = \"{bad}\"\ntarget = {{ kind = \"site\", domain = \"x.com\" }}\ndaily_limit_sec = 60"
        );
        match err(&toml) {
            ConfigError::InvalidRuleId { value } => assert_eq!(value, bad),
            other => panic!("rule id {bad:?}: {other:?}"),
        }
    }
    let long_id = "a".repeat(65);
    assert!(matches!(
        err(&format!(
            "schema = 1\n[[rules]]\nid = \"{long_id}\"\ntarget = {{ kind = \"site\", domain = \"x.com\" }}\ndaily_limit_sec = 60"
        )),
        ConfigError::InvalidRuleId { .. }
    ));

    let duplicate = r#"
        schema = 1
        [[rules]]
        id = "same"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        [[rules]]
        id = "same"
        target = { kind = "site", domain = "youtube.com" }
        daily_limit_sec = 60
    "#;
    match err(duplicate) {
        ConfigError::DuplicateRuleId { id } => assert_eq!(id, "same"),
        other => panic!("duplicate id: {other:?}"),
    }
}

#[test]
fn rule_limit_level_and_ceiling_validation() {
    let rule = |extra: &str| {
        format!(
            "schema = 1\n[[rules]]\nid = \"r\"\ntarget = {{ kind = \"site\", domain = \"x.com\" }}\n{extra}"
        )
    };

    for bad in ["-1", "0", "59", "4294967296"] {
        match err(&rule(&format!("daily_limit_sec = {bad}"))) {
            ConfigError::InvalidDailyLimit { rule_id, value } => {
                assert_eq!(rule_id, "r");
                assert_eq!(value.to_string(), bad);
            }
            other => panic!("limit {bad}: {other:?}"),
        }
    }
    assert_eq!(
        cfg(&rule("daily_limit_sec = 60")).rules[0].daily_limit_sec,
        60
    );
    assert_eq!(
        cfg(&rule("daily_limit_sec = 4294967295")).rules[0].daily_limit_sec,
        u32::MAX
    );

    for bad in ["-1", "5", "100"] {
        match err(&rule(&format!("daily_limit_sec = 60\nlevel = {bad}"))) {
            ConfigError::InvalidRuleLevel { rule_id, value } => {
                assert_eq!(rule_id, "r");
                assert_eq!(value.to_string(), bad);
            }
            other => panic!("rule level {bad}: {other:?}"),
        }
    }
    for level in 0..=4 {
        let parsed = cfg(&rule(&format!("daily_limit_sec = 60\nlevel = {level}")));
        assert_eq!(parsed.rules[0].level, level);
        assert_eq!(parsed.rules[0].ceiling, level);
    }

    // Ceiling below level (explicit or inherited) and ceiling above 4.
    match err(&rule("daily_limit_sec = 60\nlevel = 2\nceiling = 1")) {
        ConfigError::InvalidRuleCeiling {
            rule_id,
            level,
            ceiling,
        } => {
            assert_eq!((rule_id.as_str(), level, ceiling), ("r", 2, 1));
        }
        other => panic!("ceiling below level: {other:?}"),
    }
    // An explicit ceiling above the (default) level is fine up to 4.
    let explicit = cfg(&rule("daily_limit_sec = 60\nceiling = 4"));
    assert_eq!((explicit.rules[0].level, explicit.rules[0].ceiling), (1, 4));
    for bad in ["-1", "0", "5", "99"] {
        assert!(
            matches!(
                err(&rule(&format!("daily_limit_sec = 60\nceiling = {bad}"))),
                ConfigError::InvalidRuleCeiling { .. }
            ),
            "ceiling {bad}"
        );
    }
    let valid = cfg(&rule("daily_limit_sec = 60\nlevel = 1\nceiling = 4"));
    assert_eq!((valid.rules[0].level, valid.rules[0].ceiling), (1, 4));

    // app.level = 4 with an explicit ceiling 4 is fine; ceiling 3 is not.
    let base = "schema = 1\n[app]\nlevel = 4\n[[rules]]\nid = \"r\"\ntarget = { kind = \"site\", domain = \"x.com\" }\ndaily_limit_sec = 60\n";
    let ok = cfg(base);
    assert_eq!((ok.rules[0].level, ok.rules[0].ceiling), (4, 4));
    let bad = err(&format!("{base}ceiling = 3"));
    assert!(matches!(
        bad,
        ConfigError::InvalidRuleCeiling {
            level: 4,
            ceiling: 3,
            ..
        }
    ));
}

#[test]
fn weekday_parsing_and_errors() {
    let all = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    for (index, day) in all.iter().enumerate() {
        let toml = format!(
            "schema = 1\n[[rules]]\nid = \"r\"\ntarget = {{ kind = \"site\", domain = \"x.com\" }}\ndaily_limit_sec = 60\nweekdays = [\"{day}\"]"
        );
        let parsed = cfg(&toml);
        for (other_index, other) in Weekday::ALL.iter().enumerate() {
            assert_eq!(
                parsed.rules[0].weekdays.contains(*other),
                index == other_index
            );
        }
    }

    // Duplicates are harmless; empty lists and bad names are rejected.
    let duplicated = cfg(r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        weekdays = ["sat", "sat"]
    "#);
    assert_eq!(
        duplicated.rules[0].weekdays,
        Weekdays::from_days(&[Weekday::Sat])
    );
    let empty = err(r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "site", domain = "x.com" }
        daily_limit_sec = 60
        weekdays = []
    "#);
    match empty {
        ConfigError::EmptyWeekdays { rule_id } => assert_eq!(rule_id, "r"),
        other => panic!("empty weekdays: {other:?}"),
    }
    for bad in ["funday", "Mon", "monday", "", "1"] {
        let toml = format!(
            "schema = 1\n[[rules]]\nid = \"r\"\ntarget = {{ kind = \"site\", domain = \"x.com\" }}\ndaily_limit_sec = 60\nweekdays = [\"{bad}\"]"
        );
        match err(&toml) {
            ConfigError::Toml(inner) => {
                assert!(
                    inner.to_string().contains("unknown variant"),
                    "{bad}: {inner}"
                );
            }
            other => panic!("weekday {bad:?}: {other:?}"),
        }
    }
}

#[test]
fn target_validation() {
    let rule_with_target = |target: &str| {
        format!("schema = 1\n[[rules]]\nid = \"r\"\ntarget = {target}\ndaily_limit_sec = 60")
    };

    // Dangling group reference.
    match err(&rule_with_target("{ kind = \"group\", name = \"social\" }")) {
        ConfigError::UnknownGroup { rule_id, group } => {
            assert_eq!((rule_id.as_str(), group.as_str()), ("r", "social"));
        }
        other => panic!("dangling group: {other:?}"),
    }

    // Group exists once defined, even if the rule is declared before it.
    let ok = cfg(r#"
        schema = 1
        [[rules]]
        id = "r"
        target = { kind = "group", name = "social" }
        daily_limit_sec = 60
        [groups.social]
        domains = ["x.com"]
    "#);
    assert_eq!(
        ok.rules[0].target,
        Target::Group {
            name: "social".into()
        }
    );

    // Bad group target fields.
    assert!(matches!(
        err(&rule_with_target("{ kind = \"group\" }")),
        ConfigError::Toml(_)
    ));
    assert!(matches!(
        err(&rule_with_target(
            "{ kind = \"group\", name = \"social\", domain = \"x.com\" }"
        )),
        ConfigError::Toml(_)
    ));

    // Bad app targets.
    for bad in ["", "   ", ".", ".."] {
        match err(&rule_with_target(&format!(
            "{{ kind = \"app\", exe = \"{bad}\" }}"
        ))) {
            ConfigError::InvalidExe { value } => assert_eq!(value, bad),
            other => panic!("exe {bad:?}: {other:?}"),
        }
    }
    match err(&rule_with_target("{ kind = \"app\", exe = \".exe\" }")) {
        ConfigError::InvalidExe { value } => assert_eq!(value, ".exe"),
        other => panic!(".exe: {other:?}"),
    }

    // Bad site targets. Single-label domains such as "localhost" are allowed
    // on purpose (no public suffix list in this crate).
    for bad in ["", "  ", "bad domain", "https://x.com", "x..com", "@handle"] {
        match err(&rule_with_target(&format!(
            "{{ kind = \"site\", domain = \"{bad}\" }}"
        ))) {
            ConfigError::InvalidDomain { value } => assert_eq!(value, bad),
            other => panic!("site domain {bad:?}: {other:?}"),
        }
    }
    assert_eq!(
        cfg(&rule_with_target(
            "{ kind = \"site\", domain = \"localhost\" }"
        ))
        .rules[0]
            .target,
        Target::Site {
            domain: "localhost".into()
        }
    );
    let normalized_site = cfg(&rule_with_target(
        "{ kind = \"site\", domain = \"WWW.X.com.\" }",
    ));
    assert_eq!(
        normalized_site.rules[0].target,
        Target::Site {
            domain: "x.com".into()
        }
    );

    // Unknown kinds, missing kinds and wrong types.
    for bad in [
        "{ kind = \"game\", name = \"chess\" }",
        "{ exe = \"discord.exe\" }",
        "{ kind = \"app\" }",
        "{ kind = \"site\" }",
        "\"x.com\"",
        "5",
    ] {
        assert!(
            matches!(err(&rule_with_target(bad)), ConfigError::Toml(_)),
            "target {bad} should be a TOML error"
        );
    }
}

#[test]
fn target_matching_normalizes_both_sides() {
    let mut groups = Groups::new();
    groups.insert(
        "social".to_string(),
        Group {
            domains: vec!["x.com".into(), "reddit.com".into()],
        },
    );

    let app = Target::App {
        exe: "Chrome.EXE".into(),
    };
    let site = Target::Site {
        domain: "WWW.X.COM.".into(),
    };
    let group = Target::Group {
        name: "social".into(),
    };
    let missing_group = Target::Group {
        name: "nope".into(),
    };

    let x_on_chrome = Observation::new(
        r"C:\Program Files\Chrome\chrome.exe",
        Some("WWW.X.com."),
        false,
    );
    assert!(app.matches(&x_on_chrome, &groups));
    assert!(site.matches(&x_on_chrome, &groups));
    assert!(group.matches(&x_on_chrome, &groups));
    assert!(!missing_group.matches(&x_on_chrome, &groups));

    // Raw, unnormalized struct literals are normalized on the fly.
    let raw_obs = Observation {
        app_exe: "CHROME.EXE".into(),
        site: Some("Reddit.COM.".into()),
        audible: false,
    };
    assert!(app.matches(&raw_obs, &groups));
    assert!(!site.matches(&raw_obs, &groups));
    assert!(group.matches(&raw_obs, &groups));

    // Exact registrable-domain match: subdomains are not equal to the domain.
    let subdomain = Observation::new("chrome.exe", Some("old.reddit.com"), false);
    assert!(!group.matches(&subdomain, &groups));
    assert!(!site.matches(&subdomain, &groups));

    // A browser app observation without a site still matches app targets only.
    let browser_only = Observation::new("chrome.exe", None, false);
    assert!(app.matches(&browser_only, &groups));
    assert!(!site.matches(&browser_only, &groups));
    assert!(!group.matches(&browser_only, &groups));

    // Non-browser apps never match site or group targets.
    let discord = Observation::new("discord.exe", None, true);
    assert!(!app.matches(&discord, &groups));
    assert!(!group.matches(&discord, &groups));
    assert!(
        Target::App {
            exe: "Discord".into()
        }
        .matches(&discord, &groups)
    );

    // Empty values never match.
    assert!(
        !Target::App { exe: "".into() }
            .matches(&Observation::new("chrome.exe", None, false), &groups)
    );
    assert!(!Target::Site { domain: "".into() }.matches(&x_on_chrome, &groups));
    let empty_obs = Observation {
        app_exe: "".into(),
        site: Some("".into()),
        audible: false,
    };
    assert!(!app.matches(&empty_obs, &groups));
    assert!(!site.matches(&empty_obs, &groups));
    assert!(!group.matches(&empty_obs, &groups));
}

#[test]
fn to_toml_string_roundtrips_default_and_example_configs() {
    for config in [cfg("schema = 1"), cfg(EXAMPLE)] {
        let text = config.to_toml_string().expect("serialize");
        assert!(
            text.starts_with(
                "# StillOnTask config (schema 1) — rewritten by the Settings window; hand edits are kept until the next GUI save.\n\n"
            ),
            "{text}"
        );
        assert_eq!(Config::from_toml_str(&text).expect("parse back"), config);
        // Deterministic output.
        assert_eq!(text, config.to_toml_string().expect("serialize again"));
        // Integer-only numeric fields: no floats are emitted.
        for line in text.lines() {
            if let Some((key, value)) = line.split_once(" = ")
                && matches!(
                    key,
                    "reset_hour"
                        | "idle_threshold_sec"
                        | "level"
                        | "max_level"
                        | "daily_limit_sec"
                        | "ceiling"
                )
            {
                value
                    .parse::<i64>()
                    .unwrap_or_else(|_| panic!("non-integer numeric value in {line:?}"));
            }
        }
    }

    let example = cfg(EXAMPLE).to_toml_string().expect("serialize");
    assert!(example.contains("schema = 1\n"));
    assert!(example.contains("[app]\nreset_hour = 4\nidle_threshold_sec = 60\nlevel = 1\n"));
    assert!(
        example.contains("[app.quiet_hours]\nstart = \"22:30\"\nend = \"07:00\"\nmax_level = 1\n")
    );
    assert!(example.contains("[groups.social]\ndomains = [\n"));
    for domain in [
        "\"x.com\"",
        "\"twitter.com\"",
        "\"reddit.com\"",
        "\"instagram.com\"",
    ] {
        assert!(example.contains(domain), "{example}");
    }
    assert!(example.contains("target = { kind = \"group\", name = \"social\" }\n"));
    assert!(example.contains("target = { kind = \"app\", exe = \"discord.exe\" }\n"));
    assert!(
        example.contains(
            "weekdays = [\"mon\", \"tue\", \"wed\", \"thu\", \"fri\", \"sat\", \"sun\"]\n"
        )
    );
}

#[test]
fn to_toml_string_omits_quiet_hours_when_none_and_keeps_all_target_kinds() {
    let config = cfg(r#"
        schema = 1
        [app]
        reset_hour = 0
        idle_threshold_sec = 3600
        level = 4
        [groups.social]
        domains = ["x.com"]
        [[rules]]
        id = "app_rule"
        target = { kind = "app", exe = "discord.exe" }
        daily_limit_sec = 61
        weekdays = ["mon", "wed", "sun"]
        level = 0
        ceiling = 4
        escalate_on_reopen = true
        enabled = false
        [[rules]]
        id = "site_rule"
        target = { kind = "site", domain = "youtube.com" }
        daily_limit_sec = 60
        level = 2
        ceiling = 3
        [[rules]]
        id = "group_rule"
        target = { kind = "group", name = "social" }
        daily_limit_sec = 2700
        enabled = false
    "#);
    let text = config.to_toml_string().expect("serialize");
    assert!(!text.contains("quiet_hours"), "{text}");
    assert!(text.contains("target = { kind = \"app\", exe = \"discord.exe\" }\n"));
    assert!(text.contains("target = { kind = \"site\", domain = \"youtube.com\" }\n"));
    assert!(text.contains("target = { kind = \"group\", name = \"social\" }\n"));
    assert!(text.contains("weekdays = [\"mon\", \"wed\", \"sun\"]\n"));
    assert!(text.contains("escalate_on_reopen = true\nenabled = false\n"));
    assert_eq!(text.matches("[[rules]]").count(), 3);
    assert_eq!(Config::from_toml_str(&text).expect("parse back"), config);
}

#[test]
fn to_toml_string_handles_quiet_hours_after_midnight_and_escaped_names() {
    let config = cfg(r#"
        schema = 1
        [app]
        reset_hour = 5
        [app.quiet_hours]
        start = "9:05"
        end = "23:59"
        max_level = 0
        [groups."team.alpha"]
        domains = ["x.com"]
        [[rules]]
        id = "weird\"id"
        target = { kind = "group", name = "team.alpha" }
        daily_limit_sec = 120
    "#);
    let text = config.to_toml_string().expect("serialize");
    assert!(
        text.contains("start = \"09:05\"\nend = \"23:59\"\nmax_level = 0\n"),
        "{text}"
    );
    assert_eq!(Config::from_toml_str(&text).expect("parse back"), config);
}

#[test]
fn to_toml_string_without_rules_or_groups_stays_minimal() {
    let config = cfg("schema = 1\n[app]\nlevel = 3\n");
    let text = config.to_toml_string().expect("serialize");
    assert!(!text.contains("[[rules]]"), "{text}");
    assert!(!text.contains("[groups."), "{text}");
    assert_eq!(Config::from_toml_str(&text).expect("parse back"), config);
}
