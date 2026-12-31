//! WTS session notifications and lock state.
//!
//! The tray window registers for `WM_WTSSESSION_CHANGE` (lock/unlock/connect/
//! disconnect) with a top-level window handle, and can poll [`is_session_locked`]
//! via `WTSSessionInfoEx` as a cross-check. `WM_POWERBROADCAST` (suspend/resume)
//! is a broadcast that the tray window handles directly; the message constants
//! are re-exported here so callers need no extra imports.

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTS_CURRENT_SESSION, WTS_SESSIONSTATE_LOCK, WTS_SESSIONSTATE_UNLOCK,
    WTSFreeMemory, WTSINFOEXW, WTSQuerySessionInformationW, WTSRegisterSessionNotification,
    WTSSessionInfoEx, WTSUnRegisterSessionNotification,
};
use windows::core::PWSTR;

use crate::error::PlatformError;

pub use windows::Win32::UI::WindowsAndMessaging::{
    PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMECRITICAL, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND,
    WM_POWERBROADCAST, WM_WTSSESSION_CHANGE, WTS_CONSOLE_CONNECT, WTS_CONSOLE_DISCONNECT,
    WTS_REMOTE_CONNECT, WTS_REMOTE_DISCONNECT, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
};

/// Registration for `WM_WTSSESSION_CHANGE` on a top-level window.
///
/// The window must remain alive for the guard's lifetime; dropping the guard
/// unregisters it.
pub struct SessionNotifications {
    hwnd: HWND,
}

impl SessionNotifications {
    /// Registers `hwnd` for session change notifications for this session.
    pub fn register(hwnd: HWND) -> Result<Self, PlatformError> {
        if hwnd.0.is_null() {
            return Err(PlatformError::InvalidInput(
                "session notifications need a top-level window",
            ));
        }
        // SAFETY: `hwnd` is a live top-level window owned by the caller;
        // NOTIFY_FOR_THIS_SESSION limits delivery to this session.
        unsafe { WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) }?;
        Ok(Self { hwnd })
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
}

impl Drop for SessionNotifications {
    fn drop(&mut self) {
        // SAFETY: the handle was registered in `register` and is unregistered once.
        let _ = unsafe { WTSUnRegisterSessionNotification(self.hwnd) };
    }
}

/// Interprets `WTSINFOEX_LEVEL1_W::SessionFlags` on Windows 8+:
/// `WTS_SESSIONSTATE_LOCK` (0) = locked, `WTS_SESSIONSTATE_UNLOCK` (1) = unlocked.
/// Any other value yields `None` (unknown).
pub fn parse_session_flags(flags: i32) -> Option<bool> {
    if flags == WTS_SESSIONSTATE_LOCK as i32 {
        Some(true)
    } else if flags == WTS_SESSIONSTATE_UNLOCK as i32 {
        Some(false)
    } else {
        None
    }
}

/// Queries `WTSSessionInfoEx` for this session. Returns the raw `SessionFlags`.
fn query_session_flags() -> Option<i32> {
    let mut buffer = PWSTR::null();
    let mut bytes = 0u32;
    // SAFETY: the API allocates `buffer` on success (freed with WTSFreeMemory);
    // a null server handle and WTS_CURRENT_SESSION query the calling session.
    if unsafe {
        WTSQuerySessionInformationW(
            None,
            WTS_CURRENT_SESSION,
            WTSSessionInfoEx,
            &mut buffer,
            &mut bytes,
        )
    }
    .is_err()
        || buffer.0.is_null()
    {
        return None;
    }

    let flags = if (bytes as usize) >= size_of::<WTSINFOEXW>() {
        // SAFETY: the buffer holds at least a WTSINFOEXW; read an aligned copy.
        let info = unsafe { ptr::read_unaligned(buffer.0 as *const WTSINFOEXW) };
        if info.Level == 1 {
            // SAFETY: Level 1 selects the WTSInfoExLevel1 union member.
            Some(unsafe { info.Data.WTSInfoExLevel1.SessionFlags })
        } else {
            None
        }
    } else {
        None
    };

    // SAFETY: `buffer` was allocated by WTSQuerySessionInformationW.
    unsafe { WTSFreeMemory(buffer.0 as *mut c_void) };
    flags
}

/// Whether the current session is locked, from `WTSSessionInfoEx`.
/// `None` means the state could not be determined (caller keeps its last state).
pub fn is_session_locked() -> Option<bool> {
    query_session_flags().and_then(parse_session_flags)
}

/// Whether the current session is connected and active (`WTSConnectState == WTSActive`).
/// `None` when unavailable.
pub fn is_session_active() -> Option<bool> {
    use windows::Win32::System::RemoteDesktop::{WTSActive, WTSConnectState};
    let mut buffer = PWSTR::null();
    let mut bytes = 0u32;
    // SAFETY: as in `query_session_flags`; WTSConnectState returns a DWORD-sized value.
    let result = unsafe {
        WTSQuerySessionInformationW(
            None,
            WTS_CURRENT_SESSION,
            WTSConnectState,
            &mut buffer,
            &mut bytes,
        )
    };
    if result.is_err() || buffer.0.is_null() {
        return None;
    }
    let active = if (bytes as usize) >= size_of::<i32>() {
        // SAFETY: buffer is at least 4 bytes; WTS_CONNECTSTATE_CLASS is a u32 wrapper.
        let state = unsafe { ptr::read_unaligned(buffer.0 as *const i32) };
        state == WTSActive.0
    } else {
        false
    };
    // SAFETY: `buffer` was allocated by WTSQuerySessionInformationW.
    unsafe { WTSFreeMemory(buffer.0 as *mut c_void) };
    Some(active)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_flags_parse_windows_8_semantics() {
        assert_eq!(
            parse_session_flags(WTS_SESSIONSTATE_LOCK as i32),
            Some(true)
        );
        assert_eq!(
            parse_session_flags(WTS_SESSIONSTATE_UNLOCK as i32),
            Some(false)
        );
        assert_eq!(parse_session_flags(2), None);
        assert_eq!(parse_session_flags(-1), None);
    }

    #[test]
    fn session_queries_never_panic_on_this_machine() {
        // A desktop session reports both values; `None` is tolerated on exotic
        // hosts or if the workstation locks while the suite runs.
        let locked = is_session_locked();
        let active = is_session_active();
        assert!(
            locked.is_some() || active.is_some(),
            "WTSSessionInfoEx and WTSConnectState both failed"
        );
    }
}
