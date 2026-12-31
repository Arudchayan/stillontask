//! Hidden message window, state machine and message loop.

use core::ffi::c_void;
use core::mem::size_of;
use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::time::{Duration, Instant};

use sot_platform_windows::PlatformError;
use sot_platform_windows::foreground::{AppSnapshot, ForegroundResolver};
use sot_platform_windows::hook::ForegroundWatcher;
use sot_platform_windows::idle;
use sot_platform_windows::metrics;
use sot_platform_windows::power::{
    self, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMECRITICAL, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND,
    SessionNotifications, WM_POWERBROADCAST, WM_WTSSESSION_CHANGE, WTS_CONSOLE_CONNECT,
    WTS_CONSOLE_DISCONNECT, WTS_REMOTE_CONNECT, WTS_REMOTE_DISCONNECT, WTS_SESSION_LOCK,
    WTS_SESSION_UNLOCK,
};
use sot_platform_windows::session::{self, NotificationState};
use sot_platform_windows::single_instance::SingleInstance;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CREATESTRUCTW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
    GetForegroundWindow, GetMessageW, GetWindowLongPtrW, KillTimer, MSG, PostQuitMessage,
    RegisterClassExW, RegisterWindowMessageW, SetTimer, SetWindowLongPtrW, TranslateMessage,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_CONTEXTMENU, WM_DESTROY, WM_ENDSESSION,
    WM_NCCREATE, WM_QUERYENDSESSION, WM_RBUTTONUP, WM_TIMER, WNDCLASS_STYLES, WNDCLASSEXW,
};
use windows::core::{PCWSTR, w};

use crate::bench::{BenchFlags, BenchmarkState};
use crate::cli::{BenchmarkArgs, Cli};
use crate::tray::{self, TrayIcon};
use crate::{WM_APP_FOREGROUND, WM_APP_TRAY};

const WINDOW_CLASS: PCWSTR = w!("StillOnTask.HiddenWindow");
const WINDOW_TITLE: PCWSTR = w!("StillOnTask");
const TASKBAR_CREATED_MESSAGE: PCWSTR = w!("TaskbarCreated");
const TIMER_TICK_ID: usize = 1;
const TICK_MS: u32 = 1_000;
/// "Pause 1h" lasts one hour.
const PAUSE_SECONDS: u64 = 3_600;
/// No input for this long means the user is idle.
const IDLE_THRESHOLD_SECONDS: u64 = 60;
const BENCH_INSTANCE_TAG: &str = "benchmark";

/// What the user is doing right now, recomputed on every tick/event.
struct Activity {
    foreground: Option<AppSnapshot>,
    idle_seconds: u64,
    notification_state: Option<NotificationState>,
    /// Unpaused, unlocked, not suspended, foreground present and user not idle.
    active: bool,
}

struct AppState {
    hwnd: HWND,
    tray: Option<TrayIcon>,
    tray_ok: bool,
    desired_tip: String,
    tray_ready_ms: Option<f64>,
    /// Consumed once the loop is armed to create the benchmark state.
    bench_args: Option<BenchmarkArgs>,
    benchmark: Option<BenchmarkState>,
    watcher: Option<ForegroundWatcher>,
    session_notifications: Option<SessionNotifications>,
    taskbar_created_msg: u32,
    paused_until: Option<Instant>,
    suspended: bool,
    locked: bool,
    session_active: bool,
    /// Foreground resolver with a short-lived process-identity cache.
    resolver: ForegroundResolver,
    activity: Activity,
    log: Option<File>,
}

impl AppState {
    fn new(log: Option<File>, bench_args: Option<BenchmarkArgs>) -> Self {
        Self {
            hwnd: HWND(core::ptr::null_mut()),
            tray: None,
            tray_ok: false,
            desired_tip: String::new(),
            tray_ready_ms: None,
            bench_args,
            benchmark: None,
            watcher: None,
            session_notifications: None,
            // SAFETY: RegisterWindowMessageW registers/looks up a broadcast message id;
            // it takes no pointers and returns 0 on failure (checked at use).
            taskbar_created_msg: unsafe { RegisterWindowMessageW(TASKBAR_CREATED_MESSAGE) },
            paused_until: None,
            suspended: false,
            locked: false,
            session_active: true,
            resolver: ForegroundResolver::new(),
            activity: Activity {
                foreground: None,
                idle_seconds: 0,
                notification_state: None,
                active: false,
            },
            log,
        }
    }

    fn is_paused(&self) -> bool {
        self.paused_until.is_some()
    }
}

/// Pure pause toggle: paused → resume, running → pause for [`PAUSE_SECONDS`].
fn toggled_pause(now: Instant, current: Option<Instant>) -> Option<Instant> {
    if current.is_some() {
        None
    } else {
        Some(now + Duration::from_secs(PAUSE_SECONDS))
    }
}

/// Pure activity predicate used by the 1 Hz tick.
fn is_user_active(
    paused: bool,
    suspended: bool,
    locked: bool,
    session_active: bool,
    notification_state: Option<NotificationState>,
    idle_seconds: u64,
    has_foreground: bool,
) -> bool {
    if paused || suspended || locked || !session_active || !has_foreground {
        return false;
    }
    if idle_seconds >= IDLE_THRESHOLD_SECONDS {
        return false;
    }
    // QUNS_NOT_PRESENT covers lock screen, screensaver and inactive sessions;
    // a failed QUNS query does not veto activity on its own.
    notification_state.is_none_or(NotificationState::is_present)
}

fn process_age_ms() -> Option<f64> {
    metrics::process_age().map(|age| age.as_secs_f64() * 1_000.0)
}

fn acquire_instance(benchmark: bool) -> Result<Option<SingleInstance>, PlatformError> {
    if benchmark {
        SingleInstance::acquire_tagged(Some(BENCH_INSTANCE_TAG))
    } else {
        SingleInstance::acquire()
    }
}

/// Entry point for both modes. Returns the process exit code.
pub fn run(cli: Cli) -> i32 {
    let Cli {
        benchmark,
        log_path,
    } = cli;
    let is_benchmark = benchmark.is_some();
    let headless_args = benchmark.clone();

    let Ok(Some(_instance_guard)) = acquire_instance(is_benchmark) else {
        // Another instance owns the mutex: exit quietly (normal mode) or fail (benchmark).
        return i32::from(is_benchmark);
    };

    let log =
        log_path.and_then(|path| OpenOptions::new().create(true).append(true).open(path).ok());
    let state = Box::new(AppState::new(log, benchmark));
    let Ok(hwnd) = create_hidden_window(state) else {
        return match headless_args {
            Some(args) if args.seconds > 0 => crate::bench::run_headless(&args),
            _ => 1,
        };
    };

    configure(hwnd);

    let mut msg = MSG::default();
    let exit_code = loop {
        // SAFETY: `msg` is a valid MSG; GetMessageW returns 0 for WM_QUIT, -1 on error.
        let result = unsafe { GetMessageW(&mut msg, None, 0, 0) };
        if result.0 == 0 {
            break msg.wParam.0 as i32;
        }
        if result.0 == -1 {
            break 1;
        }
        // SAFETY: `msg` was filled by GetMessageW for this thread.
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    };

    teardown(hwnd);
    exit_code
}

/// Arms tray, hook, session notifications, timer and benchmark after the window exists.
fn configure(hwnd: HWND) {
    let Some(state) = state_mut(hwnd) else {
        return;
    };

    // Tray first: tray-ready latency is the budget we care about most.
    if let Some(mut tray) = TrayIcon::new(hwnd) {
        let tip = tray::tooltip_text(false, None);
        let added = tray.apply_tip(&tip);
        state.desired_tip = tip;
        state.tray_ok = added;
        if added {
            state.tray_ready_ms = process_age_ms();
        }
        state.tray = Some(tray);
    } else {
        log_line(state, "tray icon resource creation failed");
    }

    // Out-of-context hook; events are posted to this thread's message queue.
    match ForegroundWatcher::install(hwnd, WM_APP_FOREGROUND) {
        Ok(watcher) => state.watcher = Some(watcher),
        Err(err) => log_line(state, &format!("hook install failed: {err}")),
    }
    match SessionNotifications::register(hwnd) {
        Ok(notifications) => state.session_notifications = Some(notifications),
        Err(err) => log_line(state, &format!("WTS register failed: {err}")),
    }
    state.locked = power::is_session_locked().unwrap_or(false);
    state.session_active = power::is_session_active().unwrap_or(true);

    if let Some(snapshot) = state.resolver.resolve() {
        set_foreground(state, snapshot);
    }
    refresh_activity(state);
    refresh_tray(state);

    // SAFETY: SetTimer on our live window; returns 0 on failure.
    if unsafe { SetTimer(Some(hwnd), TIMER_TICK_ID, TICK_MS, None) } == 0 {
        log_line(state, "SetTimer failed");
    }

    // Start the benchmark window only now, after all startup work.
    if let Some(args) = state.bench_args.take() {
        let loop_ready_ms = process_age_ms();
        let tray_ready_ms = state.tray_ready_ms;
        state.benchmark = Some(BenchmarkState::new(
            args.seconds,
            args.out_path,
            tray_ready_ms,
            loop_ready_ms,
        ));
    }
    log_line(state, "loop ready");
}

/// Stops the timer, drops the state (tray/hook/WTS cleanup) and destroys the window.
fn teardown(hwnd: HWND) {
    // SAFETY: KillTimer on our window with an id that may not be armed is harmless.
    let _ = unsafe { KillTimer(Some(hwnd), TIMER_TICK_ID) };
    // SAFETY: read the state pointer before clearing user data so WM_DESTROY during
    // DestroyWindow cannot reach it.
    let state_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState };
    // SAFETY: clear user data first; state_mut now returns None.
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
    if !state_ptr.is_null() {
        // SAFETY: `state_ptr` is the Box<AppState> allocated in create_hidden_window
        // and is dropped exactly once here, while `hwnd` is still valid so the
        // tray icon can be removed. TrayIcon, ForegroundWatcher and
        // SessionNotifications release their OS resources in their Drop impls.
        drop(unsafe { Box::from_raw(state_ptr) });
    }
    // SAFETY: destroys the hidden window created in create_hidden_window.
    let _ = unsafe { DestroyWindow(hwnd) };
}

fn create_hidden_window(state: Box<AppState>) -> Result<HWND, String> {
    let state_ptr = Box::into_raw(state);
    // SAFETY: GetModuleHandleW(None) returns the handle of this executable.
    let module = match unsafe { GetModuleHandleW(None) } {
        Ok(module) => module,
        Err(err) => {
            // SAFETY: nothing else owns `state_ptr` yet; reclaim the Box.
            unsafe { drop(Box::from_raw(state_ptr)) };
            return Err(format!("GetModuleHandleW: {err}"));
        }
    };

    let window_class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        style: WNDCLASS_STYLES(0),
        lpfnWndProc: Some(wndproc),
        hInstance: HINSTANCE(module.0),
        lpszClassName: WINDOW_CLASS,
        ..Default::default()
    };
    // SAFETY: `window_class` is fully initialised with cbSize and a valid WNDPROC.
    if unsafe { RegisterClassExW(&window_class) } == 0 {
        let err = last_error_string("RegisterClassExW");
        // SAFETY: no window owns `state_ptr`; reclaim the Box.
        unsafe { drop(Box::from_raw(state_ptr)) };
        return Err(err);
    }

    // Hidden top-level window: not shown, but still receives broadcasts such as
    // TaskbarCreated, WM_POWERBROADCAST and WM_WTSSESSION_CHANGE.
    // SAFETY: the class is registered; lpCreateParams is our Box<AppState> pointer,
    // which wndproc stores in GWLP_USERDATA on WM_NCCREATE.
    let created = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            WINDOW_CLASS,
            WINDOW_TITLE,
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(HINSTANCE(module.0)),
            Some(state_ptr.cast::<c_void>()),
        )
    };
    match created {
        Ok(hwnd) => Ok(hwnd),
        Err(err) => {
            // SAFETY: creation failed before the state could be handed off; reclaim the Box.
            unsafe { drop(Box::from_raw(state_ptr)) };
            Err(format!("CreateWindowExW: {err}"))
        }
    }
}

fn last_error_string(context: &str) -> String {
    let err = windows::core::Error::from_thread();
    format!("{context}: {} (0x{:08X})", err.message(), err.code().0)
}

/// Borrows the state attached to the window. Only called on the window's thread.
fn state_mut(hwnd: HWND) -> Option<&'static mut AppState> {
    // SAFETY: GWLP_USERDATA holds the live Box<AppState> pointer stored in
    // WM_NCCREATE and cleared in teardown before the Box is dropped.
    unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState).as_mut() }
}

fn default_window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: DefWindowProcW handles any message the app does not process.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        // SAFETY: for WM_NCCREATE, lParam is a valid CREATESTRUCTW whose
        // lpCreateParams is the Box<AppState> pointer passed to CreateWindowExW.
        unsafe {
            let create = &*(lparam.0 as *const CREATESTRUCTW);
            let state_ptr = create.lpCreateParams as *mut AppState;
            if !state_ptr.is_null() {
                (*state_ptr).hwnd = hwnd;
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            }
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
    }

    let Some(state) = state_mut(hwnd) else {
        return default_window_proc(hwnd, msg, wparam, lparam);
    };
    handle_message(state, msg, wparam, lparam)
}

fn handle_message(state: &mut AppState, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if state.taskbar_created_msg != 0 && msg == state.taskbar_created_msg {
        // Explorer restarted: re-add the icon with the current tooltip.
        if let Some(tray) = state.tray.as_mut() {
            tray.readd(&state.desired_tip);
        }
        refresh_tray(state);
        log_line(state, "taskbar recreated: tray re-added");
        return LRESULT(0);
    }

    match msg {
        WM_APP_FOREGROUND => {
            on_foreground_event(state, HWND(wparam.0 as *mut c_void));
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_TICK_ID {
                tick(state, Instant::now());
            }
            LRESULT(0)
        }
        WM_APP_TRAY => {
            on_tray_message(state, lparam);
            LRESULT(0)
        }
        WM_POWERBROADCAST => on_power_broadcast(state, wparam.0 as u32),
        WM_WTSSESSION_CHANGE => on_session_change(state, wparam.0 as u32),
        WM_QUERYENDSESSION => {
            // Allow shutdown; persistent state would be flushed here.
            flush_log(state);
            LRESULT(1)
        }
        WM_ENDSESSION => {
            flush_log(state);
            LRESULT(0)
        }
        WM_CLOSE | WM_DESTROY => {
            quit(0);
            LRESULT(0)
        }
        _ => default_window_proc(state.hwnd, msg, wparam, lparam),
    }
}

fn quit(code: i32) {
    // SAFETY: PostQuitMessage posts WM_QUIT to this thread's message queue.
    unsafe { PostQuitMessage(code) };
}

fn on_foreground_event(state: &mut AppState, posted: HWND) {
    let started = Instant::now();
    // SAFETY: GetForegroundWindow has no preconditions and may return NULL.
    let current = unsafe { GetForegroundWindow() };
    // Use the window named by the hook when it is still foreground; otherwise
    // resolve the current one (newer event arrived, or the post was stale).
    let target = if posted.0.is_null() || posted != current {
        current
    } else {
        posted
    };
    // Hook events bypass the identity cache: this is where the app really changed.
    let snapshot = state.resolver.resolve_window(target);
    let elapsed = started.elapsed();

    if let Some(snapshot) = snapshot {
        set_foreground(state, snapshot);
        if let Some(bench) = state.benchmark.as_mut() {
            bench.record_event(elapsed);
        }
    }
    refresh_activity(state);
    refresh_tray(state);
}

fn tick(state: &mut AppState, now: Instant) {
    if state.paused_until.is_some_and(|until| now >= until) {
        state.paused_until = None;
        log_line(state, "pause expired");
    }

    let started = Instant::now();
    let snapshot = state.resolver.resolve();
    let elapsed = started.elapsed();
    let resolved = snapshot.is_some();
    if let Some(snapshot) = snapshot {
        set_foreground(state, snapshot);
    }
    refresh_activity(state);
    refresh_tray(state);

    let mut due = false;
    if let Some(bench) = state.benchmark.as_mut() {
        bench.record_tick(resolved, elapsed);
        due = bench.is_due(now);
    }
    log_tick(state);

    if due {
        finish_benchmark(state);
    }
}

/// Synchronous re-read after resume/unlock/pause changes (never counts as a tick).
/// The identity cache is dropped so exe/PID/class are resolved from scratch.
fn sync_now(state: &mut AppState) {
    state.resolver.invalidate();
    if let Some(snapshot) = state.resolver.resolve() {
        set_foreground(state, snapshot);
    }
    refresh_activity(state);
    refresh_tray(state);
}

/// Stores `snapshot` when it differs from the previous one.
fn set_foreground(state: &mut AppState, snapshot: AppSnapshot) {
    if state.activity.foreground.as_ref() == Some(&snapshot) {
        return;
    }
    if state.log.is_some() {
        // Titles are untrusted in-memory data: only log whether one exists.
        let detail = format!(
            "fg exe={} pid={} class={} fullscreen={} has_title={}",
            snapshot.exe,
            snapshot.pid,
            snapshot.class_name,
            snapshot.is_fullscreen,
            snapshot.window_title.is_some()
        );
        log_line(state, &detail);
    }
    state.activity.foreground = Some(snapshot);
}

/// Recomputes idle seconds, QUNS state and the activity flag.
fn refresh_activity(state: &mut AppState) {
    let idle_seconds = idle::idle_seconds();
    let notification_state = session::user_notification_state().ok();
    let active = is_user_active(
        state.is_paused(),
        state.suspended,
        state.locked,
        state.session_active,
        notification_state,
        idle_seconds,
        state.activity.foreground.is_some(),
    );
    state.activity.idle_seconds = idle_seconds;
    state.activity.notification_state = notification_state;
    state.activity.active = active;
}

/// Keeps the tray icon and tooltip in sync; only sends NIM_MODIFY when the
/// tooltip text actually changed (TrayIcon compares against the last applied tip).
fn refresh_tray(state: &mut AppState) {
    let desired = tray::tooltip_text(
        state.is_paused(),
        state
            .activity
            .foreground
            .as_ref()
            .map(|app| app.exe.as_str()),
    );
    state.desired_tip.clone_from(&desired);
    let added = match state.tray.as_mut() {
        Some(tray) => {
            tray.apply_tip(&desired);
            tray.is_added()
        }
        None => false,
    };
    if added && !state.tray_ok {
        let age_ms = process_age_ms();
        if state.tray_ready_ms.is_none() {
            state.tray_ready_ms = age_ms;
        }
        if let Some(bench) = state.benchmark.as_mut() {
            bench.note_tray_ready(age_ms);
        }
        log_line(state, "tray icon visible");
    }
    state.tray_ok = added;
}

fn on_tray_message(state: &mut AppState, lparam: LPARAM) {
    // Classic Shell_NotifyIcon callback: lParam is the mouse message.
    let mouse_message = (lparam.0 as u32) & 0xFFFF;
    if mouse_message != WM_RBUTTONUP && mouse_message != WM_CONTEXTMENU {
        // Left click intentionally does nothing in the spike.
        return;
    }
    let Some(tray) = state.tray.as_ref() else {
        return;
    };
    match tray.show_menu(state.is_paused()) {
        tray::MENU_PAUSE => toggle_pause(state, Instant::now()),
        tray::MENU_EXIT => quit(0),
        _ => {}
    }
}

fn toggle_pause(state: &mut AppState, now: Instant) {
    state.paused_until = toggled_pause(now, state.paused_until);
    let paused = state.paused_until.is_some();
    refresh_activity(state);
    refresh_tray(state);
    log_line(
        state,
        if paused {
            "paused for 1h"
        } else {
            "resumed by user"
        },
    );
}

fn restart_timer(hwnd: HWND) {
    // SAFETY: KillTimer/SetTimer on our live window; a stale id is harmless.
    unsafe {
        let _ = KillTimer(Some(hwnd), TIMER_TICK_ID);
        let _ = SetTimer(Some(hwnd), TIMER_TICK_ID, TICK_MS, None);
    }
}

fn on_power_broadcast(state: &mut AppState, event: u32) -> LRESULT {
    match event {
        PBT_APMSUSPEND => {
            state.suspended = true;
            refresh_activity(state);
            flush_log(state);
            log_line(state, "suspending");
            LRESULT(1)
        }
        PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND | PBT_APMRESUMECRITICAL => {
            state.suspended = false;
            // Reset the idle baseline and timer so time asleep is never credited
            // to the previous foreground app.
            state.activity.idle_seconds = 0;
            restart_timer(state.hwnd);
            sync_now(state);
            log_line(state, "resumed from suspend");
            LRESULT(1)
        }
        _ => LRESULT(0),
    }
}

fn on_session_change(state: &mut AppState, event: u32) -> LRESULT {
    match event {
        WTS_SESSION_LOCK => {
            state.locked = true;
            refresh_activity(state);
            flush_log(state);
            log_line(state, "session locked");
        }
        WTS_SESSION_UNLOCK => {
            state.locked = false;
            state.activity.idle_seconds = 0;
            restart_timer(state.hwnd);
            sync_now(state);
            log_line(state, "session unlocked");
        }
        WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT => {
            state.session_active = false;
            refresh_activity(state);
            flush_log(state);
            log_line(state, "session disconnected");
        }
        WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT => {
            state.session_active = true;
            state.activity.idle_seconds = 0;
            restart_timer(state.hwnd);
            sync_now(state);
            log_line(state, "session connected");
        }
        _ => {}
    }
    LRESULT(0)
}

fn finish_benchmark(state: &mut AppState) {
    let Some(bench) = state.benchmark.take() else {
        return;
    };
    let out_path = bench.out_path().to_path_buf();
    let flags = BenchFlags {
        window_ok: true,
        tray_ok: state.tray_ok,
        hook_ok: state.watcher.is_some(),
        session_notify_ok: state.session_notifications.is_some(),
    };
    // Close the measurement window BEFORE the final footprint snapshot: its
    // Thread32 enumeration can take tens of milliseconds and must not count.
    let end_cpu_100ns = metrics::process_cpu_time_100ns();
    let ended_at = Instant::now();
    let end_metrics = metrics::process_metrics();
    let report = bench.finish(ended_at, end_cpu_100ns, end_metrics, flags);
    let code = i32::from(crate::bench::write_report(&out_path, &report).is_err());
    log_line(
        state,
        &format!("benchmark written to {} (exit {code})", out_path.display()),
    );
    quit(code);
}

fn log_line(state: &mut AppState, line: &str) {
    if let Some(file) = state.log.as_mut() {
        let _ = writeln!(file, "{line}");
        let _ = file.flush();
    }
}

fn flush_log(state: &mut AppState) {
    if let Some(file) = state.log.as_mut() {
        let _ = file.flush();
    }
}

fn log_tick(state: &mut AppState) {
    if state.log.is_none() {
        return;
    }
    let line = {
        let activity = &state.activity;
        format!(
            "tick active={} idle_s={} quns={} exe={} paused={} locked={} suspended={} tray_ok={}",
            activity.active,
            activity.idle_seconds,
            activity.notification_state.map_or(-1, |quns| quns.as_raw()),
            activity
                .foreground
                .as_ref()
                .map_or("none", |app| app.exe.as_str()),
            state.paused_until.is_some(),
            state.locked,
            state.suspended,
            state.tray_ok
        )
    };
    log_line(state, &line);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_toggle_is_one_hour_and_resumes_on_second_toggle() {
        let now = Instant::now();
        let until = toggled_pause(now, None);
        assert_eq!(until, Some(now + Duration::from_secs(3_600)));
        assert_eq!(toggled_pause(now, until), None);
    }

    #[test]
    fn active_requires_all_gates_open() {
        let quns_ok = Some(NotificationState::AcceptsNotifications);
        assert!(is_user_active(false, false, false, true, quns_ok, 0, true));
        assert!(is_user_active(false, false, false, true, None, 59, true));

        // Each single blocker turns activity off.
        assert!(!is_user_active(true, false, false, true, quns_ok, 0, true));
        assert!(!is_user_active(false, true, false, true, quns_ok, 0, true));
        assert!(!is_user_active(false, false, true, true, quns_ok, 0, true));
        assert!(!is_user_active(
            false, false, false, false, quns_ok, 0, true
        ));
        assert!(!is_user_active(
            false, false, false, true, quns_ok, 60, true
        ));
        assert!(!is_user_active(
            false, false, false, true, quns_ok, 0, false
        ));
        assert!(!is_user_active(
            false,
            false,
            false,
            true,
            Some(NotificationState::NotPresent),
            0,
            true
        ));
    }

    #[test]
    fn fullscreen_busy_or_presentation_still_counts_as_active() {
        // Fullscreen video or a presentation is not idle time; nudge suppression
        // is a separate decision made from `notification_state`.
        for state in [
            NotificationState::Busy,
            NotificationState::RunningD3dFullScreen,
            NotificationState::PresentationMode,
            NotificationState::QuietTime,
            NotificationState::App,
        ] {
            assert!(is_user_active(
                false,
                false,
                false,
                true,
                Some(state),
                5,
                true
            ));
        }
        // QUNS_NOT_PRESENT (lock screen, screensaver, inactive session) is not active.
        assert!(!is_user_active(
            false,
            false,
            false,
            true,
            Some(NotificationState::NotPresent),
            0,
            true
        ));
    }
}
