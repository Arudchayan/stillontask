//! Caller authorisation from the process arguments supplied by the browser.
//!
//! Chromium-based browsers (Chrome, Edge, Brave, Chromium) launch a native
//! messaging host with `argv[1] = "chrome-extension://<extension-id>/"`, plus
//! optional switches such as `--parent-window=<decimal>`.
//!
//! Firefox launches it with `argv[1] = "<path to the host manifest>"` and
//! `argv[2] = "<add-on id>"`.
//!
//! Checking the caller against a compiled allowlist is defence in depth, not
//! authentication: any process running as this user can launch the executable
//! with any arguments. The real boundary is the per-user pipe and the browser's
//! own host-manifest lookup.

use std::fmt;

/// Pinned Chromium extension origin (`chrome-extension://<32-char id>/`). The ID
/// is the first 16 bytes of SHA-256 over the DER SubjectPublicKeyInfo in
/// `companion/scripts/extension-key.mjs`, each nibble mapped to `a`–`p`. The
/// companion manifest carries the matching public `key`, so Chrome, Edge and
/// Brave derive this same stable ID for the unpacked build (the private key is
/// not stored in this repository).
pub const PINNED_CHROMIUM_ORIGIN: &str = "chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/";

/// Compiled allowlist of Chromium-style extension origins
/// (`chrome-extension://<32-char id>/`). Must stay in sync with
/// [`PINNED_CHROMIUM_ORIGIN`] / `companion/scripts/extension-key.mjs`; the
/// companion's `scripts/check-manifest.mjs` asserts this origin literal is
/// present. Edge and Brave use the `chrome-extension://` scheme and the same
/// pinned ID. Never add a wildcard or prefix match.
pub const ALLOWED_ORIGINS: &[&str] = &[PINNED_CHROMIUM_ORIGIN];

/// Compiled allowlist of Firefox add-on IDs (passed as `argv[2]`).
///
/// Empty until a Firefox add-on ID is frozen (Firefox is not wired yet).
pub const ALLOWED_FIREFOX_EXTENSIONS: &[&str] = &[];

/// Debug-build-only environment override for unpacked extensions whose ID has
/// not been pinned yet. The value must equal the presented origin
/// (`chrome-extension://<id>/`) or Firefox add-on ID. Release builds never read
/// it: [`authorize_process_args`] compiles the lookup out entirely.
#[cfg_attr(not(debug_assertions), allow(dead_code))]
pub const DEV_ORIGIN_ENV: &str = "STILLONTASK_DEV_ORIGIN";

/// The caller after a successful allowlist check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorizedPeer {
    Chromium { id: String },
    Firefox { addon_id: String },
}

/// Why the caller was rejected. Messages never echo the untrusted argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthError {
    MissingOrigin,
    MalformedOrigin,
    NotAllowed,
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOrigin => f.write_str("missing origin argument"),
            Self::MalformedOrigin => f.write_str("malformed origin argument"),
            Self::NotAllowed => f.write_str("origin is not allowlisted"),
        }
    }
}

impl std::error::Error for AuthError {}

/// Authorises the process arguments, consulting [`DEV_ORIGIN_ENV`] only in
/// debug builds (`cfg!(debug_assertions)`). Release builds never read the
/// variable, so a stale environment cannot widen the allowlist.
pub fn authorize_process_args(args: &[String]) -> Result<AuthorizedPeer, AuthError> {
    #[cfg(debug_assertions)]
    let env_override = std::env::var(DEV_ORIGIN_ENV).ok();
    #[cfg(not(debug_assertions))]
    let env_override: Option<String> = None;
    authorize(args, env_override.as_deref())
}

/// Checks browser-supplied arguments (without `argv[0]`) against the compiled
/// allowlist, optionally plus the debug-only override.
pub fn authorize(args: &[String], env_override: Option<&str>) -> Result<AuthorizedPeer, AuthError> {
    let first = args.first().ok_or(AuthError::MissingOrigin)?;

    if let Some(rest) = first.strip_prefix("chrome-extension://") {
        // Chromium: origin first, optional --parent-window=... after it.
        let id = rest.strip_suffix('/').unwrap_or(rest);
        if !is_chromium_extension_id(id) {
            return Err(AuthError::MalformedOrigin);
        }
        let origin = format!("chrome-extension://{id}/");
        if ALLOWED_ORIGINS
            .iter()
            .any(|allowed| same_origin(allowed, &origin))
            || debug_override_matches(env_override, &origin)
        {
            return Ok(AuthorizedPeer::Chromium { id: id.to_owned() });
        }
        return Err(AuthError::NotAllowed);
    }

    // Anything that looks like a URL scheme other than chrome-extension:// is
    // never a Firefox manifest path and must not fall through to the add-on path.
    if first.contains("://") {
        return Err(AuthError::MalformedOrigin);
    }

    // Firefox: argv[1] is the host manifest path, argv[2] is the add-on ID.
    let Some(addon_id) = args.get(1) else {
        return Err(AuthError::MissingOrigin);
    };
    if !is_valid_addon_id(addon_id) {
        return Err(AuthError::MalformedOrigin);
    }
    if ALLOWED_FIREFOX_EXTENSIONS.contains(&addon_id.as_str())
        || debug_override_matches(env_override, addon_id)
    {
        return Ok(AuthorizedPeer::Firefox {
            addon_id: addon_id.clone(),
        });
    }
    Err(AuthError::NotAllowed)
}

/// Chromium extension IDs are exactly 32 characters from `a` through `p`.
fn is_chromium_extension_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_lowercase() && b <= b'p')
}

/// Firefox add-on IDs are opaque short strings (email-like or a GUID); reject
/// whitespace, control characters and path separators.
fn is_valid_addon_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_graphic() && b != b'/' && b != b'\\')
}

/// Compares origins after trimming trailing slashes; never matches prefixes.
fn same_origin(allowed: &str, presented: &str) -> bool {
    let allowed = allowed.trim_end_matches('/');
    let presented = presented.trim_end_matches('/');
    !presented.is_empty() && allowed.eq_ignore_ascii_case(presented)
}

/// Debug builds only: lets developers test an unpacked extension without
/// recompiling. Compiled out (`cfg!` is false) in release builds.
fn debug_override_matches(env_override: Option<&str>, candidate: &str) -> bool {
    if !cfg!(debug_assertions) {
        return false;
    }
    let Some(value) = env_override else {
        return false;
    };
    let value = value.trim();
    !value.is_empty() && same_origin(value, candidate)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pinned_id() -> &'static str {
        PINNED_CHROMIUM_ORIGIN
            .strip_prefix("chrome-extension://")
            .and_then(|rest| rest.strip_suffix('/'))
            .expect("pinned origin shape")
    }

    fn other_chromium_origin() -> String {
        format!("chrome-extension://{}/", "b".repeat(32))
    }

    fn to_args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn allowlists_use_canonical_shape() {
        let id = pinned_id();
        assert!(is_chromium_extension_id(id));
        assert_eq!(ALLOWED_ORIGINS, [PINNED_CHROMIUM_ORIGIN]);
        assert!(ALLOWED_ORIGINS.iter().all(|origin| {
            origin
                .strip_prefix("chrome-extension://")
                .and_then(|rest| rest.strip_suffix('/'))
                .is_some_and(is_chromium_extension_id)
        }));
        assert!(
            ALLOWED_FIREFOX_EXTENSIONS
                .iter()
                .all(|id| is_valid_addon_id(id))
        );
    }

    #[test]
    fn accepts_allowlisted_chromium_origin_with_optional_parent_window() {
        let expected = AuthorizedPeer::Chromium {
            id: pinned_id().to_owned(),
        };
        assert_eq!(
            authorize(&to_args(&[PINNED_CHROMIUM_ORIGIN]), None),
            Ok(expected.clone())
        );
        assert_eq!(
            authorize(
                &to_args(&[PINNED_CHROMIUM_ORIGIN, "--parent-window=0"]),
                None
            ),
            Ok(expected.clone())
        );
        assert_eq!(
            authorize(
                &to_args(&[PINNED_CHROMIUM_ORIGIN, "--parent-window=123456"]),
                None
            ),
            Ok(expected)
        );
    }

    #[test]
    fn rejects_unknown_or_malformed_chromium_origins() {
        let origin = PINNED_CHROMIUM_ORIGIN;
        let other = other_chromium_origin();
        assert_eq!(
            authorize(&to_args(&[&other, "--parent-window=0"]), None),
            Err(AuthError::NotAllowed)
        );
        // No prefix/loose matching: extra path, query, different scheme, bad IDs.
        for bad in [
            format!("{origin}extra/"),
            format!("{origin}?x=1"),
            format!("{origin}//"),
            format!("chrome-extension://{}/", "a".repeat(32)), // placeholder ID is not pinned
            format!("chrome-extension://{}/", pinned_id().to_uppercase()),
            "chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/".to_owned(), // 31 chars
            "chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab/".to_owned(), // 33 chars
            "chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaz/".to_owned(), // 'z' outside a-p
            "edge-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/".to_owned(),
            "chrome-extension:///".to_owned(),
        ] {
            let result = authorize(&to_args(&[&bad]), None);
            assert!(
                matches!(
                    result,
                    Err(AuthError::NotAllowed | AuthError::MalformedOrigin)
                ),
                "should reject {bad}: {result:?}"
            );
        }
        assert_eq!(authorize(&[], None), Err(AuthError::MissingOrigin));
    }

    #[test]
    fn firefox_requires_manifest_path_plus_allowlisted_addon_id() {
        // Empty compile-time list: any add-on ID is refused (defence in depth).
        let args = to_args(&[
            r"C:\Users\me\AppData\Local\StillOnTask\host.json",
            "companion@stillontask.example",
        ]);
        if ALLOWED_FIREFOX_EXTENSIONS.is_empty() {
            assert_eq!(authorize(&args, None), Err(AuthError::NotAllowed));
        }
        // A Chromium-style origin in argv[1] is never treated as a Firefox manifest path.
        let other = other_chromium_origin();
        let mixed = to_args(&[other.as_str(), pinned_id()]);
        assert_eq!(authorize(&mixed, None), Err(AuthError::NotAllowed));
        // Manifest path without an add-on ID.
        assert_eq!(
            authorize(&to_args(&[r"C:\host.json"]), None),
            Err(AuthError::MissingOrigin)
        );
        // Malformed add-on IDs.
        let bad_ids = [
            "".to_owned(),
            "has space".to_owned(),
            "a/b".to_owned(),
            "line\nbreak".to_owned(),
            "x".repeat(129),
        ];
        for bad in &bad_ids {
            assert_eq!(
                authorize(&to_args(&[r"C:\host.json", bad]), None),
                Err(AuthError::MalformedOrigin),
                "for {bad:?}"
            );
        }
    }

    #[test]
    fn debug_override_matches_exact_origin_only() {
        let other = other_chromium_origin();
        let args = to_args(&[&other]);
        let allowed = authorize(&args, Some(&other));
        if cfg!(debug_assertions) {
            assert_eq!(allowed, Ok(AuthorizedPeer::Chromium { id: "b".repeat(32) }));
            // Surrounding whitespace and a missing trailing slash are tolerated.
            assert!(
                authorize(&args, Some(&format!("  {}  ", other.trim_end_matches('/')))).is_ok()
            );
            // A different origin in the env var never authorises.
            assert_eq!(
                authorize(&args, Some(PINNED_CHROMIUM_ORIGIN)),
                Err(AuthError::NotAllowed)
            );
            assert_eq!(authorize(&args, Some("")), Err(AuthError::NotAllowed));
            // Prefix/suffix tricks do not pass.
            assert_eq!(
                authorize(
                    &args,
                    Some(&format!("{}extra", other.trim_end_matches('/')))
                ),
                Err(AuthError::NotAllowed)
            );
            assert_eq!(
                authorize(
                    &args,
                    Some("chrome-extension://cccccccccccccccccccccccccccccccc/")
                ),
                Err(AuthError::NotAllowed)
            );
        } else {
            assert_eq!(allowed, Err(AuthError::NotAllowed));
        }
    }

    #[test]
    fn debug_override_never_authorizes_other_origins() {
        let other = other_chromium_origin();
        assert_eq!(
            authorize(&to_args(&[&other]), Some(PINNED_CHROMIUM_ORIGIN)),
            Err(AuthError::NotAllowed)
        );
    }
}
