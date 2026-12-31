//! Typed errors for framing, protocol validation and named-pipe I/O.
//!
//! Error messages never echo untrusted payloads or domains: these values can end
//! up in diagnostics, and observation data must not leak into logs.

use std::io;

use thiserror::Error;

/// Maximum payload size of one frame, in bytes. Shared by the bridge, the native
/// host and (documented) the companion extension.
pub const MAX_FRAME_BYTES: usize = 16 * 1024;

/// Anything that can go wrong while reading, writing or decoding a frame.
#[derive(Debug, Error)]
pub enum BridgeError {
    /// Underlying stream failure. A clean end-of-stream is reported as
    /// `UnexpectedEof` by [`crate::read_frame`]; use [`crate::read_frame_or_eof`]
    /// to treat end-of-stream at a frame boundary as `Ok(None)`.
    #[error("i/o error: {0}")]
    Io(#[from] io::Error),

    /// The length prefix announced more than [`MAX_FRAME_BYTES`].
    #[error("frame length {len} exceeds the {MAX_FRAME_BYTES}-byte limit")]
    TooLarge { len: usize },

    /// The length prefix was zero; empty frames are never valid.
    #[error("frame length must not be zero")]
    BadLength,

    /// The payload was not valid UTF-8 or not valid JSON for the expected type
    /// (including unknown fields, wrong types, missing fields or unknown `kind`).
    #[error("invalid JSON payload: {0}")]
    BadJson(String),

    /// The JSON decoded, but the message violates a protocol invariant.
    #[error("invalid message: {0}")]
    InvalidMessage(#[from] MessageError),
}

/// Why a syntactically valid message was rejected.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MessageError {
    #[error("unsupported protocol version {0} (expected 1)")]
    UnsupportedVersion(u8),

    #[error("unsupported protocol field {0} (expected 1)")]
    UnsupportedProtocol(u8),

    #[error("unsupported extension identifier")]
    UnsupportedExtension,

    #[error("invalid extension version string")]
    InvalidExtensionVersion,

    #[error("invalid host version string")]
    InvalidHostVersion,

    #[error("observation must carry exactly one of domain or reason")]
    DomainReasonMismatch,

    #[error("invalid domain: {0}")]
    InvalidDomain(#[from] DomainError),

    #[error("unfocused browser must report reason not_focused")]
    UnfocusedReasonMismatch,

    #[error("focused browser must not report reason not_focused")]
    FocusedReasonMismatch,

    #[error("observation seq {seq} is not greater than previous seq {previous}")]
    SequenceNotIncreasing { previous: u64, seq: u64 },
}

/// Why a domain string failed [`crate::validate_domain`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("domain is empty")]
    Empty,

    #[error("domain exceeds 253 characters")]
    TooLong,

    #[error("domain must contain at least two labels")]
    NoDot,

    #[error("domain contains an empty label")]
    EmptyLabel,

    #[error("domain label exceeds 63 characters")]
    LabelTooLong,

    #[error("domain contains a character outside ASCII lowercase letters, digits and hyphen")]
    InvalidChar,

    #[error("domain label starts or ends with a hyphen")]
    BadHyphen,

    #[error("top-level domain label is numeric")]
    NumericTld,

    #[error("top-level domain label is shorter than two characters")]
    ShortTld,
}

/// Failures when binding, connecting or accepting a named-pipe endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PipeError {
    /// No server instance became available before the connect timeout expired,
    /// or no pipe with this name exists. The native host maps this to
    /// `status: app_not_running`.
    #[error("pipe server is not available")]
    Unavailable,

    /// `FILE_FLAG_FIRST_PIPE_INSTANCE` refused creation because the name already
    /// exists (Win32 reports this as `ERROR_ACCESS_DENIED` or `ERROR_PIPE_BUSY`).
    /// Never retry without the flag.
    #[error("pipe name already exists (first-instance check failed)")]
    AlreadyExists,

    /// The pipe name was empty, too long or contained a NUL byte.
    #[error("invalid pipe name")]
    InvalidName,

    /// The peer process failed identity verification (unexpected executable
    /// image name, different Windows session, or its identity could not be
    /// read). The connection is closed; the failure is fail-closed.
    #[error("pipe peer verification failed")]
    PeerRejected,

    /// The pipe hub was stopped (or dropped) before a client could be accepted.
    #[error("pipe hub is stopped")]
    Closed,

    /// Any other Win32 failure. `op` is a static label, `code` a Win32 error.
    #[error("pipe {op} failed (win32 error {code})")]
    Os { op: &'static str, code: u32 },
}
