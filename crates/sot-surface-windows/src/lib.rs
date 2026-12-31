//! StillOnTask Win32/GDI surfaces: the translucent no-activate nudge card, the
//! alpha Today window and the Settings config screen. Pure Win32/GDI, no
//! framework, no WebView.
//!
//! # Today window
//!
//! [`TodayWindow::show`] opens one calm, activatable window (title
//! `StillOnTask — Today`) on its own GUI thread and returns a [`TodayHandle`].
//! The tray keeps the handle, pushes fresh [`TodayViewModel`] snapshots with
//! [`TodayHandle::update`], checks [`TodayHandle::is_open`], and calls
//! [`TodayWindow::show`] again after the user closes the window. The pure
//! formatting and layout live in [`today_layout`].
//!
//! # Card
//!
//! Two layers:
//!
//! * [`layout`] is pure and deterministic (no Win32): DPI-scaled metrics, text
//!   wrapping, button placement, hit-testing, hover/press/click transitions,
//!   auto-dismiss progress and work-area placement. Every function here is
//!   unit-tested without a window station.
//! * [`CardHandle`] shows a compact, rounded, translucent card on its own
//!   dedicated GUI thread (`WS_POPUP` + `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW |
//!   WS_EX_TOPMOST | WS_EX_LAYERED`, alpha [`CARD_ALPHA`]), paints with GDI into
//!   a memory DC, and never activates: no `SetForegroundWindow`, `SetFocus`,
//!   `ShowWindow(SW_SHOW)` or `FlashWindowEx`. A spec with no buttons renders as
//!   a compact notification bar (muted eyebrow, one or two body lines, no
//!   button row).
//!
//! # Settings window
//!
//! [`SettingsWindow::show`] opens a resizable, dark-framed config screen on its
//! own GUI thread and returns a [`SettingsHandle`] (`Send + Sync`). The window
//! edits a draft [`SettingsModel`] (Rules, Schedule and General tabs), validates
//! before saving and calls the [`SaveCallback`] on the GUI thread. Pure model
//! helpers, hit-testing and layout live in [`settings_layout`].
//!
//! # Threading and message loop
//!
//! Each card owns a dedicated GUI thread that creates the window and runs its
//! own message loop, so **the host thread does not need to pump messages for
//! cards** and may call [`CardHandle::show`] from a console/test `main`, a
//! worker thread, or a UI thread. The `on_event` callback runs on the card's
//! GUI thread: keep it short and do not block on the card from inside it.
//! Events are also queued for [`CardHandle::wait`] / [`CardHandle::try_recv`].
//! Dropping a [`CardHandle`] closes its card and joins the GUI thread.
//!
//! Call [`enable_per_monitor_dpi`] once at process start (before any window
//! exists). It is optional: when skipped (or already set by the host manifest)
//! the card still works at the process's existing DPI awareness.
//!
//! # Example
//!
//! ```no_run
//! use std::time::Duration;
//! use sot_surface_windows::{CardButton, CardEvent, CardHandle, CardSpec, enable_per_monitor_dpi};
//!
//! enable_per_monitor_dpi();
//! let spec = CardSpec {
//!     title: "Time check".into(),
//!     body: "You have been on x.com for 20 minutes today.".into(),
//!     buttons: vec![CardButton { id: "back".into(), label: "Back to it".into(), primary: true }],
//!     auto_dismiss_ms: Some(20_000),
//!     accent: None,
//! };
//! let card = CardHandle::show(spec, |event| println!("card event: {event:?}")).expect("show card");
//! match card.wait(Duration::from_secs(30)) {
//!     Some(CardEvent::Button(id)) => println!("clicked {id}"),
//!     Some(other) => println!("ended: {other:?}"),
//!     None => card.close(),
//! }
//! ```
#![deny(unsafe_op_in_unsafe_fn)]

pub mod card;
pub mod layout;
pub mod settings;
pub mod settings_layout;
pub mod spec;
pub mod today;
pub mod today_layout;

pub use card::{CARD_ALPHA, CardHandle, enable_per_monitor_dpi};
pub use layout::{
    BASE_WIDTH_DIP, ButtonLayout, Interaction, Layout, MAX_BODY_LINES, MAX_TITLE_LINES,
    MIN_WIDTH_DIP, NOTICE_WIDTH_DIP, Rect, TextLine, is_expired, margin_px, pack_mouse_lparam,
    place, progress_fraction, remaining_ms, unpack_mouse_lparam, wrap_text,
};
pub use settings::{
    SaveCallback, SettingsHandle, SettingsModel, SettingsRule, SettingsTargetKind, SettingsWindow,
};
pub use spec::{
    CardButton, CardEvent, CardSpec, Color, DEFAULT_ACCENT, MAX_BUTTONS, Placement, SurfaceError,
};
pub use today::{TodayHandle, TodayWindow};
pub use today_layout::{
    EMPTY_RULES_MESSAGE, RuleRow, TextSlot, TodayLayout, TodayRule, TodayViewModel, bar_fill_width,
    ellipsize, empty_rules_message, format_duration, format_signed_duration, format_used_limit,
    level_name, more_rules_text, status_label,
};
