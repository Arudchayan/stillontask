//! Shared bridge for the StillOnTask companion path:
//!
//! ```text
//! companion extension ──stdio native messaging──▶ stillontask-nm.exe ──named pipe──▶ StillOnTask tray (later)
//! ```
//!
//! This crate owns protocol v1 (framing, message types, validation), the
//! per-user pipe name and the Windows named-pipe transport. It is a plain
//! synchronous library: no async runtime, no database, no network, no UI.
//!
//! * [`frame`] — 4-byte little-endian length prefix + UTF-8 JSON, 16 KiB cap
//! * [`protocol`] — `Hello` / `Observation` / `HelloAck` / `Status` and validation
//! * [`domain`] — [`validate_domain`] shape checks for reported domains
//! * [`pipe`] — Windows named-pipe client/server, multi-client [`PipeHub`],
//!   current-user-only DACL and peer image/session verification (not available
//!   on other targets)

pub mod domain;
pub mod error;
pub mod frame;
pub mod protocol;

#[cfg(windows)]
pub mod pipe;

pub use domain::validate_domain;
pub use error::{BridgeError, DomainError, MAX_FRAME_BYTES, MessageError, PipeError};
pub use frame::{
    LENGTH_PREFIX_BYTES, parse_json, read_frame, read_frame_or_eof, read_json_frame, to_json,
    write_frame, write_json_frame,
};
pub use protocol::{
    ClientMessage, EXTENSION_ID, Hello, HelloAck, HostMessage, MAX_VERSION_LEN, Observation,
    PROTOCOL_VERSION, Reason, SeqGuard, Status, StatusCode,
};

#[cfg(windows)]
pub use pipe::{PeerPolicy, PipeClient, PipeHub, PipeServer, VerifiedClient};

/// Prefix shared by every StillOnTask named pipe.
pub const PIPE_PREFIX: &str = r"\\.\pipe\StillOnTask.";

/// Longest SID string Windows produces for a valid account SID (15 sub-authorities).
const MAX_SID_CHARS: usize = 184;

/// Returns the per-user pipe name `\\.\pipe\StillOnTask.<SID>`.
///
/// `sid` is trusted OS input (the current token's user SID, e.g.
/// `S-1-5-21-3623811015-3361044348-30300820-1013`). The helper panics on an
/// empty, over-long or syntactically impossible SID so a malformed value can
/// never smuggle path separators into the pipe namespace.
pub fn pipe_name_for(sid: &str) -> String {
    assert!(
        !sid.is_empty()
            && sid.len() <= MAX_SID_CHARS
            && sid.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
        "invalid SID for pipe name"
    );
    format!("{PIPE_PREFIX}{sid}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipe_name_uses_per_user_sid() {
        let sid = "S-1-5-21-3623811015-3361044348-30300820-1013";
        assert_eq!(
            pipe_name_for(sid),
            r"\\.\pipe\StillOnTask.S-1-5-21-3623811015-3361044348-30300820-1013"
        );
        assert_eq!(pipe_name_for("S-1-5-18"), r"\\.\pipe\StillOnTask.S-1-5-18");
    }

    #[test]
    fn pipe_name_accepts_maximum_length_sid() {
        // 15 sub-authorities of 10 digits plus separators stays within 184 chars.
        let sid = format!("S-1-5-21{}", "-1234567890".repeat(14));
        assert!(sid.len() <= MAX_SID_CHARS);
        let name = pipe_name_for(&sid);
        assert!(name.starts_with(PIPE_PREFIX));
        assert!(name.len() < 256, "named pipes allow at most 256 characters");
    }

    #[test]
    #[should_panic(expected = "invalid SID")]
    fn pipe_name_rejects_empty_sid() {
        let _ = pipe_name_for("");
    }

    #[test]
    #[should_panic(expected = "invalid SID")]
    fn pipe_name_rejects_path_separators() {
        let _ = pipe_name_for(r"S-1-5-21\..\evil");
    }

    #[test]
    #[should_panic(expected = "invalid SID")]
    fn pipe_name_rejects_overlong_sid() {
        let _ = pipe_name_for(&"S".repeat(MAX_SID_CHARS + 1));
    }
}
