//! Length-prefixed framing: 4-byte little-endian length + UTF-8 JSON payload.
//!
//! The length is validated (non-zero, `<= MAX_FRAME_BYTES`) before any payload
//! buffer is allocated. This is also the framing used by Chromium and Firefox
//! native messaging on Windows (native-endian = little-endian), so the same
//! codec serves both stdio and the named pipe.

use std::io::{self, Read, Write};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{BridgeError, MAX_FRAME_BYTES};

/// Size of the little-endian length prefix.
pub const LENGTH_PREFIX_BYTES: usize = 4;

/// Reads the 4-byte header. Returns `Ok(None)` only for a clean end-of-stream
/// before the first header byte; a partially read header is `UnexpectedEof`.
fn read_header_or_eof<R: Read>(
    reader: &mut R,
) -> Result<Option<[u8; LENGTH_PREFIX_BYTES]>, BridgeError> {
    let mut header = [0u8; LENGTH_PREFIX_BYTES];
    let mut filled = 0;
    while filled < header.len() {
        match reader.read(&mut header[filled..]) {
            Ok(0) => {
                if filled == 0 {
                    return Ok(None);
                }
                return Err(BridgeError::Io(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated frame length",
                )));
            }
            Ok(n) => filled += n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(BridgeError::Io(err)),
        }
    }
    Ok(Some(header))
}

/// Reads one frame and returns its payload.
///
/// Returns `Ok(None)` when the stream ends cleanly at a frame boundary. A
/// truncated header or payload is an `Io(UnexpectedEof)` error; zero and
/// oversized lengths are rejected from the header alone, before allocating.
pub fn read_frame_or_eof<R: Read>(reader: &mut R) -> Result<Option<Vec<u8>>, BridgeError> {
    let Some(header) = read_header_or_eof(reader)? else {
        return Ok(None);
    };
    let len = u32::from_le_bytes(header) as usize;
    if len == 0 {
        return Err(BridgeError::BadLength);
    }
    if len > MAX_FRAME_BYTES {
        return Err(BridgeError::TooLarge { len });
    }
    let mut payload = vec![0u8; len];
    reader.read_exact(&mut payload).map_err(BridgeError::Io)?;
    Ok(Some(payload))
}

/// Reads one frame and returns its payload. End-of-stream at a frame boundary is
/// reported as `Io(UnexpectedEof)`; see [`read_frame_or_eof`] for the clean-EOF
/// variant.
pub fn read_frame<R: Read>(reader: &mut R) -> Result<Vec<u8>, BridgeError> {
    read_frame_or_eof(reader)?.ok_or_else(|| {
        BridgeError::Io(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "end of stream before frame length",
        ))
    })
}

/// Writes one frame: length prefix, payload, then flushes the writer so the
/// frame is not left sitting in user-space buffers.
pub fn write_frame<W: Write>(writer: &mut W, payload: &[u8]) -> Result<(), BridgeError> {
    let len = payload.len();
    if len == 0 {
        return Err(BridgeError::BadLength);
    }
    if len > MAX_FRAME_BYTES {
        return Err(BridgeError::TooLarge { len });
    }
    // `len <= MAX_FRAME_BYTES` guarantees the cast is lossless.
    let header = (len as u32).to_le_bytes();
    writer.write_all(&header)?;
    writer.write_all(payload)?;
    writer.flush()?;
    Ok(())
}

/// Decodes a JSON payload, rejecting invalid UTF-8 before handing it to serde.
pub fn parse_json<T: DeserializeOwned>(payload: &[u8]) -> Result<T, BridgeError> {
    let text = std::str::from_utf8(payload)
        .map_err(|_| BridgeError::BadJson("payload is not valid UTF-8".to_owned()))?;
    serde_json::from_str(text).map_err(|err| BridgeError::BadJson(err.to_string()))
}

/// Encodes a value as compact JSON, enforcing the frame-size limit.
pub fn to_json<T: Serialize>(value: &T) -> Result<Vec<u8>, BridgeError> {
    let bytes = serde_json::to_vec(value).map_err(|err| BridgeError::BadJson(err.to_string()))?;
    if bytes.len() > MAX_FRAME_BYTES {
        return Err(BridgeError::TooLarge { len: bytes.len() });
    }
    Ok(bytes)
}

/// Reads one frame and decodes it as JSON.
pub fn read_json_frame<R: Read, T: DeserializeOwned>(reader: &mut R) -> Result<T, BridgeError> {
    parse_json(&read_frame(reader)?)
}

/// Encodes a value as JSON and writes it as one frame.
pub fn write_json_frame<W: Write, T: Serialize>(
    writer: &mut W,
    value: &T,
) -> Result<(), BridgeError> {
    let bytes = to_json(value)?;
    write_frame(writer, &bytes)
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read};

    use serde::{Deserialize, Serialize};

    use super::*;

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Sample {
        a: u32,
        b: String,
    }

    /// Reader that hands out at most one byte per `read` call, like a slow pipe.
    struct Fragmented<'a> {
        data: &'a [u8],
        pos: usize,
    }

    impl Read for Fragmented<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.pos >= self.data.len() || buf.is_empty() {
                return Ok(0);
            }
            buf[0] = self.data[self.pos];
            self.pos += 1;
            Ok(1)
        }
    }

    #[test]
    fn roundtrip_frames_multiple_messages() {
        let mut wire = Vec::new();
        let first = Sample {
            a: 1,
            b: "one".into(),
        };
        let second = Sample {
            a: 2,
            b: "two".into(),
        };
        write_json_frame(&mut wire, &first).unwrap();
        write_json_frame(&mut wire, &second).unwrap();

        let mut cursor = Cursor::new(wire);
        assert_eq!(read_json_frame::<_, Sample>(&mut cursor).unwrap(), first);
        assert_eq!(read_json_frame::<_, Sample>(&mut cursor).unwrap(), second);
        assert!(read_frame_or_eof(&mut cursor).unwrap().is_none());
    }

    #[test]
    fn write_frame_uses_little_endian_length_prefix() {
        let mut wire = Vec::new();
        write_frame(&mut wire, &[1, 2, 3]).unwrap();
        assert_eq!(wire, [3, 0, 0, 0, 1, 2, 3]);
    }

    #[test]
    fn fragmented_reader_is_reassembled() {
        let payload = br#"{"a":7,"b":"fragmented"}"#;
        let mut wire = Vec::new();
        write_frame(&mut wire, payload).unwrap();
        // Two frames back to back, fed one byte at a time.
        let mut wire2 = wire.clone();
        wire2.extend_from_slice(&wire);

        let mut reader = Fragmented {
            data: &wire2,
            pos: 0,
        };
        assert_eq!(read_frame(&mut reader).unwrap(), payload);
        assert_eq!(read_frame(&mut reader).unwrap(), payload);
        assert_eq!(read_frame_or_eof(&mut reader).unwrap(), None);
    }

    #[test]
    fn zero_length_is_rejected_before_payload() {
        let mut cursor = Cursor::new(vec![0, 0, 0, 0, 1, 2, 3]);
        let err = read_frame(&mut cursor).unwrap_err();
        assert!(matches!(err, BridgeError::BadLength));
        assert_eq!(cursor.position(), 4, "payload must not be consumed");

        let mut out = Vec::new();
        assert!(matches!(
            write_frame(&mut out, &[]),
            Err(BridgeError::BadLength)
        ));
        assert!(out.is_empty());
    }

    #[test]
    fn oversized_length_is_rejected_before_allocating() {
        // 16385 = one byte over the limit; u32::MAX exercises the far end.
        for len in [MAX_FRAME_BYTES as u32 + 1, u32::MAX] {
            let mut wire = len.to_le_bytes().to_vec();
            wire.extend_from_slice(&[b'x'; 32]);
            let mut cursor = Cursor::new(wire);
            let err = read_frame_or_eof(&mut cursor).unwrap_err();
            match err {
                BridgeError::TooLarge { len: reported } => {
                    assert_eq!(reported, len as usize);
                }
                other => panic!("unexpected error: {other:?}"),
            }
            assert_eq!(cursor.position(), 4, "only the header may be consumed");
        }

        let mut out = Vec::new();
        let big = vec![b'x'; MAX_FRAME_BYTES + 1];
        assert!(matches!(
            write_frame(&mut out, &big),
            Err(BridgeError::TooLarge { len }) if len == MAX_FRAME_BYTES + 1
        ));
        assert!(out.is_empty());
    }

    #[test]
    fn max_size_frame_is_accepted() {
        let payload = vec![b' '; MAX_FRAME_BYTES];
        let mut wire = Vec::new();
        write_frame(&mut wire, &payload).unwrap();
        assert_eq!(wire.len(), MAX_FRAME_BYTES + LENGTH_PREFIX_BYTES);
        let mut cursor = Cursor::new(wire);
        assert_eq!(read_frame(&mut cursor).unwrap().len(), MAX_FRAME_BYTES);
    }

    #[test]
    fn truncated_header_and_payload_are_io_errors() {
        // EOF at a frame boundary.
        let mut empty = Cursor::new(Vec::<u8>::new());
        assert_eq!(read_frame_or_eof(&mut empty).unwrap(), None);
        let err = read_frame(&mut empty).unwrap_err();
        assert!(matches!(&err, BridgeError::Io(e) if e.kind() == io::ErrorKind::UnexpectedEof));

        // Partial length prefix: not a clean EOF.
        let mut partial_header = Cursor::new(vec![5, 0]);
        let err = read_frame_or_eof(&mut partial_header).unwrap_err();
        assert!(matches!(&err, BridgeError::Io(e) if e.kind() == io::ErrorKind::UnexpectedEof));

        // Length says 5, only 2 payload bytes are present.
        let mut partial_payload = Cursor::new(vec![5, 0, 0, 0, b'{', b'}']);
        let err = read_frame_or_eof(&mut partial_payload).unwrap_err();
        assert!(matches!(&err, BridgeError::Io(e) if e.kind() == io::ErrorKind::UnexpectedEof));
    }

    #[test]
    fn eof_after_complete_frame_is_clean() {
        let mut wire = Vec::new();
        write_frame(&mut wire, br#"{"ok":true}"#).unwrap();
        let mut cursor = Cursor::new(wire);
        assert_eq!(
            read_frame_or_eof(&mut cursor).unwrap().unwrap(),
            br#"{"ok":true}"#
        );
        assert_eq!(read_frame_or_eof(&mut cursor).unwrap(), None);
    }

    #[test]
    fn invalid_utf8_and_invalid_json_are_bad_json() {
        let mut cursor = Cursor::new(vec![4, 0, 0, 0, 0xff, 0xfe, 0xfd, 0xfc]);
        let payload = read_frame(&mut cursor).unwrap();
        let err = parse_json::<serde_json::Value>(&payload).unwrap_err();
        assert!(matches!(err, BridgeError::BadJson(ref msg) if msg.contains("UTF-8")));

        let mut cursor = Cursor::new(vec![3, 0, 0, 0, b'{', b'o', b'k']);
        let err = read_json_frame::<_, serde_json::Value>(&mut cursor).unwrap_err();
        assert!(matches!(err, BridgeError::BadJson(_)));

        // Trailing garbage after a complete JSON value is rejected too.
        assert!(matches!(
            parse_json::<serde_json::Value>(br#"{"a":1} extra"#),
            Err(BridgeError::BadJson(_))
        ));
    }

    #[test]
    fn interrupted_reads_are_retried() {
        struct InterruptOnce<'a> {
            data: &'a [u8],
            pos: usize,
            interrupted: bool,
        }
        impl Read for InterruptOnce<'_> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                if !self.interrupted {
                    self.interrupted = true;
                    return Err(io::Error::from(io::ErrorKind::Interrupted));
                }
                let rest = &self.data[self.pos..];
                let n = rest.len().min(buf.len());
                buf[..n].copy_from_slice(&rest[..n]);
                self.pos += n;
                Ok(n)
            }
        }
        let payload = br#"{"hello":"world"}"#;
        let mut wire = Vec::new();
        write_frame(&mut wire, payload).unwrap();
        let mut reader = InterruptOnce {
            data: &wire,
            pos: 0,
            interrupted: false,
        };
        assert_eq!(read_frame(&mut reader).unwrap(), payload);
    }
}
