//! Win32 no-activate card: window creation, message loop, painting, interaction.
//!
//! Every card owns a dedicated GUI thread that creates a `WS_POPUP` window with
//! `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED`, sets
//! a uniform window alpha of [`CARD_ALPHA`] / 255, shows it through
//! `SetWindowPos(SWP_NOACTIVATE | SWP_SHOWWINDOW)` and runs its own message
//! loop. Nothing in this module calls `SetForegroundWindow`, `SetFocus`,
//! `ShowWindow` or `FlashWindowEx`, so the foreground window never changes.

use std::ffi::c_void;
use std::mem::size_of;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    COLORREF, ERROR_CLASS_ALREADY_EXISTS, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, RECT,
    WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleBitmap,
    CreateCompatibleDC, CreateFontW, CreatePen, CreateRoundRectRgn, CreateSolidBrush,
    DEFAULT_CHARSET, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
    DeleteDC, DeleteObject, DrawTextW, EndPaint, FW_NORMAL, FW_SEMIBOLD, FillRect, GetMonitorInfoW,
    GetStockObject, HBRUSH, HDC, HFONT, HGDIOBJ, HPEN, InvalidateRect, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow, NULL_BRUSH, NULL_PEN, OUT_TT_PRECIS,
    PAINTSTRUCT, PS_SOLID, RoundRect, SRCCOPY, SelectObject, SetBkMode, SetTextColor, SetWindowRgn,
    TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
    GetForegroundWindow, GetMessageW, GetSystemMetrics, GetWindowLongPtrW, HCURSOR, HICON,
    HWND_TOPMOST, IDC_ARROW, IsWindow, KillTimer, LWA_ALPHA, LoadCursorW, MA_NOACTIVATE, MSG,
    PostMessageW, PostQuitMessage, RegisterClassExW, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE,
    SWP_NOOWNERZORDER, SWP_SHOWWINDOW, SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW,
    SetWindowPos, TranslateMessage, WM_CAPTURECHANGED, WM_CLOSE, WM_DESTROY, WM_DPICHANGED,
    WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_PAINT,
    WM_TIMER, WNDCLASS_STYLES, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::PCWSTR;

use crate::layout::{
    self, Interaction, Layout, Rect, TextLine, progress_fraction, unpack_mouse_lparam,
};
use crate::spec::{CardEvent, CardSpec, Color, DEFAULT_ACCENT, Placement, SurfaceError};

const CLASS_NAME: &str = "StillOnTaskNoActivateCard";
const WINDOW_TITLE: &str = "StillOnTask";
const FONT_FACE: &str = "Segoe UI";

/// `WM_MOUSELEAVE` (0x02A3). The windows crate exposes it under
/// `Win32::UI::Controls`, which this crate does not otherwise need.
const WM_MOUSELEAVE: u32 = 0x02A3;

const TIMER_DISMISS: usize = 1;
const TIMER_PROGRESS: usize = 2;
const PROGRESS_TICK_MS: u32 = 200;
const INITIAL_HEIGHT_PX: i32 = 140;

/// Window alpha (0..=255) applied through `SetLayeredWindowAttributes` with
/// `LWA_ALPHA`: ~91% opaque, so the bar is subtly see-through while text
/// rendered into the double-buffered GDI surface stays crisp.
pub const CARD_ALPHA: u8 = 232;

// Dark, calm palette.
const CARD_BG: Color = Color::rgb(0x11, 0x11, 0x13);
const CARD_BORDER: Color = Color::rgb(0x33, 0x33, 0x3B);
const TITLE_FG: Color = Color::rgb(0xF4, 0xF4, 0xF6);
const EYEBROW_FG: Color = Color::rgb(0xA6, 0xA6, 0xB2);
const BODY_FG: Color = Color::rgb(0xC2, 0xC2, 0xCA);
const PRIMARY_FG: Color = Color::rgb(0x0B, 0x0B, 0x0D);
const SECONDARY_BG: Color = Color::rgb(0x1E, 0x1E, 0x22);
const SECONDARY_BG_HOVER: Color = Color::rgb(0x2A, 0x2A, 0x30);
const SECONDARY_BG_PRESSED: Color = Color::rgb(0x17, 0x17, 0x1A);
const SECONDARY_BORDER: Color = Color::rgb(0x3A, 0x3A, 0x42);
const SECONDARY_FG: Color = Color::rgb(0xE8, 0xE8, 0xEC);
const PROGRESS_TRACK: Color = Color::rgb(0x26, 0x26, 0x2B);

/// Opt the calling process into Per-Monitor-V2 DPI awareness.
///
/// Call once at process start, before creating any window. Returns `true` when
/// the call succeeded and `false` when awareness was already set (by an earlier
/// call or the application manifest) or the OS refused. A `false` return is not
/// fatal: the card still works with the process's existing DPI awareness (at
/// system DPI, or virtualised for DPI-unaware processes).
pub fn enable_per_monitor_dpi() -> bool {
    // SAFETY: no pointers are involved; this only sets process-wide DPI awareness.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_ok() }
}

/// Handle to a card being shown on its own GUI thread.
///
/// Dropping the handle posts `WM_CLOSE` and joins the GUI thread.
///
/// The handle owns the receiving end of the event channel and is [`Send`] but
/// not [`Sync`]; wrap it in a `Mutex`/`Arc` to share it across threads. Wait
/// helpers ([`CardHandle::wait`], [`CardHandle::try_recv`]) and the `on_event`
/// callback both observe each event; the callback runs on the card's GUI thread
/// and must return quickly and must not block on the card itself.
pub struct CardHandle {
    hwnd: isize,
    events: Receiver<CardEvent>,
    thread: Mutex<Option<JoinHandle<()>>>,
    layout: Arc<Mutex<Layout>>,
}

impl CardHandle {
    /// Show `spec` in the top-right corner of the foreground window's monitor.
    ///
    /// Returns once the window exists, is positioned and has been shown without
    /// activation, so the caller can immediately inspect or message [`CardHandle::hwnd`].
    pub fn show<F>(spec: CardSpec, on_event: F) -> Result<CardHandle, SurfaceError>
    where
        F: Fn(CardEvent) + Send + 'static,
    {
        Self::show_with_placement(spec, Placement::TopRight, on_event)
    }

    /// Like [`CardHandle::show`] but chooses the work-area corner.
    pub fn show_with_placement<F>(
        spec: CardSpec,
        placement: Placement,
        on_event: F,
    ) -> Result<CardHandle, SurfaceError>
    where
        F: Fn(CardEvent) + Send + 'static,
    {
        spec.validate()?;
        let initial_layout = Layout::ideal(&spec, 1.0);
        let shared_layout = Arc::new(Mutex::new(initial_layout));
        let (ready_tx, ready_rx) = mpsc::channel::<Result<isize, SurfaceError>>();
        let (event_tx, event_rx) = mpsc::channel::<CardEvent>();
        let thread_layout = Arc::clone(&shared_layout);
        let join = thread::Builder::new()
            .name("sot-card".to_string())
            .spawn(move || {
                gui_thread(
                    spec,
                    placement,
                    Box::new(on_event),
                    event_tx,
                    ready_tx,
                    thread_layout,
                );
            })
            .map_err(|e| SurfaceError::ThreadSpawn(e.to_string()))?;

        match ready_rx.recv() {
            Ok(Ok(hwnd)) => Ok(CardHandle {
                hwnd,
                events: event_rx,
                thread: Mutex::new(Some(join)),
                layout: shared_layout,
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

    /// Raw window handle (`HWND` as `isize`) of the card window.
    pub fn hwnd(&self) -> isize {
        self.hwnd
    }

    /// Snapshot of the card's current physical-pixel layout (also useful for
    /// automation and tests that need button coordinates).
    pub fn layout(&self) -> Layout {
        lock_layout(&self.layout).clone()
    }

    /// Ask the card to close. Posts `WM_CLOSE`; the GUI thread reports
    /// [`CardEvent::Dismissed`] unless a terminal event was already emitted.
    /// Safe to call repeatedly and after the card has closed.
    pub fn close(&self) {
        // SAFETY: PostMessageW only queues a message; a stale handle just fails.
        unsafe {
            let _ = PostMessageW(
                Some(HWND(self.hwnd as *mut c_void)),
                WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }

    /// Wait up to `timeout` for the next event. Returns `None` on timeout or
    /// once the GUI thread has ended.
    pub fn wait(&self, timeout: Duration) -> Option<CardEvent> {
        match self.events.recv_timeout(timeout) {
            Ok(event) => Some(event),
            Err(RecvTimeoutError::Timeout) | Err(RecvTimeoutError::Disconnected) => None,
        }
    }

    /// Take the next queued event without blocking.
    pub fn try_recv(&self) -> Option<CardEvent> {
        self.events.try_recv().ok()
    }
}

impl Drop for CardHandle {
    fn drop(&mut self) {
        self.close();
        let guard = match self.thread.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let Some(handle) = guard.as_ref() else {
            return;
        };
        // Dropping the last handle from inside the event callback must not try
        // to join the current thread; the GUI thread exits on its own.
        if handle.thread().id() != thread::current().id() {
            let handle = {
                drop(guard);
                let mut guard = match self.thread.lock() {
                    Ok(g) => g,
                    Err(poisoned) => poisoned.into_inner(),
                };
                guard.take()
            };
            if let Some(handle) = handle {
                let _ = handle.join();
            }
        }
    }
}

fn lock_layout(mutex: &Mutex<Layout>) -> std::sync::MutexGuard<'_, Layout> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// State owned by the GUI thread for the lifetime of one card window.
struct WindowState {
    spec: CardSpec,
    placement: Placement,
    layout: Layout,
    shared_layout: Arc<Mutex<Layout>>,
    interaction: Interaction,
    shown_at: Instant,
    auto_dismiss_ms: Option<u32>,
    on_event: Box<dyn Fn(CardEvent) + Send>,
    events: Sender<CardEvent>,
    finished: bool,
    tracking_leave: bool,
    captured: bool,
    dpi: u32,
    work: Rect,
}

impl WindowState {
    fn publish_layout(&mut self, layout: Layout) {
        *lock_layout(&self.shared_layout) = layout.clone();
        self.layout = layout;
    }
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

fn emit_event(state: &mut WindowState, event: CardEvent) {
    if state.finished {
        return;
    }
    state.finished = true;
    // Queue first so a waiter that the callback wakes up already sees the event.
    let _ = state.events.send(event.clone());
    // Never let a panicking callback unwind across the `extern "system"` boundary.
    let callback = &state.on_event;
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| callback(event)));
}

/// Register the window class. Safe to call repeatedly; an existing
/// registration for this process is accepted.
fn register_class(hinstance: HINSTANCE) -> Result<(), SurfaceError> {
    let class_name = wide(CLASS_NAME);
    // SAFETY: `class_name` outlives the call; all handles are valid or null.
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

/// Work area (physical pixels) of the monitor that hosts the current foreground
/// window; falls back to the primary monitor.
fn foreground_work_area() -> Rect {
    // SAFETY: plain queries; `mi` is a valid out-pointer for the call.
    unsafe {
        let fg = GetForegroundWindow();
        let flags = if fg.0.is_null() {
            MONITOR_DEFAULTTOPRIMARY
        } else {
            MONITOR_DEFAULTTONEAREST
        };
        let monitor = MonitorFromWindow(fg, flags);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };
        if !monitor.0.is_null() && GetMonitorInfoW(monitor, &mut mi).as_bool() {
            return Rect::new(
                mi.rcWork.left,
                mi.rcWork.top,
                mi.rcWork.right,
                mi.rcWork.bottom,
            );
        }
        let w = GetSystemMetrics(SM_CXSCREEN).max(1);
        let h = GetSystemMetrics(SM_CYSCREEN).max(1);
        Rect::new(0, 0, w, h)
    }
}

/// Entry point of the dedicated GUI thread. Owns `WindowState` until the
/// message loop ends; reports `Ok(hwnd)` through `ready_tx` once the card is on
/// screen (or `Err` if creation fails).
fn gui_thread(
    spec: CardSpec,
    placement: Placement,
    on_event: Box<dyn Fn(CardEvent) + Send>,
    event_tx: Sender<CardEvent>,
    ready_tx: Sender<Result<isize, SurfaceError>>,
    shared_layout: Arc<Mutex<Layout>>,
) {
    // SAFETY: every Win32 call below follows its documented contract; handles
    // are created and destroyed on this thread and checked for null before use.
    unsafe {
        let hmodule = match GetModuleHandleW(None) {
            Ok(m) => m,
            Err(e) => {
                let _ = ready_tx.send(Err(SurfaceError::Win32 {
                    call: "GetModuleHandleW",
                    code: error_code(&e),
                }));
                return;
            }
        };
        let hinstance = HINSTANCE(hmodule.0);
        if let Err(err) = register_class(hinstance) {
            let _ = ready_tx.send(Err(err));
            return;
        }

        let work = foreground_work_area();
        let auto_dismiss_ms = spec.auto_dismiss_ms.map(|ms| ms.max(1));
        let layout = Layout::ideal(&spec, 1.0);
        let initial_width = layout.width;
        let mut state = Box::new(WindowState {
            spec,
            placement,
            layout,
            shared_layout,
            interaction: Interaction::default(),
            shown_at: Instant::now(),
            auto_dismiss_ms,
            on_event,
            events: event_tx,
            finished: false,
            tracking_leave: false,
            captured: false,
            dpi: 96,
            work,
        });
        let state_ptr: *mut WindowState = &mut *state;

        let class_name = wide(CLASS_NAME);
        let title = wide(WINDOW_TITLE);
        let ex_style = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED;
        // Created hidden on the target monitor's work area so GetDpiForWindow
        // reports that monitor's DPI even on mixed-DPI setups.
        let hwnd = match CreateWindowExW(
            ex_style,
            PCWSTR::from_raw(class_name.as_ptr()),
            PCWSTR::from_raw(title.as_ptr()),
            WS_POPUP,
            work.left,
            work.top,
            initial_width,
            INITIAL_HEIGHT_PX,
            None,
            None,
            Some(hinstance),
            None,
        ) {
            Ok(h) => h,
            Err(e) => {
                let _ = ready_tx.send(Err(SurfaceError::Win32 {
                    call: "CreateWindowExW",
                    code: error_code(&e),
                }));
                return;
            }
        };
        // Translucent layered window: uniform alpha over the whole rounded card.
        // Failure is non-fatal; the card then shows fully opaque.
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), CARD_ALPHA, LWA_ALPHA);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        let dpi = GetDpiForWindow(hwnd);
        state.dpi = if dpi >= 48 { dpi } else { 96 };
        apply_geometry(hwnd, state_ptr);

        state.shown_at = Instant::now();
        if let Some(ms) = state.auto_dismiss_ms {
            // Timer ids are per-window; reuse is safe.
            SetTimer(Some(hwnd), TIMER_DISMISS, ms, None);
            SetTimer(Some(hwnd), TIMER_PROGRESS, PROGRESS_TICK_MS, None);
        }

        if ready_tx.send(Ok(hwnd.0 as isize)).is_err() {
            // The caller vanished before receiving the handle; tear down.
            let _ = DestroyWindow(hwnd);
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
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        drop(state);
    }
}

/// Recompute layout for the current DPI and work area, update the window
/// region and move/show the window without activating it.
///
/// # Safety
/// `state_ptr` must point to the live `WindowState` owned by the GUI thread.
unsafe fn apply_geometry(hwnd: HWND, state_ptr: *mut WindowState) {
    // SAFETY: called on the GUI thread with a live state pointer; the state
    // reference is not used across the message-sending Win32 calls below.
    unsafe {
        let state = &mut *state_ptr;
        let scale = state.dpi as f32 / 96.0;
        let ideal = Layout::ideal(&state.spec, scale);
        let margin = layout::margin_px(scale);
        let avail_w = (state.work.width() - 2 * margin).max(1);
        let avail_h = (state.work.height() - 2 * margin).max(1);
        let fitted = if ideal.width > avail_w {
            Layout::compute(&state.spec, avail_w, scale)
        } else {
            ideal
        }
        .clamp_height(avail_h);
        let (w, h) = (fitted.width, fitted.height);
        let radius = fitted.radius_px;
        let (x, y) = layout::place(state.work, (w, h), margin, state.placement);

        state.publish_layout(fitted);

        let region = CreateRoundRectRgn(0, 0, w + 1, h + 1, radius * 2, radius * 2);
        if !region.0.is_null() {
            // SetWindowRgn owns the region on success; free it only on failure.
            if SetWindowRgn(hwnd, Some(region), true) == 0 {
                let _ = DeleteObject(HGDIOBJ(region.0));
            }
        }
        let flags = SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW;
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, w, h, flags);
    }
}

/// Window procedure. Stateless until `GWLP_USERDATA` is set right after
/// creation; every arm keeps borrows of `WindowState` short so re-entrant
/// messages (for example `WM_CAPTURECHANGED` from `ReleaseCapture`) are safe.
unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: `hwnd` is a window of our class on the GUI thread that owns it.
    // GWLP_USERDATA holds either 0 or the live `WindowState` allocated in
    // `gui_thread` for the whole lifetime of the window.
    unsafe {
        match msg {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_ERASEBKGND => return LRESULT(1),
            _ => {}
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
                    paint(hdc, state);
                }
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let (x, y) = unpack_mouse_lparam(lparam.0);
                let state = &mut *state_ptr;
                if !state.tracking_leave {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    if TrackMouseEvent(&mut tme).is_ok() {
                        state.tracking_leave = true;
                    }
                }
                if state.interaction.pointer_moved(Some((x, y)), &state.layout) {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                let state = &mut *state_ptr;
                state.tracking_leave = false;
                if state.interaction.cancel() {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let (x, y) = unpack_mouse_lparam(lparam.0);
                let need_capture = {
                    let state = &mut *state_ptr;
                    if state.interaction.button_down((x, y), &state.layout) {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    state.interaction.pressed().is_some() && !state.captured
                };
                if need_capture {
                    SetCapture(hwnd);
                    (*state_ptr).captured = true;
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (x, y) = unpack_mouse_lparam(lparam.0);
                let (clicked, had_capture) = {
                    let state = &mut *state_ptr;
                    let clicked = state.interaction.button_up((x, y), &state.layout);
                    (clicked, state.captured)
                };
                if had_capture {
                    // May synchronously deliver WM_CAPTURECHANGED, which clears
                    // pressed/hover; re-establish hover below when not clicking.
                    let _ = ReleaseCapture();
                }
                match clicked {
                    Some(index) => {
                        let state = &*state_ptr;
                        let button_id = state
                            .spec
                            .buttons
                            .get(index)
                            .map(|button| button.id.clone());
                        if let Some(id) = button_id {
                            emit_event(&mut *state_ptr, CardEvent::Button(id));
                            // WM_DESTROY (if not already run) reports Dismissed.
                            let _ = DestroyWindow(hwnd);
                        }
                    }
                    None => {
                        let state = &mut *state_ptr;
                        if state.interaction.pointer_moved(Some((x, y)), &state.layout) {
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                let state = &mut *state_ptr;
                state.captured = false;
                if state.interaction.cancel() {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_TIMER => {
                if wparam.0 == TIMER_DISMISS {
                    emit_event(&mut *state_ptr, CardEvent::TimedOut);
                    let _ = DestroyWindow(hwnd);
                } else if wparam.0 == TIMER_PROGRESS && (*state_ptr).auto_dismiss_ms.is_some() {
                    // Refresh only the depleting progress bar; no entry/exit animation.
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                {
                    let state = &mut *state_ptr;
                    let _ = KillTimer(Some(hwnd), TIMER_DISMISS);
                    let _ = KillTimer(Some(hwnd), TIMER_PROGRESS);
                    // Safety net for external DestroyWindow: emit Dismissed once.
                    emit_event(state, CardEvent::Dismissed);
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                PostQuitMessage(0);
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let new_dpi = (wparam.0 & 0xFFFF) as u32;
                if new_dpi >= 48 {
                    (*state_ptr).dpi = new_dpi;
                }
                // Ignore the suggested rectangle; keep the card anchored in its
                // corner of the (original) foreground monitor's work area.
                apply_geometry(hwnd, state_ptr);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Paint the whole card into a memory DC and blit it in one go.
///
/// # Safety
/// `hdc` must be a valid device context; all GDI objects are created and
/// deleted within this call.
unsafe fn paint(hdc: HDC, state: &WindowState) {
    // SAFETY: see above; every handle is checked before use and released.
    unsafe {
        let layout = &state.layout;
        let (w, h) = (layout.width, layout.height);
        if w <= 0 || h <= 0 {
            return;
        }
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

        let accent = state.spec.accent.unwrap_or(DEFAULT_ACCENT);
        fill_solid_rect(mem_dc, Rect::new(0, 0, w, h), CARD_BG);

        // Subtle 1px border following the rounded region.
        let inset = layout.border_px / 2;
        round_rect(
            mem_dc,
            Rect::new(inset, inset, w - inset, h - inset),
            layout.radius_px,
            None,
            Some((CARD_BORDER, layout.border_px)),
        );

        let face = wide(FONT_FACE);
        let title_font = create_font(layout.title_font_px, FW_SEMIBOLD.0 as i32, &face);
        let body_font = create_font(layout.body_font_px, FW_NORMAL.0 as i32, &face);
        let button_font = create_font(layout.button_font_px, FW_NORMAL.0 as i32, &face);
        let button_font_bold = create_font(layout.button_font_px, FW_SEMIBOLD.0 as i32, &face);

        // Notice bars paint the title as a muted eyebrow; regular cards use it
        // as the primary title. Both are semibold in the same font slot.
        let title_color = if layout.notice { EYEBROW_FG } else { TITLE_FG };
        draw_lines(mem_dc, title_font, &layout.title_lines, title_color);

        // Body: same single-line drawing path, stacked line boxes.
        draw_lines(mem_dc, body_font, &layout.body_lines, BODY_FG);

        for button in &layout.buttons {
            let Some(spec_button) = state.spec.buttons.get(button.index) else {
                continue;
            };
            let hovered = state.interaction.is_hovered(button.index);
            let pressed = state.interaction.is_pressed(button.index) && hovered;
            let (fill, text_color, border, font) = if spec_button.primary {
                let fill = if pressed {
                    accent.blend(Color::rgb(0, 0, 0), 16, 100)
                } else if hovered {
                    accent.blend(Color::rgb(255, 255, 255), 18, 100)
                } else {
                    accent
                };
                (fill, PRIMARY_FG, None, button_font_bold)
            } else {
                let fill = if pressed {
                    SECONDARY_BG_PRESSED
                } else if hovered {
                    SECONDARY_BG_HOVER
                } else {
                    SECONDARY_BG
                };
                let border = Some((SECONDARY_BORDER, layout.border_px));
                (fill, SECONDARY_FG, border, button_font)
            };
            round_rect(
                mem_dc,
                button.rect,
                layout.button_radius_px,
                Some(fill),
                border,
            );
            draw_button_label(mem_dc, font, &spec_button.label, button.rect, text_color);
        }

        if let Some(bar) = layout.progress_bar
            && bar.bottom <= h
            && bar.width() > 0
        {
            let pill = (bar.height() / 2).max(0);
            round_rect(mem_dc, bar, pill, Some(PROGRESS_TRACK), None);
            let elapsed_ms = state
                .shown_at
                .elapsed()
                .as_millis()
                .min(u128::from(u64::MAX)) as u64;
            if let Some(fraction) = progress_fraction(elapsed_ms, state.auto_dismiss_ms) {
                let fill_w = ((bar.width() as f64) * f64::from(fraction)).round() as i32;
                if fill_w > 0 {
                    let fill_rect = Rect::new(
                        bar.left,
                        bar.top,
                        bar.left + fill_w.min(bar.width()),
                        bar.bottom,
                    );
                    round_rect(mem_dc, fill_rect, pill, Some(accent), None);
                }
            }
        }

        for font in [title_font, body_font, button_font, button_font_bold] {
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

fn text_flags() -> windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT {
    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX
}

/// # Safety
/// `hdc` must be a valid device context. GDI objects are selected and restored
/// within the call.
unsafe fn fill_solid_rect(hdc: HDC, rect: Rect, color: Color) {
    // SAFETY: valid DC and rect; brush deleted before returning.
    unsafe {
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
    // SAFETY: valid DC; created objects are restored and deleted before return.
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
/// `hdc` must be a valid device context; `face` must be NUL-terminated.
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
unsafe fn draw_line(
    hdc: HDC,
    text: &str,
    rect: Rect,
    format: windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT,
) {
    // SAFETY: `buf` and `r` are valid for the duration of the call.
    unsafe {
        if text.is_empty() || rect.width() <= 0 || rect.height() <= 0 {
            return;
        }
        let mut buf: Vec<u16> = text.encode_utf16().collect();
        let mut r = win_rect(rect);
        let _ = DrawTextW(hdc, &mut buf, &mut r, format);
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn draw_lines(hdc: HDC, font: HFONT, lines: &[TextLine], color: Color) {
    // SAFETY: valid DC; the previous font is restored before returning.
    unsafe {
        let old_font = if font.0.is_null() {
            None
        } else {
            Some(SelectObject(hdc, HGDIOBJ(font.0)))
        };
        SetTextColor(hdc, colorref(color));
        SetBkMode(hdc, TRANSPARENT);
        for line in lines {
            draw_line(hdc, &line.text, line.rect, text_flags());
        }
        if let Some(old_font) = old_font {
            SelectObject(hdc, old_font);
        }
    }
}

/// # Safety
/// `hdc` must be a valid device context.
unsafe fn draw_button_label(hdc: HDC, font: HFONT, label: &str, rect: Rect, color: Color) {
    // SAFETY: valid DC; the previous font is restored before returning.
    unsafe {
        let old_font = if font.0.is_null() {
            None
        } else {
            Some(SelectObject(hdc, HGDIOBJ(font.0)))
        };
        SetTextColor(hdc, colorref(color));
        SetBkMode(hdc, TRANSPARENT);
        let flags = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;
        draw_line(hdc, label, rect, flags);
        if let Some(old_font) = old_font {
            SelectObject(hdc, old_font);
        }
    }
}
