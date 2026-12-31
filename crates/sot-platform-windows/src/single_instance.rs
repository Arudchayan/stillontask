//! Per-user, per-session single-instance guard.
//!
//! A named kernel mutex `Local\StillOnTask.<userSID>.<sessionId>` prevents two
//! copies of the tray process in the same logon session without ever using the
//! `Global\` namespace.

use core::ffi::c_void;
use core::mem::size_of;
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HLOCAL, LocalFree, SetLastError,
    WIN32_ERROR,
};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, GetCurrentProcessId, OpenProcessToken,
};
use windows::core::{PCWSTR, PWSTR};

use crate::error::PlatformError;
use crate::util::wide_null;

const MUTEX_PREFIX: &str = "StillOnTask";

/// Builds the mutex name. `tag` appends a `.tag` suffix (used by the benchmark
/// so it never collides with the running tray instance); `None` is the app name.
pub fn mutex_name(user_sid: &str, session_id: u32, tag: Option<&str>) -> String {
    match tag {
        Some(tag) if !tag.is_empty() => {
            format!("Local\\{MUTEX_PREFIX}.{user_sid}.{session_id}.{tag}")
        }
        _ => format!("Local\\{MUTEX_PREFIX}.{user_sid}.{session_id}"),
    }
}

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        // SAFETY: the handle is owned by this guard and closed exactly once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Current user's SID as a string (`S-1-5-21-...`), read from the process token.
fn current_user_sid() -> Result<String, PlatformError> {
    let mut token = HANDLE::default();
    // SAFETY: GetCurrentProcess is a pseudo handle; OpenProcessToken writes a
    // new handle with TOKEN_QUERY access; the guard closes it on every path.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }?;
    let token = OwnedHandle(token);

    let mut needed = 0u32;
    // SAFETY: a null buffer with length 0 is the documented size probe; the
    // call fails with ERROR_INSUFFICIENT_BUFFER and sets `needed`.
    let probe = unsafe { GetTokenInformation(token.0, TokenUser, None, 0, &mut needed) };
    if probe.is_ok() || needed == 0 {
        return Err(PlatformError::InvalidInput(
            "token user information unavailable",
        ));
    }

    // usize words give the buffer pointer alignment required by TOKEN_USER.
    let mut buffer = vec![0usize; (needed as usize).div_ceil(size_of::<usize>())];
    let mut returned = 0u32;
    // SAFETY: `buffer` is writable for `needed` bytes and aligned; `returned` is valid.
    unsafe {
        GetTokenInformation(
            token.0,
            TokenUser,
            Some(buffer.as_mut_ptr().cast::<c_void>()),
            needed,
            &mut returned,
        )
    }?;

    // SAFETY: on success the buffer starts with a TOKEN_USER whose Sid pointer
    // stays valid while `buffer` (and the token) live.
    let token_user = unsafe { &*(buffer.as_ptr() as *const TOKEN_USER) };
    let mut sid_string = PWSTR::null();
    // SAFETY: `Sid` is a valid PSID from the token buffer; on success the API
    // allocates a LocalAlloc string that is freed below.
    unsafe { ConvertSidToStringSidW(token_user.User.Sid, &mut sid_string) }?;
    if sid_string.0.is_null() {
        return Err(PlatformError::InvalidInput("empty SID string"));
    }

    // SAFETY: `sid_string` points to a NUL-terminated wide string of bounded
    // length (a SID string is at most ~184 characters); scan at most 256 units.
    let units = unsafe {
        let mut len = 0usize;
        while len < 256 && *sid_string.0.add(len) != 0 {
            len += 1;
        }
        core::slice::from_raw_parts(sid_string.0, len)
    };
    let sid = String::from_utf16_lossy(units);

    // SAFETY: `sid_string` came from ConvertSidToStringSidW (LocalAlloc).
    unsafe { LocalFree(Some(HLOCAL(sid_string.0 as *mut c_void))) };
    if sid.is_empty() {
        return Err(PlatformError::InvalidInput("empty SID string"));
    }
    Ok(sid)
}

fn current_session_id() -> Result<u32, PlatformError> {
    let mut session_id = 0u32;
    // SAFETY: current process id is always valid; `session_id` is a valid out pointer.
    unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session_id) }?;
    Ok(session_id)
}

/// Live single-instance guard. The mutex stays owned until the guard is dropped.
#[derive(Debug)]
pub struct SingleInstance {
    handle: HANDLE,
    name: String,
}

impl SingleInstance {
    /// Acquires `Local\StillOnTask.<SID>.<sessionId>`. Returns `Ok(None)` when
    /// another process (or an earlier guard in this process) already holds it.
    pub fn acquire() -> Result<Option<Self>, PlatformError> {
        Self::acquire_tagged(None)
    }

    /// Like [`SingleInstance::acquire`] with an extra `.tag` name suffix.
    pub fn acquire_tagged(tag: Option<&str>) -> Result<Option<Self>, PlatformError> {
        let sid = current_user_sid()?;
        let session_id = current_session_id()?;
        Self::acquire_name(&mutex_name(&sid, session_id, tag))
    }

    /// Acquires a mutex with an explicit name (mainly for tests).
    pub fn acquire_name(name: &str) -> Result<Option<Self>, PlatformError> {
        let wide = wide_null(name);
        // SAFETY: `wide` is NUL-terminated and lives for the call. SetLastError(0)
        // makes ERROR_ALREADY_EXISTS describe this CreateMutexW call only.
        let (handle, status) = unsafe {
            SetLastError(WIN32_ERROR(0));
            let handle = CreateMutexW(None, false, PCWSTR(wide.as_ptr()))?;
            (handle, GetLastError())
        };
        if status == ERROR_ALREADY_EXISTS {
            // SAFETY: this handle is ours; another owner keeps the mutex alive.
            let _ = unsafe { CloseHandle(handle) };
            return Ok(None);
        }
        Ok(Some(Self {
            handle,
            name: name.to_owned(),
        }))
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        // SAFETY: the mutex handle is owned by this guard and closed once.
        let _ = unsafe { CloseHandle(self.handle) };
    }
}

// The raw handle is thread-safe to close; the guard carries no thread affinity.
unsafe impl Send for SingleInstance {}

#[cfg(test)]
mod tests {
    use super::*;

    const SID: &str = "S-1-5-21-1111-2222-3333-1001";

    #[test]
    fn mutex_name_is_per_user_per_session_and_local() {
        assert_eq!(
            mutex_name(SID, 1, None),
            "Local\\StillOnTask.S-1-5-21-1111-2222-3333-1001.1"
        );
        assert_eq!(
            mutex_name(SID, 0, Some("benchmark")),
            "Local\\StillOnTask.S-1-5-21-1111-2222-3333-1001.0.benchmark"
        );
        assert_eq!(mutex_name(SID, 2, Some("")), mutex_name(SID, 2, None));
        assert!(!mutex_name(SID, 1, None).starts_with("Global\\"));
    }

    #[test]
    fn second_acquire_is_rejected_until_guard_drops() {
        let tag = format!("selftest-{}", std::process::id());
        let name = format!("Local\\StillOnTask.test.{tag}");

        let first = SingleInstance::acquire_name(&name)
            .expect("acquire")
            .expect("free");
        assert_eq!(first.name(), name);
        assert!(
            SingleInstance::acquire_name(&name)
                .expect("acquire")
                .is_none()
        );
        drop(first);
        let again = SingleInstance::acquire_name(&name).expect("acquire");
        assert!(
            again.is_some(),
            "mutex must be released when the guard drops"
        );
    }

    #[test]
    fn current_user_mutex_name_resolves_sid_and_session() {
        let sid = current_user_sid().expect("process token SID");
        assert!(sid.starts_with("S-1-"), "unexpected SID {sid}");
        let session_id = current_session_id().expect("session id");
        let name = mutex_name(&sid, session_id, None);
        assert!(name.starts_with("Local\\StillOnTask.S-1-"));
        assert!(name.ends_with(&format!(".{session_id}")));
    }

    #[test]
    fn duplicate_tagged_guard_is_rejected_end_to_end() {
        let tag = format!("e2e-{}", std::process::id());
        let first = SingleInstance::acquire_tagged(Some(&tag))
            .expect("acquire")
            .expect("free");
        assert!(
            SingleInstance::acquire_tagged(Some(&tag))
                .expect("acquire")
                .is_none()
        );
        drop(first);
        assert!(
            SingleInstance::acquire_tagged(Some(&tag))
                .expect("acquire")
                .is_some()
        );
    }
}
