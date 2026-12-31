//! StillOnTask tray process (week-0 spike S3).
//!
//! Normal mode: single-instance guard, hidden top-level window, tray icon with
//! Pause/Exit menu, out-of-context foreground hook, 1 Hz reconciliation tick,
//! session/power handling. Benchmark mode: `--benchmark [seconds] --out <path>`
//! runs the same loop and writes a footprint report, then exits.
//!
//! No networking, no elevation, no global input hooks, no UI Automation.

// Release builds are GUI-subsystem binaries (no console window); debug builds
// keep the console so `--log` / test output is easy to inspect.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bench;
mod cli;
mod tray;

use windows::Win32::UI::WindowsAndMessaging::WM_APP;

/// Posted by the foreground hook callback: `wParam = HWND`, `lParam = event time`.
pub(crate) const WM_APP_FOREGROUND: u32 = WM_APP + 0x51;
/// Sent by the tray icon (classic callback): `lParam = mouse message`.
pub(crate) const WM_APP_TRAY: u32 = WM_APP + 0x52;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let exit_code = match cli::parse_args(&args) {
        Ok(parsed) => app::run(parsed),
        Err(_) => 2,
    };
    std::process::exit(exit_code);
}
