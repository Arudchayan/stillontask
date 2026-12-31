//! Session/desktop state: QUNS notification state and fullscreen detection.
//!
//! QUNS answers "is the foreground busy / presenting / fullscreen / DND", and
//! the rect comparison catches borderless fullscreen windows that QUNS misses.
//! A window that is merely maximized (`IsZoomed`) is deliberately *not*
//! treated as fullscreen: Windows pads maximized rects past the monitor edges.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::Shell::SHQueryUserNotificationState;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowRect, IsIconic, IsWindowVisible, IsZoomed,
};

use crate::error::PlatformError;

/// `QUERY_USER_NOTIFICATION_STATE` as a plain, testable enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationState {
    /// Locked, screensaver up, or this session is not the active one.
    NotPresent,
    /// A full-screen app (including Presentation Settings) is running.
    Busy,
    /// An exclusive Direct3D full-screen app is running.
    RunningD3dFullScreen,
    /// Presentation mode is active.
    PresentationMode,
    /// Notifications may be shown.
    AcceptsNotifications,
    /// Quiet hours (not used by third-party apps; informational).
    QuietTime,
    /// A non-D3D full-screen app is in the foreground.
    App,
    Unknown(i32),
}

impl NotificationState {
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            1 => Self::NotPresent,
            2 => Self::Busy,
            3 => Self::RunningD3dFullScreen,
            4 => Self::PresentationMode,
            5 => Self::AcceptsNotifications,
            6 => Self::QuietTime,
            7 => Self::App,
            other => Self::Unknown(other),
        }
    }

    pub fn as_raw(self) -> i32 {
        match self {
            Self::NotPresent => 1,
            Self::Busy => 2,
            Self::RunningD3dFullScreen => 3,
            Self::PresentationMode => 4,
            Self::AcceptsNotifications => 5,
            Self::QuietTime => 6,
            Self::App => 7,
            Self::Unknown(raw) => raw,
        }
    }

    /// `QUNS_BUSY`, `QUNS_RUNNING_D3D_FULL_SCREEN` or `QUNS_PRESENTATION_MODE`:
    /// suppress non-boundary nudges while true.
    pub fn is_fullscreen_or_presenting(self) -> bool {
        matches!(
            self,
            Self::Busy | Self::RunningD3dFullScreen | Self::PresentationMode
        )
    }

    /// True only for `QUNS_ACCEPTS_NOTIFICATIONS`.
    pub fn accepts_notifications(self) -> bool {
        self == Self::AcceptsNotifications
    }

    /// Lock screen, screensaver or an inactive session (Fast User Switching / RDP).
    pub fn is_present(self) -> bool {
        self != Self::NotPresent
    }
}

/// Current `SHQueryUserNotificationState` value.
pub fn user_notification_state() -> Result<NotificationState, PlatformError> {
    // SAFETY: SHQueryUserNotificationState has no preconditions and no pointers.
    let raw = unsafe { SHQueryUserNotificationState() }?;
    Ok(NotificationState::from_raw(raw.0))
}

/// Physical-pixel rectangle (monitor coordinates), independent of Win32 types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl PixelRect {
    pub fn from_rect(rect: RECT) -> Self {
        Self {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        }
    }

    pub fn width(self) -> i32 {
        self.right - self.left
    }

    pub fn height(self) -> i32 {
        self.bottom - self.top
    }
}

/// True when `window` covers the whole monitor. Maximized windows are excluded
/// because Windows extends their rect beyond the monitor by resize borders.
pub fn rect_covers_monitor(window: PixelRect, monitor: PixelRect, is_maximized: bool) -> bool {
    if is_maximized || monitor.width() <= 0 || monitor.height() <= 0 {
        return false;
    }
    window.left <= monitor.left
        && window.top <= monitor.top
        && window.right >= monitor.right
        && window.bottom >= monitor.bottom
}

/// Whether `hwnd` is a visible, non-minimized, non-maximized window that covers
/// its monitor in physical pixels.
pub fn window_is_fullscreen(hwnd: HWND) -> bool {
    if hwnd.0.is_null() {
        return false;
    }
    // SAFETY: Every call takes `hwnd` plus stack out-structs; all are read-only
    // queries and tolerate stale handles (returning false / Err).
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return false;
        }
        let mut window_rect = RECT::default();
        if GetWindowRect(hwnd, &mut window_rect).is_err() {
            return false;
        }
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if monitor.0.is_null() {
            return false;
        }
        let mut info = MONITORINFO {
            cbSize: core::mem::size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return false;
        }
        rect_covers_monitor(
            PixelRect::from_rect(window_rect),
            PixelRect::from_rect(info.rcMonitor),
            IsZoomed(hwnd).as_bool(),
        )
    }
}

/// Whether the current foreground window is fullscreen in the rect sense.
pub fn foreground_is_fullscreen() -> bool {
    // SAFETY: GetForegroundWindow has no preconditions and may return NULL.
    window_is_fullscreen(unsafe { GetForegroundWindow() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_round_trip_and_classification() {
        let cases = [
            (1, NotificationState::NotPresent, false, false),
            (2, NotificationState::Busy, true, false),
            (3, NotificationState::RunningD3dFullScreen, true, false),
            (4, NotificationState::PresentationMode, true, false),
            (5, NotificationState::AcceptsNotifications, false, true),
            (6, NotificationState::QuietTime, false, false),
            (7, NotificationState::App, false, false),
            (99, NotificationState::Unknown(99), false, false),
        ];
        for (raw, state, fullscreen, accepts) in cases {
            assert_eq!(NotificationState::from_raw(raw), state);
            assert_eq!(state.as_raw(), raw);
            assert_eq!(state.is_fullscreen_or_presenting(), fullscreen, "raw {raw}");
            assert_eq!(state.accepts_notifications(), accepts, "raw {raw}");
        }
        assert!(!NotificationState::NotPresent.is_present());
        assert!(NotificationState::AcceptsNotifications.is_present());
    }

    #[test]
    fn rect_cover_checks_physical_monitor_bounds() {
        let monitor = PixelRect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let exact = PixelRect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let oversized = PixelRect {
            left: -8,
            top: -8,
            right: 1928,
            bottom: 1088,
        };
        let short = PixelRect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        assert!(rect_covers_monitor(exact, monitor, false));
        assert!(rect_covers_monitor(oversized, monitor, false));
        assert!(!rect_covers_monitor(exact, monitor, true));
        assert!(!rect_covers_monitor(oversized, monitor, true));
        assert!(!rect_covers_monitor(short, monitor, false));
    }

    #[test]
    fn secondary_monitor_with_negative_origin() {
        let monitor = PixelRect {
            left: -2560,
            top: -360,
            right: 0,
            bottom: 1080,
        };
        let window = PixelRect {
            left: -2560,
            top: -360,
            right: 0,
            bottom: 1080,
        };
        assert!(rect_covers_monitor(window, monitor, false));
    }

    #[test]
    fn degenerate_monitor_never_counts() {
        let window = PixelRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        assert!(!rect_covers_monitor(window, window, false));
    }

    #[test]
    fn live_queries_never_panic() {
        // QUNS availability depends on the host session (desktop vs. headless
        // service session), so only exercise the calls without asserting a value.
        let _ = user_notification_state();
        let _ = foreground_is_fullscreen();
    }
}
