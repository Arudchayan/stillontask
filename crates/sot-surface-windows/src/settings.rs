//! Settings window: public model/API contract and the Win32/GDI config screen.
//!
//! The public types below ([`SettingsTargetKind`], [`SettingsRule`],
//! [`SettingsModel`], [`SaveCallback`], [`SettingsHandle`],
//! [`SettingsWindow`]) are the contract shared with the tray runtime. The GUI
//! edits a draft copy of [`SettingsModel`] and only calls `on_save` when the
//! user presses Save and the draft validates.
//!
//! Architecture mirrors the Today window: [`SettingsWindow::show`] spawns one
//! dedicated GUI thread that creates a normal resizable window, dark-frames it
//! through DWM (best effort), doubles all GDI painting into a memory DC and
//! runs its own message loop. All geometry and hit-testing live in the pure
//! [`crate::settings_layout`] module.

use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{
    COLORREF, ERROR_CLASS_ALREADY_EXISTS, GetLastError, HGLOBAL, HINSTANCE, HWND, LPARAM, LRESULT,
    POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_OVER, AlphaBlend, BLENDFUNCTION, BeginPaint, BitBlt, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DEFAULT_CHARSET, DRAW_TEXT_FORMAT, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT,
    DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, Ellipse,
    EndPaint, FW_NORMAL, FW_SEMIBOLD, FillRect, GetMonitorInfoW, GetStockObject,
    GetTextExtentPoint32W, HBRUSH, HDC, HFONT, HGDIOBJ, HPEN, IntersectClipRect, InvalidateRect,
    LineTo, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, MoveToEx, NULL_BRUSH,
    NULL_PEN, OUT_TT_PRECIS, PAINTSTRUCT, PS_SOLID, RestoreDC, RoundRect, SRCCOPY, SaveDC,
    ScreenToClient, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, VK_CONTROL, VK_ESCAPE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
    GetClientRect, GetMessageW, GetSystemMetrics, GetWindowLongPtrW, HCURSOR, HICON, IDC_ARROW,
    IDC_HAND, IDC_IBEAM, IsWindow, KillTimer, LoadCursorW, MINMAXINFO, MSG, PostMessageW,
    PostQuitMessage, RegisterClassExW, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA, SW_SHOWNORMAL,
    SWP_NOACTIVATE, SWP_NOZORDER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetCursor,
    SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    SystemParametersInfoW, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP,
    WM_CAPTURECHANGED, WM_CHAR, WM_CLOSE, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND,
    WM_GETMINMAXINFO, WM_KEYDOWN, WM_KILLFOCUS, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_PAINT, WM_SETFOCUS, WM_SIZE, WM_TIMER, WNDCLASS_STYLES, WNDCLASSEXW,
    WS_OVERLAPPEDWINDOW,
};
use windows::core::PCWSTR;

use crate::SurfaceError;
use crate::layout::{Rect, TextLine, px};
use crate::settings_layout::{
    self, Action, BtnState, DayChipLayout, GeneralLayout, LayoutInput, RuleCardLayout,
    ScheduleLayout, SegmentLayout, SegmentedLayout, SettingsLayout, Status, StatusTone,
    StepperLayout, Tab, ToggleLayout, clamp_level, clamp_scroll, input_backspace, input_paste,
    push_utf16, scroll_from_thumb_top, step_idle, step_quiet_min, step_reset_hour,
};
use crate::spec::Color;

// ----- Public contract (shared with the tray runtime) ------------------------

/// Kind of target a rule applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsTargetKind {
    /// Foreground executable (base name, e.g. `discord.exe`).
    App,
    /// Website base domain (e.g. `youtube.com`).
    Site,
    /// Named group from `[groups]` in `config.toml`.
    Group,
}

/// Editable copy of one `[[rules]]` entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsRule {
    /// Stable rule id (`[a-z0-9-]`, unique).
    pub id: String,
    /// Target kind.
    pub target_kind: SettingsTargetKind,
    /// Executable, domain or group name depending on `target_kind`.
    pub target_value: String,
    /// Daily limit in minutes (stored as seconds in config; at least 1).
    pub limit_min: u32,
    /// Weekday bitmask, bit 0 = Monday … bit 6 = Sunday. `0x7f` = every day.
    pub weekday_mask: u8,
    /// Base tone level 0..=4 (Quiet, Gentle, Coach, Snarky, Savage).
    pub level: u8,
    /// Maximum tone level reachable by escalation (>= `level`).
    pub ceiling: u8,
    /// Allow "sharper tone on reopen" escalation.
    pub escalate_on_reopen: bool,
    /// Whether the rule is active.
    pub enabled: bool,
}

/// Editable copy of the app settings and rules shown in the Settings window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsModel {
    /// Opt-in per-user auto-start toggle.
    pub autostart: bool,
    /// Local hour at which the logical day rolls over (0..=23).
    pub reset_hour: u8,
    /// Idle threshold in seconds (1..=3600).
    pub idle_threshold_sec: u32,
    /// Default tone level for rules that do not override it (0..=4).
    pub default_level: u8,
    /// Whether quiet hours clamp the tone at all.
    pub quiet_hours_enabled: bool,
    /// Quiet-hours start in minutes since local midnight (0..=1439).
    pub quiet_start_min: u16,
    /// Quiet-hours end in minutes since local midnight (0..=1439).
    pub quiet_end_min: u16,
    /// Maximum tone level during quiet hours (0..=4).
    pub quiet_max_level: u8,
    /// Names of `[groups]` available for group-target rules (read-only here).
    pub group_names: Vec<String>,
    /// Rules in display order.
    pub rules: Vec<SettingsRule>,
}

/// Callback invoked on the Settings GUI thread when the user saves.
///
/// Return `Ok(())` to show the saved state (clears the dirty marker), or
/// `Err(message)` to show an inline error and keep the window open.
pub type SaveCallback = Box<dyn Fn(SettingsModel) -> Result<(), String> + Send + 'static>;

// ----- Handle plumbing -------------------------------------------------------

const CLASS_NAME: &str = "StillOnTaskSettingsWindow";
const WINDOW_TITLE: &str = "StillOnTask — Settings";
const FONT_FACE: &str = "Segoe UI";
const FONT_MONO_FACE: &str = "Consolas";
const WM_APP_UPDATE: u32 = WM_APP + 1;
const WM_APP_FORCE_CLOSE: u32 = WM_APP + 2;
const TIMER_CARET: usize = 1;
const CARET_BLINK_MS: u32 = 530;
const WHEEL_STEP_DIP: i32 = 64;
const CF_UNICODETEXT: u32 = 13;
const WINDOW_STYLE_FLAGS: WINDOW_STYLE = WS_OVERLAPPEDWINDOW;
/// `WM_MOUSELEAVE` (0x02A3); the windows crate exposes it under
/// `Win32::UI::Controls`, which this crate does not otherwise need.
const WM_MOUSELEAVE: u32 = 0x02A3;

/// State shared between a [`SettingsHandle`] and its GUI thread.
struct Shared {
    /// Raw `HWND` while the window is alive, `0` before creation and after destroy.
    hwnd: AtomicIsize,
    /// `true` from just before `show` returns until `close` or `WM_DESTROY`.
    open: AtomicBool,
    /// Latest model waiting for the GUI thread; newer updates overwrite older ones.
    pending: Mutex<Option<SettingsModel>>,
}

fn lock_pending(shared: &Shared) -> MutexGuard<'_, Option<SettingsModel>> {
    match shared.pending.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn clear_pending(shared: &Shared) {
    *lock_pending(shared) = None;
}

/// Handle to the open Settings window. `Send + Sync`.
///
/// Dropping the handle force-closes the window (without the discard prompt)
/// and waits for the GUI thread to finish.
pub struct SettingsHandle {
    shared: Arc<Shared>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl SettingsHandle {
    /// Replace the displayed model (e.g. after a config reload). Returns false
    /// after the window has closed.
    ///
    /// The new model becomes the draft baseline: dirty state and any inline
    /// error are cleared when the GUI thread applies it.
    pub fn update(&self, model: SettingsModel) -> bool {
        if !self.shared.open.load(Ordering::Acquire) {
            return false;
        }
        {
            let mut pending = lock_pending(&self.shared);
            if !self.shared.open.load(Ordering::Acquire) {
                return false;
            }
            *pending = Some(model);
        }
        let raw = self.shared.hwnd.load(Ordering::Acquire);
        if raw == 0 {
            return false;
        }
        // SAFETY: `raw` is a live HWND published by our GUI thread while `open`
        // is true; PostMessageW only queues a message and fails harmlessly if
        // the window was destroyed concurrently.
        let posted = unsafe {
            PostMessageW(
                Some(HWND(raw as *mut c_void)),
                WM_APP_UPDATE,
                WPARAM(0),
                LPARAM(0),
            )
        }
        .is_ok();
        posted && self.shared.open.load(Ordering::Acquire)
    }

    /// Ask the window to close (bypassing the discard prompt) and wait for its
    /// GUI thread to finish. Safe to call repeatedly and from any thread.
    pub fn close(&self) {
        self.request_close();
        self.join_thread();
    }

    /// Whether the window is still open.
    pub fn is_open(&self) -> bool {
        self.shared.open.load(Ordering::Acquire)
    }

    fn request_close(&self) {
        if !self.shared.open.swap(false, Ordering::AcqRel) {
            return;
        }
        clear_pending(&self.shared);
        let raw = self.shared.hwnd.load(Ordering::Acquire);
        if raw != 0 {
            // SAFETY: `raw` came from our live window; a stale handle only makes
            // PostMessageW fail, which is ignored.
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(raw as *mut c_void)),
                    WM_APP_FORCE_CLOSE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    }

    fn join_thread(&self) {
        let guard = match self.thread.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let Some(handle) = guard.as_ref() else {
            return;
        };
        // Dropping the handle on its own GUI thread cannot join itself.
        if handle.thread().id() == thread::current().id() {
            return;
        }
        drop(guard);
        let handle = {
            let mut guard = match self.thread.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            guard.take()
        };
        if let Some(handle) = handle {
            let _ = handle.join();
        }
    }
}

impl Drop for SettingsHandle {
    fn drop(&mut self) {
        self.request_close();
        self.join_thread();
    }
}

/// Opens the Settings window.
pub struct SettingsWindow;

impl SettingsWindow {
    /// Shows the Settings window on its own GUI thread and returns a handle.
    ///
    /// Returns once the window is visible and ready for updates. Call
    /// [`crate::enable_per_monitor_dpi`] once at process start so sizing is in
    /// physical pixels on mixed-DPI setups.
    pub fn show(
        model: SettingsModel,
        on_save: SaveCallback,
    ) -> Result<SettingsHandle, SurfaceError> {
        let shared = Arc::new(Shared {
            hwnd: AtomicIsize::new(0),
            open: AtomicBool::new(false),
            pending: Mutex::new(None),
        });
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), SurfaceError>>();
        let thread_shared = Arc::clone(&shared);
        let join = thread::Builder::new()
            .name("sot-settings".to_string())
            .spawn(move || gui_thread(model, on_save, thread_shared, ready_tx))
            .map_err(|e| SurfaceError::ThreadSpawn(e.to_string()))?;

        match ready_rx.recv() {
            Ok(Ok(())) => Ok(SettingsHandle {
                shared,
                thread: Mutex::new(Some(join)),
            }),
            Ok(Err(err)) => {
                let _ = join.join();
                Err(err)
            }
            Err(_) => {
                let _ = join.join();
                Err(SurfaceError::ThreadExited)
            }
        }
    }
}

// ----- Palette ---------------------------------------------------------------

const BG: Color = Color::rgb(0x0B, 0x0B, 0x0D);
const SIDEBAR_BG: Color = Color::rgb(0x0F, 0x0F, 0x12);
const SURFACE: Color = Color::rgb(0x14, 0x14, 0x17);
const ELEVATED: Color = Color::rgb(0x1A, 0x1A, 0x1F);
const ELEVATED_HOVER: Color = Color::rgb(0x23, 0x23, 0x2A);
const HAIRLINE: Color = Color::rgb(0x28, 0x28, 0x2F);
const BORDER_STRONG: Color = Color::rgb(0x3C, 0x3C, 0x47);
const TEXT: Color = Color::rgb(0xF4, 0xF4, 0xF5);
const MUTED: Color = Color::rgb(0x9A, 0x9A, 0xA5);
const FAINT: Color = Color::rgb(0x6B, 0x6B, 0x76);
const DISABLED_FG: Color = Color::rgb(0x5E, 0x5E, 0x69);
const ACCENT: Color = Color::rgb(0x7A, 0xA2, 0xFF);
const ACCENT_HOVER: Color = Color::rgb(0x93, 0xB3, 0xFF);
const ACCENT_PRESSED: Color = Color::rgb(0x66, 0x8B, 0xE0);
const ON_ACCENT: Color = Color::rgb(0x0B, 0x0B, 0x0D);
const DANGER: Color = Color::rgb(0xF2, 0x8B, 0x82);
const DANGER_HOVER: Color = Color::rgb(0xFF, 0xA2, 0x9A);
const DANGER_PRESSED: Color = Color::rgb(0xD9, 0x76, 0x6E);
const DANGER_BG: Color = Color::rgb(0x2A, 0x17, 0x19);
const DANGER_BORDER: Color = Color::rgb(0x5A, 0x2C, 0x30);
const DANGER_TEXT: Color = Color::rgb(0xF6, 0xB2, 0xAA);
const SUCCESS: Color = Color::rgb(0x8F, 0xD1, 0x9E);
const WARNING: Color = Color::rgb(0xF2, 0xB6, 0x5A);
const INPUT_BG: Color = Color::rgb(0x0F, 0x0F, 0x12);
const TRACK_OFF: Color = Color::rgb(0x2C, 0x2C, 0x35);
const TRACK_OFF_BORDER: Color = Color::rgb(0x3A, 0x3A, 0x44);
const SCROLL_TRACK: Color = Color::rgb(0x14, 0x14, 0x18);
const SCROLL_THUMB: Color = Color::rgb(0x33, 0x33, 0x3D);
const SCROLL_THUMB_HOVER: Color = Color::rgb(0x4B, 0x4B, 0x58);
const OVERLAY_BG: Color = Color::rgb(0x16, 0x16, 0x1B);

// ----- Small helpers ---------------------------------------------------------

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn colorref(color: Color) -> COLORREF {
    COLORREF(color.to_colorref())
}

fn error_code(err: &windows::core::Error) -> u32 {
    let hr = err.code().0 as u32;
    if hr & 0xFFFF_0000 == 0x8007_0000 {
        hr & 0xFFFF
    } else {
        hr
    }
}

fn effective_dpi(raw: u32) -> u32 {
    if raw >= 48 { raw } else { 96 }
}

fn stroke_px(scale: f32) -> i32 {
    (1.6 * scale).round().max(1.0) as i32
}

// ----- Window geometry (dark frame, initial placement, DPI changes) ---------

fn register_class(hinstance: HINSTANCE) -> Result<(), SurfaceError> {
    let class_name = wide(CLASS_NAME);
    // SAFETY: `class_name` outlives the call; handles are valid or null.
    unsafe {
        let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_else(|_| HCURSOR::default());
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: WNDCLASS_STYLES(0),
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: HICON::default(),
            hCursor: cursor,
            hbrBackground: HBRUSH::default(),
            lpszMenuName: PCWSTR::null(),
            lpszClassName: PCWSTR::from_raw(class_name.as_ptr()),
            hIconSm: HICON::default(),
        };
        if RegisterClassExW(&wc) != 0 {
            return Ok(());
        }
        let err = GetLastError();
        if err == ERROR_CLASS_ALREADY_EXISTS {
            Ok(())
        } else {
            Err(SurfaceError::Win32 {
                call: "RegisterClassExW",
                code: err.0,
            })
        }
    }
}

/// Best-effort dark title bar and rounded frame (Windows 11 DWM attributes;
/// older systems simply ignore the unsupported attributes).
fn apply_dark_frame(hwnd: HWND, frame_bg: Color, frame_text: Color, frame_border: Color) {
    let dark: i32 = 1;
    let caption = colorref(frame_bg);
    let text = colorref(frame_text);
    let border = colorref(frame_border);
    let corner = DWMWCP_ROUND;
    // SAFETY: all pointers reference live stack values of the documented size;
    // failures on older Windows builds are ignored.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const i32 as *const c_void,
            size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &caption as *const COLORREF as *const c_void,
            size_of::<COLORREF>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR,
            &text as *const COLORREF as *const c_void,
            size_of::<COLORREF>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border as *const COLORREF as *const c_void,
            size_of::<COLORREF>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const c_void,
            size_of::<i32>() as u32,
        );
    }
}

fn primary_work_area() -> Rect {
    // SAFETY: `rect` is a valid out-pointer for SPI_GETWORKAREA; the metrics
    // calls take no pointers.
    unsafe {
        let mut rect = RECT::default();
        let ok = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&mut rect as *mut RECT).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok();
        if ok && rect.right > rect.left && rect.bottom > rect.top {
            return Rect::new(rect.left, rect.top, rect.right, rect.bottom);
        }
        let w = GetSystemMetrics(SM_CXSCREEN).max(1);
        let h = GetSystemMetrics(SM_CYSCREEN).max(1);
        Rect::new(0, 0, w, h)
    }
}

fn monitor_work_area(hwnd: HWND) -> Rect {
    // SAFETY: read-only monitor queries; `mi` is a valid out-pointer with its
    // declared size.
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };
        if !monitor.0.is_null() && GetMonitorInfoW(monitor, &mut mi).as_bool() {
            let work = Rect::new(
                mi.rcWork.left,
                mi.rcWork.top,
                mi.rcWork.right,
                mi.rcWork.bottom,
            );
            if work.width() > 0 && work.height() > 0 {
                return work;
            }
        }
        primary_work_area()
    }
}

/// Outer window size (caption + frame + borders) for a client area of
/// `client_w` x `client_h` physical pixels at `dpi`.
fn outer_size_for_client(client_w: i32, client_h: i32, dpi: u32) -> (i32, i32) {
    let dpi = effective_dpi(dpi);
    let client_w = client_w.max(1);
    let client_h = client_h.max(1);
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: client_w,
        bottom: client_h,
    };
    // SAFETY: `rect` is a valid RECT; the call only adjusts its edges.
    let adjusted = unsafe {
        AdjustWindowRectExForDpi(
            &mut rect,
            WINDOW_STYLE_FLAGS,
            false,
            WINDOW_EX_STYLE(0),
            dpi,
        )
    }
    .is_ok();
    if adjusted && rect.right > rect.left && rect.bottom > rect.top {
        (rect.right - rect.left, rect.bottom - rect.top)
    } else {
        let scale = dpi as f32 / 96.0;
        (client_w + px(16, scale), client_h + px(39, scale))
    }
}

/// Clamp `desired` inside `work`, shrinking oversized dimensions and pulling
/// off-screen edges back inside.
fn clamp_to_work(desired: Rect, work: Rect) -> Rect {
    let work_w = work.width().max(1);
    let work_h = work.height().max(1);
    let w = desired.width().clamp(1, work_w);
    let h = desired.height().clamp(1, work_h);
    let x = desired
        .left
        .clamp(work.left, (work.right - w).max(work.left));
    let y = desired.top.clamp(work.top, (work.bottom - h).max(work.top));
    Rect::new(x, y, x + w, y + h)
}

/// Size and centre the freshly created (still hidden) window on the primary
/// monitor at its current DPI, clamped to the work area.
fn apply_initial_geometry(hwnd: HWND) {
    // SAFETY: `hwnd` is the live window on this thread; queries are read-only
    // and SetWindowPos only moves/resizes this window.
    unsafe {
        let dpi = effective_dpi(GetDpiForWindow(hwnd));
        let scale = dpi as f32 / 96.0;
        let work = primary_work_area();
        let (w, h) = outer_size_for_client(
            px(settings_layout::DEFAULT_WIDTH_DIP, scale),
            px(settings_layout::DEFAULT_HEIGHT_DIP, scale),
            dpi,
        );
        let w = w.min(work.width()).max(1);
        let h = h.min(work.height()).max(1);
        let x = work.left + ((work.width() - w) / 2).max(0);
        let y = work.top + ((work.height() - h) / 2).max(0);
        let _ = SetWindowPos(hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

/// Apply a DPI change: scale the default size when the OS supplied no usable
/// suggested rectangle, then clamp to the nearest monitor's work area.
fn handle_dpi_changed(hwnd: HWND, new_dpi: u32, suggested: Option<Rect>) {
    // SAFETY: `hwnd` is the live window on the GUI thread; queries are read-only
    // and SetWindowPos only moves/resizes this window.
    unsafe {
        let dpi = effective_dpi(new_dpi);
        let work = monitor_work_area(hwnd);
        let desired = match suggested {
            Some(rect) if rect.width() > 0 && rect.height() > 0 => rect,
            _ => {
                let scale = dpi as f32 / 96.0;
                let (w, h) = outer_size_for_client(
                    px(settings_layout::DEFAULT_WIDTH_DIP, scale),
                    px(settings_layout::DEFAULT_HEIGHT_DIP, scale),
                    dpi,
                );
                let w = w.min(work.width()).max(1);
                let h = h.min(work.height()).max(1);
                let x = work.left + ((work.width() - w) / 2).max(0);
                let y = work.top + ((work.height() - h) / 2).max(0);
                Rect::new(x, y, x + w, y + h)
            }
        };
        let clamped = clamp_to_work(desired, work);
        let _ = SetWindowPos(
            hwnd,
            None,
            clamped.left,
            clamped.top,
            clamped.width(),
            clamped.height(),
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

// ----- GUI-thread state ------------------------------------------------------

struct WindowState {
    shared: Arc<Shared>,
    draft: SettingsModel,
    on_save: SaveCallback,
    tab: Tab,
    /// Per-tab scroll offsets; clamped whenever the layout is computed.
    scroll: [i32; 3],
    status: Status,
    focused_rule: Option<usize>,
    /// Whole target text is selected: the next insertion replaces it.
    select_all: bool,
    pending_high: Option<u16>,
    caret_visible: bool,
    confirm_discard: bool,
    hover: Option<Action>,
    pressed: Option<Action>,
    /// Active scrollbar drag: `(grab offset inside thumb, thumb height)`.
    scroll_drag: Option<(i32, i32)>,
    hover_scrollbar: bool,
    tracking_leave: bool,
    captured: bool,
    dpi: u32,
}

impl WindowState {
    fn is_dirty(&self) -> bool {
        !matches!(self.status, Status::Clean | Status::Saved)
    }

    fn mark_dirty(&mut self) {
        if !matches!(self.status, Status::Dirty) {
            self.status = Status::Dirty;
        }
        self.caret_visible = true;
    }

    fn compute_layout(&self, width: i32, height: i32, dpi: u32) -> SettingsLayout {
        let scale = effective_dpi(dpi) as f32 / 96.0;
        SettingsLayout::compute(&LayoutInput {
            model: &self.draft,
            tab: self.tab,
            scroll_y: self.scroll[self.tab.index()],
            width,
            height,
            scale,
            status: &self.status,
            focused_rule: self.focused_rule,
            confirm_discard: self.confirm_discard,
        })
    }

    fn layout_for(&self, hwnd: HWND) -> Option<SettingsLayout> {
        let mut rc = RECT::default();
        // SAFETY: `rc` is a valid out-pointer for the live window.
        unsafe { GetClientRect(hwnd, &mut rc).ok()? };
        let (w, h) = (rc.right - rc.left, rc.bottom - rc.top);
        if w <= 0 || h <= 0 {
            return None;
        }
        Some(self.compute_layout(w, h, self.dpi))
    }

    fn clamp_scroll(&mut self, hwnd: HWND) {
        if let Some(layout) = self.layout_for(hwnd) {
            self.scroll[self.tab.index()] = layout.scroll_y;
        }
    }

    fn blur(&mut self, hwnd: HWND) {
        if self.focused_rule.take().is_some() {
            self.select_all = false;
            self.pending_high = None;
            self.caret_visible = true;
            // SAFETY: live window on this thread; killing an unset timer is a no-op.
            unsafe {
                let _ = KillTimer(Some(hwnd), TIMER_CARET);
            }
        }
    }

    fn start_caret_timer(&self, hwnd: HWND) {
        // SAFETY: live window on this thread; timer ids are per-window.
        unsafe {
            SetTimer(Some(hwnd), TIMER_CARET, CARET_BLINK_MS, None);
        }
    }

    fn set_scroll_from_thumb(&mut self, layout: &SettingsLayout, thumb_top: i32, thumb_h: i32) {
        if let Some(sb) = &layout.pane.scrollbar {
            let view_h = layout.pane.viewport.height();
            let content_h = view_h + layout.scroll_max;
            let next = scroll_from_thumb_top(sb.track, content_h, view_h, thumb_top, thumb_h);
            self.scroll[self.tab.index()] = clamp_scroll(next, content_h, view_h);
        }
    }

    fn scroll_rule_into_view(&mut self, hwnd: HWND, index: usize) {
        let Some(layout) = self.layout_for(hwnd) else {
            return;
        };
        let Some(card) = layout.rules.iter().find(|card| card.index == index) else {
            return;
        };
        let vp = layout.pane.viewport;
        let delta = if card.rect.top < vp.top {
            card.rect.top - vp.top
        } else if card.rect.bottom > vp.bottom {
            card.rect.bottom - vp.bottom
        } else {
            0
        };
        if delta != 0 {
            let idx = self.tab.index();
            self.scroll[idx] = (layout.scroll_y + delta).max(0);
            self.clamp_scroll(hwnd);
        }
    }

    /// Validate and save. Clean/saved states are a no-op; invalid drafts never
    /// reach the callback.
    fn try_save(&mut self, hwnd: HWND) {
        if matches!(self.status, Status::Clean | Status::Saved) {
            return;
        }
        match self.draft.validate() {
            Err(err) => {
                self.status = Status::Invalid(err);
                if let Some(index) = self.status.invalid_rule()
                    && self.tab == Tab::Rules
                {
                    self.scroll_rule_into_view(hwnd, index);
                    // Jump straight back into an empty editable target field so
                    // the user can fix it without another click (typing replaces
                    // any leftover whitespace).
                    let focus_target = self.draft.rules.get(index).is_some_and(|rule| {
                        rule.target_kind != SettingsTargetKind::Group
                            && rule.target_value.trim().is_empty()
                    });
                    if focus_target {
                        self.focused_rule = Some(index);
                        self.select_all = true;
                        self.pending_high = None;
                        self.caret_visible = true;
                        self.start_caret_timer(hwnd);
                    }
                }
            }
            Ok(()) => {
                let draft = self.draft.clone();
                let on_save = &self.on_save;
                // Never let a panicking callback unwind across the window procedure.
                let result =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| on_save(draft)));
                self.status = match result {
                    Ok(Ok(())) => Status::Saved,
                    Ok(Err(message)) => {
                        let trimmed = message.trim();
                        Status::SaveError(if trimmed.is_empty() {
                            "Save failed.".to_string()
                        } else {
                            trimmed.to_string()
                        })
                    }
                    Err(_) => Status::SaveError("Save failed unexpectedly.".to_string()),
                };
            }
        }
        // SAFETY: live window on this thread.
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }

    /// Apply a click action to the draft. Returns `true` when the window
    /// should be destroyed (Discard confirmed).
    fn apply_action(&mut self, hwnd: HWND, action: Action) -> bool {
        match action {
            Action::Nav(tab) => {
                if self.tab != tab {
                    self.tab = tab;
                    self.blur(hwnd);
                }
            }
            Action::Save => self.try_save(hwnd),
            Action::Close => {
                if self.is_dirty() {
                    self.confirm_discard = true;
                    self.blur(hwnd);
                } else {
                    return true;
                }
            }
            Action::AddRule => {
                let index = self.draft.add_rule();
                self.tab = Tab::Rules;
                self.focused_rule = Some(index);
                self.select_all = true;
                self.pending_high = None;
                self.caret_visible = true;
                self.mark_dirty();
                self.start_caret_timer(hwnd);
                // The new rule is appended last: jump to the bottom so it is in view.
                if let Some(layout) = self.layout_for(hwnd) {
                    self.scroll[Tab::Rules.index()] = layout.scroll_max;
                }
            }
            Action::Kind(i) => {
                if self.draft.cycle_kind(i) {
                    self.mark_dirty();
                    if self.focused_rule == Some(i) {
                        self.blur(hwnd);
                    }
                }
            }
            Action::FocusTarget(i) => {
                let Some(rule) = self.draft.rules.get(i) else {
                    return false;
                };
                if rule.target_kind == SettingsTargetKind::Group {
                    if self.draft.cycle_group(i) {
                        self.mark_dirty();
                    }
                    if self.focused_rule == Some(i) {
                        self.blur(hwnd);
                    }
                } else {
                    let was_focused = self.focused_rule == Some(i);
                    self.focused_rule = Some(i);
                    self.select_all = !was_focused;
                    self.pending_high = None;
                    self.caret_visible = true;
                    self.start_caret_timer(hwnd);
                }
            }
            Action::ToggleEnabled(i) => {
                if let Some(rule) = self.draft.rules.get_mut(i) {
                    rule.enabled = !rule.enabled;
                    self.mark_dirty();
                }
            }
            Action::DeleteRule(i) => {
                if self.draft.remove_rule(i).is_some() {
                    match self.focused_rule {
                        Some(f) if f == i => self.blur(hwnd),
                        Some(f) if f > i => self.focused_rule = Some(f - 1),
                        _ => {}
                    }
                    self.mark_dirty();
                    self.clamp_scroll(hwnd);
                }
            }
            Action::LimitDelta(i, delta) => {
                if let Some(rule) = self.draft.rules.get_mut(i)
                    && rule.step_limit(delta)
                {
                    self.mark_dirty();
                }
            }
            Action::Weekday(i, day) => {
                if let Some(rule) = self.draft.rules.get_mut(i)
                    && rule.toggle_weekday(day)
                {
                    self.mark_dirty();
                }
            }
            Action::Tone(i, level) => {
                if let Some(rule) = self.draft.rules.get_mut(i)
                    && rule.set_level(level)
                {
                    self.mark_dirty();
                }
            }
            Action::Escalate(i) => {
                if let Some(rule) = self.draft.rules.get_mut(i) {
                    let next = !rule.escalate_on_reopen;
                    if rule.set_escalate(next) {
                        self.mark_dirty();
                    }
                }
            }
            Action::QuietEnabled => {
                self.draft.quiet_hours_enabled = !self.draft.quiet_hours_enabled;
                self.mark_dirty();
            }
            Action::QuietStartDelta(delta) => {
                if self.draft.quiet_hours_enabled {
                    let next = step_quiet_min(self.draft.quiet_start_min, delta);
                    if next != self.draft.quiet_start_min {
                        self.draft.quiet_start_min = next;
                        self.mark_dirty();
                    }
                }
            }
            Action::QuietEndDelta(delta) => {
                if self.draft.quiet_hours_enabled {
                    let next = step_quiet_min(self.draft.quiet_end_min, delta);
                    if next != self.draft.quiet_end_min {
                        self.draft.quiet_end_min = next;
                        self.mark_dirty();
                    }
                }
            }
            Action::QuietMaxTone(level) => {
                if self.draft.quiet_hours_enabled {
                    let level = clamp_level(level);
                    if self.draft.quiet_max_level != level {
                        self.draft.quiet_max_level = level;
                        self.mark_dirty();
                    }
                }
            }
            Action::ResetHourDelta(delta) => {
                let next = step_reset_hour(self.draft.reset_hour, delta);
                if next != self.draft.reset_hour {
                    self.draft.reset_hour = next;
                    self.mark_dirty();
                }
            }
            Action::IdleDelta(delta) => {
                let next = step_idle(self.draft.idle_threshold_sec, delta);
                if next != self.draft.idle_threshold_sec {
                    self.draft.idle_threshold_sec = next;
                    self.mark_dirty();
                }
            }
            Action::Autostart => {
                self.draft.autostart = !self.draft.autostart;
                self.mark_dirty();
            }
            Action::DefaultTone(level) => {
                let level = clamp_level(level);
                if self.draft.default_level != level {
                    self.draft.default_level = level;
                    self.mark_dirty();
                }
            }
            Action::ConfirmDiscard => return true,
            Action::ConfirmCancel => {
                self.confirm_discard = false;
            }
        }
        false
    }

    /// Replace the draft with a model pushed through [`SettingsHandle::update`].
    fn replace_model(&mut self, hwnd: HWND, model: SettingsModel) {
        self.draft = model;
        self.status = Status::Clean;
        self.confirm_discard = false;
        self.pressed = None;
        self.scroll_drag = None;
        self.blur(hwnd);
        self.clamp_scroll(hwnd);
    }

    fn update_cursor(&self) {
        if self.scroll_drag.is_some() {
            return;
        }
        let cursor = match self.hover {
            Some(Action::FocusTarget(i)) => {
                let is_group = self
                    .draft
                    .rules
                    .get(i)
                    .is_some_and(|rule| rule.target_kind == SettingsTargetKind::Group);
                if is_group { IDC_HAND } else { IDC_IBEAM }
            }
            Some(_) => IDC_HAND,
            None => IDC_ARROW,
        };
        // SAFETY: loading a shared system cursor and setting it has no lifetime
        // requirements; failures leave the previous cursor in place.
        unsafe {
            if let Ok(handle) = LoadCursorW(None, cursor) {
                SetCursor(Some(handle));
            }
        }
    }

    /// Apply one UTF-16 code unit (or backspace, 0x08) to the focused target
    /// field. Returns `true` when the draft changed.
    fn type_unit(&mut self, unit: u16) -> bool {
        let Some(index) = self.focused_rule else {
            return false;
        };
        let Some(rule) = self.draft.rules.get_mut(index) else {
            return false;
        };
        if rule.target_kind == SettingsTargetKind::Group {
            return false;
        }
        let changed = if unit == 0x08 {
            self.pending_high = None;
            input_backspace(&mut rule.target_value, &mut self.select_all)
        } else {
            push_utf16(
                &mut rule.target_value,
                unit,
                &mut self.pending_high,
                &mut self.select_all,
            )
        };
        if changed {
            self.mark_dirty();
        }
        changed
    }
}

/// Read Unicode text from the clipboard. Returns `None` when the clipboard is
/// unavailable or holds no text.
unsafe fn read_clipboard_text() -> Option<String> {
    // SAFETY: the clipboard is opened and closed symmetrically on this thread;
    // the global memory block is only read while locked.
    unsafe {
        OpenClipboard(None).ok()?;
        let mut out = None;
        if let Ok(handle) = GetClipboardData(CF_UNICODETEXT)
            && !handle.0.is_null()
        {
            let hglobal = HGLOBAL(handle.0);
            let size = GlobalSize(hglobal);
            let ptr = GlobalLock(hglobal) as *const u16;
            if !ptr.is_null() && size >= 2 {
                // Cap the read: target fields only accept 64 characters.
                let max_units = (size / 2).min(4096);
                let mut len = 0_usize;
                while len < max_units && *ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(ptr, len);
                out = Some(String::from_utf16_lossy(slice));
                let _ = GlobalUnlock(hglobal);
            }
        }
        let _ = CloseClipboard();
        out
    }
}

// ----- GUI thread ------------------------------------------------------------

fn gui_thread(
    model: SettingsModel,
    on_save: SaveCallback,
    shared: Arc<Shared>,
    ready: Sender<Result<(), SurfaceError>>,
) {
    // SAFETY: every Win32 call below follows its documented contract; the
    // window, the boxed `WindowState` and the message loop live on this thread.
    unsafe {
        let hmodule = match GetModuleHandleW(None) {
            Ok(module) => module,
            Err(err) => {
                let _ = ready.send(Err(SurfaceError::Win32 {
                    call: "GetModuleHandleW",
                    code: error_code(&err),
                }));
                return;
            }
        };
        let hinstance = HINSTANCE(hmodule.0);
        if let Err(err) = register_class(hinstance) {
            let _ = ready.send(Err(err));
            return;
        }

        let class_name = wide(CLASS_NAME);
        let title = wide(WINDOW_TITLE);
        let hwnd = match CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR::from_raw(class_name.as_ptr()),
            PCWSTR::from_raw(title.as_ptr()),
            WINDOW_STYLE_FLAGS,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            None,
            None,
            Some(hinstance),
            None,
        ) {
            Ok(hwnd) => hwnd,
            Err(err) => {
                let _ = ready.send(Err(SurfaceError::Win32 {
                    call: "CreateWindowExW",
                    code: error_code(&err),
                }));
                return;
            }
        };

        let state = Box::new(WindowState {
            shared: Arc::clone(&shared),
            draft: model,
            on_save,
            tab: Tab::Rules,
            scroll: [0; 3],
            status: Status::Clean,
            focused_rule: None,
            select_all: false,
            pending_high: None,
            caret_visible: true,
            confirm_discard: false,
            hover: None,
            pressed: None,
            scroll_drag: None,
            hover_scrollbar: false,
            tracking_leave: false,
            captured: false,
            dpi: 96,
        });
        let state_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
        (*state_ptr).dpi = effective_dpi(GetDpiForWindow(hwnd));

        apply_dark_frame(hwnd, BG, TEXT, HAIRLINE);
        apply_initial_geometry(hwnd);

        // Publish the handle before showing the window: `WM_DESTROY` clears
        // `open`/`hwnd`, so setting them afterwards could resurrect a closed
        // window's state.
        shared.hwnd.store(hwnd.0 as isize, Ordering::Release);
        shared.open.store(true, Ordering::Release);
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        let _ = SetForegroundWindow(hwnd);

        if IsWindow(Some(hwnd)).as_bool() && shared.open.load(Ordering::Acquire) {
            if ready.send(Ok(())).is_err() {
                // The caller vanished before receiving the handle; tear down.
                let _ = DestroyWindow(hwnd);
            }
        } else {
            shared.open.store(false, Ordering::Release);
            shared.hwnd.store(0, Ordering::Release);
            let _ = ready.send(Err(SurfaceError::ThreadExited));
        }

        let mut msg = MSG::default();
        loop {
            let result = GetMessageW(&mut msg, None, 0, 0);
            if result.0 <= 0 {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // Normally WM_CLOSE/WM_DESTROY already destroyed the window.
        if IsWindow(Some(hwnd)).as_bool() {
            let _ = DestroyWindow(hwnd);
        }
        shared.open.store(false, Ordering::Release);
        shared.hwnd.store(0, Ordering::Release);
        clear_pending(&shared);
        // SAFETY: `state_ptr` came from `Box::into_raw` above; `WM_DESTROY`
        // cleared `GWLP_USERDATA` and the message loop has ended, so nothing
        // references the state anymore.
        drop(Box::from_raw(state_ptr));
    }
}

// ----- Window procedure ------------------------------------------------------

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: `hwnd` belongs to this module's class on the GUI thread that owns
    // it; `GWLP_USERDATA` is either 0 or the live `WindowState` allocated in
    // `gui_thread` for the lifetime of the window. Pointer payloads are only
    // dereferenced in the message arms documented to carry them.
    unsafe {
        if msg == WM_ERASEBKGND {
            // The whole client area is painted from a memory DC in WM_PAINT.
            return LRESULT(1);
        }
        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
        if state_ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                if !hdc.0.is_null() {
                    paint(hdc, hwnd, &*state_ptr);
                }
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_APP_UPDATE => {
                let state = &mut *state_ptr;
                let next = lock_pending(&state.shared).take();
                if let Some(model) = next {
                    state.replace_model(hwnd, model);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_APP_FORCE_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_CLOSE => {
                let state = &mut *state_ptr;
                if state.is_dirty() {
                    state.confirm_discard = true;
                    state.blur(hwnd);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                } else {
                    let _ = DestroyWindow(hwnd);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                {
                    let state = &*state_ptr;
                    let _ = KillTimer(Some(hwnd), TIMER_CARET);
                    state.shared.open.store(false, Ordering::Release);
                    state.shared.hwnd.store(0, Ordering::Release);
                    clear_pending(&state.shared);
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                PostQuitMessage(0);
                LRESULT(0)
            }
            WM_SIZE => {
                let state = &mut *state_ptr;
                state.clamp_scroll(hwnd);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_GETMINMAXINFO => {
                if lparam.0 != 0 {
                    let state = &*state_ptr;
                    let scale = effective_dpi(state.dpi) as f32 / 96.0;
                    let (min_w, min_h) = outer_size_for_client(
                        px(settings_layout::MIN_WIDTH_DIP, scale),
                        px(settings_layout::MIN_HEIGHT_DIP, scale),
                        state.dpi,
                    );
                    // SAFETY: WM_GETMINMAXINFO's lparam is a MINMAXINFO pointer.
                    let info = &mut *(lparam.0 as *mut MINMAXINFO);
                    info.ptMinTrackSize.x = min_w;
                    info.ptMinTrackSize.y = min_h;
                }
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let state = &mut *state_ptr;
                let new_dpi = (wparam.0 & 0xFFFF) as u32;
                if new_dpi >= 48 {
                    state.dpi = new_dpi;
                }
                let suggested = if lparam.0 != 0 {
                    // SAFETY: WM_DPICHANGED's lparam is a suggested window RECT.
                    let r = *(lparam.0 as *const RECT);
                    Some(Rect::new(r.left, r.top, r.right, r.bottom))
                } else {
                    None
                };
                handle_dpi_changed(hwnd, new_dpi, suggested);
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let (x, y) = crate::layout::unpack_mouse_lparam(lparam.0);
                let state = &mut *state_ptr;
                if !state.tracking_leave {
                    let mut tme = windows::Win32::UI::Input::KeyboardAndMouse::TRACKMOUSEEVENT {
                        cbSize: size_of::<
                            windows::Win32::UI::Input::KeyboardAndMouse::TRACKMOUSEEVENT,
                        >() as u32,
                        dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    if windows::Win32::UI::Input::KeyboardAndMouse::TrackMouseEvent(&mut tme)
                        .is_ok()
                    {
                        state.tracking_leave = true;
                    }
                }
                let Some(layout) = state.layout_for(hwnd) else {
                    return LRESULT(0);
                };
                if let Some((grab, thumb_h)) = state.scroll_drag {
                    state.set_scroll_from_thumb(&layout, y - grab, thumb_h);
                    state.hover = None;
                    state.hover_scrollbar = false;
                    let _ = InvalidateRect(Some(hwnd), None, false);
                } else {
                    let hit = layout.hit(x, y);
                    let over_scroll = layout
                        .pane
                        .scrollbar
                        .as_ref()
                        .is_some_and(|sb| sb.thumb.contains(x, y));
                    if hit != state.hover || over_scroll != state.hover_scrollbar {
                        state.hover = hit;
                        state.hover_scrollbar = over_scroll;
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    state.update_cursor();
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                let state = &mut *state_ptr;
                state.tracking_leave = false;
                if state.hover.is_some() || state.hover_scrollbar {
                    state.hover = None;
                    state.hover_scrollbar = false;
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let (x, y) = crate::layout::unpack_mouse_lparam(lparam.0);
                let state = &mut *state_ptr;
                let Some(layout) = state.layout_for(hwnd) else {
                    return LRESULT(0);
                };
                // Scrollbar thumb / track presses start a drag.
                if let Some(sb) = &layout.pane.scrollbar
                    && (sb.thumb.contains(x, y) || sb.track.contains(x, y))
                {
                    state.blur(hwnd);
                    let thumb_h = sb.thumb.height();
                    let on_thumb = sb.thumb.contains(x, y);
                    let grab = if on_thumb {
                        y - sb.thumb.top
                    } else {
                        thumb_h / 2
                    };
                    if !on_thumb {
                        state.set_scroll_from_thumb(&layout, y - grab, thumb_h);
                    }
                    state.scroll_drag = Some((grab, thumb_h));
                    state.pressed = None;
                    state.hover = None;
                    if !state.captured {
                        SetCapture(hwnd);
                        state.captured = true;
                    }
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }
                let hit = layout.hit(x, y);
                if let Some(focused) = state.focused_rule
                    && hit != Some(Action::FocusTarget(focused))
                {
                    state.blur(hwnd);
                }
                state.pressed = hit;
                state.hover = hit;
                state.hover_scrollbar = false;
                if hit.is_some() && !state.captured {
                    SetCapture(hwnd);
                    state.captured = true;
                }
                state.update_cursor();
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (x, y) = crate::layout::unpack_mouse_lparam(lparam.0);
                let state = &mut *state_ptr;
                let Some(layout) = state.layout_for(hwnd) else {
                    return LRESULT(0);
                };
                if state.scroll_drag.take().is_some() {
                    if state.captured {
                        let _ = ReleaseCapture();
                        state.captured = false;
                    }
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }
                let hit = layout.hit(x, y);
                let clicked = match (state.pressed.take(), hit) {
                    (Some(pressed), Some(released)) if pressed == released => Some(released),
                    _ => None,
                };
                if state.captured {
                    // May synchronously deliver WM_CAPTURECHANGED (clears press).
                    let _ = ReleaseCapture();
                    state.captured = false;
                }
                if let Some(action) = clicked
                    && state.apply_action(hwnd, action)
                {
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                if let Some(layout) = state.layout_for(hwnd) {
                    state.hover = layout.hit(x, y);
                    state.hover_scrollbar = layout
                        .pane
                        .scrollbar
                        .as_ref()
                        .is_some_and(|sb| sb.thumb.contains(x, y));
                }
                state.update_cursor();
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                let state = &mut *state_ptr;
                state.captured = false;
                state.pressed = None;
                state.scroll_drag = None;
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let state = &mut *state_ptr;
                let delta = i32::from((wparam.0 >> 16) as u16 as i16);
                let sx = i32::from((lparam.0 & 0xFFFF) as u16 as i16);
                let sy = i32::from(((lparam.0 >> 16) & 0xFFFF) as u16 as i16);
                let mut pt = POINT { x: sx, y: sy };
                let _ = ScreenToClient(hwnd, &mut pt);
                let Some(layout) = state.layout_for(hwnd) else {
                    return LRESULT(0);
                };
                if delta != 0 && !state.confirm_discard && layout.pane.rect.contains(pt.x, pt.y) {
                    let scale = effective_dpi(state.dpi) as f32 / 96.0;
                    let step = px(WHEEL_STEP_DIP, scale);
                    let mut notches = -delta / 120;
                    if notches == 0 {
                        notches = if delta > 0 { -1 } else { 1 };
                    }
                    let view_h = layout.pane.viewport.height();
                    let content_h = view_h + layout.scroll_max;
                    let idx = state.tab.index();
                    let next = clamp_scroll(state.scroll[idx] + notches * step, content_h, view_h);
                    if next != layout.scroll_y {
                        state.scroll[idx] = next;
                        state.hover_scrollbar = false;
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                }
                LRESULT(0)
            }
            WM_CHAR => {
                let state = &mut *state_ptr;
                let editable_focus = state
                    .focused_rule
                    .and_then(|index| state.draft.rules.get(index))
                    .is_some_and(|rule| rule.target_kind != SettingsTargetKind::Group);
                if editable_focus {
                    let unit = wparam.0 as u16;
                    // Tab / Enter / Esc are handled as key presses, not text.
                    if unit != 0x09 && unit != 0x0D && unit != 0x1B && state.type_unit(unit) {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    return LRESULT(0);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_KEYDOWN => {
                let state = &mut *state_ptr;
                let key = wparam.0 as u16;
                let ctrl = (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0;
                let editable_focus = state
                    .focused_rule
                    .and_then(|index| state.draft.rules.get(index))
                    .is_some_and(|rule| rule.target_kind != SettingsTargetKind::Group);
                if ctrl && editable_focus && key == u16::from(b'V') {
                    if let Some(text) = read_clipboard_text()
                        && let Some(index) = state.focused_rule
                        && let Some(rule) = state.draft.rules.get_mut(index)
                    {
                        let changed =
                            input_paste(&mut rule.target_value, &text, &mut state.select_all);
                        if changed {
                            state.mark_dirty();
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                    return LRESULT(0);
                }
                if ctrl && editable_focus && key == u16::from(b'A') {
                    state.select_all = true;
                    state.caret_visible = true;
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }
                if key == VK_ESCAPE.0 {
                    if state.focused_rule.is_some() {
                        state.blur(hwnd);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        return LRESULT(0);
                    }
                    if state.confirm_discard {
                        state.confirm_discard = false;
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        return LRESULT(0);
                    }
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_SETFOCUS => {
                let state = &mut *state_ptr;
                state.caret_visible = true;
                if state.focused_rule.is_some() && !state.confirm_discard {
                    state.start_caret_timer(hwnd);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_KILLFOCUS => {
                let state = &mut *state_ptr;
                state.caret_visible = true;
                let _ = KillTimer(Some(hwnd), TIMER_CARET);
                LRESULT(0)
            }
            WM_TIMER => {
                if wparam.0 == TIMER_CARET {
                    let state = &mut *state_ptr;
                    if state.focused_rule.is_some() && !state.confirm_discard {
                        state.caret_visible = !state.caret_visible;
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    } else {
                        let _ = KillTimer(Some(hwnd), TIMER_CARET);
                    }
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

// ----- GDI fonts and primitives ---------------------------------------------

struct Fonts {
    brand: HFONT,
    suffix: HFONT,
    status: HFONT,
    button: HFONT,
    page_title: HFONT,
    card_title: HFONT,
    body: HFONT,
    body_bold: HFONT,
    control: HFONT,
    control_bold: HFONT,
    micro: HFONT,
    micro_bold: HFONT,
    nav: HFONT,
    nav_bold: HFONT,
    overlay_title: HFONT,
    empty: HFONT,
    mono: HFONT,
}

impl Fonts {
    /// # Safety
    /// `scale` must be finite and positive. Creates GDI fonts that must be
    /// released with [`Fonts::delete`] on the same thread.
    unsafe fn new(scale: f32) -> Fonts {
        let face = wide(FONT_FACE);
        let mono_face = wide(FONT_MONO_FACE);
        let normal = FW_NORMAL.0 as i32;
        let semibold = FW_SEMIBOLD.0 as i32;
        // SAFETY: `face` / `mono_face` outlive every CreateFontW call.
        unsafe {
            let make = |dip: i32, weight: i32, name: &[u16]| {
                create_font(px(dip, scale).max(1), weight, name)
            };
            Fonts {
                brand: make(15, semibold, &face),
                suffix: make(14, normal, &face),
                status: make(12, normal, &face),
                button: make(12, semibold, &face),
                page_title: make(24, semibold, &face),
                card_title: make(15, semibold, &face),
                body: make(13, normal, &face),
                body_bold: make(13, semibold, &face),
                control: make(12, normal, &face),
                control_bold: make(12, semibold, &face),
                micro: make(11, normal, &face),
                micro_bold: make(11, semibold, &face),
                nav: make(13, normal, &face),
                nav_bold: make(13, semibold, &face),
                overlay_title: make(16, semibold, &face),
                empty: make(13, normal, &face),
                mono: make(12, normal, &mono_face),
            }
        }
    }

    fn all(&self) -> [HFONT; 17] {
        [
            self.brand,
            self.suffix,
            self.status,
            self.button,
            self.page_title,
            self.card_title,
            self.body,
            self.body_bold,
            self.control,
            self.control_bold,
            self.micro,
            self.micro_bold,
            self.nav,
            self.nav_bold,
            self.overlay_title,
            self.empty,
            self.mono,
        ]
    }

    /// # Safety
    /// Must be called on the thread that created the fonts, after all painting
    /// with them is done.
    unsafe fn delete(&self) {
        for font in self.all() {
            if !font.0.is_null() {
                // SAFETY: each font was created by `Fonts::new` and is not selected.
                unsafe {
                    let _ = DeleteObject(HGDIOBJ(font.0));
                }
            }
        }
    }
}

/// # Safety
/// `face` must be NUL-terminated.
unsafe fn create_font(font_px: i32, weight: i32, face: &[u16]) -> HFONT {
    // SAFETY: documented CreateFontW arguments; `face` outlives the call.
    unsafe {
        CreateFontW(
            -font_px.max(1),
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_TT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0, // DEFAULT_PITCH | FF_DONTCARE
            PCWSTR::from_raw(face.as_ptr()),
        )
    }
}

fn text_flags_left() -> DRAW_TEXT_FORMAT {
    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS
}

fn text_flags_left_plain() -> DRAW_TEXT_FORMAT {
    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX
}

fn text_flags_center() -> DRAW_TEXT_FORMAT {
    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS
}

fn text_flags_right() -> DRAW_TEXT_FORMAT {
    DT_RIGHT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn fill_rect(hdc: HDC, rect: Rect, color: Color) {
    // SAFETY: valid DC; brush is created and deleted within the call.
    unsafe {
        if rect.width() <= 0 || rect.height() <= 0 {
            return;
        }
        let brush = CreateSolidBrush(colorref(color));
        if brush.0.is_null() {
            return;
        }
        let r = RECT {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        };
        let _ = FillRect(hdc, &r, brush);
        let _ = DeleteObject(HGDIOBJ(brush.0));
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn round_rect(
    hdc: HDC,
    rect: Rect,
    radius_px: i32,
    fill: Option<Color>,
    border: Option<(Color, i32)>,
) {
    // SAFETY: valid DC; created objects are selected, restored and deleted.
    unsafe {
        if rect.width() <= 0 || rect.height() <= 0 || (fill.is_none() && border.is_none()) {
            return;
        }
        let mut own_brush = false;
        let brush = match fill {
            Some(color) => {
                let owned = CreateSolidBrush(colorref(color));
                if owned.0.is_null() {
                    HBRUSH(GetStockObject(NULL_BRUSH).0)
                } else {
                    own_brush = true;
                    owned
                }
            }
            None => HBRUSH(GetStockObject(NULL_BRUSH).0),
        };
        let mut own_pen = false;
        let pen = match border {
            Some((color, width)) => {
                let owned = CreatePen(PS_SOLID, width.max(1), colorref(color));
                if owned.0.is_null() {
                    HPEN(GetStockObject(NULL_PEN).0)
                } else {
                    own_pen = true;
                    owned
                }
            }
            None => HPEN(GetStockObject(NULL_PEN).0),
        };
        let old_brush = SelectObject(hdc, HGDIOBJ(brush.0));
        let old_pen = SelectObject(hdc, HGDIOBJ(pen.0));
        let d = (radius_px.max(0) * 2).min(rect.width()).min(rect.height());
        let _ = RoundRect(hdc, rect.left, rect.top, rect.right, rect.bottom, d, d);
        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        if own_brush {
            let _ = DeleteObject(HGDIOBJ(brush.0));
        }
        if own_pen {
            let _ = DeleteObject(HGDIOBJ(pen.0));
        }
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn fill_ellipse(hdc: HDC, rect: Rect, color: Color) {
    // SAFETY: valid DC; brush/pen are restored and deleted before returning.
    unsafe {
        if rect.width() <= 0 || rect.height() <= 0 {
            return;
        }
        let brush = CreateSolidBrush(colorref(color));
        if brush.0.is_null() {
            return;
        }
        let null_pen = HPEN(GetStockObject(NULL_PEN).0);
        let old_brush = SelectObject(hdc, HGDIOBJ(brush.0));
        let old_pen = SelectObject(hdc, HGDIOBJ(null_pen.0));
        let _ = Ellipse(hdc, rect.left, rect.top, rect.right, rect.bottom);
        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        let _ = DeleteObject(HGDIOBJ(brush.0));
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn stroke_line(hdc: HDC, x1: i32, y1: i32, x2: i32, y2: i32, color: Color, width: i32) {
    // SAFETY: valid DC; pen is restored and deleted before returning.
    unsafe {
        let pen = CreatePen(PS_SOLID, width.max(1), colorref(color));
        if pen.0.is_null() {
            return;
        }
        let old_pen = SelectObject(hdc, HGDIOBJ(pen.0));
        let _ = MoveToEx(hdc, x1, y1, None);
        let _ = LineTo(hdc, x2, y2);
        SelectObject(hdc, old_pen);
        let _ = DeleteObject(HGDIOBJ(pen.0));
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn stroke_ellipse(hdc: HDC, rect: Rect, color: Color, width: i32) {
    // SAFETY: valid DC; objects are restored and deleted before returning.
    unsafe {
        if rect.width() <= 0 || rect.height() <= 0 {
            return;
        }
        let pen = CreatePen(PS_SOLID, width.max(1), colorref(color));
        if pen.0.is_null() {
            return;
        }
        let null_brush = HBRUSH(GetStockObject(NULL_BRUSH).0);
        let old_pen = SelectObject(hdc, HGDIOBJ(pen.0));
        let old_brush = SelectObject(hdc, HGDIOBJ(null_brush.0));
        let _ = Ellipse(hdc, rect.left, rect.top, rect.right, rect.bottom);
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
        let _ = DeleteObject(HGDIOBJ(pen.0));
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn draw_text(
    hdc: HDC,
    font: HFONT,
    text: &str,
    rect: Rect,
    color: Color,
    flags: DRAW_TEXT_FORMAT,
) {
    // SAFETY: valid DC; the previous font is restored before returning.
    unsafe {
        if text.is_empty() || rect.width() <= 0 || rect.height() <= 0 {
            return;
        }
        let old_font = if font.0.is_null() {
            None
        } else {
            Some(SelectObject(hdc, HGDIOBJ(font.0)))
        };
        SetTextColor(hdc, colorref(color));
        SetBkMode(hdc, TRANSPARENT);
        let mut buf: Vec<u16> = text.encode_utf16().collect();
        let mut r = RECT {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        };
        let _ = DrawTextW(hdc, &mut buf, &mut r, flags);
        if let Some(old_font) = old_font {
            SelectObject(hdc, old_font);
        }
    }
}

/// Draw wrapped lines with one shared font.
///
/// # Safety
/// `hdc` must be a valid device context.
unsafe fn draw_lines(hdc: HDC, font: HFONT, lines: &[TextLine], color: Color) {
    for line in lines {
        // SAFETY: valid DC; draw_text restores the font.
        unsafe {
            draw_text(
                hdc,
                font,
                &line.text,
                line.rect,
                color,
                text_flags_left_plain(),
            );
        }
    }
}

/// Draw uppercase micro text with extra tracking between characters.
///
/// # Safety
/// `hdc` must be a valid device context.
unsafe fn draw_tracked_left(
    hdc: HDC,
    font: HFONT,
    text: &str,
    rect: Rect,
    color: Color,
    tracking: i32,
) {
    // SAFETY: valid DC; the previous font is restored before returning.
    unsafe {
        if text.is_empty() || rect.width() <= 0 || rect.height() <= 0 {
            return;
        }
        let old_font = if font.0.is_null() {
            None
        } else {
            Some(SelectObject(hdc, HGDIOBJ(font.0)))
        };
        SetTextColor(hdc, colorref(color));
        SetBkMode(hdc, TRANSPARENT);
        let mut x = rect.left;
        for ch in text.chars() {
            let mut buf = [0_u16; 2];
            let units = ch.encode_utf16(&mut buf);
            let mut size = SIZE::default();
            let _ = GetTextExtentPoint32W(hdc, units, &mut size);
            let mut r = RECT {
                left: x,
                top: rect.top,
                right: x + size.cx + 4,
                bottom: rect.bottom,
            };
            let mut glyph = units.to_vec();
            let _ = DrawTextW(
                hdc,
                &mut glyph,
                &mut r,
                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
            );
            x += size.cx + tracking;
        }
        if let Some(old_font) = old_font {
            SelectObject(hdc, old_font);
        }
    }
}

/// GDI-measured advance width of `text` in the given font.
///
/// # Safety
/// `hdc` must be a valid device context.
unsafe fn measure_text_px(hdc: HDC, font: HFONT, text: &str) -> i32 {
    // SAFETY: valid DC; the previous font is restored before returning.
    unsafe {
        if text.is_empty() {
            return 0;
        }
        let old_font = if font.0.is_null() {
            None
        } else {
            Some(SelectObject(hdc, HGDIOBJ(font.0)))
        };
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE::default();
        let ok = GetTextExtentPoint32W(hdc, &units, &mut size).as_bool();
        if let Some(old_font) = old_font {
            SelectObject(hdc, old_font);
        }
        if ok { size.cx } else { 0 }
    }
}

// ----- Painting --------------------------------------------------------------

#[derive(Clone, Copy)]
enum BtnStyle {
    Primary,
    Secondary,
    Danger,
}

fn button_colors(style: BtnStyle, state: BtnState) -> (Color, Color, Option<Color>) {
    match style {
        BtnStyle::Primary => {
            if !state.enabled {
                (ACCENT.blend(BG, 72, 100), MUTED.blend(BG, 25, 100), None)
            } else if state.pressed {
                (ACCENT_PRESSED, ON_ACCENT, None)
            } else if state.hovered {
                (ACCENT_HOVER, ON_ACCENT, None)
            } else {
                (ACCENT, ON_ACCENT, None)
            }
        }
        BtnStyle::Secondary => {
            let fill = if state.pressed {
                Color::rgb(0x12, 0x12, 0x16)
            } else if state.hovered {
                ELEVATED_HOVER
            } else {
                ELEVATED
            };
            let border = if state.hovered {
                BORDER_STRONG
            } else {
                HAIRLINE
            };
            let text = if state.pressed {
                TEXT.blend(MUTED, 30, 100)
            } else {
                TEXT
            };
            (fill, text, Some(border))
        }
        BtnStyle::Danger => {
            if state.pressed {
                (DANGER_PRESSED, ON_ACCENT, None)
            } else if state.hovered {
                (DANGER_HOVER, ON_ACCENT, None)
            } else {
                (DANGER, ON_ACCENT, None)
            }
        }
    }
}

fn btn_state(
    action: Action,
    hover: Option<Action>,
    pressed: Option<Action>,
    enabled: bool,
) -> BtnState {
    let hovered = enabled && hover == Some(action);
    BtnState {
        enabled,
        hovered,
        pressed: hovered && pressed == Some(action),
    }
}

/// # Safety
/// `hdc` must be a valid device context.
#[allow(clippy::too_many_arguments)]
unsafe fn draw_button(
    hdc: HDC,
    font: HFONT,
    rect: Rect,
    radius_px: i32,
    label: &str,
    style: BtnStyle,
    state: BtnState,
    border_px: i32,
) {
    let (fill, text_color, border) = button_colors(style, state);
    // SAFETY: valid DC; draw_text restores the font.
    unsafe {
        round_rect(
            hdc,
            rect,
            radius_px,
            Some(fill),
            border.map(|c| (c, border_px)),
        );
        draw_text(hdc, font, label, rect, text_color, text_flags_center());
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn paint_toggle(
    hdc: HDC,
    t: &ToggleLayout,
    action: Action,
    hover: Option<Action>,
    pressed: Option<Action>,
    scale: f32,
) {
    let hovered = t.enabled && hover == Some(action);
    let down = hovered && pressed == Some(action);
    let rect = t.rect;
    let radius = rect.height() / 2;
    let track = if !t.enabled {
        if t.on {
            ACCENT.blend(BG, 68, 100)
        } else {
            TRACK_OFF.blend(BG, 45, 100)
        }
    } else if t.on {
        if down {
            ACCENT_PRESSED
        } else if hovered {
            ACCENT_HOVER
        } else {
            ACCENT
        }
    } else if down {
        Color::rgb(0x24, 0x24, 0x2C)
    } else if hovered {
        Color::rgb(0x39, 0x39, 0x45)
    } else {
        TRACK_OFF
    };
    let border = if t.on {
        None
    } else {
        Some((
            if hovered {
                BORDER_STRONG
            } else {
                TRACK_OFF_BORDER
            },
            px(1, scale).max(1),
        ))
    };
    // SAFETY: valid DC; helpers release their GDI objects.
    unsafe {
        round_rect(hdc, rect, radius, Some(track), border);
        let inset = px(3, scale);
        let knob = (rect.height() - 2 * inset).max(2);
        let knob_x = if t.on {
            rect.right - inset - knob
        } else {
            rect.left + inset
        };
        let knob_y = rect.top + (rect.height() - knob) / 2;
        let knob_color = if !t.enabled {
            Color::rgb(0x6E, 0x6E, 0x79)
        } else if t.on {
            Color::rgb(0xFF, 0xFF, 0xFF)
        } else {
            Color::rgb(0x9A, 0x9A, 0xA5)
        };
        fill_ellipse(
            hdc,
            Rect::new(knob_x, knob_y, knob_x + knob, knob_y + knob),
            knob_color,
        );
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn paint_segmented<F: Fn(u8) -> Action>(
    hdc: HDC,
    fonts: &Fonts,
    seg: &SegmentedLayout,
    hover: Option<Action>,
    pressed: Option<Action>,
    map: F,
    scale: f32,
) {
    let hairline = px(1, scale).max(1);
    let radius = px(9, scale);
    let inset = px(2, scale);
    // SAFETY: valid DC; GDI objects are released by the helpers.
    unsafe {
        round_rect(
            hdc,
            seg.rect,
            radius,
            Some(INPUT_BG),
            Some((HAIRLINE, hairline)),
        );
        for item in &seg.segments {
            paint_segment(
                hdc,
                fonts,
                item,
                seg.enabled,
                hover,
                pressed,
                map(item.level),
                inset,
                radius - inset.min(radius),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn paint_segment(
    hdc: HDC,
    fonts: &Fonts,
    item: &SegmentLayout,
    group_enabled: bool,
    hover: Option<Action>,
    pressed: Option<Action>,
    action: Action,
    inset: i32,
    radius: i32,
) {
    let rect = Rect::new(
        item.rect.left + inset,
        item.rect.top + inset,
        item.rect.right - inset,
        item.rect.bottom - inset,
    );
    if rect.width() <= 0 || rect.height() <= 0 {
        return;
    }
    let hovered = group_enabled && hover == Some(action);
    let down = hovered && pressed == Some(action);
    let (fill, text_color) = if item.selected {
        if group_enabled {
            let fill = if down {
                ACCENT_PRESSED
            } else if hovered {
                ACCENT_HOVER
            } else {
                ACCENT
            };
            (Some(fill), ON_ACCENT)
        } else {
            (Some(ELEVATED), MUTED.blend(BG, 20, 100))
        }
    } else if !group_enabled {
        (None, DISABLED_FG)
    } else if down {
        (Some(Color::rgb(0x12, 0x12, 0x16)), TEXT)
    } else if hovered {
        (Some(ELEVATED), TEXT)
    } else {
        (None, MUTED)
    };
    // SAFETY: valid DC; draw_text restores the font.
    unsafe {
        if let Some(fill) = fill {
            round_rect(hdc, rect, radius, Some(fill), None);
        }
        draw_text(
            hdc,
            fonts.micro_bold,
            &item.label,
            item.rect,
            text_color,
            text_flags_center(),
        );
    }
}

/// # Safety
/// `hdc` must be a valid device context.
#[allow(clippy::too_many_arguments)]
unsafe fn paint_stepper<F: Fn(i32) -> Action>(
    hdc: HDC,
    fonts: &Fonts,
    st: &StepperLayout,
    invalid: bool,
    hover: Option<Action>,
    pressed: Option<Action>,
    map: F,
    scale: f32,
) {
    let hairline = px(1, scale).max(1);
    let radius = px(7, scale);
    let stroke = stroke_px(scale);
    for (rect, delta) in [(st.minus, -1), (st.plus, 1)] {
        let action = map(delta);
        let hovered = st.enabled && hover == Some(action);
        let down = hovered && pressed == Some(action);
        let (fill, border, icon) = if !st.enabled {
            (INPUT_BG, HAIRLINE.blend(BG, 35, 100), DISABLED_FG)
        } else if down {
            (Color::rgb(0x12, 0x12, 0x16), BORDER_STRONG, TEXT)
        } else if hovered {
            (ELEVATED_HOVER, BORDER_STRONG, TEXT)
        } else {
            (ELEVATED, HAIRLINE, MUTED)
        };
        // SAFETY: valid DC; helpers release their GDI objects.
        unsafe {
            round_rect(hdc, rect, radius, Some(fill), Some((border, hairline)));
            let cx = rect.left + rect.width() / 2;
            let cy = rect.top + rect.height() / 2;
            let arm = px(4, scale).max(2);
            stroke_line(hdc, cx - arm, cy, cx + arm, cy, icon, stroke);
            if delta > 0 {
                stroke_line(hdc, cx, cy - arm, cx, cy + arm, icon, stroke);
            }
        }
    }
    let value_color = if invalid {
        DANGER
    } else if st.enabled {
        TEXT
    } else {
        DISABLED_FG
    };
    // SAFETY: valid DC; draw_text restores the font.
    unsafe {
        draw_text(
            hdc,
            fonts.control_bold,
            &st.value.text,
            st.value.rect,
            value_color,
            text_flags_center(),
        );
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn paint_weekday_chip(
    hdc: HDC,
    fonts: &Fonts,
    chip: &DayChipLayout,
    action: Action,
    hover: Option<Action>,
    pressed: Option<Action>,
    scale: f32,
) {
    let hovered = hover == Some(action);
    let down = hovered && pressed == Some(action);
    let radius = px(7, scale);
    let hairline = px(1, scale).max(1);
    let (fill, text_color, border) = if chip.on {
        let fill = if down {
            ACCENT_PRESSED
        } else if hovered {
            ACCENT_HOVER
        } else {
            ACCENT
        };
        (fill, ON_ACCENT, None)
    } else {
        let fill = if down {
            Color::rgb(0x12, 0x12, 0x16)
        } else if hovered {
            ELEVATED_HOVER
        } else {
            ELEVATED
        };
        let border = if hovered { BORDER_STRONG } else { HAIRLINE };
        (
            fill,
            if hovered { TEXT } else { MUTED },
            Some((border, hairline)),
        )
    };
    // SAFETY: valid DC; helpers release their GDI objects.
    unsafe {
        round_rect(hdc, chip.rect, radius, Some(fill), border);
        draw_text(
            hdc,
            fonts.micro_bold,
            chip.label,
            chip.rect,
            text_color,
            text_flags_center(),
        );
    }
}

/// Draw a target text field: background, border (accent when focused, danger
/// when invalid), clipped text or placeholder, caret and the group chevron.
///
/// # Safety
/// `hdc` must be a valid device context.
#[allow(clippy::too_many_arguments)]
unsafe fn paint_target_field(
    hdc: HDC,
    fonts: &Fonts,
    card: &RuleCardLayout,
    rule: &SettingsRule,
    focused: bool,
    caret_visible: bool,
    hovered: bool,
    scale: f32,
) {
    let hairline = px(1, scale).max(1);
    let field = card.target;
    let border_color = if card.target_invalid {
        DANGER
    } else if focused {
        ACCENT
    } else if hovered {
        BORDER_STRONG
    } else {
        HAIRLINE
    };
    let border_w = if card.target_invalid || focused {
        (hairline + 1).max(hairline)
    } else {
        hairline
    };
    // SAFETY: valid DC; objects are restored and deleted by the helpers.
    unsafe {
        round_rect(
            hdc,
            field,
            px(8, scale),
            Some(INPUT_BG),
            Some((border_color, border_w)),
        );

        let text_rect = card.target_text.rect;
        let saved = SaveDC(hdc);
        IntersectClipRect(
            hdc,
            field.left + px(2, scale),
            field.top,
            field.right - px(2, scale),
            field.bottom,
        );
        let placeholder = card.target_is_placeholder;
        let color = if placeholder {
            FAINT
        } else if card.target_editable && !focused {
            TEXT.blend(MUTED, 15, 100)
        } else {
            TEXT
        };
        let mut caret_x = text_rect.left;
        if card.target_editable {
            let full = rule.target_value.as_str();
            let full_w = measure_text_px(hdc, fonts.body, full);
            let avail = text_rect.width();
            let offset = if focused && !placeholder && full_w > avail {
                avail - full_w - px(2, scale)
            } else {
                0
            };
            if placeholder {
                draw_text(
                    hdc,
                    fonts.body,
                    &card.target_text.text,
                    text_rect,
                    FAINT,
                    if focused {
                        text_flags_left_plain()
                    } else {
                        text_flags_left()
                    },
                );
                caret_x = text_rect.left;
            } else if focused {
                let shifted = Rect::new(
                    text_rect.left + offset,
                    text_rect.top,
                    text_rect.left + offset + full_w.max(avail) + px(4, scale),
                    text_rect.bottom,
                );
                draw_text(
                    hdc,
                    fonts.body,
                    full,
                    shifted,
                    color,
                    text_flags_left_plain(),
                );
                caret_x = (text_rect.left + offset + full_w + px(1, scale)).min(text_rect.right);
            } else {
                draw_text(
                    hdc,
                    fonts.body,
                    &card.target_text.text,
                    text_rect,
                    color,
                    text_flags_left(),
                );
            }
        } else {
            draw_text(
                hdc,
                fonts.body,
                &card.target_text.text,
                text_rect,
                if placeholder { FAINT } else { TEXT },
                text_flags_left(),
            );
            // Chevron hints that clicking cycles the configured groups.
            let cx = field.right - px(15, scale);
            let cy = field.top + field.height() / 2;
            let arm = px(4, scale).max(2);
            let stroke = stroke_px(scale);
            let chevron = if hovered { TEXT } else { MUTED };
            stroke_line(
                hdc,
                cx - arm,
                cy - arm / 2,
                cx,
                cy + arm / 2,
                chevron,
                stroke,
            );
            stroke_line(
                hdc,
                cx,
                cy + arm / 2,
                cx + arm,
                cy - arm / 2,
                chevron,
                stroke,
            );
        }
        if card.target_editable && focused && caret_visible {
            let caret_w = px(2, scale).max(1);
            let top = field.top + px(7, scale);
            let bottom = field.bottom - px(7, scale);
            fill_rect(
                hdc,
                Rect::new(caret_x, top, caret_x + caret_w, bottom),
                ACCENT,
            );
        }
        if saved != 0 {
            let _ = RestoreDC(hdc, saved);
        }
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn paint_delete_x(hdc: HDC, rect: Rect, color: Color, scale: f32) {
    let cx = rect.left + rect.width() / 2;
    let cy = rect.top + rect.height() / 2;
    let arm = px(4, scale).max(2);
    let stroke = stroke_px(scale);
    // SAFETY: valid DC; stroke_line releases its pen.
    unsafe {
        stroke_line(hdc, cx - arm, cy - arm, cx + arm, cy + arm, color, stroke);
        stroke_line(hdc, cx - arm, cy + arm, cx + arm, cy - arm, color, stroke);
    }
}

/// # Safety
/// `hdc` must be a valid device context; `state` is the live window state.
#[allow(clippy::too_many_arguments)]
unsafe fn paint_rule_card(
    hdc: HDC,
    fonts: &Fonts,
    card: &RuleCardLayout,
    rule: &SettingsRule,
    state: &WindowState,
    hover: Option<Action>,
    pressed: Option<Action>,
    scale: f32,
) {
    let i = card.index;
    let hairline = px(1, scale).max(1);
    let hover = if state.confirm_discard { None } else { hover };
    let pressed = if state.confirm_discard { None } else { pressed };
    // SAFETY: valid DC; helpers release their GDI objects.
    unsafe {
        round_rect(
            hdc,
            card.rect,
            px(settings_layout::CARD_RADIUS_DIP, scale),
            Some(SURFACE),
            Some((HAIRLINE, hairline)),
        );

        // Kind badge (cycles APP / SITE / GROUP).
        let badge_action = Action::Kind(i);
        let badge_hover = hover == Some(badge_action);
        let badge_down = badge_hover && pressed == Some(badge_action);
        let badge_fill = if badge_down {
            Color::rgb(0x15, 0x15, 0x19)
        } else if badge_hover {
            ELEVATED_HOVER
        } else {
            ELEVATED
        };
        round_rect(
            hdc,
            card.badge.rect,
            px(7, scale),
            Some(badge_fill),
            Some((if badge_hover { BORDER_STRONG } else { HAIRLINE }, hairline)),
        );
        draw_text(
            hdc,
            fonts.micro_bold,
            &card.badge.text,
            card.badge.rect,
            ACCENT,
            text_flags_center(),
        );

        // Target field.
        let field_focus = state.focused_rule == Some(i) && card.target_editable;
        paint_target_field(
            hdc,
            fonts,
            card,
            rule,
            field_focus && !state.confirm_discard,
            state.caret_visible,
            hover == Some(Action::FocusTarget(i)),
            scale,
        );

        // Enabled toggle.
        paint_toggle(
            hdc,
            &card.enabled,
            Action::ToggleEnabled(i),
            hover,
            pressed,
            scale,
        );

        // Delete button.
        let delete_action = Action::DeleteRule(i);
        let delete_hover = hover == Some(delete_action);
        if delete_hover {
            round_rect(
                hdc,
                card.delete,
                px(7, scale),
                Some(if pressed == Some(delete_action) {
                    DANGER_BORDER.blend(BG, 40, 100)
                } else {
                    DANGER_BG
                }),
                None,
            );
        }
        paint_delete_x(
            hdc,
            card.delete,
            if delete_hover {
                DANGER
            } else {
                MUTED.blend(BG, 15, 100)
            },
            scale,
        );

        // Daily limit label + stepper.
        draw_tracked_left(
            hdc,
            fonts.micro_bold,
            &card.limit_label.text,
            card.limit_label.rect,
            FAINT,
            px(settings_layout::TRACKING_DIP, scale),
        );
        paint_stepper(
            hdc,
            fonts,
            &card.limit_stepper,
            card.limit_invalid,
            hover,
            pressed,
            |delta| Action::LimitDelta(i, delta),
            scale,
        );

        // "Sharper on reopen" toggle.
        draw_text(
            hdc,
            fonts.body,
            &card.escalate_label.text,
            card.escalate_label.rect,
            MUTED,
            text_flags_right(),
        );
        paint_toggle(
            hdc,
            &card.escalate,
            Action::Escalate(i),
            hover,
            pressed,
            scale,
        );

        // Weekday chips.
        for chip in &card.weekdays {
            paint_weekday_chip(
                hdc,
                fonts,
                chip,
                Action::Weekday(i, chip.day),
                hover,
                pressed,
                scale,
            );
        }

        // Tone segmented control.
        paint_segmented(
            hdc,
            fonts,
            &card.tone,
            hover,
            pressed,
            |level| Action::Tone(i, level),
            scale,
        );
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn paint_schedule(
    hdc: HDC,
    fonts: &Fonts,
    s: &ScheduleLayout,
    hover: Option<Action>,
    pressed: Option<Action>,
    scale: f32,
) {
    let hairline = px(1, scale).max(1);
    let card_radius = px(settings_layout::CARD_RADIUS_DIP, scale);
    // SAFETY: valid DC; helpers release their GDI objects.
    unsafe {
        for card in &s.cards {
            round_rect(
                hdc,
                *card,
                card_radius,
                Some(SURFACE),
                Some((HAIRLINE, hairline)),
            );
        }

        // Quiet hours.
        draw_text(
            hdc,
            fonts.card_title,
            &s.quiet_title.text,
            s.quiet_title.rect,
            TEXT,
            text_flags_left(),
        );
        draw_text(
            hdc,
            fonts.body,
            &s.quiet_helper.text,
            s.quiet_helper.rect,
            MUTED,
            text_flags_left(),
        );
        paint_toggle(
            hdc,
            &s.quiet_toggle,
            Action::QuietEnabled,
            hover,
            pressed,
            scale,
        );
        let label_color = if s.quiet_start.enabled {
            MUTED
        } else {
            DISABLED_FG
        };
        draw_text(
            hdc,
            fonts.control,
            &s.quiet_start_label.text,
            s.quiet_start_label.rect,
            label_color,
            text_flags_left(),
        );
        draw_text(
            hdc,
            fonts.control,
            &s.quiet_end_label.text,
            s.quiet_end_label.rect,
            label_color,
            text_flags_left(),
        );
        paint_stepper(
            hdc,
            fonts,
            &s.quiet_start,
            false,
            hover,
            pressed,
            Action::QuietStartDelta,
            scale,
        );
        paint_stepper(
            hdc,
            fonts,
            &s.quiet_end,
            false,
            hover,
            pressed,
            Action::QuietEndDelta,
            scale,
        );
        draw_text(
            hdc,
            fonts.control,
            &s.quiet_max_label.text,
            s.quiet_max_label.rect,
            label_color,
            text_flags_left(),
        );
        paint_segmented(
            hdc,
            fonts,
            &s.quiet_max,
            hover,
            pressed,
            Action::QuietMaxTone,
            scale,
        );

        // Day reset.
        draw_text(
            hdc,
            fonts.card_title,
            &s.reset_title.text,
            s.reset_title.rect,
            TEXT,
            text_flags_left(),
        );
        draw_text(
            hdc,
            fonts.body,
            &s.reset_caption.text,
            s.reset_caption.rect,
            MUTED,
            text_flags_left(),
        );
        paint_stepper(
            hdc,
            fonts,
            &s.reset_stepper,
            false,
            hover,
            pressed,
            Action::ResetHourDelta,
            scale,
        );

        // Idle threshold.
        draw_text(
            hdc,
            fonts.card_title,
            &s.idle_title.text,
            s.idle_title.rect,
            TEXT,
            text_flags_left(),
        );
        paint_stepper(
            hdc,
            fonts,
            &s.idle_stepper,
            false,
            hover,
            pressed,
            Action::IdleDelta,
            scale,
        );
        draw_lines(hdc, fonts.body, &s.idle_helper, MUTED);
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn paint_general(
    hdc: HDC,
    fonts: &Fonts,
    g: &GeneralLayout,
    hover: Option<Action>,
    pressed: Option<Action>,
    scale: f32,
) {
    let hairline = px(1, scale).max(1);
    let card_radius = px(settings_layout::CARD_RADIUS_DIP, scale);
    // SAFETY: valid DC; helpers release their GDI objects.
    unsafe {
        for card in &g.cards {
            round_rect(
                hdc,
                *card,
                card_radius,
                Some(SURFACE),
                Some((HAIRLINE, hairline)),
            );
        }

        // Start with Windows.
        draw_text(
            hdc,
            fonts.card_title,
            &g.autostart_title.text,
            g.autostart_title.rect,
            TEXT,
            text_flags_left(),
        );
        paint_toggle(hdc, &g.autostart, Action::Autostart, hover, pressed, scale);
        draw_lines(hdc, fonts.body, &g.autostart_helper, MUTED);

        // Default tone.
        draw_text(
            hdc,
            fonts.card_title,
            &g.default_tone_title.text,
            g.default_tone_title.rect,
            TEXT,
            text_flags_left(),
        );
        draw_lines(hdc, fonts.body, &g.default_tone_helper, MUTED);
        paint_segmented(
            hdc,
            fonts,
            &g.default_tone,
            hover,
            pressed,
            Action::DefaultTone,
            scale,
        );

        // Config file (read-only).
        draw_text(
            hdc,
            fonts.card_title,
            &g.config_title.text,
            g.config_title.rect,
            TEXT,
            text_flags_left(),
        );
        round_rect(
            hdc,
            g.config_path_pill,
            px(8, scale),
            Some(INPUT_BG),
            Some((HAIRLINE, hairline)),
        );
        draw_text(
            hdc,
            fonts.mono,
            &g.config_path.text,
            g.config_path.rect,
            Color::rgb(0xCF, 0xD4, 0xE6),
            text_flags_left(),
        );
        draw_lines(hdc, fonts.body, &g.config_note, MUTED);

        // Groups (read-only chips).
        if let Some(groups) = &g.groups {
            draw_text(
                hdc,
                fonts.card_title,
                &groups.title.text,
                groups.title.rect,
                TEXT,
                text_flags_left(),
            );
            draw_text(
                hdc,
                fonts.body,
                &groups.helper.text,
                groups.helper.rect,
                MUTED,
                text_flags_left(),
            );
            for chip in &groups.chips {
                round_rect(
                    hdc,
                    chip.rect,
                    chip.rect.height() / 2,
                    Some(ELEVATED),
                    Some((HAIRLINE, hairline)),
                );
                draw_text(
                    hdc,
                    fonts.body_bold,
                    &chip.text,
                    chip.rect,
                    Color::rgb(0xD6, 0xDC, 0xF0),
                    text_flags_center(),
                );
            }
        }
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn draw_nav_icon(hdc: HDC, tab: Tab, rect: Rect, color: Color, scale: f32) {
    let stroke = px(1, scale).max(1);
    // SAFETY: valid DC; stroke helpers release pens.
    unsafe {
        match tab {
            Tab::Rules => {
                for k in 0..3 {
                    let y = rect.top + px(3 + k * 4, scale);
                    stroke_line(
                        hdc,
                        rect.left + 1,
                        y,
                        rect.left + px(3, scale),
                        y,
                        color,
                        stroke,
                    );
                    stroke_line(
                        hdc,
                        rect.left + px(5, scale),
                        y,
                        rect.right - px(1, scale),
                        y,
                        color,
                        stroke,
                    );
                }
            }
            Tab::Schedule => {
                let inner = Rect::new(
                    rect.left + px(1, scale),
                    rect.top + px(1, scale),
                    rect.right - px(1, scale),
                    rect.bottom - px(1, scale),
                );
                stroke_ellipse(hdc, inner, color, stroke);
                let cx = rect.left + rect.width() / 2;
                let cy = rect.top + rect.height() / 2;
                stroke_line(hdc, cx, cy, cx, cy - px(4, scale), color, stroke);
                stroke_line(hdc, cx, cy, cx + px(3, scale), cy, color, stroke);
            }
            Tab::General => {
                for (k, knob) in [(0, 5), (1, 9), (2, 4)] {
                    let y = rect.top + px(3 + k * 4, scale);
                    stroke_line(
                        hdc,
                        rect.left + px(1, scale),
                        y,
                        rect.right - px(1, scale),
                        y,
                        color,
                        stroke,
                    );
                    let kx = rect.left + px(knob, scale);
                    fill_rect(
                        hdc,
                        Rect::new(
                            kx - px(1, scale),
                            y - px(1, scale),
                            kx + px(2, scale),
                            y + px(2, scale),
                        ),
                        color,
                    );
                }
            }
        }
    }
}

/// Dim the whole client with a constant-alpha black blend before drawing the
/// modal confirm card. Falls back to no dimming if AlphaBlend is unavailable.
///
/// # Safety
/// `dest` and `reference` must be valid device contexts.
unsafe fn dim_client(dest: HDC, reference: HDC, width: i32, height: i32) {
    // SAFETY: all handles are checked and released before returning.
    unsafe {
        let bitmap = CreateCompatibleBitmap(reference, 1, 1);
        if bitmap.0.is_null() {
            return;
        }
        let dc = CreateCompatibleDC(Some(reference));
        if dc.0.is_null() {
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
            return;
        }
        let old = SelectObject(dc, HGDIOBJ(bitmap.0));
        fill_rect(dc, Rect::new(0, 0, 1, 1), Color::rgb(0, 0, 0));
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 150,
            AlphaFormat: 0,
        };
        let _ = AlphaBlend(dest, 0, 0, width, height, dc, 0, 0, 1, 1, blend);
        SelectObject(dc, old);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        let _ = DeleteDC(dc);
    }
}

/// Paint the entire Settings window into a memory DC and blit it in one go.
///
/// # Safety
/// `hdc` must be a valid paint DC and `hwnd` the live window being painted;
/// every GDI object created here is selected/restored and released before return.
unsafe fn paint(hdc: HDC, hwnd: HWND, state: &WindowState) {
    // SAFETY: see above; handles are checked for null and released in order.
    unsafe {
        let mut client = RECT::default();
        if GetClientRect(hwnd, &mut client).is_err() {
            return;
        }
        let (w, h) = (client.right - client.left, client.bottom - client.top);
        if w <= 0 || h <= 0 {
            return;
        }
        let scale = effective_dpi(state.dpi) as f32 / 96.0;
        let layout = state.compute_layout(w, h, state.dpi);

        let mem_dc = CreateCompatibleDC(Some(hdc));
        if mem_dc.0.is_null() {
            return;
        }
        let bitmap = CreateCompatibleBitmap(hdc, w, h);
        if bitmap.0.is_null() {
            let _ = DeleteDC(mem_dc);
            return;
        }
        let old_bitmap = SelectObject(mem_dc, HGDIOBJ(bitmap.0));
        fill_rect(mem_dc, Rect::new(0, 0, w, h), BG);

        let fonts = Fonts::new(scale);
        let hairline = px(1, scale).max(1);
        let hover = if state.confirm_discard {
            None
        } else {
            state.hover
        };
        let pressed = if state.confirm_discard {
            None
        } else {
            state.pressed
        };

        // ---- Header ----
        fill_rect(mem_dc, layout.header.divider, HAIRLINE);
        let dot_r = layout.header.dot.width() / 2;
        round_rect(mem_dc, layout.header.dot, dot_r, Some(ACCENT), None);
        draw_text(
            mem_dc,
            fonts.brand,
            &layout.header.wordmark.text,
            layout.header.wordmark.rect,
            TEXT,
            text_flags_left(),
        );
        draw_text(
            mem_dc,
            fonts.suffix,
            &layout.header.suffix.text,
            layout.header.suffix.rect,
            MUTED,
            text_flags_left(),
        );
        let status_color = match state.status.tone() {
            StatusTone::Muted => MUTED,
            StatusTone::Warning => WARNING,
            StatusTone::Success => SUCCESS,
            StatusTone::Danger => DANGER,
        };
        draw_text(
            mem_dc,
            fonts.status,
            &layout.header.status.text,
            layout.header.status.rect,
            status_color,
            text_flags_right(),
        );
        draw_button(
            mem_dc,
            fonts.button,
            layout.header.save.rect,
            layout.header.save.radius_px,
            settings_layout::SAVE_LABEL,
            BtnStyle::Primary,
            btn_state(Action::Save, hover, pressed, layout.header.save_clickable),
            hairline,
        );
        draw_button(
            mem_dc,
            fonts.button,
            layout.header.close.rect,
            layout.header.close.radius_px,
            settings_layout::CLOSE_LABEL,
            BtnStyle::Secondary,
            btn_state(Action::Close, hover, pressed, true),
            hairline,
        );

        // ---- Sidebar ----
        fill_rect(mem_dc, layout.sidebar.rect, SIDEBAR_BG);
        fill_rect(mem_dc, layout.sidebar.edge, HAIRLINE);
        draw_tracked_left(
            mem_dc,
            fonts.micro_bold,
            &layout.sidebar.caption.text,
            layout.sidebar.caption.rect,
            FAINT,
            px(settings_layout::TRACKING_DIP, scale),
        );
        for item in &layout.sidebar.items {
            let action = Action::Nav(item.tab);
            let item_hover = hover == Some(action);
            let item_down = item_hover && pressed == Some(action);
            let fg = if item.selected || item_hover {
                TEXT
            } else {
                MUTED
            };
            if item.selected {
                round_rect(
                    mem_dc,
                    item.rect,
                    px(10, scale),
                    Some(ELEVATED),
                    Some((HAIRLINE, hairline)),
                );
                let bar_w = px(3, scale).max(2);
                let bar_h = px(16, scale);
                let bar_top = item.rect.top + (item.rect.height() - bar_h) / 2;
                let bar_left = item.rect.left + px(7, scale);
                round_rect(
                    mem_dc,
                    Rect::new(bar_left, bar_top, bar_left + bar_w, bar_top + bar_h),
                    bar_w / 2,
                    Some(ACCENT),
                    None,
                );
            } else if item_hover {
                round_rect(
                    mem_dc,
                    item.rect,
                    px(10, scale),
                    Some(if item_down {
                        Color::rgb(0x12, 0x12, 0x16)
                    } else {
                        SURFACE
                    }),
                    None,
                );
            }
            draw_nav_icon(
                mem_dc,
                item.tab,
                item.icon_rect,
                if item.selected { ACCENT } else { fg },
                scale,
            );
            draw_text(
                mem_dc,
                if item.selected {
                    fonts.nav_bold
                } else {
                    fonts.nav
                },
                &item.label.text,
                item.label.rect,
                fg,
                text_flags_left(),
            );
        }
        draw_text(
            mem_dc,
            fonts.micro,
            &layout.sidebar.footer.text,
            layout.sidebar.footer.rect,
            FAINT,
            text_flags_left(),
        );

        // ---- Pane header ----
        if let Some(banner) = &layout.pane.banner {
            round_rect(
                mem_dc,
                banner.rect,
                px(10, scale),
                Some(DANGER_BG),
                Some((DANGER_BORDER, hairline)),
            );
            draw_lines(mem_dc, fonts.body, &banner.lines, DANGER_TEXT);
        }
        draw_text(
            mem_dc,
            fonts.page_title,
            &layout.pane.title.text,
            layout.pane.title.rect,
            TEXT,
            text_flags_left(),
        );
        if let Some(count) = &layout.pane.count {
            round_rect(
                mem_dc,
                count.rect,
                count.rect.height() / 2,
                Some(ELEVATED),
                Some((HAIRLINE, hairline)),
            );
            draw_text(
                mem_dc,
                fonts.micro_bold,
                &count.text,
                count.rect,
                MUTED,
                text_flags_center(),
            );
        }
        if let Some(add) = &layout.pane.add_rule {
            draw_button(
                mem_dc,
                fonts.button,
                add.rect,
                add.radius_px,
                settings_layout::ADD_RULE_LABEL,
                BtnStyle::Primary,
                btn_state(Action::AddRule, hover, pressed, true),
                hairline,
            );
        }

        // ---- Scrollable content, clipped to the viewport ----
        let saved = SaveDC(mem_dc);
        IntersectClipRect(
            mem_dc,
            layout.pane.viewport.left,
            layout.pane.viewport.top,
            layout.pane.viewport.right,
            layout.pane.viewport.bottom,
        );
        match state.tab {
            Tab::Rules => {
                if let Some(empty) = &layout.pane.empty_text {
                    draw_text(
                        mem_dc,
                        fonts.empty,
                        &empty.text,
                        empty.rect,
                        MUTED,
                        text_flags_center(),
                    );
                }
                for card in &layout.rules {
                    if card.rect.bottom < layout.pane.viewport.top
                        || card.rect.top > layout.pane.viewport.bottom
                    {
                        continue;
                    }
                    let Some(rule) = state.draft.rules.get(card.index) else {
                        continue;
                    };
                    paint_rule_card(mem_dc, &fonts, card, rule, state, hover, pressed, scale);
                }
            }
            Tab::Schedule => {
                if let Some(s) = &layout.schedule {
                    paint_schedule(mem_dc, &fonts, s, hover, pressed, scale);
                }
            }
            Tab::General => {
                if let Some(g) = &layout.general {
                    paint_general(mem_dc, &fonts, g, hover, pressed, scale);
                }
            }
        }
        if saved != 0 {
            let _ = RestoreDC(mem_dc, saved);
        }

        // ---- Scrollbar ----
        if let Some(sb) = &layout.pane.scrollbar {
            let track_r = sb.track.width() / 2;
            round_rect(mem_dc, sb.track, track_r, Some(SCROLL_TRACK), None);
            let active = state.scroll_drag.is_some() || state.hover_scrollbar;
            round_rect(
                mem_dc,
                sb.thumb,
                track_r,
                Some(if active {
                    SCROLL_THUMB_HOVER
                } else {
                    SCROLL_THUMB
                }),
                None,
            );
        }

        // ---- Confirm-discard overlay ----
        if let Some(overlay) = &layout.overlay {
            dim_client(mem_dc, hdc, w, h);
            round_rect(
                mem_dc,
                overlay.card,
                px(16, scale),
                Some(OVERLAY_BG),
                Some((BORDER_STRONG, hairline)),
            );
            draw_text(
                mem_dc,
                fonts.overlay_title,
                &overlay.title.text,
                overlay.title.rect,
                TEXT,
                text_flags_left(),
            );
            draw_text(
                mem_dc,
                fonts.body,
                &overlay.body.text,
                overlay.body.rect,
                MUTED,
                text_flags_left(),
            );
            draw_button(
                mem_dc,
                fonts.button,
                overlay.keep,
                overlay.button_radius_px,
                settings_layout::KEEP_EDITING_LABEL,
                BtnStyle::Secondary,
                btn_state(Action::ConfirmCancel, hover, pressed, true),
                hairline,
            );
            draw_button(
                mem_dc,
                fonts.button,
                overlay.discard,
                overlay.button_radius_px,
                settings_layout::DISCARD_LABEL,
                BtnStyle::Danger,
                btn_state(Action::ConfirmDiscard, hover, pressed, true),
                hairline,
            );
        }

        fonts.delete();
        let _ = BitBlt(hdc, 0, 0, w, h, Some(mem_dc), 0, 0, SRCCOPY);
        SelectObject(mem_dc, old_bitmap);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        let _ = DeleteDC(mem_dc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpi_change_keeps_suggested_size_and_clamps_to_work_area() {
        let work = Rect::new(0, 0, 1920, 1040);
        let suggested = Rect::new(200, 100, 900, 700);
        assert_eq!(clamp_to_work(suggested, work), suggested);
        let off = Rect::new(-100, -50, 500, 300);
        assert_eq!(clamp_to_work(off, work), Rect::new(0, 0, 600, 350));
        let huge = Rect::new(100, 100, 2500, 1500);
        assert_eq!(clamp_to_work(huge, work), Rect::new(0, 0, 1920, 1040));
        // Secondary monitor to the left of the primary.
        let left = Rect::new(-1280, 0, 0, 1024);
        let moved = Rect::new(-1500, 40, -900, 640);
        assert_eq!(clamp_to_work(moved, left), Rect::new(-1280, 40, -680, 640));
    }

    #[test]
    fn button_colors_reflect_state_and_style() {
        let pressed = button_colors(
            BtnStyle::Primary,
            BtnState {
                enabled: true,
                hovered: true,
                pressed: true,
            },
        );
        let hovered = button_colors(
            BtnStyle::Primary,
            BtnState {
                enabled: true,
                hovered: true,
                pressed: false,
            },
        );
        let idle = button_colors(
            BtnStyle::Primary,
            BtnState {
                enabled: true,
                hovered: false,
                pressed: false,
            },
        );
        let disabled = button_colors(
            BtnStyle::Primary,
            BtnState {
                enabled: false,
                hovered: true,
                pressed: true,
            },
        );
        assert_eq!(idle.0, ACCENT);
        assert_eq!(idle.1, ON_ACCENT);
        assert_eq!(hovered.0, ACCENT_HOVER);
        assert_eq!(pressed.0, ACCENT_PRESSED);
        assert_eq!(disabled.0, ACCENT.blend(BG, 72, 100));
        assert!(disabled.2.is_none());
        let danger = button_colors(
            BtnStyle::Danger,
            BtnState {
                enabled: true,
                hovered: false,
                pressed: false,
            },
        );
        assert_eq!(danger.0, DANGER);
        let secondary = button_colors(
            BtnStyle::Secondary,
            BtnState {
                enabled: true,
                hovered: false,
                pressed: false,
            },
        );
        assert_eq!(secondary.0, ELEVATED);
        assert_eq!(secondary.2, Some(HAIRLINE));
    }

    #[test]
    fn disabled_button_state_never_reports_hover_or_press() {
        let state = btn_state(Action::Save, Some(Action::Save), Some(Action::Save), false);
        assert!(!state.enabled && !state.hovered && !state.pressed);
        let state = btn_state(Action::Save, Some(Action::Save), Some(Action::Save), true);
        assert!(state.enabled && state.hovered && state.pressed);
        let state = btn_state(Action::Save, Some(Action::Close), Some(Action::Save), true);
        assert!(state.enabled && !state.hovered && !state.pressed);
    }

    #[test]
    fn error_code_extracts_win32_from_hresult() {
        let win32 = windows::core::Error::from(windows::Win32::Foundation::ERROR_ACCESS_DENIED);
        assert_eq!(error_code(&win32), 5);
        let hresult =
            windows::core::Error::from_hresult(windows::core::HRESULT(0x8007_0005u32 as i32));
        assert_eq!(error_code(&hresult), 5);
        // HRESULTs that are not FACILITY_WIN32 are reported unchanged.
        let other =
            windows::core::Error::from_hresult(windows::core::HRESULT(0x8000_4005u32 as i32));
        assert_eq!(error_code(&other), 0x8000_4005);
    }
}
