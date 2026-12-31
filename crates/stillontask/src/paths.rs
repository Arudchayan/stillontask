//! Per-user file locations and the first-run default configuration.
//!
//! Everything lives under `%LOCALAPPDATA%\StillOnTask\`: `config.toml` holds
//! the TOML rules and `data\` holds the encrypted store. Path construction and
//! config creation take explicit arguments so they stay pure and testable.

use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use sot_core::{AppConfig, CONFIG_SCHEMA, Config, ConfigError};

/// Directory name under `%LOCALAPPDATA%`.
pub const APP_DIR_NAME: &str = "StillOnTask";
/// Config file name inside the app directory.
pub const CONFIG_FILE_NAME: &str = "config.toml";
/// Encrypted store directory name inside the app directory.
pub const DATA_DIR_NAME: &str = "data";

/// Concise first-run configuration (schema 1): 30 min/day social and a 45 min
/// YouTube coach rule. `config::tests` keeps this valid for `Config`.
pub const DEFAULT_CONFIG_TOML: &str = r#"# StillOnTask configuration (schema 1).
# Edit this file, then choose "Reload config" from the tray menu.
# Limits are in seconds: 1800 = 30 min, 2700 = 45 min.
# Weekdays: mon tue wed thu fri sat sun.

schema = 1

[app]
reset_hour = 4
idle_threshold_sec = 60
level = 1

[groups.social]
domains = ["x.com", "twitter.com"]

[groups.video]
domains = ["youtube.com"]

[[rules]]
id = "social-30"
target = { kind = "group", name = "social" }
daily_limit_sec = 1800
weekdays = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
level = 1
ceiling = 2
escalate_on_reopen = true

[[rules]]
id = "video-45"
target = { kind = "group", name = "video" }
daily_limit_sec = 2700
level = 2
"#;

/// All paths the tray process uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    /// `%LOCALAPPDATA%\StillOnTask`
    pub root: PathBuf,
    /// `%LOCALAPPDATA%\StillOnTask\config.toml`
    pub config: PathBuf,
    /// `%LOCALAPPDATA%\StillOnTask\data`
    pub data_dir: PathBuf,
}

impl AppPaths {
    /// Builds every path below `root` (normally `%LOCALAPPDATA%\StillOnTask`).
    pub fn under(root: PathBuf) -> Self {
        Self {
            config: root.join(CONFIG_FILE_NAME),
            data_dir: root.join(DATA_DIR_NAME),
            root,
        }
    }

    /// Builds the paths for a given local-app-data directory (pure).
    pub fn from_local_app_data(local_app_data: &Path) -> Self {
        Self::under(local_app_data.join(APP_DIR_NAME))
    }

    /// Resolves the real per-user locations from `LOCALAPPDATA`.
    pub fn from_env() -> Result<Self, String> {
        let base = std::env::var_os("LOCALAPPDATA")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .ok_or_else(|| "LOCALAPPDATA is not set".to_owned())?;
        Ok(Self::from_local_app_data(&base))
    }
}

/// Why loading `config.toml` failed.
///
/// Log lines must never contain config text (TOML errors quote the offending
/// line, which can include domains or group names), so only the short `label`
/// and an optional 1-based source position are exposed for diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigLoadError {
    /// Short label such as `"config invalid"`.
    pub label: &'static str,
    /// 1-based line of a TOML error, when the parser reported a span.
    pub line: Option<usize>,
    /// 1-based column of a TOML error, when the parser reported a span.
    pub column: Option<usize>,
}

impl ConfigLoadError {
    /// Code-only diagnostic summary: label plus optional `line`/`col`.
    pub fn log_summary(&self) -> String {
        match (self.line, self.column) {
            (Some(line), Some(column)) => format!("{} (line {line}, col {column})", self.label),
            (Some(line), None) => format!("{} (line {line})", self.label),
            _ => self.label.to_owned(),
        }
    }
}

/// 1-based line and column of a TOML parse error inside `input`.
fn toml_error_position(input: &str, err: &ConfigError) -> Option<(usize, usize)> {
    let ConfigError::Toml(toml_err) = err else {
        return None;
    };
    let span = toml_err.span()?;
    let prefix = input.get(..span.start.min(input.len()))?;
    let line = prefix.bytes().filter(|&byte| byte == b'\n').count() + 1;
    let line_start = prefix.rfind('\n').map_or(0, |index| index + 1);
    let column = prefix[line_start..].chars().count() + 1;
    Some((line, column))
}

/// Reads and validates the config file at `path`.
pub fn load_config(path: &Path) -> Result<Config, ConfigLoadError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Err(ConfigLoadError {
                label: "config missing",
                line: None,
                column: None,
            });
        }
        Err(_) => {
            return Err(ConfigLoadError {
                label: "config unreadable",
                line: None,
                column: None,
            });
        }
    };
    Config::from_toml_str(&text).map_err(|err| {
        let position = toml_error_position(&text, &err);
        ConfigLoadError {
            label: "config invalid",
            line: position.map(|(line, _)| line),
            column: position.map(|(_, column)| column),
        }
    })
}

/// The built-in default rules. Never fails: an (impossible) parse error falls
/// back to an empty config so startup can always proceed.
pub fn default_config() -> Config {
    Config::from_toml_str(DEFAULT_CONFIG_TOML).unwrap_or_else(|_| Config {
        schema: CONFIG_SCHEMA,
        app: AppConfig::default(),
        groups: Default::default(),
        rules: Vec::new(),
    })
}

/// Writes the default config when `paths.config` does not exist yet. Returns
/// whether a file was created; an existing config is never overwritten.
pub fn ensure_default_config(paths: &AppPaths) -> Result<bool, String> {
    match fs::metadata(&paths.config) {
        Ok(_) => return Ok(false),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(format!("config metadata: {err}")),
    }
    fs::create_dir_all(&paths.root)
        .map_err(|err| format!("create {}: {err}", paths.root.display()))?;
    let mut file = match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&paths.config)
    {
        Ok(file) => file,
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => return Ok(false),
        Err(err) => return Err(format!("create {}: {err}", paths.config.display())),
    };
    file.write_all(DEFAULT_CONFIG_TOML.as_bytes())
        .map_err(|err| format!("write {}: {err}", paths.config.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sot_core::{Target, Weekdays};

    #[test]
    fn default_config_parses_and_has_the_expected_rules() {
        let config = Config::from_toml_str(DEFAULT_CONFIG_TOML).expect("default TOML is valid");
        assert_eq!(config.rules.len(), 2);

        let social = &config.rules[0];
        assert_eq!(social.id, "social-30");
        assert_eq!(
            social.target,
            Target::Group {
                name: "social".into()
            }
        );
        assert_eq!(social.daily_limit_sec, 1800);
        assert_eq!(social.weekdays, Weekdays::ALL);
        assert_eq!(social.level, 1);
        assert_eq!(social.ceiling, 2);
        assert!(social.escalate_on_reopen);
        assert!(social.enabled);
        assert_eq!(config.groups["social"].domains, ["x.com", "twitter.com"]);

        let video = &config.rules[1];
        assert_eq!(video.id, "video-45");
        assert_eq!(
            video.target,
            Target::Group {
                name: "video".into()
            }
        );
        assert_eq!(video.daily_limit_sec, 2700);
        assert_eq!(video.level, 2);
        assert_eq!(video.weekdays, Weekdays::ALL);
        assert!(!video.escalate_on_reopen);

        // The runtime fallback is the same validated document.
        assert_eq!(default_config(), config);
    }

    #[test]
    fn paths_live_under_local_app_data() {
        let base = Path::new(r"C:\Users\Ada\AppData\Local");
        let paths = AppPaths::from_local_app_data(base);
        assert_eq!(paths.root, base.join("StillOnTask"));
        assert_eq!(paths.config, base.join("StillOnTask").join("config.toml"));
        assert_eq!(paths.data_dir, base.join("StillOnTask").join("data"));
        assert_eq!(
            AppPaths::under(base.join("StillOnTask")),
            AppPaths {
                root: base.join("StillOnTask"),
                config: base.join("StillOnTask").join("config.toml"),
                data_dir: base.join("StillOnTask").join("data"),
            }
        );
    }

    #[test]
    fn ensure_default_config_creates_once_and_never_overwrites() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = AppPaths::from_local_app_data(dir.path());
        assert!(!paths.root.exists());

        assert!(ensure_default_config(&paths).expect("create"));
        assert_eq!(
            fs::read_to_string(&paths.config).expect("read"),
            DEFAULT_CONFIG_TOML
        );

        let custom = "schema = 1\n";
        fs::write(&paths.config, custom).expect("overwrite in test");
        assert!(!ensure_default_config(&paths).expect("second call"));
        assert_eq!(fs::read_to_string(&paths.config).expect("read"), custom);
    }

    #[test]
    fn load_config_reports_short_labels() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = AppPaths::from_local_app_data(dir.path());

        let missing = load_config(&paths.config).expect_err("missing");
        assert_eq!(missing.label, "config missing");
        assert_eq!(missing.log_summary(), "config missing");

        fs::create_dir_all(&paths.root).expect("mkdir");
        fs::write(&paths.config, "schema = 1\n[[rules]]\nid = \"x\"\n").expect("write");
        let invalid = load_config(&paths.config).expect_err("invalid");
        assert_eq!(invalid.label, "config invalid");
        let summary = invalid.log_summary();
        assert!(summary.starts_with("config invalid"), "{summary}");
        assert!(!summary.contains("rules"), "{summary}");

        fs::write(&paths.config, DEFAULT_CONFIG_TOML).expect("write");
        let loaded = load_config(&paths.config).expect("valid");
        assert_eq!(loaded, default_config());
    }

    #[test]
    fn config_error_summary_has_position_but_no_config_text() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = AppPaths::from_local_app_data(dir.path());
        fs::create_dir_all(&paths.root).expect("mkdir");
        // Type error on line 3: the TOML detail quotes the line containing x.com.
        fs::write(
            &paths.config,
            "schema = 1\n[groups.social]\ndomains = \"x.com\"\n",
        )
        .expect("write");

        let err = load_config(&paths.config).expect_err("invalid");
        assert_eq!(err.label, "config invalid");
        assert_eq!(err.line, Some(3));
        assert!(err.column.is_some(), "{err:?}");
        let summary = err.log_summary();
        assert!(
            summary.starts_with("config invalid (line 3, col "),
            "{summary}"
        );
        assert!(!summary.contains("x.com"), "{summary}");
        assert!(!summary.contains("social"), "{summary}");
        assert!(!summary.contains("domains"), "{summary}");
    }
}
