//! Win32 adapters for the StillOnTask tray process.
//!
//! Scope: foreground resolution (including UWP frames), the out-of-context
//! foreground hook, idle time, QUNS/fullscreen state, WTS session notifications,
//! the per-user single-instance mutex, opt-in HKCU Run auto-start, user-scope
//! DPAPI, and own-process footprint metrics. No networking, no elevation, no
//! global input hooks, no UI Automation.
//!
//! Every `unsafe` block carries a `// SAFETY:` justification; runtime paths
//! never panic or unwrap.

#[cfg(not(windows))]
compile_error!("sot-platform-windows only builds for Windows targets");

pub mod autostart;
pub mod dpapi;
pub mod error;
pub mod foreground;
pub mod hook;
pub mod idle;
pub mod meeting;
pub mod metrics;
pub mod power;
pub mod session;
pub mod single_instance;
mod util;

pub use error::PlatformError;
