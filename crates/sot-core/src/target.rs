//! Rule targets and their matching against observations.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::observation::{Observation, normalize_domain, normalize_exe};

/// A named set of registrable domains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// Normalized, deduplicated domains in the group.
    pub domains: Vec<String>,
}

/// Group lookup table keyed by group name, as stored in [`crate::Config`].
pub type Groups = BTreeMap<String, Group>;

/// What a rule watches.
///
/// TOML form (internally tagged, unknown keys rejected):
///
/// ```toml
/// target = { kind = "app", exe = "discord.exe" }
/// target = { kind = "site", domain = "youtube.com" }
/// target = { kind = "group", name = "social" }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Target {
    /// Matches a foreground executable by normalized basename.
    App {
        /// Executable basename such as `discord.exe`.
        exe: String,
    },
    /// Matches a registrable domain reported by the companion.
    Site {
        /// Domain such as `youtube.com`.
        domain: String,
    },
    /// Matches any domain listed in the named group.
    Group {
        /// Name of an entry in [`crate::Config::groups`].
        name: String,
    },
}

impl Target {
    /// Returns true when `observation` matches this target.
    ///
    /// Matching is case-insensitive, ignores `www.`, trailing dots and exe
    /// paths, and normalizes both sides on the fly. A site observation still
    /// matches an [`Target::App`] target through its foreground `app_exe`, so
    /// browser app rules count every second hosted by that browser.
    ///
    /// ```
    /// use sot_core::{Group, Groups, Observation, Target};
    ///
    /// let mut groups = Groups::new();
    /// groups.insert("social".into(), Group { domains: vec!["x.com".into()] });
    /// let obs = Observation::new("chrome.exe", Some("WWW.X.com."), false);
    ///
    /// assert!(Target::App { exe: "Chrome.EXE".into() }.matches(&obs, &groups));
    /// assert!(Target::Site { domain: "x.com".into() }.matches(&obs, &groups));
    /// assert!(Target::Group { name: "social".into() }.matches(&obs, &groups));
    /// assert!(!Target::Site { domain: "youtube.com".into() }.matches(&obs, &groups));
    /// ```
    pub fn matches(&self, observation: &Observation, groups: &Groups) -> bool {
        match self {
            Target::App { exe } => {
                let wanted = normalize_exe(exe);
                !wanted.is_empty() && normalize_exe(&observation.app_exe) == wanted
            }
            Target::Site { domain } => {
                let wanted = normalize_domain(domain);
                !wanted.is_empty()
                    && normalized_site(observation).as_deref() == Some(wanted.as_str())
            }
            Target::Group { name } => match (groups.get(name), normalized_site(observation)) {
                (Some(group), Some(site)) => group
                    .domains
                    .iter()
                    .any(|domain| normalize_domain(domain) == site),
                _ => false,
            },
        }
    }
}

fn normalized_site(observation: &Observation) -> Option<String> {
    observation
        .site
        .as_deref()
        .map(normalize_domain)
        .filter(|site| !site.is_empty())
}
