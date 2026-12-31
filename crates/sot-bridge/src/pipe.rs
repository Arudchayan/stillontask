//! Minimal Windows named-pipe transport for the companion bridge.
//!
//! Byte-mode, duplex pipes with 16 KiB buffers and overlapped I/O. Both the
//! single-instance [`PipeServer`] and the multi-client [`PipeHub`] create pipe
//! instances with:
//!
//! * an explicit current-user-only DACL (`D:P(A;;GA;;;<current user SID>)`,
//!   converted from SDDL and attached through `SECURITY_ATTRIBUTES`);
//! * `PIPE_REJECT_REMOTE_CLIENTS`;
//! * `FILE_FLAG_FIRST_PIPE_INSTANCE` on the first instance only. Creating that
//!   first instance fails closed with [`PipeError::AlreadyExists`] if any
//!   instance of the name already exists; follow-up instances (created by
//!   [`PipeHub`] after each connection) omit the flag, because Windows rejects
//!   an unknown number of first-instance creations on one name.
//!
//! # Peer verification
//!
//! [`PipeHub::accept`] verifies the connecting client and
//! [`PipeClient::connect_verified`] verifies the server it connected to. Both
//! read the peer's process ID from the pipe handle, compare its executable
//! base name against a [`PeerPolicy`] and, by default, require the peer to run
//! in the same Windows session. Verification is defence in depth, not
//! authentication: a same-user process can run a copy of an allowed
//! executable. The per-user DACL and the first-instance check are the primary
//! boundaries; same-user malware and administrators are out of scope.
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
//! One pipe instance carries one host connection. [`PipeHub::accept`] blocks
//! until a client connects; there is no async runtime.

use std::ffi::OsStr;
use std::io::{self, Read, Write};
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde::de::DeserializeOwned;
use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_BROKEN_PIPE, ERROR_FILE_NOT_FOUND, ERROR_HANDLE_EOF,
    ERROR_IO_PENDING, ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED,
    ERROR_PIPE_NOT_CONNECTED, GENERIC_READ, GENERIC_WRITE, HANDLE, HLOCAL, LocalFree, WIN32_ERROR,
};
use windows::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{
    GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
    TokenUser,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED,
    FILE_SHARE_NONE, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, GetNamedPipeServerProcessId,
    PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES,
    PIPE_WAIT, WaitNamedPipeW,
};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, GetCurrentProcessId, OpenProcess, OpenProcessToken,
    PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{PCWSTR, PWSTR};

use crate::error::{BridgeError, PipeError};
use crate::frame::{parse_json, read_frame_or_eof, write_json_frame};

/// Pipe buffer size for both directions, matching the 16 KiB frame cap.
const PIPE_BUFFER_BYTES: u32 = 16 * 1024;
/// Maximum length of a Win32 pipe name under `\\.\pipe\`.
const MAX_PIPE_NAME_CHARS: usize = 256;
/// Longest SID string Windows produces for a valid account SID (15 sub-authorities).
const MAX_SID_CHARS: usize = 184;
/// Longest image path returned by `QueryFullProcessImageNameW` (extended-length).
const MAX_IMAGE_PATH_CHARS: usize = 32 * 1024;
/// Production client image accepted by a pipe server.
const CLIENT_IMAGE_NAME: &str = "stillontask-nm.exe";
/// Production server image accepted by a verified pipe client.
const SERVER_IMAGE_NAME: &str = "stillontask.exe";

fn wide_name(name: &str) -> Result<Vec<u16>, PipeError> {
    if name.is_empty() || name.contains('\0') || name.len() >= MAX_PIPE_NAME_CHARS {
        return Err(PipeError::InvalidName);
    }
    Ok(OsStr::new(name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect())
}

fn wide(sddl: &str) -> Vec<u16> {
    OsStr::new(sddl)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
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

/// Connected endpoint of a named pipe (returned by [`PipeClient::connect`],
/// [`PipeClient::connect_verified`] and [`PipeHub::accept`] via
/// [`VerifiedClient`]).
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
    /// Connects to an existing pipe server without verifying the server
    /// process. Prefer [`PipeClient::connect_verified`] outside tests.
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

    /// Connects and verifies that the server process runs the production tray
    /// image (`stillontask.exe`) in the same Windows session.
    ///
    /// On mismatch the connection is closed and [`PipeError::PeerRejected`] is
    /// returned.
    pub fn connect_verified(name: &str, timeout_ms: u32) -> Result<Self, PipeError> {
        Self::connect_verified_with_policy(name, timeout_ms, &PeerPolicy::client_default())
    }

    /// Connects and verifies the server process against `policy`.
    ///
    /// Tests and non-production tools use this to accept a different server
    /// image name; see [`PeerPolicy`].
    pub fn connect_verified_with_policy(
        name: &str,
        timeout_ms: u32,
        policy: &PeerPolicy,
    ) -> Result<Self, PipeError> {
        let client = Self::connect(name, timeout_ms)?;
        let mut pid = 0u32;
        // SAFETY: `client` is a connected pipe handle and `pid` is a valid out pointer.
        let queried = unsafe { GetNamedPipeServerProcessId(client.raw(), &mut pid) };
        if queried.is_err() || pid == 0 || !peer_matches(pid, policy) {
            return Err(PipeError::PeerRejected);
        }
        Ok(client)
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

/// Policy for identifying the process on the other end of a pipe.
///
/// Verification compares the peer's executable base name (case-insensitive)
/// against `allowed_images` and, when `require_same_session` is set, requires
/// both processes to be in the same Windows session. An empty `allowed_images`
/// rejects every peer.
///
/// This is defence in depth: a same-user process can run a renamed copy of an
/// allowed executable, so the current-user-only DACL and
/// `PIPE_REJECT_REMOTE_CLIENTS` remain the primary boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerPolicy {
    /// Executable base names accepted, e.g. `stillontask-nm.exe`.
    pub allowed_images: Vec<String>,
    /// Require the peer to run in the same Windows session as this process.
    pub require_same_session: bool,
}

impl PeerPolicy {
    /// Server-side default: accept `stillontask-nm.exe` in the same session.
    pub fn server_default() -> Self {
        Self {
            allowed_images: vec![CLIENT_IMAGE_NAME.to_owned()],
            require_same_session: true,
        }
    }

    /// Client-side default: accept `stillontask.exe` in the same session.
    pub fn client_default() -> Self {
        Self {
            allowed_images: vec![SERVER_IMAGE_NAME.to_owned()],
            require_same_session: true,
        }
    }

    /// Policy accepting exactly `images` (base names) in the same session.
    pub fn allow<I, S>(images: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            allowed_images: images.into_iter().map(Into::into).collect(),
            require_same_session: true,
        }
    }
}

/// Connected endpoint accepted by [`PipeHub`] whose peer process passed the
/// hub's [`PeerPolicy`]. Dereferences to [`PipeClient`].
#[derive(Debug)]
pub struct VerifiedClient {
    client: PipeClient,
}

impl VerifiedClient {
    /// Unwraps the verified connection into the plain [`PipeClient`].
    pub fn into_inner(self) -> PipeClient {
        self.client
    }
}

impl std::ops::Deref for VerifiedClient {
    type Target = PipeClient;

    fn deref(&self) -> &Self::Target {
        &self.client
    }
}

impl std::ops::DerefMut for VerifiedClient {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.client
    }
}

impl Read for &VerifiedClient {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&mut &self.client).read(buf)
    }
}

impl Write for &VerifiedClient {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&mut &self.client).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&mut &self.client).flush()
    }
}

/// Server end of a single named-pipe instance.
///
/// Bound with `FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED`,
/// `PIPE_REJECT_REMOTE_CLIENTS`, `PIPE_TYPE_BYTE | PIPE_READMODE_BYTE |
/// PIPE_WAIT` and an explicit current-user-only DACL. It accepts one client
/// without verifying the peer; for multi-client servers and peer verification
/// use [`PipeHub`].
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
        let name = wide_name(name)?;
        let sddl = current_user_sddl().ok_or(PipeError::Os {
            op: "current_user_sid",
            code: 0,
        })?;
        let handle = create_pipe_instance(&name, &sddl, true)?;
        Ok(Self { handle })
    }

    /// Blocks until one client connects, then returns the connected endpoint.
    ///
    /// The server handle is consumed (and closed on error). The peer is not
    /// verified; use [`PipeHub`] when the client must be checked.
    pub fn accept(self) -> Result<PipeClient, PipeError> {
        let handle = self.handle;
        connect_pipe_instance(&handle)?;
        Ok(PipeClient { handle })
    }

    fn raw(&self) -> HANDLE {
        HANDLE(self.handle.as_raw_handle())
    }
}

struct HubState {
    /// Next listening instance: accepting a connection consumes it and the
    /// follow-up instance is created immediately.
    pending: Option<PipeServer>,
    /// Raw handle of the instance currently in `ConnectNamedPipe`, if any.
    /// Owned by the `accept` thread, which keeps it alive until it has cleared
    /// this field under the state mutex; `stop` may cancel its I/O meanwhile.
    accepting: Option<isize>,
    stopped: bool,
}

/// Multi-client named-pipe hub for the per-user bridge pipe.
///
/// The first instance is created with `FILE_FLAG_FIRST_PIPE_INSTANCE` (fails
/// closed with [`PipeError::AlreadyExists`] if the name is taken), a
/// current-user-only DACL and `PIPE_REJECT_REMOTE_CLIENTS`. After every
/// accepted connection the next listening instance is created immediately
/// (without the first-instance flag), so several extension hosts (one per
/// browser profile) can stay connected at once. Every client is verified
/// against `policy`; a mismatch is closed and reported as
/// [`PipeError::PeerRejected`] while the hub keeps serving.
///
/// Call [`PipeHub::accept`] from one dedicated thread and spawn a worker thread
/// per returned [`VerifiedClient`]. [`PipeHub::stop`] (also called by `Drop`)
/// cancels a blocked `accept` and releases the pipe name.
pub struct PipeHub {
    name: Vec<u16>,
    sddl: Vec<u16>,
    policy: PeerPolicy,
    accept_lock: Mutex<()>,
    state: Mutex<HubState>,
}

impl std::fmt::Debug for PipeHub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PipeHub")
            .field("policy", &self.policy)
            .finish_non_exhaustive()
    }
}

impl PipeHub {
    /// Binds the hub with the production policy (accepts clients whose image
    /// base name is `stillontask-nm.exe` in the same session).
    pub fn bind(name: &str) -> Result<Self, PipeError> {
        Self::bind_with_policy(name, PeerPolicy::server_default())
    }

    /// Binds the hub with an explicit client [`PeerPolicy`] (for tests and
    /// non-production callers).
    pub fn bind_with_policy(name: &str, policy: PeerPolicy) -> Result<Self, PipeError> {
        let name = wide_name(name)?;
        let sddl = current_user_sddl().ok_or(PipeError::Os {
            op: "current_user_sid",
            code: 0,
        })?;
        let first = create_pipe_instance(&name, &sddl, true)?;
        Ok(Self {
            name,
            sddl,
            policy,
            accept_lock: Mutex::new(()),
            state: Mutex::new(HubState {
                pending: Some(PipeServer { handle: first }),
                accepting: None,
                stopped: false,
            }),
        })
    }

    fn lock_state(&self) -> MutexGuard<'_, HubState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Blocks until one client connects and passes the hub's policy.
    ///
    /// The next listening instance is created before the peer is verified, so
    /// the pipe name never disappears between connections. A rejected client
    /// is closed and yields [`PipeError::PeerRejected`] (the caller may simply
    /// call `accept` again). Returns [`PipeError::Closed`] after
    /// [`PipeHub::stop`] or `Drop`. Concurrent `accept` calls serialize.
    pub fn accept(&self) -> Result<VerifiedClient, PipeError> {
        let _serial = self
            .accept_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        // Take the listening instance and publish its raw handle so `stop` can
        // cancel the pending connect from another thread.
        let server = {
            let mut state = self.lock_state();
            if state.stopped {
                return Err(PipeError::Closed);
            }
            let server = match state.pending.take() {
                Some(server) => server,
                // Only reachable if a previous connect failed; the name can no
                // longer be trusted to be ours without the first-instance flag.
                None => return Err(PipeError::Closed),
            };
            state.accepting = Some(server.raw().0 as isize);
            server
        };

        let connected = connect_pipe_instance(&server.handle);

        if let Err(err) = connected {
            let mut state = self.lock_state();
            state.accepting = None;
            let stopped = state.stopped;
            // A listening instance whose connect failed is unusable; fail
            // closed rather than recreating instances without the guard flag.
            state.stopped = true;
            state.pending = None;
            return Err(if stopped { PipeError::Closed } else { err });
        }

        // Clear the in-flight marker before the handle can be closed: `stop`
        // only calls `CancelIoEx` while holding the state lock with
        // `accepting == Some`, so it can never touch a closed or reused handle.
        let stopped = {
            let mut state = self.lock_state();
            state.accepting = None;
            state.stopped
        };
        if stopped {
            return Err(PipeError::Closed);
        }

        // The accepted instance is connected, so the name still exists even if
        // it is the only instance: create the next listener right away.
        let next = PipeServer {
            handle: create_pipe_instance(&self.name, &self.sddl, false)?,
        };
        {
            let mut state = self.lock_state();
            if state.stopped {
                return Err(PipeError::Closed);
            }
            state.pending = Some(next);
        }

        let client = PipeClient {
            handle: server.handle,
        };
        let mut pid = 0u32;
        // SAFETY: `client` is a connected pipe handle and `pid` is a valid out pointer.
        let queried = unsafe { GetNamedPipeClientProcessId(client.raw(), &mut pid) };
        if queried.is_err() || pid == 0 || !peer_matches(pid, &self.policy) {
            return Err(PipeError::PeerRejected);
        }
        Ok(VerifiedClient { client })
    }

    /// Stops the hub: cancels a blocked [`PipeHub::accept`], closes the
    /// listening instance and makes later accepts return [`PipeError::Closed`].
    /// Idempotent; also invoked by `Drop`.
    pub fn stop(&self) {
        let mut state = self.lock_state();
        if !state.stopped {
            state.stopped = true;
            if let Some(raw) = state.accepting {
                // SAFETY: `accepting` is `Some` only while the accept thread
                // still owns the handle and cannot close it before clearing
                // this field under the same mutex.
                let _ = unsafe { CancelIoEx(HANDLE(raw as *mut core::ffi::c_void), None) };
            }
        }
        state.pending = None;
    }
}

impl Drop for PipeHub {
    fn drop(&mut self) {
        self.stop();
    }
}

fn connect_pipe_instance(handle: &OwnedHandle) -> Result<(), PipeError> {
    let raw = HANDLE(handle.as_raw_handle());
    let mut op = OverlappedOp::new().map_err(|code| PipeError::Os { op: "accept", code })?;
    // SAFETY: `raw` is our valid overlapped pipe handle; `op` stays alive
    // until the connect completes or fails.
    let started = unsafe { ConnectNamedPipe(raw, Some(op.as_ptr())) };
    // A client that connected and closed again before the overlapped connect
    // completed yields ERROR_NO_DATA (or ERROR_PIPE_CONNECTED if it connected
    // before ConnectNamedPipe was issued). The instance is consumed either way:
    // treat it as connected, and the peer read observes EOF (or the short-lived
    // client fails verification and is rejected).
    let connected = |code: u32| code == ERROR_PIPE_CONNECTED.0 || code == ERROR_NO_DATA.0;
    match started {
        Ok(()) => Ok(()),
        Err(err) => {
            let code = win32_code(&err);
            if code == ERROR_IO_PENDING.0 {
                match op.wait(raw) {
                    Ok(_) => Ok(()),
                    Err(code) if connected(code) => Ok(()),
                    Err(code) => Err(PipeError::Os { op: "accept", code }),
                }
            } else if connected(code) {
                Ok(())
            } else {
                Err(PipeError::Os { op: "accept", code })
            }
        }
    }
}

/// Owned security descriptor allocated by the SDDL converter.
struct OwnedSecurityDescriptor(PSECURITY_DESCRIPTOR);

impl Drop for OwnedSecurityDescriptor {
    fn drop(&mut self) {
        // SAFETY: the descriptor was allocated by
        // `ConvertStringSecurityDescriptorToSecurityDescriptorW` and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(self.0.0)));
        }
    }
}

/// Whether `sid` is a plain `S-1-...` SID string that cannot alter an SDDL
/// string (only alphanumerics and hyphens, bounded length).
fn is_plain_sid(sid: &str) -> bool {
    sid.starts_with("S-1-")
        && sid.len() <= MAX_SID_CHARS
        && sid.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Explicit protected DACL granting full access to `sid` only:
/// `D:P(A;;GA;;;<SID>)`.
fn current_user_only_sddl(sid: &str) -> Option<String> {
    is_plain_sid(sid).then(|| format!("D:P(A;;GA;;;{sid})"))
}

/// Returns the string SID (`S-1-5-21-...`) of the user owning this process token.
fn current_user_sid_string() -> Option<String> {
    // SAFETY: every pointer refers to a live, correctly sized buffer; the token
    // handle is owned by `OwnedHandle` and the SID string is freed with LocalFree.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let _token = OwnedHandle::from_raw_handle(token.0 as RawHandle);

        // First call asks for the buffer size (fails with ERROR_INSUFFICIENT_BUFFER).
        let mut needed = 0u32;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut needed);
        if needed == 0 {
            return None;
        }
        // TOKEN_USER contains a pointer, so keep the buffer pointer-aligned.
        let mut buffer = vec![0usize; (needed as usize).div_ceil(size_of::<usize>())];
        GetTokenInformation(
            token,
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            needed,
            &mut needed,
        )
        .ok()?;

        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        let mut raw = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut raw).ok()?;
        let sid = raw.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(raw.0.cast())));
        sid
    }
}

/// `<SID>` SDDL for the current user, as a NUL-terminated UTF-16 string.
fn current_user_sddl() -> Option<Vec<u16>> {
    let sddl = current_user_only_sddl(&current_user_sid_string()?)?;
    Some(wide(&sddl))
}

fn security_descriptor(sddl: &[u16]) -> Result<OwnedSecurityDescriptor, u32> {
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: `sddl` is a NUL-terminated UTF-16 string; `descriptor` receives
    // an allocated security descriptor that is wrapped and freed on drop.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    }
    .map_err(|err| win32_code(&err))?;
    Ok(OwnedSecurityDescriptor(descriptor))
}

fn create_pipe_instance(name: &[u16], sddl: &[u16], first: bool) -> Result<OwnedHandle, PipeError> {
    let descriptor = security_descriptor(sddl).map_err(|code| PipeError::Os {
        op: "security_descriptor",
        code,
    })?;
    let attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0.0,
        bInheritHandle: false.into(),
    };
    let mut open_mode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED;
    if first {
        open_mode |= FILE_FLAG_FIRST_PIPE_INSTANCE;
    }
    let pipe_mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    // SAFETY: `name` is a valid NUL-terminated UTF-16 string; `attributes` points
    // to a live security descriptor that outlives this call.
    let handle = unsafe {
        CreateNamedPipeW(
            PCWSTR(name.as_ptr()),
            open_mode,
            pipe_mode,
            PIPE_UNLIMITED_INSTANCES,
            PIPE_BUFFER_BYTES,
            PIPE_BUFFER_BYTES,
            0,
            Some(&attributes),
        )
    };
    if handle.is_invalid() {
        // SAFETY: no intervening Win32 call since `CreateNamedPipeW`.
        let code = unsafe { windows::Win32::Foundation::GetLastError() };
        return Err(if first {
            map_bind_error(code.0)
        } else {
            PipeError::Os {
                op: "bind_next",
                code: code.0,
            }
        });
    }
    // SAFETY: `handle` is a valid, owned pipe handle.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle.0 as RawHandle) })
}

/// Executable base name of `pid`, or `None` if the process cannot be queried.
fn process_image_base_name(pid: u32) -> Option<String> {
    // SAFETY: the process handle is wrapped in `OwnedHandle` immediately and
    // the path buffer is valid for the duration of the call.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let process = OwnedHandle::from_raw_handle(process.0 as RawHandle);
        let mut buffer = vec![0u16; MAX_IMAGE_PATH_CHARS];
        let mut len = buffer.len() as u32;
        QueryFullProcessImageNameW(
            HANDLE(process.as_raw_handle()),
            PROCESS_NAME_FORMAT(0),
            PWSTR(buffer.as_mut_ptr()),
            &mut len,
        )
        .ok()?;
        let path = String::from_utf16_lossy(&buffer[..len as usize]);
        path.rsplit(['\\', '/'])
            .next()
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
    }
}

/// Whether `pid` runs in the same Windows session as this process.
fn same_session(pid: u32) -> bool {
    let mut peer = 0u32;
    let mut own = 0u32;
    // SAFETY: both out pointers are valid for the duration of each call.
    unsafe {
        ProcessIdToSessionId(pid, &mut peer).is_ok()
            && ProcessIdToSessionId(GetCurrentProcessId(), &mut own).is_ok()
            && peer == own
    }
}

/// Checks a peer PID against `policy`. Any failure to read the image or session
/// is a rejection (fail closed).
fn peer_matches(pid: u32, policy: &PeerPolicy) -> bool {
    if policy.allowed_images.is_empty() {
        return false;
    }
    if policy.require_same_session && !same_session(pid) {
        return false;
    }
    match process_image_base_name(pid) {
        Some(image) => policy
            .allowed_images
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(&image)),
        None => false,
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

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Security::Authorization::{
        ConvertSecurityDescriptorToStringSecurityDescriptorW, GetSecurityInfo, SE_KERNEL_OBJECT,
    };
    use windows::Win32::Security::DACL_SECURITY_INFORMATION;

    #[test]
    fn sddl_is_current_user_only() {
        assert_eq!(
            current_user_only_sddl("S-1-5-21-1-2-3-1001").as_deref(),
            Some("D:P(A;;GA;;;S-1-5-21-1-2-3-1001)")
        );
        assert!(current_user_only_sddl("S-1-5-18;D:(A;;GA;;;WD)").is_none());
        assert!(current_user_only_sddl("").is_none());
        assert!(current_user_only_sddl(&"S".repeat(MAX_SID_CHARS + 1)).is_none());
    }

    #[test]
    fn bound_pipe_carries_explicit_current_user_dacl() {
        let sid = current_user_sid_string().expect("current user SID");
        let name = format!(
            r"\\.\pipe\StillOnTask.unit.{}.{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let server = PipeServer::bind(&name).expect("bind");

        // Read the DACL back from the live pipe handle and render it as SDDL.
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: `server.raw()` is a live handle; `descriptor` is a valid out
        // pointer, freed with `LocalFree` below.
        let status = unsafe {
            GetSecurityInfo(
                server.raw(),
                SE_KERNEL_OBJECT,
                DACL_SECURITY_INFORMATION,
                None,
                None,
                None,
                None,
                Some(&mut descriptor),
            )
        };
        assert_eq!(status.0, 0, "GetSecurityInfo failed with {}", status.0);
        let descriptor = OwnedSecurityDescriptor(descriptor);
        let mut raw_sddl = PWSTR::null();
        // SAFETY: `descriptor` is a live security descriptor; `raw_sddl`
        // receives an allocated string freed with `LocalFree`.
        unsafe {
            ConvertSecurityDescriptorToStringSecurityDescriptorW(
                descriptor.0,
                SDDL_REVISION_1,
                DACL_SECURITY_INFORMATION,
                &mut raw_sddl,
                None,
            )
        }
        .expect("render DACL as SDDL");
        let rendered = unsafe { raw_sddl.to_string() }.expect("DACL string");
        let _ = unsafe { LocalFree(Some(HLOCAL(raw_sddl.0.cast()))) };

        // `GA` (generic all) is rendered as the equivalent file-specific `FA`
        // for a named-pipe object; no other ACEs may be present.
        assert_eq!(
            rendered,
            format!("D:P(A;;FA;;;{sid})"),
            "only the current user may access the pipe"
        );
    }
}
