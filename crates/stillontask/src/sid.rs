//! Current-user SID lookup for the per-user bridge pipe name.
//!
//! `\\.\pipe\StillOnTask.<SID>` is derived from the user SID of this process
//! token, so the tray resolves the same name as `stillontask-nm.exe` without
//! reading configuration or environment variables.

use std::mem::size_of;
use std::os::windows::io::{FromRawHandle, OwnedHandle};

use windows::Win32::Foundation::{HANDLE, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::PWSTR;

/// Returns the string SID (`S-1-5-21-...`) of the user owning this process token.
pub fn current_user_sid_string() -> Option<String> {
    // SAFETY: every pointer refers to a live, correctly sized buffer; the token
    // handle is owned by `OwnedHandle` and the SID string is freed with LocalFree.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let _token = OwnedHandle::from_raw_handle(token.0);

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

        // SAFETY: on success the buffer starts with a TOKEN_USER whose Sid
        // pointer stays valid while `buffer` and the token live.
        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        let mut raw = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut raw).ok()?;
        let sid = raw.to_string().ok();
        // SAFETY: `raw` came from ConvertSidToStringSidW (LocalAlloc).
        let _ = LocalFree(Some(HLOCAL(raw.0.cast())));
        sid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_a_plausible_current_user_sid() {
        let sid = current_user_sid_string().expect("current user SID");
        assert!(sid.starts_with("S-1-"), "unexpected SID shape: {sid}");
        let pipe = sot_bridge::pipe_name_for(&sid);
        assert!(pipe.starts_with(r"\\.\pipe\StillOnTask.S-1-"));
    }
}
