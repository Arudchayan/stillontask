//! Idle time via `GetLastInputInfo` (no global hooks).

use core::mem::size_of;
use windows::Win32::System::SystemInformation::{GetTickCount, GetTickCount64};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

/// Idle milliseconds from two 32-bit tick counts.
///
/// `wrapping_sub` handles the ~49.7-day tick rollover and clamps to the 32-bit
/// span. A last-input tick ahead of `now` (timestamp jitter) would wrap to a
/// huge value; anything larger than the machine uptime is treated as activity.
pub fn idle_ms_at(now_tick32: u32, last_input_tick32: u32, uptime_ms: u64) -> u64 {
    let delta = u64::from(now_tick32.wrapping_sub(last_input_tick32));
    if delta > uptime_ms { 0 } else { delta }
}

/// Whole idle seconds from tick counts; see [`idle_ms_at`].
pub fn idle_seconds_at(now_tick32: u32, last_input_tick32: u32, uptime_ms: u64) -> u64 {
    idle_ms_at(now_tick32, last_input_tick32, uptime_ms) / 1000
}

/// Seconds since the last keyboard/mouse input in this session.
///
/// Returns `0` (treat as active) if the query fails, so a transient error never
/// inflates idle time.
pub fn idle_seconds() -> u64 {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: `info` is a valid LASTINPUTINFO with cbSize set; the call only
    // reads the thread's desktop input timestamp.
    if !unsafe { GetLastInputInfo(&mut info) }.as_bool() {
        return 0;
    }
    // SAFETY: Both functions are argument-free tick counters.
    let now = unsafe { GetTickCount() };
    let uptime_ms = unsafe { GetTickCount64() };
    idle_seconds_at(now, info.dwTime, uptime_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_elapsed_time() {
        assert_eq!(idle_ms_at(10_000, 5_250, 60_000), 4_750);
        assert_eq!(idle_seconds_at(10_000, 5_250, 60_000), 4);
        assert_eq!(idle_seconds_at(5_000, 5_000, 60_000), 0);
    }

    #[test]
    fn tick_rollover_after_49_days_is_handled() {
        // Last input just before the 32-bit rollover, now just after it.
        let last = 0xFFFF_F000u32;
        let now = 0x0000_1000u32;
        assert_eq!(idle_ms_at(now, last, 100_000_000), 0x2000);
        assert_eq!(idle_seconds_at(now, last, 100_000_000), 8);
    }

    #[test]
    fn backward_jump_is_treated_as_recent_activity() {
        // Last input tick ahead of now by 50 ms wraps to ~49.7 days of idle;
        // the machine uptime (1 hour) exposes it as bogus.
        let now = 1_000u32;
        let last = 1_050u32;
        assert_eq!(idle_ms_at(now, last, 3_600_000), 0);
        assert_eq!(idle_seconds_at(now, last, 3_600_000), 0);
    }

    #[test]
    fn idle_cannot_exceed_uptime() {
        assert_eq!(idle_ms_at(9_000_000, 0, 5_000), 0);
        assert_eq!(idle_ms_at(5_000, 0, 9_000_000), 5_000);
    }

    #[test]
    fn live_idle_query_is_bounded() {
        let idle = idle_seconds();
        // Must never be absurd on a normal desktop; 49.7 days is the format cap.
        assert!(idle < 5_000_000, "idle {idle}s");
    }
}
