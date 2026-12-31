//! Normalized foreground observations.
//!
//! The platform layer and the browser companion hand over plain strings. The
//! helpers here reduce them to canonical keys so matching never depends on
//! case, path noise, `www.` prefixes or trailing dots.

/// One foreground sample.
///
/// `app_exe` is the lowercase executable basename (`chrome.exe`). `site` is
/// the registrable domain already reduced by the companion (`x.com`), or
/// `None` when the foreground app is not a browser tab or the companion has
/// nothing fresh. `audible` is carried for the platform and future passive
/// media rules; the alpha engine counts active seconds regardless of it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Observation {
    /// Normalized lowercase basename of the foreground executable.
    pub app_exe: String,
    /// Normalized registrable domain, when a fresh companion snapshot exists.
    pub site: Option<String>,
    /// Whether the companion reports audio playing for the current tab.
    pub audible: bool,
}

impl Observation {
    /// Creates a normalized observation.
    ///
    /// ```
    /// use sot_core::Observation;
    ///
    /// let obs = Observation::new(r"C:\Program Files\Google\Chrome\chrome.EXE", Some("WWW.X.com."), true);
    /// assert_eq!(obs.app_exe, "chrome.exe");
    /// assert_eq!(obs.site.as_deref(), Some("x.com"));
    /// ```
    ///
    /// An empty site after normalization becomes `None`.
    pub fn new(app_exe: impl AsRef<str>, site: Option<&str>, audible: bool) -> Self {
        let app_exe = normalize_exe(app_exe.as_ref());
        let site = site.map(normalize_domain).filter(|s| !s.is_empty());
        Self {
            app_exe,
            site,
            audible,
        }
    }
}

/// Reduces an executable name or path to a canonical lowercase basename.
///
/// The value is trimmed, anything before the last `\` or `/` is dropped,
/// trailing dots are removed, ASCII letters are lowercased, and a bare name
/// without an extension gets `.exe` appended (`discord` becomes `discord.exe`).
/// Empty or dot-only input yields an empty string.
///
/// ```
/// use sot_core::normalize_exe;
///
/// assert_eq!(normalize_exe(r"C:\Apps\Discord.EXE"), "discord.exe");
/// assert_eq!(normalize_exe("  Notepad "), "notepad.exe");
/// assert_eq!(normalize_exe(""), "");
/// ```
pub fn normalize_exe(input: &str) -> String {
    let base = input.rsplit(['\\', '/']).next().unwrap_or(input);
    let trimmed = base.trim().trim_end_matches(['.', ' ']).trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.is_empty() {
        String::new()
    } else if lower.contains('.') {
        lower
    } else {
        format!("{lower}.exe")
    }
}

/// Reduces a domain to a canonical lowercase form.
///
/// Surrounding whitespace and dots are trimmed, ASCII letters are lowercased,
/// and one leading `www.` is removed. The helper is deliberately simple: it
/// does not consult a public suffix list and does not touch subdomains. The
/// companion is responsible for reducing URLs to registrable domains.
///
/// ```
/// use sot_core::normalize_domain;
///
/// assert_eq!(normalize_domain("  WWW.Example.COM. "), "example.com");
/// assert_eq!(normalize_domain("news.ycombinator.com"), "news.ycombinator.com");
/// ```
pub fn normalize_domain(input: &str) -> String {
    let trimmed = input.trim().trim_matches('.').to_ascii_lowercase();
    let without_www = trimmed.strip_prefix("www.").unwrap_or(&trimmed);
    without_www.trim_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exe_normalization() {
        assert_eq!(
            normalize_exe(r"C:\Program Files\Discord\Discord.EXE"),
            "discord.exe"
        );
        assert_eq!(normalize_exe(r"  /usr/bin/firefox  "), "firefox.exe");
        assert_eq!(normalize_exe("discord"), "discord.exe");
        assert_eq!(normalize_exe("discord.exe."), "discord.exe");
        assert_eq!(normalize_exe("discord.exe . "), "discord.exe");
        assert_eq!(normalize_exe("My.Tool"), "my.tool");
        assert_eq!(normalize_exe(""), "");
        assert_eq!(normalize_exe("   "), "");
        assert_eq!(normalize_exe(r"C:\directory\"), "");
        assert_eq!(normalize_exe("..."), "");
        // Only ASCII letters are folded; other Unicode characters are preserved.
        assert_eq!(normalize_exe("ÉXAMPLE"), "Éxample.exe");
    }

    #[test]
    fn domain_normalization() {
        assert_eq!(normalize_domain("  WWW.X.COM. "), "x.com");
        assert_eq!(normalize_domain("x.com..."), "x.com");
        assert_eq!(normalize_domain("WWW.Example.co.uk"), "example.co.uk");
        assert_eq!(normalize_domain("www.www.x.com"), "www.x.com");
        assert_eq!(normalize_domain("www."), "www");
        assert_eq!(normalize_domain("..www.x.com.."), "x.com");
        assert_eq!(
            normalize_domain("news.ycombinator.com"),
            "news.ycombinator.com"
        );
        assert_eq!(normalize_domain(""), "");
        assert_eq!(normalize_domain("   "), "");
        assert_eq!(normalize_domain("..."), "");
    }

    #[test]
    fn observation_new_normalizes_and_clears_empty_site() {
        let obs = Observation::new(r"C:\x\CHROME.EXE", Some(" WWW.Reddit.com. "), false);
        assert_eq!(obs.app_exe, "chrome.exe");
        assert_eq!(obs.site.as_deref(), Some("reddit.com"));
        assert!(!obs.audible);
        assert_eq!(Observation::new("chrome.exe", Some("  "), false).site, None);
        assert_eq!(Observation::new("chrome.exe", None, true).site, None);
        assert_eq!(Observation::new("chrome", None, true).app_exe, "chrome.exe");
    }
}
