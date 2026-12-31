//! Out-of-context `EVENT_SYSTEM_FOREGROUND` hook.
//!
//! The hook procedure only posts `(hwnd, event_time)` to a window owned by the
//! installing process and returns immediately. The installing thread must pump
//! messages for events to be delivered. The hook is never installed in-context,
//! so no DLL is mapped into other processes.

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, PostMessageW, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
};

use crate::error::PlatformError;

static INSTALLED: AtomicBool = AtomicBool::new(false);
static TARGET_HWND: AtomicIsize = AtomicIsize::new(0);
static TARGET_MESSAGE: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn foreground_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _event_thread: u32,
    event_time: u32,
) {
    if event != EVENT_SYSTEM_FOREGROUND {
        return;
    }
    let target = TARGET_HWND.load(Ordering::Relaxed);
    if target == 0 {
        return;
    }
    let message = TARGET_MESSAGE.load(Ordering::Relaxed);
    // SAFETY: `target` is the window supplied at install time and lives in this
    // process; posting to a closed handle simply fails and is ignored here.
    // wParam carries the new foreground HWND, lParam the event timestamp.
    let _ = unsafe {
        PostMessageW(
            Some(HWND(target as *mut c_void)),
            message,
            WPARAM(hwnd.0 as usize),
            LPARAM(event_time as isize),
        )
    };
}

/// Active foreground hook. Unhooks itself on drop.
///
/// One watcher may be installed per process; installing a second one while the
/// first is alive returns [`PlatformError::InvalidInput`].
pub struct ForegroundWatcher {
    hook: HWINEVENTHOOK,
}

impl ForegroundWatcher {
    /// Installs the out-of-context hook on the calling thread. Foreground
    /// changes are posted to `target` as `message` with `wParam = HWND` and
    /// `lParam = event time`. The calling thread must pump messages.
    pub fn install(target: HWND, message: u32) -> Result<Self, PlatformError> {
        if target.0.is_null() {
            return Err(PlatformError::InvalidInput("watcher target window is null"));
        }
        if message == 0 {
            return Err(PlatformError::InvalidInput(
                "watcher message must be non-zero",
            ));
        }
        INSTALLED
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| {
                PlatformError::InvalidInput("a foreground watcher is already installed")
            })?;
        TARGET_HWND.store(target.0 as isize, Ordering::Release);
        TARGET_MESSAGE.store(message, Ordering::Release);

        // SAFETY: out-of-context hook (WINEVENT_OUTOFCONTEXT, no DLL injection);
        // the callback is a 'static function pointer; process/thread filters 0
        // mean all processes, and SKIPOWNPROCESS drops our own windows.
        let hook = unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(foreground_event_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        };
        if hook.0.is_null() {
            TARGET_HWND.store(0, Ordering::Release);
            TARGET_MESSAGE.store(0, Ordering::Release);
            INSTALLED.store(false, Ordering::Release);
            return Err(PlatformError::last_error("SetWinEventHook failed"));
        }
        Ok(Self { hook })
    }
}

impl Drop for ForegroundWatcher {
    fn drop(&mut self) {
        // SAFETY: `self.hook` was returned by SetWinEventHook and is unhooked once.
        let _ = unsafe { UnhookWinEvent(self.hook) };
        TARGET_HWND.store(0, Ordering::Release);
        TARGET_MESSAGE.store(0, Ordering::Release);
        INSTALLED.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_drop_reinstall_round_trip() {
        // The target is a non-null sentinel: this test thread never pumps
        // messages, so the hook callback cannot run and only the guard logic
        // is exercised.
        let sentinel = HWND(core::ptr::without_provenance_mut(1));
        assert!(ForegroundWatcher::install(HWND(core::ptr::null_mut()), 0x8001).is_err());
        assert!(ForegroundWatcher::install(sentinel, 0).is_err());

        let first = ForegroundWatcher::install(sentinel, 0x8001).expect("first install");
        assert!(ForegroundWatcher::install(sentinel, 0x8001).is_err());
        drop(first);
        let second = ForegroundWatcher::install(sentinel, 0x8001).expect("reinstall after drop");
        drop(second);
    }
}
