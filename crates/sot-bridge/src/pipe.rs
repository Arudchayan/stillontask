//! Minimal Windows named-pipe transport for the companion bridge.
//!
//! Byte-mode, duplex pipes with 16 KiB buffers. The server side is created with
//! `FILE_FLAG_FIRST_PIPE_INSTANCE` (fail closed if the name is already taken)
//! and `PIPE_REJECT_REMOTE_CLIENTS`. The spike uses the default pipe security
//! descriptor; the tray release should pass an explicit current-user-only DACL
//! (plus client image verification) at bind time.
//!
//! # Why overlapped I/O
//!
//! Handles are opened with `FILE_FLAG_OVERLAPPED` and every read/write is
//! issued with its own `OVERLAPPED` + manual-reset event, then waited on
//! synchronously with `GetOverlappedResult`. This looks blocking to callers
//! while still allowing a **reader thread and a writer thread to share one
//! endpoint** (each via `&PipeClient`). The relay needs that on both ends.
//! Synchronous pipe handles cannot do it: Windows serializes blocking I/O on a
//! synchronous file object, so a pending read (even on a duplicated handle)
//! blocks a write on the same pipe and the two sides deadlock.
//!
//! One pipe instance carries one host connection. `PipeServer::accept` blocks
//! until a client connects; there is no async runtime.

use std::ffi::OsStr;
use std::io::{self, Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde::de::DeserializeOwned;
use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_BROKEN_PIPE, ERROR_FILE_NOT_FOUND, ERROR_HANDLE_EOF,
    ERROR_IO_PENDING, ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED,
    ERROR_PIPE_NOT_CONNECTED, GENERIC_READ, GENERIC_WRITE, HANDLE, WIN32_ERROR,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED,
    FILE_SHARE_NONE, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows::Win32::System::IO::{GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_WAIT, WaitNamedPipeW,
};
use windows::Win32::System::Threading::CreateEventW;
use windows::core::PCWSTR;

use crate::error::{BridgeError, PipeError};
use crate::frame::{parse_json, read_frame_or_eof, write_json_frame};

/// Pipe buffer size for both directions, matching the 16 KiB frame cap.
const PIPE_BUFFER_BYTES: u32 = 16 * 1024;
/// Maximum length of a Win32 pipe name under `\\.\pipe\`.
const MAX_PIPE_NAME_CHARS: usize = 256;

fn wide_name(name: &str) -> Result<Vec<u16>, PipeError> {
    if name.is_empty() || name.contains('\0') || name.len() >= MAX_PIPE_NAME_CHARS {
        return Err(PipeError::InvalidName);
    }
    Ok(OsStr::new(name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect())
}

fn win32_code(err: &windows::core::Error) -> u32 {
    WIN32_ERROR::from_error(err).map_or_else(|| err.code().0 as u32, |code| code.0)
}

fn open_once(wide: &[u16]) -> Result<HANDLE, u32> {
    let result = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            GENERIC_READ.0 | GENERIC_WRITE.0,
            FILE_SHARE_NONE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED,
            None,
        )
    };
    result.map_err(|err| win32_code(&err))
}

/// One overlapped operation: a private manual-reset event plus the `OVERLAPPED`
/// block that refers to it. Each concurrent read/write gets its own instance,
/// so a waiting reader never interferes with a writer.
struct OverlappedOp {
    _event: OwnedHandle,
    overlapped: OVERLAPPED,
}

impl OverlappedOp {
    fn new() -> Result<Self, u32> {
        // SAFETY: plain Win32 call with no pointers passed in; the returned
        // handle is owned and wrapped immediately.
        let event = unsafe { CreateEventW(None, true, false, PCWSTR::null()) }
            .map_err(|err| win32_code(&err))?;
        // SAFETY: `CreateEventW` returned a valid, owned handle.
        let event = unsafe { OwnedHandle::from_raw_handle(event.0 as RawHandle) };
        let overlapped = OVERLAPPED {
            hEvent: HANDLE(event.as_raw_handle()),
            ..Default::default()
        };
        Ok(Self {
            _event: event,
            overlapped,
        })
    }

    fn as_ptr(&mut self) -> *mut OVERLAPPED {
        &mut self.overlapped
    }

    /// Waits for the operation to finish and returns the byte count or the
    /// Win32 error code.
    ///
    /// Takes `&self` on purpose: the `OVERLAPPED` block must stay at the exact
    /// address that was handed to `ReadFile`/`WriteFile`/`ConnectNamedPipe`
    /// until the operation completes, because the kernel writes the result
    /// there. Never move an `OverlappedOp` while its I/O is in flight.
    fn wait(&self, handle: HANDLE) -> Result<u32, u32> {
        let mut transferred = 0u32;
        // SAFETY: `self.overlapped` was passed to the pending operation on
        // `handle` and has not moved since.
        match unsafe { GetOverlappedResult(handle, &self.overlapped, &mut transferred, true) } {
            Ok(()) => Ok(transferred),
            Err(err) => Err(win32_code(&err)),
        }
    }
}

/// Errors that simply mean "the peer closed its end" for a pipe read.
fn is_eof_code(code: u32) -> bool {
    code == ERROR_BROKEN_PIPE.0
        || code == ERROR_PIPE_NOT_CONNECTED.0
        || code == ERROR_NO_DATA.0
        || code == ERROR_HANDLE_EOF.0
}

fn wait_read(handle: HANDLE, op: &OverlappedOp) -> io::Result<usize> {
    match op.wait(handle) {
        Ok(n) => Ok(n as usize),
        Err(code) if is_eof_code(code) => Ok(0),
        Err(code) => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

fn read_overlapped(handle: HANDLE, buf: &mut [u8]) -> io::Result<usize> {
    if buf.is_empty() {
        return Ok(0);
    }
    let mut op = OverlappedOp::new().map_err(|code| io::Error::from_raw_os_error(code as i32))?;
    // SAFETY: `handle` is a live overlapped pipe handle; `buf` and `op` stay
    // alive until the operation completes, and `lpNumberOfBytesRead` is null as
    // required when `OVERLAPPED` is supplied.
    match unsafe { ReadFile(handle, Some(buf), None, Some(op.as_ptr())) } {
        Ok(()) => wait_read(handle, &op),
        Err(err) => {
            let code = win32_code(&err);
            if code == ERROR_IO_PENDING.0 {
                wait_read(handle, &op)
            } else if is_eof_code(code) {
                Ok(0)
            } else {
                Err(io::Error::from_raw_os_error(code as i32))
            }
        }
    }
}

fn write_overlapped(handle: HANDLE, buf: &[u8]) -> io::Result<usize> {
    if buf.is_empty() {
        return Ok(0);
    }
    let mut op = OverlappedOp::new().map_err(|code| io::Error::from_raw_os_error(code as i32))?;
    // SAFETY: same invariants as `read_overlapped`.
    let started = unsafe { WriteFile(handle, Some(buf), None, Some(op.as_ptr())) };
    let outcome = match started {
        Ok(()) => op.wait(handle),
        Err(err) => {
            let code = win32_code(&err);
            if code == ERROR_IO_PENDING.0 {
                op.wait(handle)
            } else {
                Err(code)
            }
        }
    };
    outcome
        .map(|n| n as usize)
        .map_err(|code| io::Error::from_raw_os_error(code as i32))
}

/// Connected endpoint of a named pipe (returned by [`PipeClient::connect`] and
/// [`PipeServer::accept`]).
///
/// [`Read`] and [`Write`] are implemented for `&PipeClient` (and for
/// `PipeClient` / `&mut PipeClient`), so one endpoint can be shared by a reader
/// thread and a writer thread, e.g. behind an `Arc`, without duplicating its
/// handle. Each read and write uses its own overlapped operation, so a pending
/// read never blocks a concurrent write.
#[derive(Debug)]
pub struct PipeClient {
    handle: OwnedHandle,
}

impl PipeClient {
    /// Connects to an existing pipe server.
    ///
    /// While every server instance is busy (`ERROR_PIPE_BUSY`), waits with
    /// `WaitNamedPipeW` and retries until `timeout_ms` has elapsed. A missing
    /// pipe (`ERROR_FILE_NOT_FOUND`) fails immediately with
    /// [`PipeError::Unavailable`], which callers map to `app_not_running`.
    pub fn connect(name: &str, timeout_ms: u32) -> Result<Self, PipeError> {
        let wide = wide_name(name)?;
        let deadline = Instant::now() + Duration::from_millis(u64::from(timeout_ms));
        loop {
            match open_once(&wide) {
                Ok(handle) => {
                    // SAFETY: `CreateFileW` returned a valid, owned handle.
                    let handle = unsafe { OwnedHandle::from_raw_handle(handle.0 as RawHandle) };
                    return Ok(Self { handle });
                }
                Err(code) if code == ERROR_PIPE_BUSY.0 => {
                    let now = Instant::now();
                    if now >= deadline {
                        return Err(PipeError::Unavailable);
                    }
                    let remaining = deadline.saturating_duration_since(now).as_millis();
                    // `WaitNamedPipeW(0)` means "default timeout" (50 s), so never pass 0.
                    let wait_ms = remaining.clamp(1, u128::from(u32::MAX)) as u32;
                    let waited = unsafe { WaitNamedPipeW(PCWSTR(wide.as_ptr()), wait_ms) };
                    if !waited.as_bool() && Instant::now() >= deadline {
                        // Timed out (ERROR_SEM_TIMEOUT) or the pipe vanished.
                        return Err(PipeError::Unavailable);
                    }
                    // Loop: either an instance should be free now, or the next
                    // `CreateFileW` reports the precise error (e.g. deleted).
                }
                Err(code) if code == ERROR_FILE_NOT_FOUND.0 => return Err(PipeError::Unavailable),
                Err(code) => {
                    return Err(PipeError::Os {
                        op: "connect",
                        code,
                    });
                }
            }
        }
    }

    fn raw(&self) -> HANDLE {
        HANDLE(self.handle.as_raw_handle())
    }

    /// Serializes `message` as one framed JSON message and writes it.
    ///
    /// Takes `&self` so one endpoint can serve a reader and a writer thread.
    pub fn send_frame<T: Serialize>(&self, message: &T) -> Result<(), BridgeError> {
        let mut writer = self;
        write_json_frame(&mut writer, message)
    }

    /// Reads one frame and decodes it as JSON. End-of-stream is
    /// `Io(UnexpectedEof)`; see [`PipeClient::recv_frame_or_eof`].
    pub fn recv_frame<T: DeserializeOwned>(&self) -> Result<T, BridgeError> {
        let mut reader = self;
        let payload = crate::frame::read_frame(&mut reader)?;
        parse_json(&payload)
    }

    /// Reads one frame and decodes it as JSON, returning `Ok(None)` when the
    /// peer closes the pipe cleanly at a frame boundary.
    pub fn recv_frame_or_eof<T: DeserializeOwned>(&self) -> Result<Option<T>, BridgeError> {
        let mut reader = self;
        match read_frame_or_eof(&mut reader)? {
            Some(payload) => Ok(Some(parse_json(&payload)?)),
            None => Ok(None),
        }
    }
}

impl Read for &PipeClient {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        read_overlapped(self.raw(), buf)
    }
}

impl Write for &PipeClient {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        write_overlapped(self.raw(), buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        // Overlapped writes complete once the bytes are in the pipe; there is
        // no user-space buffer to drain (and FlushFileBuffers would wait for
        // the peer to read, which is not what a relay wants).
        Ok(())
    }
}

impl Read for PipeClient {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&mut &*self).read(buf)
    }
}

impl Write for PipeClient {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&mut &*self).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&mut &*self).flush()
    }
}

/// Server end of a single named-pipe instance.
///
/// Bound with `FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED` and
/// `PIPE_REJECT_REMOTE_CLIENTS`, `PIPE_TYPE_BYTE | PIPE_READMODE_BYTE |
/// PIPE_WAIT`, one instance, 16 KiB buffers, and the default security
/// descriptor (current user only on the default pipe namespace; tighten with
/// an explicit DACL before shipping).
#[derive(Debug)]
pub struct PipeServer {
    handle: OwnedHandle,
}

impl PipeServer {
    /// Creates the first (and only) instance of `name`.
    ///
    /// Fails with [`PipeError::AlreadyExists`] if any instance of the name
    /// already exists. Windows reports this first-instance collision as
    /// `ERROR_ACCESS_DENIED` (documented) or `ERROR_PIPE_BUSY` (observed on
    /// Windows 11). Callers must not retry without the flag.
    pub fn bind(name: &str) -> Result<Self, PipeError> {
        let wide = wide_name(name)?;
        let open_mode = PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED;
        let pipe_mode =
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
        // SAFETY: `wide` is a valid NUL-terminated UTF-16 string; all other
        // arguments are plain flags and sizes.
        let handle = unsafe {
            CreateNamedPipeW(
                PCWSTR(wide.as_ptr()),
                open_mode,
                pipe_mode,
                1,
                PIPE_BUFFER_BYTES,
                PIPE_BUFFER_BYTES,
                0,
                None,
            )
        };
        if handle.is_invalid() {
            // SAFETY: no intervening Win32 call since `CreateNamedPipeW`.
            let code = unsafe { windows::Win32::Foundation::GetLastError() };
            return Err(map_bind_error(code.0));
        }
        // SAFETY: `handle` is a valid, owned pipe handle.
        let handle = unsafe { OwnedHandle::from_raw_handle(handle.0 as RawHandle) };
        Ok(Self { handle })
    }

    /// Blocks until one client connects, then returns the connected endpoint.
    ///
    /// The server handle is consumed (and closed on error).
    pub fn accept(self) -> Result<PipeClient, PipeError> {
        let raw = self.raw();
        let mut op = OverlappedOp::new().map_err(|code| PipeError::Os { op: "accept", code })?;
        // SAFETY: `raw` is our valid overlapped pipe handle; `op` stays alive
        // until the connect completes or fails.
        let started = unsafe { ConnectNamedPipe(raw, Some(op.as_ptr())) };
        match started {
            Ok(()) => {}
            Err(err) => {
                let code = win32_code(&err);
                if code == ERROR_IO_PENDING.0 {
                    match op.wait(raw) {
                        Ok(_) => {}
                        // The client connected before ConnectNamedPipe was issued.
                        Err(code) if code == ERROR_PIPE_CONNECTED.0 => {}
                        Err(code) => return Err(PipeError::Os { op: "accept", code }),
                    }
                } else if code != ERROR_PIPE_CONNECTED.0 {
                    return Err(PipeError::Os { op: "accept", code });
                }
            }
        }
        let handle = self.handle;
        Ok(PipeClient { handle })
    }

    fn raw(&self) -> HANDLE {
        HANDLE(self.handle.as_raw_handle())
    }
}

fn map_bind_error(code: u32) -> PipeError {
    // With FILE_FLAG_FIRST_PIPE_INSTANCE, Windows reports an existing name as
    // ERROR_ACCESS_DENIED (documented) or ERROR_PIPE_BUSY (observed on
    // Windows 11 when the first instance is already listening).
    if code == ERROR_ACCESS_DENIED.0 || code == ERROR_PIPE_BUSY.0 {
        PipeError::AlreadyExists
    } else {
        PipeError::Os { op: "bind", code }
    }
}
