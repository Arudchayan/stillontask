//! Protocol v1 message types for the companion extension ↔ native host ↔ tray path.
//!
//! Extension → host (and host → tray over the pipe):
//!   * first frame: `Hello { v: 1, kind: "hello", extension: "companion", version, protocol: 1 }`
//!   * then:        `Observation { v: 1, kind: "observation", seq, ts_ms, domain, reason, audible, focused }`
//!
//! Host → extension (and tray → host over the pipe):
//!   * `HelloAck { v: 1, kind: "hello_ack", protocol: 1, host_version }`
//!   * `Status { v: 1, kind: "status", code: "app_not_running" | "host_error" }`
//!
//! Every struct denies unknown fields. JSON that does not match the schema
//! (unknown `kind`, unknown field, wrong type, missing field) is a
//! `BridgeError::BadJson`; JSON that matches the schema but breaks a semantic
//! invariant is a `BridgeError::InvalidMessage`.
//!
//! Privacy invariants enforced here: observations carry no URL, path, title or
//! tab identifier, only a registrable domain or a coded reason.

use std::io::{Read, Write};

use serde::{Deserialize, Serialize};

use crate::domain::validate_domain;
use crate::error::{BridgeError, MessageError};
use crate::frame::{parse_json, read_frame, read_frame_or_eof, to_json, write_frame};

/// Protocol version carried in every message (`v` and `protocol`).
pub const PROTOCOL_VERSION: u8 = 1;
/// The only extension identifier accepted in `Hello.extension`.
pub const EXTENSION_ID: &str = "companion";
/// Maximum length of version strings (`Hello.version`, `HelloAck.host_version`).
pub const MAX_VERSION_LEN: usize = 64;

fn validate_version_str(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_VERSION_LEN
        && value.bytes().all(|b| b.is_ascii_graphic())
}

/// Messages sent by the companion extension (relayed verbatim by the native host).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum ClientMessage {
    #[serde(rename = "hello")]
    Hello(Hello),
    #[serde(rename = "observation")]
    Observation(Observation),
}

/// First frame of every connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hello {
    pub v: u8,
    pub extension: String,
    pub version: String,
    pub protocol: u8,
}

/// Why no domain is reported. Serialized in `snake_case`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    NotFocused,
    Incognito,
    Restricted,
    Intranet,
    Ignored,
    NoTab,
}

impl Reason {
    /// Canonical wire string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotFocused => "not_focused",
            Self::Incognito => "incognito",
            Self::Restricted => "restricted",
            Self::Intranet => "intranet",
            Self::Ignored => "ignored",
            Self::NoTab => "no_tab",
        }
    }
}

/// A full observation snapshot. Sent only when it changed, or as a heartbeat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub v: u8,
    /// Strictly increasing per connection; enforced by [`SeqGuard`].
    pub seq: u64,
    /// Wall-clock milliseconds at the extension; diagnostic only.
    pub ts_ms: u64,
    /// Registrable domain, present only when `reason` is `None`.
    pub domain: Option<String>,
    /// Coded reason, present only when `domain` is `None`.
    pub reason: Option<Reason>,
    pub audible: bool,
    pub focused: bool,
}

/// Messages sent towards the companion extension.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum HostMessage {
    #[serde(rename = "hello_ack")]
    HelloAck(HelloAck),
    #[serde(rename = "status")]
    Status(Status),
}

/// Reply from the tray (relayed by the host) confirming the pipe connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelloAck {
    pub v: u8,
    pub protocol: u8,
    pub host_version: String,
}

/// Coded status. The native host itself only originates `app_not_running`
/// (pipe unavailable) and `host_error` (invalid input / relay failure).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub v: u8,
    pub code: StatusCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusCode {
    AppNotRunning,
    HostError,
}

impl StatusCode {
    /// Canonical wire string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AppNotRunning => "app_not_running",
            Self::HostError => "host_error",
        }
    }
}

impl Hello {
    /// Creates a valid v1 hello for the companion extension.
    pub fn new(version: impl Into<String>) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            extension: EXTENSION_ID.to_owned(),
            version: version.into(),
            protocol: PROTOCOL_VERSION,
        }
    }

    pub fn validate(&self) -> Result<(), MessageError> {
        if self.v != PROTOCOL_VERSION {
            return Err(MessageError::UnsupportedVersion(self.v));
        }
        if self.protocol != PROTOCOL_VERSION {
            return Err(MessageError::UnsupportedProtocol(self.protocol));
        }
        if self.extension != EXTENSION_ID {
            return Err(MessageError::UnsupportedExtension);
        }
        if !validate_version_str(&self.version) {
            return Err(MessageError::InvalidExtensionVersion);
        }
        Ok(())
    }
}

impl Observation {
    /// Validates the message invariants:
    /// * `v == 1`;
    /// * exactly one of `domain` / `reason` is present;
    /// * a domain passes [`validate_domain`];
    /// * `focused == false` implies `reason == Some(NotFocused)`, and
    ///   `reason == Some(NotFocused)` implies `focused == false`.
    pub fn validate(&self) -> Result<(), MessageError> {
        if self.v != PROTOCOL_VERSION {
            return Err(MessageError::UnsupportedVersion(self.v));
        }
        match (&self.domain, self.reason) {
            (Some(domain), None) => {
                validate_domain(domain)?;
                if !self.focused {
                    return Err(MessageError::UnfocusedReasonMismatch);
                }
            }
            (None, Some(reason)) => match (self.focused, reason) {
                (false, Reason::NotFocused) => {}
                (false, _) => return Err(MessageError::UnfocusedReasonMismatch),
                (true, Reason::NotFocused) => return Err(MessageError::FocusedReasonMismatch),
                (true, _) => {}
            },
            (Some(_), Some(_)) | (None, None) => return Err(MessageError::DomainReasonMismatch),
        }
        Ok(())
    }
}

impl HelloAck {
    pub fn new(host_version: impl Into<String>) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            protocol: PROTOCOL_VERSION,
            host_version: host_version.into(),
        }
    }

    pub fn validate(&self) -> Result<(), MessageError> {
        if self.v != PROTOCOL_VERSION {
            return Err(MessageError::UnsupportedVersion(self.v));
        }
        if self.protocol != PROTOCOL_VERSION {
            return Err(MessageError::UnsupportedProtocol(self.protocol));
        }
        if !validate_version_str(&self.host_version) {
            return Err(MessageError::InvalidHostVersion);
        }
        Ok(())
    }
}

impl Status {
    pub fn new(code: StatusCode) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            code,
        }
    }

    pub fn validate(&self) -> Result<(), MessageError> {
        if self.v != PROTOCOL_VERSION {
            return Err(MessageError::UnsupportedVersion(self.v));
        }
        Ok(())
    }
}

impl ClientMessage {
    /// Validates the message semantics. Call after constructing by hand.
    pub fn validate(&self) -> Result<(), MessageError> {
        match self {
            Self::Hello(hello) => hello.validate(),
            Self::Observation(observation) => observation.validate(),
        }
    }

    /// Decodes a JSON payload and validates it.
    pub fn from_json_bytes(payload: &[u8]) -> Result<Self, BridgeError> {
        let message: Self = parse_json(payload)?;
        message.validate()?;
        Ok(message)
    }

    /// Validates then encodes as compact JSON.
    pub fn to_json_bytes(&self) -> Result<Vec<u8>, BridgeError> {
        self.validate()?;
        to_json(self)
    }

    /// Reads and validates one frame.
    pub fn read_from<R: Read>(reader: &mut R) -> Result<Self, BridgeError> {
        Self::from_json_bytes(&read_frame(reader)?)
    }

    /// Reads and validates one frame, returning `Ok(None)` on clean EOF.
    pub fn read_from_or_eof<R: Read>(reader: &mut R) -> Result<Option<Self>, BridgeError> {
        match read_frame_or_eof(reader)? {
            Some(payload) => Ok(Some(Self::from_json_bytes(&payload)?)),
            None => Ok(None),
        }
    }

    /// Validates and writes one framed message.
    pub fn write_to<W: Write>(&self, writer: &mut W) -> Result<(), BridgeError> {
        write_frame(writer, &self.to_json_bytes()?)
    }
}

impl HostMessage {
    /// Validates the message semantics. Call after constructing by hand.
    pub fn validate(&self) -> Result<(), MessageError> {
        match self {
            Self::HelloAck(ack) => ack.validate(),
            Self::Status(status) => status.validate(),
        }
    }

    /// Decodes a JSON payload and validates it.
    pub fn from_json_bytes(payload: &[u8]) -> Result<Self, BridgeError> {
        let message: Self = parse_json(payload)?;
        message.validate()?;
        Ok(message)
    }

    /// Validates then encodes as compact JSON.
    pub fn to_json_bytes(&self) -> Result<Vec<u8>, BridgeError> {
        self.validate()?;
        to_json(self)
    }

    /// Reads and validates one frame.
    pub fn read_from<R: Read>(reader: &mut R) -> Result<Self, BridgeError> {
        Self::from_json_bytes(&read_frame(reader)?)
    }

    /// Reads and validates one frame, returning `Ok(None)` on clean EOF.
    pub fn read_from_or_eof<R: Read>(reader: &mut R) -> Result<Option<Self>, BridgeError> {
        match read_frame_or_eof(reader)? {
            Some(payload) => Ok(Some(Self::from_json_bytes(&payload)?)),
            None => Ok(None),
        }
    }

    /// Validates and writes one framed message.
    pub fn write_to<W: Write>(&self, writer: &mut W) -> Result<(), BridgeError> {
        write_frame(writer, &self.to_json_bytes()?)
    }
}

/// Enforces strictly increasing `seq` within one connection.
#[derive(Debug, Default, Clone, Copy)]
pub struct SeqGuard {
    last: Option<u64>,
}

impl SeqGuard {
    pub fn new() -> Self {
        Self::default()
    }

    /// Last accepted sequence number, if any.
    pub fn last(&self) -> Option<u64> {
        self.last
    }

    /// Accepts `seq` only if it is greater than every previously accepted value.
    pub fn accept(&mut self, seq: u64) -> Result<(), MessageError> {
        if let Some(previous) = self.last
            && seq <= previous
        {
            return Err(MessageError::SequenceNotIncreasing { previous, seq });
        }
        self.last = Some(seq);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_observation(seq: u64) -> Observation {
        Observation {
            v: PROTOCOL_VERSION,
            seq,
            ts_ms: 1_798_710_012_500,
            domain: Some("example.com".to_owned()),
            reason: None,
            audible: true,
            focused: true,
        }
    }

    fn json_value(bytes: &[u8]) -> serde_json::Value {
        serde_json::from_slice(bytes).unwrap()
    }

    #[test]
    fn hello_roundtrips_and_matches_wire_shape() {
        let hello = ClientMessage::Hello(Hello::new("0.1.0"));
        let bytes = hello.to_json_bytes().unwrap();
        let value = json_value(&bytes);
        assert_eq!(
            value,
            serde_json::json!({
                "v": 1,
                "kind": "hello",
                "extension": "companion",
                "version": "0.1.0",
                "protocol": 1
            })
        );
        assert_eq!(ClientMessage::from_json_bytes(&bytes).unwrap(), hello);
    }

    #[test]
    fn observation_roundtrips_domain_and_reasons() {
        let domain_obs = ClientMessage::Observation(sample_observation(1));
        let value = json_value(&domain_obs.to_json_bytes().unwrap());
        assert_eq!(
            value,
            serde_json::json!({
                "v": 1,
                "kind": "observation",
                "seq": 1,
                "ts_ms": 1_798_710_012_500u64,
                "domain": "example.com",
                "reason": null,
                "audible": true,
                "focused": true
            })
        );

        let wire_names = [
            (Reason::NotFocused, "not_focused", false),
            (Reason::Incognito, "incognito", true),
            (Reason::Restricted, "restricted", true),
            (Reason::Intranet, "intranet", true),
            (Reason::Ignored, "ignored", true),
            (Reason::NoTab, "no_tab", true),
        ];
        for (index, (reason, wire, focused)) in wire_names.into_iter().enumerate() {
            let obs = Observation {
                v: 1,
                seq: index as u64 + 2,
                ts_ms: 42,
                domain: None,
                reason: Some(reason),
                audible: false,
                focused,
            };
            let msg = ClientMessage::Observation(obs);
            let bytes = msg.to_json_bytes().unwrap();
            let value = json_value(&bytes);
            assert_eq!(value["reason"], wire);
            assert_eq!(value["domain"], serde_json::Value::Null);
            assert_eq!(value["focused"], focused);
            assert_eq!(ClientMessage::from_json_bytes(&bytes).unwrap(), msg);
        }
    }

    #[test]
    fn host_messages_roundtrip_and_match_wire_shape() {
        let ack = HostMessage::HelloAck(HelloAck::new("0.1.0"));
        let value = json_value(&ack.to_json_bytes().unwrap());
        assert_eq!(
            value,
            serde_json::json!({"v": 1, "kind": "hello_ack", "protocol": 1, "host_version": "0.1.0"})
        );
        assert_eq!(
            HostMessage::from_json_bytes(&ack.to_json_bytes().unwrap()).unwrap(),
            ack
        );

        for (code, wire) in [
            (StatusCode::AppNotRunning, "app_not_running"),
            (StatusCode::HostError, "host_error"),
        ] {
            let status = HostMessage::Status(Status::new(code));
            let value = json_value(&status.to_json_bytes().unwrap());
            assert_eq!(
                value,
                serde_json::json!({"v": 1, "kind": "status", "code": wire})
            );
            assert_eq!(
                HostMessage::from_json_bytes(&status.to_json_bytes().unwrap()).unwrap(),
                status
            );
        }
    }

    #[test]
    fn framing_roundtrip_through_readers_and_writers() {
        let mut wire = Vec::new();
        ClientMessage::Hello(Hello::new("0.1.0"))
            .write_to(&mut wire)
            .unwrap();
        ClientMessage::Observation(sample_observation(1))
            .write_to(&mut wire)
            .unwrap();
        HostMessage::HelloAck(HelloAck::new("0.1.0"))
            .write_to(&mut wire)
            .unwrap();

        let mut cursor = std::io::Cursor::new(wire);
        assert!(matches!(
            ClientMessage::read_from(&mut cursor).unwrap(),
            ClientMessage::Hello(_)
        ));
        assert!(matches!(
            ClientMessage::read_from(&mut cursor).unwrap(),
            ClientMessage::Observation(_)
        ));
        assert!(matches!(
            HostMessage::read_from(&mut cursor).unwrap(),
            HostMessage::HelloAck(_)
        ));
        assert_eq!(ClientMessage::read_from_or_eof(&mut cursor).unwrap(), None);
    }

    #[test]
    fn rejects_unknown_fields_and_unknown_kinds() {
        let base =
            r#"{"v":1,"kind":"hello","extension":"companion","version":"0.1.0","protocol":1}"#;
        assert!(ClientMessage::from_json_bytes(base.as_bytes()).is_ok());

        let extra = r#"{"v":1,"kind":"hello","extension":"companion","version":"0.1.0","protocol":1,"url":"https://x.com"}"#;
        assert!(matches!(
            ClientMessage::from_json_bytes(extra.as_bytes()),
            Err(BridgeError::BadJson(_))
        ));

        let kind = r#"{"v":1,"kind":"hello","extension":"companion","version":"0.1.0","protocol":1,"kind2":"x"}"#;
        assert!(matches!(
            ClientMessage::from_json_bytes(kind.as_bytes()),
            Err(BridgeError::BadJson(_))
        ));

        let unknown_kind = r#"{"v":1,"kind":"heartbeat","seq":1}"#;
        assert!(matches!(
            ClientMessage::from_json_bytes(unknown_kind.as_bytes()),
            Err(BridgeError::BadJson(_))
        ));

        // Host messages must not decode as client messages and vice versa.
        let ack = r#"{"v":1,"kind":"hello_ack","protocol":1,"host_version":"0.1.0"}"#;
        assert!(matches!(
            ClientMessage::from_json_bytes(ack.as_bytes()),
            Err(BridgeError::BadJson(_))
        ));
        let obs = r#"{"v":1,"kind":"observation","seq":1,"ts_ms":0,"domain":null,"reason":"incognito","audible":false,"focused":true}"#;
        assert!(matches!(
            HostMessage::from_json_bytes(obs.as_bytes()),
            Err(BridgeError::BadJson(_))
        ));

        // An omitted `domain` key is equivalent to `null` (serde's Option default),
        // so a reason-only observation is still valid. Omitting both is not.
        let missing_domain = r#"{"v":1,"kind":"observation","seq":1,"ts_ms":0,"reason":"incognito","audible":false,"focused":true}"#;
        assert!(matches!(
            ClientMessage::from_json_bytes(missing_domain.as_bytes()),
            Ok(ClientMessage::Observation(Observation {
                domain: None,
                reason: Some(Reason::Incognito),
                ..
            }))
        ));
        let missing_both =
            r#"{"v":1,"kind":"observation","seq":1,"ts_ms":0,"audible":false,"focused":true}"#;
        assert!(matches!(
            ClientMessage::from_json_bytes(missing_both.as_bytes()),
            Err(BridgeError::InvalidMessage(
                MessageError::DomainReasonMismatch
            ))
        ));
        let missing_seq = r#"{"v":1,"kind":"observation","ts_ms":0,"domain":null,"reason":"incognito","audible":false,"focused":true}"#;
        assert!(matches!(
            ClientMessage::from_json_bytes(missing_seq.as_bytes()),
            Err(BridgeError::BadJson(_))
        ));

        let unknown_reason = r#"{"v":1,"kind":"observation","seq":1,"ts_ms":0,"domain":null,"reason":"idle","audible":false,"focused":true}"#;
        assert!(matches!(
            ClientMessage::from_json_bytes(unknown_reason.as_bytes()),
            Err(BridgeError::BadJson(_))
        ));

        let unknown_code = r#"{"v":1,"kind":"status","code":"app_busy"}"#;
        assert!(matches!(
            HostMessage::from_json_bytes(unknown_code.as_bytes()),
            Err(BridgeError::BadJson(_))
        ));

        let unknown_ack_field =
            r#"{"v":1,"kind":"hello_ack","protocol":1,"host_version":"0.1.0","extra":true}"#;
        assert!(matches!(
            HostMessage::from_json_bytes(unknown_ack_field.as_bytes()),
            Err(BridgeError::BadJson(_))
        ));
    }

    #[test]
    fn rejects_bad_hello_semantics() {
        let cases: [(&str, MessageError); 5] = [
            (
                r#"{"v":2,"kind":"hello","extension":"companion","version":"0.1.0","protocol":1}"#,
                MessageError::UnsupportedVersion(2),
            ),
            (
                r#"{"v":1,"kind":"hello","extension":"companion","version":"0.1.0","protocol":2}"#,
                MessageError::UnsupportedProtocol(2),
            ),
            (
                r#"{"v":1,"kind":"hello","extension":"overstay","version":"0.1.0","protocol":1}"#,
                MessageError::UnsupportedExtension,
            ),
            (
                r#"{"v":1,"kind":"hello","extension":"companion","version":"","protocol":1}"#,
                MessageError::InvalidExtensionVersion,
            ),
            (
                r#"{"v":1,"kind":"hello","extension":"companion","version":"0.1 beta","protocol":1}"#,
                MessageError::InvalidExtensionVersion,
            ),
        ];
        for (json, expected) in cases {
            let err = ClientMessage::from_json_bytes(json.as_bytes()).unwrap_err();
            assert!(
                matches!(&err, BridgeError::InvalidMessage(e) if *e == expected),
                "for {json}: {err:?}"
            );
        }
    }

    #[test]
    fn rejects_observation_domain_reason_mismatches() {
        let both = r#"{"v":1,"kind":"observation","seq":1,"ts_ms":0,"domain":"example.com","reason":"ignored","audible":false,"focused":true}"#;
        let neither = r#"{"v":1,"kind":"observation","seq":1,"ts_ms":0,"domain":null,"reason":null,"audible":false,"focused":true}"#;
        for json in [both, neither] {
            let err = ClientMessage::from_json_bytes(json.as_bytes()).unwrap_err();
            assert!(matches!(
                err,
                BridgeError::InvalidMessage(MessageError::DomainReasonMismatch)
            ));
        }

        // Domain with an unfocused flag is a mismatch: unfocused must be not_focused.
        let unfocused_domain = r#"{"v":1,"kind":"observation","seq":1,"ts_ms":0,"domain":"example.com","reason":null,"audible":false,"focused":false}"#;
        let err = ClientMessage::from_json_bytes(unfocused_domain.as_bytes()).unwrap_err();
        assert!(matches!(
            err,
            BridgeError::InvalidMessage(MessageError::UnfocusedReasonMismatch)
        ));

        // Unfocused + incognito is not allowed; blur always reports not_focused.
        let unfocused_incognito = r#"{"v":1,"kind":"observation","seq":1,"ts_ms":0,"domain":null,"reason":"incognito","audible":false,"focused":false}"#;
        let err = ClientMessage::from_json_bytes(unfocused_incognito.as_bytes()).unwrap_err();
        assert!(matches!(
            err,
            BridgeError::InvalidMessage(MessageError::UnfocusedReasonMismatch)
        ));

        // Focused + not_focused is contradictory.
        let focused_blur = r#"{"v":1,"kind":"observation","seq":1,"ts_ms":0,"domain":null,"reason":"not_focused","audible":false,"focused":true}"#;
        let err = ClientMessage::from_json_bytes(focused_blur.as_bytes()).unwrap_err();
        assert!(matches!(
            err,
            BridgeError::InvalidMessage(MessageError::FocusedReasonMismatch)
        ));
    }

    #[test]
    fn rejects_invalid_domain_values_in_observations() {
        for domain in [
            "https://example.com",
            "example.com/path",
            "localhost",
            "192.168.1.1",
            "exa mple.com",
            "EXAMPLE.com",
        ] {
            let json = format!(
                r#"{{"v":1,"kind":"observation","seq":1,"ts_ms":0,"domain":"{domain}","reason":null,"audible":false,"focused":true}}"#
            );
            let err = ClientMessage::from_json_bytes(json.as_bytes()).unwrap_err();
            assert!(
                matches!(
                    err,
                    BridgeError::InvalidMessage(MessageError::InvalidDomain(_))
                ),
                "for {domain}: {err:?}"
            );
        }
        // Intranet filtering happens in the extension: from the bridge's point
        // of view `printer.local` is just a well-formed LDH name.
        let intranet = r#"{"v":1,"kind":"observation","seq":1,"ts_ms":0,"domain":"printer.local","reason":null,"audible":false,"focused":true}"#;
        assert!(ClientMessage::from_json_bytes(intranet.as_bytes()).is_ok());
    }

    #[test]
    fn rejects_bad_host_message_semantics() {
        let ack_v2 = r#"{"v":2,"kind":"hello_ack","protocol":1,"host_version":"0.1.0"}"#;
        assert!(matches!(
            HostMessage::from_json_bytes(ack_v2.as_bytes()),
            Err(BridgeError::InvalidMessage(
                MessageError::UnsupportedVersion(2)
            ))
        ));
        let ack_proto = r#"{"v":1,"kind":"hello_ack","protocol":2,"host_version":"0.1.0"}"#;
        assert!(matches!(
            HostMessage::from_json_bytes(ack_proto.as_bytes()),
            Err(BridgeError::InvalidMessage(
                MessageError::UnsupportedProtocol(2)
            ))
        ));
        let ack_version = r#"{"v":1,"kind":"hello_ack","protocol":1,"host_version":""}"#;
        assert!(matches!(
            HostMessage::from_json_bytes(ack_version.as_bytes()),
            Err(BridgeError::InvalidMessage(
                MessageError::InvalidHostVersion
            ))
        ));
        let status_v2 = r#"{"v":2,"kind":"status","code":"host_error"}"#;
        assert!(matches!(
            HostMessage::from_json_bytes(status_v2.as_bytes()),
            Err(BridgeError::InvalidMessage(
                MessageError::UnsupportedVersion(2)
            ))
        ));
    }

    #[test]
    fn hand_built_invalid_messages_fail_to_encode() {
        let bad = ClientMessage::Observation(Observation {
            v: 1,
            seq: 1,
            ts_ms: 0,
            domain: Some("https://example.com/".into()),
            reason: None,
            audible: false,
            focused: true,
        });
        assert!(matches!(
            bad.to_json_bytes(),
            Err(BridgeError::InvalidMessage(MessageError::InvalidDomain(_)))
        ));
    }

    #[test]
    fn seq_guard_requires_strictly_increasing_values() {
        let mut guard = SeqGuard::new();
        assert_eq!(guard.last(), None);
        guard.accept(5).unwrap();
        assert_eq!(guard.last(), Some(5));
        guard.accept(6).unwrap();
        assert_eq!(
            guard.accept(6),
            Err(MessageError::SequenceNotIncreasing {
                previous: 6,
                seq: 6
            })
        );
        assert_eq!(
            guard.accept(5),
            Err(MessageError::SequenceNotIncreasing {
                previous: 6,
                seq: 5
            })
        );
        assert_eq!(guard.last(), Some(6));
        guard.accept(u64::MAX).unwrap();
        assert!(guard.accept(u64::MAX).is_err());
        // A fresh guard starts a new stream; zero is accepted as the first value.
        let mut next = SeqGuard::new();
        next.accept(0).unwrap();
        next.accept(1).unwrap();
    }
}
