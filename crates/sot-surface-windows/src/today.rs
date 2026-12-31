//! Win32 "Today" window: one calm, activatable window listing current activity
//! and today's rule progress.
//!
//! Architecture mirrors the no-activate card: each [`TodayWindow::show`] spawns
//! a dedicated GUI thread that creates a normal overlapped window
//! (`WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU`), runs its own message loop and
//! double-buffers all GDI painting into a memory DC. Closing the window (close
//! button, `Alt+F4`, [`TodayHandle::close`] or dropping the handle) destroys it
//! and ends the GUI thread, so the window never keeps the process alive after
//! it has been closed. [`TodayHandle::update`] pushes a new view model from any
//! thread through a pending slot plus a posted `WM_APP` message; updates after
//! close are rejected.

use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{
    COLORREF, ERROR_CLASS_ALREADY_EXISTS, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, RECT,
    WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleBitmap,
    CreateCompatibleDC, CreateFontW, CreatePen, CreateSolidBrush, DEFAULT_CHARSET,
    DRAW_TEXT_FORMAT, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
    DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, EndPaint, FW_NORMAL, FW_SEMIBOLD, FillRect,
    GetMonitorInfoW, GetStockObject, HBRUSH, HDC, HFONT, HGDIOBJ, HPEN, InvalidateRect,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, NULL_BRUSH, NULL_PEN, OUT_TT_PRECIS,
    PAINTSTRUCT, PS_SOLID, RoundRect, SRCCOPY, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
    GetClientRect, GetMessageW, GetSystemMetrics, GetWindowLongPtrW, HCURSOR, HICON, IDC_ARROW,
    IsWindow, LoadCursorW, MINMAXINFO, MSG, PostMessageW, PostQuitMessage, RegisterClassExW,
    SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOZORDER,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, SystemParametersInfoW, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP,
    WM_CLOSE, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_PAINT, WM_SIZE,
    WNDCLASS_STYLES, WNDCLASSEXW, WS_CAPTION, WS_OVERLAPPED, WS_SYSMENU,
};
use windows::core::PCWSTR;

use crate::layout::{Rect, px};
use crate::spec::{Color, DEFAULT_ACCENT, SurfaceError};

pub use crate::today_layout::{
    DEFAULT_HEIGHT_DIP, DEFAULT_WIDTH_DIP, MIN_HEIGHT_DIP, MIN_WIDTH_DIP, RuleRow, TextSlot,
    TodayLayout, TodayRule, TodayViewModel, bar_fill_width, ellipsize, empty_rules_message,
    format_duration, format_signed_duration, format_used_limit, level_name, more_rules_text,
    status_label,
};

const CLASS_NAME: &str = "StillOnTaskTodayWindow";
const WINDOW_TITLE: &str = "StillOnTask — Today";
const FONT_FACE: &str = "Segoe UI";
const WM_APP_UPDATE: u32 = WM_APP + 1;

const WINDOW_STYLE_FLAGS: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0);

// Dark, calm palette shared with the nudge card.
const WINDOW_BG: Color = Color::rgb(0x11, 0x11, 0x13);
const TITLE_FG: Color = Color::rgb(0xF4, 0xF4, 0xF6);
const CURRENT_FG: Color = Color::rgb(0xE4, 0xE4, 0xEA);
const EMPTY_FG: Color = Color::rgb(0xB8, 0xB8, 0xC0);
const LABEL_FG: Color = Color::rgb(0xF0, 0xF0, 0xF2);
const AMOUNT_FG: Color = Color::rgb(0xB8, 0xB8, 0xC0);
const MUTED_FG: Color = Color::rgb(0x8E, 0x8E, 0x98);
const NOTE_FG: Color = Color::rgb(0xE0, 0xB3, 0x6A);
const GIVE_IN_FG: Color = Color::rgb(0xD8, 0xB0, 0x70);
const STATUS_WATCHING_FG: Color = Color::rgb(0x8A, 0xB4, 0xF8);
const STATUS_PAUSED_FG: Color = Color::rgb(0xF2, 0xB6, 0x5A);
const ACCENT: Color = DEFAULT_ACCENT;
const OVER_FG: Color = Color::rgb(0xF2, 0x8B, 0x82);
const TRACK_BG: Color = Color::rgb(0x26, 0x26, 0x2B);
const DIVIDER_FG: Color = Color::rgb(0x2A, 0x2A, 0x30);
const CHIP_BG: Color = Color::rgb(0x1E, 0x1E, 0x22);
const CHEVRON_FG: Color = Color::rgb(0x7F, 0xD6, 0xA4);

pub use crate::card::enable_per_monitor_dpi;

/// State shared between a [`TodayHandle`] and its GUI thread.
struct Shared {
    /// Raw `HWND` while the window is alive, `0` before creation and after destroy.
    hwnd: AtomicIsize,
    /// `true` from just before `show` returns until `close` or `WM_DESTROY`.
    open: AtomicBool,
    /// Latest model waiting for the GUI thread; newer updates overwrite older ones.
    pending: Mutex<Option<TodayViewModel>>,
}

fn lock_pending(shared: &Shared) -> MutexGuard<'_, Option<TodayViewModel>> {
    match shared.pending.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn take_pending(shared: &Shared) -> Option<TodayViewModel> {
    lock_pending(shared).take()
}

fn clear_pending(shared: &Shared) {
    *lock_pending(shared) = None;
}

/// Opens the Today window. A new window is created on every call; keep the
/// returned [`TodayHandle`] and call [`TodayHandle::update`] to refresh it.
pub struct TodayWindow;

impl TodayWindow {
    /// Show a new Today window on its own GUI thread and wait until it is
    /// visible and ready for updates.
    ///
    /// The window is a normal activatable top-level window with a close button,
    /// centered on the primary monitor's work area, sized about 460 x 560 DIP
    /// (clamped to the work area). `enable_per_monitor_dpi()` should be called
    /// once at process start so sizing is physical pixels on mixed-DPI setups.
    pub fn show(model: TodayViewModel) -> Result<TodayHandle, SurfaceError> {
        let shared = Arc::new(Shared {
            hwnd: AtomicIsize::new(0),
            open: AtomicBool::new(false),
            pending: Mutex::new(None),
        });
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), SurfaceError>>();
        let thread_shared = Arc::clone(&shared);
        let join = thread::Builder::new()
            .name("sot-today".to_string())
            .spawn(move || gui_thread(model, thread_shared, ready_tx))
            .map_err(|e| SurfaceError::ThreadSpawn(e.to_string()))?;

        match ready_rx.recv() {
            Ok(Ok(())) => Ok(TodayHandle {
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

/// Handle to an open Today window. [`Send`] and [`Sync`]: the tray may keep it
/// on one thread and push updates from another.
///
/// Dropping the handle closes the window and joins the GUI thread. `close` and
/// `update` are safe to call repeatedly and after the window has closed.
pub struct TodayHandle {
    shared: Arc<Shared>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl TodayHandle {
    /// Replace the displayed view model. Thread-safe.
    ///
    /// Returns `true` when the update was posted to the (still open) window and
    /// `false` when the window is already closed, so callers can drop stale
    /// handles and call [`TodayWindow::show`] again on the next tray click.
    pub fn update(&self, model: TodayViewModel) -> bool {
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

    /// Close the window. Posts `WM_CLOSE`; the GUI thread destroys the window
    /// and exits. Marks the handle closed immediately. Safe to call repeatedly.
    pub fn close(&self) {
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
                    WM_CLOSE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    }

    /// Whether the window is still open (`true` until `close`, the close button
    /// or dropping the handle).
    pub fn is_open(&self) -> bool {
        self.shared.open.load(Ordering::Acquire)
    }
}

impl Drop for TodayHandle {
    fn drop(&mut self) {
        self.close();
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

/// State owned by the GUI thread for the lifetime of one Today window.
struct WindowState {
    shared: Arc<Shared>,
    model: TodayViewModel,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn colorref(color: Color) -> COLORREF {
    COLORREF(color.to_colorref())
}

fn win_rect(rect: Rect) -> RECT {
    RECT {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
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

/// Register the Today window class. Safe to call repeatedly; an existing
/// registration for this process is accepted.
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

/// Work area of the primary monitor in physical pixels, falling back to the
/// primary screen rectangle.
fn primary_work_area() -> Rect {
    // SAFETY: `rect` is a valid out-pointer for SPI_GETWORKAREA and the
    // GetSystemMetrics calls take no pointers.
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

/// Work area of the monitor that hosts `hwnd`, falling back to the primary one.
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

/// Outer window size (including caption and frame) for a client area of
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

/// Size and center the freshly created (still hidden) window on the primary
/// monitor's work area at its current DPI, clamped to the work area.
fn apply_initial_geometry(hwnd: HWND) {
    // SAFETY: `hwnd` is the live window created on this thread; the queries are
    // read-only and SetWindowPos only moves/resizes this window.
    unsafe {
        let dpi = effective_dpi(GetDpiForWindow(hwnd));
        let scale = dpi as f32 / 96.0;
        let work = primary_work_area();
        let (w, h) = outer_size_for_client(
            px(DEFAULT_WIDTH_DIP, scale),
            px(DEFAULT_HEIGHT_DIP, scale),
            dpi,
        );
        let w = w.min(work.width()).max(1);
        let h = h.min(work.height()).max(1);
        let x = work.left + ((work.width() - w) / 2).max(0);
        let y = work.top + ((work.height() - h) / 2).max(0);
        let _ = SetWindowPos(hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

/// Clamps `desired` inside `work`, preserving its size where it fits and
/// shrinking oversized dimensions to the work area.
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

/// Applies the DPI change: uses the OS-suggested RECT (which keeps the user's
/// window size scaled to the new DPI) clamped to the nearest monitor's work
/// area. Falls back to the default DIP size centered on the work area when the
/// OS did not supply a usable rectangle.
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
                    px(DEFAULT_WIDTH_DIP, scale),
                    px(DEFAULT_HEIGHT_DIP, scale),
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

/// Entry point of the dedicated GUI thread. Owns the window, its state and its
/// message loop; reports `Ok(())` once the window is visible.
fn gui_thread(model: TodayViewModel, shared: Arc<Shared>, ready: Sender<Result<(), SurfaceError>>) {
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
            model,
        });
        let state_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        apply_initial_geometry(hwnd);
        // Publish the handle before showing the window: `WM_DESTROY` clears
        // `open`/`hwnd`, so setting them afterwards could resurrect a closed
        // window's state. If the window dies before/while showing, report an
        // error instead of returning a handle to a dead HWND.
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

/// Window procedure. `GWLP_USERDATA` holds the live `WindowState` pointer set
/// right after creation; before that (or after `WM_DESTROY`) it is null and
/// messages fall through to `DefWindowProcW`.
unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: `hwnd` belongs to this module's class on the GUI thread that owns
    // it; `GWLP_USERDATA` is either 0 or the live `WindowState` allocated in
    // `gui_thread` for the lifetime of the window. Pointer payloads (`lparam`)
    // are only dereferenced in the message arms documented to carry them.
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
                    let state = &*state_ptr;
                    paint(hdc, hwnd, &state.model);
                }
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_APP_UPDATE => {
                let state = &mut *state_ptr;
                let next = take_pending(&state.shared);
                if let Some(model) = next {
                    state.model = model;
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_SIZE => {
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_GETMINMAXINFO => {
                if lparam.0 != 0 {
                    let dpi = effective_dpi(GetDpiForWindow(hwnd));
                    let scale = dpi as f32 / 96.0;
                    let (min_w, min_h) = outer_size_for_client(
                        px(MIN_WIDTH_DIP, scale),
                        px(MIN_HEIGHT_DIP, scale),
                        dpi,
                    );
                    // SAFETY: WM_GETMINMAXINFO's lparam is a MINMAXINFO pointer.
                    let info = &mut *(lparam.0 as *mut MINMAXINFO);
                    info.ptMinTrackSize.x = min_w;
                    info.ptMinTrackSize.y = min_h;
                }
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let new_dpi = (wparam.0 & 0xFFFF) as u32;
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
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                {
                    let state = &*state_ptr;
                    state.shared.open.store(false, Ordering::Release);
                    state.shared.hwnd.store(0, Ordering::Release);
                    clear_pending(&state.shared);
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn level_color(level: u8) -> Color {
    match level {
        1 => Color::rgb(0x8A, 0xB4, 0xF8),
        2 => CHEVRON_FG,
        3 => Color::rgb(0xE0, 0xB3, 0x6A),
        4 => OVER_FG,
        _ => MUTED_FG,
    }
}

fn text_flags_left() -> DRAW_TEXT_FORMAT {
    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS
}

fn text_flags_right() -> DRAW_TEXT_FORMAT {
    DT_RIGHT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS
}

fn text_flags_center() -> DRAW_TEXT_FORMAT {
    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS
}

/// Paint the whole client area into a memory DC and blit it in one go.
///
/// # Safety
/// `hdc` must be a valid paint DC and `hwnd` the live window being painted;
/// every GDI object created here is selected/restored and deleted before return.
unsafe fn paint(hdc: HDC, hwnd: HWND, model: &TodayViewModel) {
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
        let dpi = effective_dpi(GetDpiForWindow(hwnd));
        let layout = TodayLayout::compute(model, w, h, dpi as f32 / 96.0);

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

        fill_solid_rect(mem_dc, Rect::new(0, 0, w, h), WINDOW_BG);

        let face = wide(FONT_FACE);
        let title_font = create_font(layout.title_font_px, FW_SEMIBOLD.0 as i32, &face);
        let status_font = create_font(layout.status_font_px, FW_SEMIBOLD.0 as i32, &face);
        let current_font = create_font(layout.current_font_px, FW_NORMAL.0 as i32, &face);
        let note_font = create_font(layout.note_font_px, FW_NORMAL.0 as i32, &face);
        let label_font = create_font(layout.label_font_px, FW_SEMIBOLD.0 as i32, &face);
        let meta_font = create_font(layout.meta_font_px, FW_NORMAL.0 as i32, &face);
        let meta_bold_font = create_font(layout.meta_font_px, FW_SEMIBOLD.0 as i32, &face);
        let fonts = [
            title_font,
            status_font,
            current_font,
            note_font,
            label_font,
            meta_font,
            meta_bold_font,
        ];

        // Header: brand on the left, status (Paused / Watching) on the right.
        draw_text_in(
            mem_dc,
            title_font,
            &layout.title.text,
            layout.title.rect,
            TITLE_FG,
            text_flags_left(),
        );
        let status_color = if model.paused {
            STATUS_PAUSED_FG
        } else {
            STATUS_WATCHING_FG
        };
        draw_text_in(
            mem_dc,
            status_font,
            &layout.status.text,
            layout.status.rect,
            status_color,
            text_flags_right(),
        );

        // Current activity line and optional note.
        draw_text_in(
            mem_dc,
            current_font,
            &layout.current.text,
            layout.current.rect,
            CURRENT_FG,
            text_flags_left(),
        );
        if let Some(note) = &layout.note {
            draw_text_in(
                mem_dc,
                note_font,
                &note.text,
                note.rect,
                NOTE_FG,
                text_flags_left(),
            );
        }
        fill_solid_rect(mem_dc, layout.divider_rect, DIVIDER_FG);

        // Rule rows.
        for row in &layout.rows {
            draw_text_in(
                mem_dc,
                label_font,
                &row.label,
                row.label_rect,
                LABEL_FG,
                text_flags_left(),
            );
            draw_text_in(
                mem_dc,
                meta_font,
                &row.amount,
                row.amount_rect,
                AMOUNT_FG,
                text_flags_right(),
            );
            round_rect(
                mem_dc,
                row.bar_rect,
                layout.bar_radius_px,
                Some(TRACK_BG),
                None,
            );
            if let Some(fill) = row.bar_fill {
                let color = if row.over { OVER_FG } else { ACCENT };
                round_rect(mem_dc, fill, layout.bar_radius_px, Some(color), None);
            }
            round_rect(
                mem_dc,
                row.level_rect,
                layout.chip_radius_px,
                Some(CHIP_BG),
                None,
            );
            let level = model
                .rules
                .get(row.index)
                .map_or(u8::MAX, |rule| rule.level);
            draw_text_in(
                mem_dc,
                meta_bold_font,
                &row.level,
                row.level_rect,
                level_color(level),
                text_flags_center(),
            );
            if let (Some(text), Some(rect)) = (&row.give_ins, row.give_ins_rect) {
                draw_text_in(
                    mem_dc,
                    meta_font,
                    text,
                    rect,
                    GIVE_IN_FG,
                    text_flags_right(),
                );
            }
        }

        // Overflow line and empty state.
        if let Some(more) = &layout.more {
            draw_text_in(
                mem_dc,
                meta_font,
                &more.text,
                more.rect,
                MUTED_FG,
                text_flags_left(),
            );
        }
        for line in &layout.empty_lines {
            draw_text_in(
                mem_dc,
                current_font,
                &line.text,
                line.rect,
                EMPTY_FG,
                text_flags_left(),
            );
        }

        for font in fonts {
            if !font.0.is_null() {
                let _ = DeleteObject(HGDIOBJ(font.0));
            }
        }

        let _ = BitBlt(hdc, 0, 0, w, h, Some(mem_dc), 0, 0, SRCCOPY);
        SelectObject(mem_dc, old_bitmap);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        let _ = DeleteDC(mem_dc);
    }
}

/// # Safety
/// `hdc` must be a valid device context and `rect` a non-empty rectangle.
unsafe fn fill_solid_rect(hdc: HDC, rect: Rect, color: Color) {
    // SAFETY: valid DC; brush created and deleted within this call.
    unsafe {
        if rect.width() <= 0 || rect.height() <= 0 {
            return;
        }
        let brush = CreateSolidBrush(colorref(color));
        if brush.0.is_null() {
            return;
        }
        let r = win_rect(rect);
        let _ = FillRect(hdc, &r, brush);
        let _ = DeleteObject(HGDIOBJ(brush.0));
    }
}

/// Fill and/or outline a rounded rectangle with temporary GDI objects.
///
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
/// `face` must be NUL-terminated.
unsafe fn create_font(px: i32, weight: i32, face: &[u16]) -> HFONT {
    // SAFETY: documented CreateFontW arguments; `face` outlives the call.
    unsafe {
        CreateFontW(
            -px.max(1),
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

/// # Safety
/// `hdc` must be a valid device context and `rect` a valid rectangle.
unsafe fn draw_text_in(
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
        let mut r = win_rect(rect);
        let _ = DrawTextW(hdc, &mut buf, &mut r, flags);
        if let Some(old_font) = old_font {
            SelectObject(hdc, old_font);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpi_change_keeps_suggested_size_and_clamps_to_work_area() {
        let work = Rect::new(0, 0, 1920, 1040);
        // A user-resized window keeps the OS-suggested rect untouched.
        let suggested = Rect::new(200, 100, 900, 700);
        assert_eq!(clamp_to_work(suggested, work), suggested);
        // Partly off-screen: position is pulled inside, size is preserved.
        let off = Rect::new(-100, -50, 500, 300);
        assert_eq!(clamp_to_work(off, work), Rect::new(0, 0, 600, 350));
        // Oversized: dimensions shrink to the work area.
        let huge = Rect::new(100, 100, 2500, 1500);
        assert_eq!(clamp_to_work(huge, work), Rect::new(0, 0, 1920, 1040));
        // Secondary monitor with negative origin.
        let left_work = Rect::new(-1280, 0, 0, 1024);
        let moved = Rect::new(-1500, 40, -900, 640);
        assert_eq!(
            clamp_to_work(moved, left_work),
            Rect::new(-1280, 40, -680, 640)
        );
    }
}
