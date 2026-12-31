//! StillOnTask tray process (slim-alpha runtime).
//!
//! Normal mode: single-instance guard, hidden top-level window, tray icon with
//! pause/nudge/stop/config/autostart/exit menu, out-of-context foreground hook,
//! 1 Hz reconciliation tick feeding the `sot-core` engine, TOML rules from
//! `%LOCALAPPDATA%\StillOnTask\config.toml`, DPAPI-sealed snapshots in
//! `%LOCALAPPDATA%\StillOnTask\data\`, browser site observations ingested from
//! the extension bridge pipe, `sot-surface-windows` no-activate nudge cards,
//! and session/power handling.
//!
//! Benchmark mode: `--benchmark [seconds] --out <path>` runs the same activity
//! loop and writes a footprint report, then exits. It skips config, store,
//! bridge and cards so the tray footprint stays measurable in isolation.
//!
//! No networking, no elevation, no global input hooks, no UI Automation.

// Release builds are GUI-subsystem binaries (no console window); debug builds
// keep the console so `--log` / test output is easy to inspect.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bench;
mod bridge;
mod cli;
mod log;
mod nudge;
mod paths;
mod runtime;
mod settings_map;
mod sid;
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
