//! Hidden message window, state machine and message loop.

use core::ffi::c_void;
use core::mem::size_of;
use std::cell::{RefCell, RefMut};
use std::os::windows::ffi::OsStrExt as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use sot_core::{Action, Effect, LocalDateTime, Now, Observation};
use sot_platform_windows::PlatformError;
use sot_platform_windows::autostart;
use sot_platform_windows::foreground::{AppSnapshot, ForegroundResolver};
use sot_platform_windows::hook::ForegroundWatcher;
use sot_platform_windows::idle;
use sot_platform_windows::meeting;
use sot_platform_windows::metrics;
use sot_platform_windows::power::{
    self, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMECRITICAL, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND,
    SessionNotifications, WM_POWERBROADCAST, WM_WTSSESSION_CHANGE, WTS_CONSOLE_CONNECT,
    WTS_CONSOLE_DISCONNECT, WTS_REMOTE_CONNECT, WTS_REMOTE_DISCONNECT, WTS_SESSION_LOCK,
    WTS_SESSION_UNLOCK,
};
use sot_platform_windows::session::{self, NotificationState};
use sot_platform_windows::single_instance::SingleInstance;
use sot_surface_windows::{
    CardEvent, CardHandle, CardSpec, SaveCallback, SettingsHandle, SettingsModel, SettingsWindow,
    SurfaceError, TodayHandle, TodayRule, TodayViewModel, TodayWindow,
};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CREATESTRUCTW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
    GetForegroundWindow, GetMessageW, GetWindowLongPtrW, IDYES, KillTimer, MB_DEFBUTTON2,
    MB_ICONWARNING, MB_YESNO, MSG, MessageBoxW, PostQuitMessage, RegisterClassExW,
    RegisterWindowMessageW, SW_SHOWNORMAL, SetTimer, SetWindowLongPtrW, TranslateMessage,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_COMMAND, WM_CONTEXTMENU, WM_DESTROY, WM_ENDSESSION,
    WM_LBUTTONUP, WM_NCCREATE, WM_QUERYENDSESSION, WM_RBUTTONUP, WM_TIMER, WNDCLASS_STYLES,
    WNDCLASSEXW,
};
use windows::core::{PCWSTR, w};

use crate::bench::{BenchFlags, BenchmarkState};
use crate::bridge::{self, ExtState};
use crate::cli::{BenchmarkArgs, Cli};
use crate::log::Logger;
use crate::nudge::{
    BTN_BACK_TO_IT, BTN_DONE, BTN_FIVE_MORE, DeliveryChannel, PendingEffect, ShowGate,
    card_content, card_spec, defer, delivery_channel, expire_pending, notification_bar_spec,
    preview_card_spec, rule_label, show_allowed, snooze_allowed, take_live, trigger_code,
};
use crate::paths::{self, AppPaths};
use crate::runtime::Runtime;
use crate::settings_map;
use crate::tray::{self, TrayIcon};
use crate::{WM_APP_FOREGROUND, WM_APP_TRAY};

const WINDOW_CLASS: PCWSTR = w!("StillOnTask.HiddenWindow");
const WINDOW_TITLE: PCWSTR = w!("StillOnTask");
const TASKBAR_CREATED_MESSAGE: PCWSTR = w!("TaskbarCreated");
const TIMER_TICK_ID: usize = 1;
const TICK_MS: u32 = 1_000;
/// "Pause 1h" lasts one hour.
const PAUSE_SECONDS: u64 = 3_600;
/// Idle threshold used when no runtime config is available (benchmark mode).
const DEFAULT_IDLE_THRESHOLD_SECONDS: u64 = 60;
const BENCH_INSTANCE_TAG: &str = "benchmark";
/// A card that outlives its 30 s auto-dismiss by this much is treated as gone.
const CARD_VISIBLE_LIMIT: Duration = Duration::from_secs(35);
/// One-time tray hint shown when the first run created `config.toml`.
const FIRST_RUN_TIP: &str = "Watching. Left-click for Today; right-click for rules and auto-start.";
/// Confirmation text for the "Delete all data…" tray action.
const DELETE_CONFIRM_TEXT: &str = "Delete all StillOnTask usage history and encryption keys? This cannot be undone. Your config.toml rules are kept.";

/// What the user is doing right now, recomputed on every tick/event.
struct Activity {
    foreground: Option<AppSnapshot>,
    idle_seconds: u64,
    notification_state: Option<NotificationState>,
    /// A known conferencing executable is running (sampled once per tick).
    meeting_active: bool,
    /// One of our own windows (Today/Settings) is foreground: never count it.
    self_foreground: bool,
    /// Unpaused, unlocked, not suspended, foreground present and user not idle.
    active: bool,
}

/// State of the nudge card currently on screen (at most one at a time).
struct CardCtx {
    handle: CardHandle,
    /// Rule that produced the card; `None` for preview cards.
    rule_id: Option<String>,
    shown_at: Instant,
    /// Preview cards exercise the surface without touching engine state.
    preview: bool,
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
    log: Logger,
    /// Normal-mode engine + encrypted store; `None` in benchmark mode.
    runtime: Option<Runtime>,
    /// Extension observation shared with the bridge thread (normal mode only).
    ext: Option<Arc<Mutex<ExtState>>>,
    /// The single card currently visible, if any.
    active_card: Option<CardCtx>,
    /// Latest effect deferred while showing was unsafe or a card was visible.
    pending: Option<PendingEffect>,
    /// The single Today window while open, if any.
    today: Option<TodayHandle>,
    /// The single Settings window while open, if any.
    settings: Option<SettingsHandle>,
    /// Set by the Settings save callback; drained on the next tick to reload.
    settings_flag: Arc<AtomicBool>,
    /// When the meeting-app guard last enumerated processes (throttled, lazy).
    meeting_checked_at: Option<Instant>,
    /// Basename of this executable, lowercased; own windows are never counted.
    own_exe: String,
}

impl AppState {
    fn new(log: Logger, bench_args: Option<BenchmarkArgs>) -> Self {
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
                meeting_active: false,
                self_foreground: false,
                active: false,
            },
            own_exe: current_process_exe_name(),
            log,
            runtime: None,
            ext: None,
            active_card: None,
            pending: None,
            today: None,
            settings: None,
            settings_flag: Arc::new(AtomicBool::new(false)),
            meeting_checked_at: None,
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

/// Idle reading paired with the configured threshold (1..=3600 s).
#[derive(Debug, Clone, Copy)]
struct IdleSample {
    seconds: u64,
    threshold_seconds: u64,
}

/// Pure activity predicate used by the 1 Hz tick. `idle.threshold_seconds`
/// comes from `config.app.idle_threshold_sec` (60 in benchmark mode).
fn is_user_active(
    paused: bool,
    suspended: bool,
    locked: bool,
    session_active: bool,
    notification_state: Option<NotificationState>,
    idle: IdleSample,
    has_foreground: bool,
) -> bool {
    if paused || suspended || locked || !session_active || !has_foreground {
        return false;
    }
    if idle.seconds >= idle.threshold_seconds {
        return false;
    }
    // QUNS_NOT_PRESENT covers lock screen, screensaver and inactive sessions;
    // a failed QUNS query does not veto activity on its own.
    notification_state.is_none_or(NotificationState::is_present)
}

/// Idle threshold from the live config, or 60 s when no runtime exists.
fn configured_idle_threshold(state: &AppState) -> u64 {
    state
        .runtime
        .as_ref()
        .map_or(DEFAULT_IDLE_THRESHOLD_SECONDS, |runtime| {
            u64::from(runtime.engine().config().app.idle_threshold_sec)
        })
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
    // Per-Monitor-V2 DPI awareness must be set before any window is created.
    // A false result is non-fatal (awareness already set or refused by the OS).
    let dpi_aware = sot_surface_windows::enable_per_monitor_dpi();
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

    let log = Logger::open(log_path);
    if !dpi_aware {
        log.line("per-monitor DPI unavailable");
    }
    let state = Box::new(RefCell::new(AppState::new(log, benchmark)));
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
    let Some(mut guard) = state_mut(hwnd) else {
        return;
    };
    let state = &mut *guard;

    // Tray first: tray-ready latency is the budget we care about most.
    if let Some(mut tray) = TrayIcon::new(hwnd) {
        let tip = tray::tooltip_text(false, None, None);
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

    // Slim-alpha runtime: config, encrypted state, bridge ingest. Benchmark
    // mode stays lean: activity loop, tray and hook only.
    if state.bench_args.is_none() {
        start_runtime(state);
    }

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

/// Loads config + encrypted state and starts the bridge ingest thread.
///
/// Any failure here is logged and leaves the tray running (in-memory, without
/// the bridge, or with built-in default rules); it never aborts startup.
fn start_runtime(state: &mut AppState) {
    let paths = match AppPaths::from_env() {
        Ok(paths) => paths,
        Err(err) => {
            log_line(state, &err);
            return;
        }
    };
    let created = match paths::ensure_default_config(&paths) {
        Ok(true) => {
            log_line(state, "default config created");
            true
        }
        Ok(false) => false,
        Err(err) => {
            log_line(state, &format!("default config write failed: {err}"));
            false
        }
    };
    let (runtime, startup_log) = Runtime::open(paths);
    for line in &startup_log {
        log_line(state, line);
    }
    let config_error = runtime.config_error().is_some();
    state.runtime = Some(runtime);
    if config_error && let Some(tray) = state.tray.as_mut() {
        tray.show_balloon("StillOnTask", "Config error — using defaults");
    }
    // First-run nicety: one generic tray hint, only when this launch created
    // config.toml and a tray icon exists. No wizard, dialog or user data.
    if created
        && let Some(tray) = state.tray.as_mut()
        && tray.show_balloon("StillOnTask", FIRST_RUN_TIP)
    {
        log_line(state, "first-run hint shown");
    }

    let ext = Arc::new(Mutex::new(ExtState::default()));
    if bridge::spawn(Arc::clone(&ext), state.log.clone()) {
        state.ext = Some(ext);
    }
}

/// Stops the timer, drops the state (tray/hook/WTS cleanup) and destroys the window.
fn teardown(hwnd: HWND) {
    // SAFETY: KillTimer on our window with an id that may not be armed is harmless.
    let _ = unsafe { KillTimer(Some(hwnd), TIMER_TICK_ID) };
    // SAFETY: read the state pointer before clearing user data so WM_DESTROY during
    // DestroyWindow cannot reach it.
    let state_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut RefCell<AppState> };
    // SAFETY: clear user data first; state_mut now returns None.
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
    if !state_ptr.is_null() {
        // SAFETY: `state_ptr` is the Box<RefCell<AppState>> allocated in
        // create_hidden_window and is dropped exactly once here, while `hwnd` is
        // still valid so the tray icon can be removed. TrayIcon, ForegroundWatcher
        // and SessionNotifications release their OS resources in Drop impls.
        drop(unsafe { Box::from_raw(state_ptr) });
    }
    // SAFETY: destroys the hidden window created in create_hidden_window.
    let _ = unsafe { DestroyWindow(hwnd) };
}

fn create_hidden_window(state: Box<RefCell<AppState>>) -> Result<HWND, String> {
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

/// Tries to mutably borrow a state cell; `None` while it is already borrowed.
fn try_borrow_state(cell: &RefCell<AppState>) -> Option<RefMut<'_, AppState>> {
    cell.try_borrow_mut().ok()
}

/// Borrows the state attached to the window. Only called on the window's thread.
/// Returns `None` while the cell is already borrowed, which happens when a
/// modal Win32 loop (tray menu, confirmation dialog) dispatches messages
/// re-entrantly to this window.
fn state_mut(hwnd: HWND) -> Option<RefMut<'static, AppState>> {
    // SAFETY: GWLP_USERDATA holds the live Box<RefCell<AppState>> pointer stored
    // in WM_NCCREATE and cleared in teardown before the Box is dropped. RefCell
    // enforces at runtime that at most one mutable borrow exists, so the shared
    // reference never aliases `&mut AppState`.
    let cell =
        unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<AppState>).as_ref()? };
    try_borrow_state(cell)
}

fn default_window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: DefWindowProcW handles any message the app does not process.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        // SAFETY: for WM_NCCREATE, lParam is a valid CREATESTRUCTW whose
        // lpCreateParams is the Box<RefCell<AppState>> pointer passed to
        // CreateWindowExW. No borrow exists yet during creation.
        unsafe {
            let create = &*(lparam.0 as *const CREATESTRUCTW);
            let state_ptr = create.lpCreateParams as *mut RefCell<AppState>;
            if !state_ptr.is_null() {
                if let Ok(mut state) = (*state_ptr).try_borrow_mut() {
                    state.hwnd = hwnd;
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            }
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
    }

    let Some(mut guard) = state_mut(hwnd) else {
        // No state attached yet/any more, or a re-entrant message dispatched
        // while a handler holds the state across a modal Win32 loop
        // (TrackPopupMenu, MessageBoxW). Never touch state in that case.
        return match msg {
            WM_TIMER | WM_CLOSE => LRESULT(0),
            WM_DESTROY => {
                quit(0);
                LRESULT(0)
            }
            _ => default_window_proc(hwnd, msg, wparam, lparam),
        };
    };
    handle_message(&mut guard, msg, wparam, lparam)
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
        WM_COMMAND => {
            // Classic menu notifications carry the command id in the low word.
            handle_menu_command(state, (wparam.0 & 0xFFFF) as u32);
            LRESULT(0)
        }
        WM_POWERBROADCAST => on_power_broadcast(state, wparam.0 as u32),
        WM_WTSSESSION_CHANGE => on_session_change(state, wparam.0 as u32),
        WM_QUERYENDSESSION => {
            // Persist immediately and allow shutdown.
            persist_now(state);
            flush_log(state);
            LRESULT(1)
        }
        WM_ENDSESSION => {
            persist_now(state);
            flush_log(state);
            LRESULT(0)
        }
        WM_CLOSE | WM_DESTROY => {
            persist_now(state);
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

    // Slim-alpha accounting, nudge delivery and periodic persistence. Benchmark
    // mode has no runtime and keeps the original activity-only loop.
    if state.runtime.is_some() {
        tick_runtime(state, now);
    }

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

/// One normal-mode tick: drain card events, feed the engine, deliver or defer
/// effects, and throttle-persist the snapshot. Never blocks on the bridge.
fn tick_runtime(state: &mut AppState, now: Instant) {
    let wall = current_now();
    // Card input first, so a click this second is recorded before the tick.
    poll_card(state, wall, now);
    // Then drain Settings close/save before ticking with the live config.
    poll_settings(state);

    let exe = state
        .activity
        .foreground
        .as_ref()
        .map(|app| app.exe.clone());
    let (site, audible) = match (exe.as_deref(), &state.ext) {
        (Some(exe), Some(ext)) => {
            let ext = bridge::lock(ext);
            (
                bridge::effective_site(exe, &ext, now).map(str::to_owned),
                bridge::effective_audible(exe, &ext, now),
            )
        }
        _ => (None, false),
    };
    let observation = exe
        .as_ref()
        .map(|exe| Observation::new(exe, site.as_deref(), audible));

    let active = state.activity.active;
    let effects = match state.runtime.as_mut() {
        Some(runtime) => {
            let effects = runtime
                .engine_mut()
                .tick(wall, observation.as_ref(), active);
            if active {
                runtime.mark_dirty();
            }
            effects
        }
        None => Vec::new(),
    };

    // The meeting-app guard is only consulted when an effect is due, something
    // is pending, or a card is visible — and at most once per
    // MEETING_SAMPLE_INTERVAL. Enumerating processes every tick costs roughly
    // 1% of a core on a busy desktop for no benefit when nothing is showing.
    if !effects.is_empty() || state.pending.is_some() || state.active_card.is_some() {
        refresh_meeting(state, now);
    }

    // Never leave a card up while a suppressor is active.
    let gate = show_gate(state);
    let allowed = show_allowed(&gate);
    if !allowed && state.active_card.is_some() {
        state.active_card = None;
        log_line(state, "card closed (gate)");
    }
    let can_show = allowed && state.active_card.is_none();

    // At most one effect per tick. A new effect supersedes any older pending one.
    // Warning80/FiveMinLeft go to the compact notification bar (no buttons, no
    // target names); if it cannot be shown they are deferred once and dropped
    // on the next failed attempt instead of retrying forever.
    if let Some(effect) = effects.into_iter().next() {
        state.pending = None;
        if can_show {
            if !deliver_effect(state, &effect, now) {
                defer(&mut state.pending, effect, now);
                log_line(state, "nudge deferred (notification unavailable)");
            }
        } else {
            defer(&mut state.pending, effect, now);
            log_line(state, "nudge deferred");
        }
    } else {
        expire_pending(&mut state.pending, now);
        if can_show
            && let Some(effect) = take_live(&mut state.pending, now)
            && !deliver_effect(state, &effect, now)
        {
            log_line(state, "nudge dropped (notification unavailable)");
        }
    }

    let save_err = state
        .runtime
        .as_mut()
        .and_then(|runtime| runtime.maybe_save(now, false));
    if let Some(err) = save_err {
        log_line(state, &err);
    }
    refresh_today(state, now);
}

/// Current local wall clock for an engine tick.
///
/// `GetLocalTime` supplies the local calendar fields used for logical days,
/// weekdays and quiet hours; Unix seconds come from the system clock for
/// interval arithmetic (cooldowns, snoozes, recency windows).
fn current_now() -> Now {
    // SAFETY: GetLocalTime has no preconditions and returns SYSTEMTIME by value.
    let st = unsafe { GetLocalTime() };
    let local = LocalDateTime {
        year: i32::from(st.wYear),
        month: st.wMonth.clamp(1, 12) as u8,
        day: st.wDay.clamp(1, 31) as u8,
        hour: st.wHour.min(23) as u8,
        minute: st.wMinute.min(59) as u8,
        second: st.wSecond.min(59) as u8,
    };
    let unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs().min(i64::MAX as u64) as i64);
    Now::new(unix, local)
}

/// Current inputs to the card show gate.
fn show_gate(state: &AppState) -> ShowGate {
    ShowGate {
        paused: state.is_paused(),
        locked: state.locked,
        suspended: state.suspended,
        session_active: state.session_active,
        notification_state: state.activity.notification_state,
        foreground_fullscreen: state
            .activity
            .foreground
            .as_ref()
            .is_some_and(|app| app.is_fullscreen),
        meeting_active: state.activity.meeting_active,
        own_window_active: state.activity.self_foreground,
    }
}

/// Basename of this executable, lowercased (`stillontask.exe` in production).
fn current_process_exe_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().to_ascii_lowercase())
        })
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "stillontask.exe".to_owned())
}

fn is_own_process(exe: &str, own_exe: &str) -> bool {
    !own_exe.is_empty() && exe.eq_ignore_ascii_case(own_exe)
}

/// Applies a terminal card event to `runtime` and returns `(log line, rule
/// whose pending effect is dropped, drop all pending)`. A refused snooze
/// (daily cap already used) is logged and does not record `Action::Snoozed`.
fn apply_card_event(
    runtime: &mut Runtime,
    event: &CardEvent,
    rule_id: &str,
    wall: Now,
    latency_ms: u32,
) -> (String, Option<String>, bool) {
    match event {
        CardEvent::Button(id) => match id.as_str() {
            BTN_BACK_TO_IT => {
                runtime
                    .engine_mut()
                    .record_action(rule_id, Action::BackToIt);
                ("card action=back_to_it".to_owned(), None, false)
            }
            BTN_FIVE_MORE => {
                if runtime.engine_mut().snooze(rule_id, 5, wall) {
                    runtime.engine_mut().record_action(rule_id, Action::Snoozed);
                    (
                        "card action=five_more".to_owned(),
                        Some(rule_id.to_owned()),
                        false,
                    )
                } else {
                    ("snooze refused".to_owned(), None, false)
                }
            }
            BTN_DONE => {
                runtime
                    .engine_mut()
                    .record_action(rule_id, Action::DoneForToday);
                ("card action=done".to_owned(), None, true)
            }
            _ => ("card action=unknown".to_owned(), None, false),
        },
        CardEvent::Dismissed | CardEvent::TimedOut => {
            let code = if matches!(event, CardEvent::Dismissed) {
                "dismissed"
            } else {
                "timed_out"
            };
            runtime
                .engine_mut()
                .record_dismiss(rule_id, latency_ms, wall);
            (
                format!("card outcome={code} latency_ms={latency_ms}"),
                None,
                false,
            )
        }
    }
}

/// Handles queued events from the visible card. Terminal events record the
/// rule action or dismissal and drop the handle; preview cards are ignored by
/// the engine. A card that silently outlives its auto-dismiss is cleaned up.
fn poll_card(state: &mut AppState, wall: Now, now: Instant) {
    let Some(card) = state.active_card.as_ref() else {
        return;
    };
    let Some(event) = card.handle.try_recv() else {
        if now.saturating_duration_since(card.shown_at) > CARD_VISIBLE_LIMIT {
            state.active_card = None;
            log_line(state, "card cleaned up (stale)");
        }
        return;
    };
    let Some(card) = state.active_card.take() else {
        return;
    };
    let CardCtx {
        handle,
        rule_id,
        shown_at,
        preview,
    } = card;
    // The card emitted its terminal event; join its GUI thread now.
    drop(handle);
    if preview {
        log_line(state, "preview card closed");
        return;
    }
    let Some(rule_id) = rule_id else {
        return;
    };
    let latency_ms = now
        .saturating_duration_since(shown_at)
        .as_millis()
        .min(u128::from(u32::MAX)) as u32;
    // (log line, pending rule to drop, drop all pending)
    let (line, drop_rule, drop_all) = {
        let Some(runtime) = state.runtime.as_mut() else {
            return;
        };
        let outcome = apply_card_event(runtime, &event, &rule_id, wall, latency_ms);
        runtime.mark_dirty();
        outcome
    };
    // "Done for today" silences every nudge; a snooze drops a deferred nudge
    // for the same rule so it cannot fire during the five minutes.
    if drop_all {
        state.pending = None;
    } else if let Some(rule_id) = drop_rule
        && state
            .pending
            .as_ref()
            .is_some_and(|pending| pending.effect.rule_id == rule_id)
    {
        state.pending = None;
    }
    log_line(state, &line);
}

/// Delivers `effect` on its trigger's channel. Returns `false` only when a
/// notification bar could not be shown, so the caller can defer it; card
/// delivery keeps its original best-effort behavior (log on failure only).
fn deliver_effect(state: &mut AppState, effect: &Effect, now: Instant) -> bool {
    match delivery_channel(effect.trigger) {
        DeliveryChannel::NotificationBar => show_notification_bar(state, effect, now),
        DeliveryChannel::Card => {
            show_effect_card(state, effect, now);
            true
        }
    }
}

/// Shows the compact, buttonless, target-free notification bar for a warning
/// trigger and logs it. Uses the preview-style card lifecycle so the tick
/// drains/closes it. Returns `false` when the surface rejects it.
fn show_notification_bar(state: &mut AppState, effect: &Effect, now: Instant) -> bool {
    let Some(spec) = notification_bar_spec(effect.trigger) else {
        return false;
    };
    match show_card(state, spec, None, true, now) {
        Ok(()) => {
            let line = format!(
                "nudge notified rule={} trigger={} level={}",
                effect.rule_id,
                trigger_code(effect.trigger),
                effect.level
            );
            log_line(state, &line);
            true
        }
        Err(_) => false,
    }
}

/// Shows the card for `effect` using the current rule status for usage stats.
fn show_effect_card(state: &mut AppState, effect: &Effect, now: Instant) {
    let spec = match state.runtime.as_ref() {
        Some(runtime) => {
            let config = runtime.engine().config();
            let label = rule_label(config, &effect.rule_id);
            let (used, limit, allow_snooze) = runtime
                .engine()
                .rule_status_for(&effect.rule_id)
                .map_or((0, 1, true), |status| {
                    (
                        status.usage_sec,
                        status.limit_sec,
                        snooze_allowed(status.snoozes_used),
                    )
                });
            card_spec(
                card_content(effect.trigger, effect.level, &label, used, limit),
                allow_snooze,
            )
        }
        None => return,
    };
    match show_card(state, spec, Some(effect.rule_id.clone()), false, now) {
        Ok(()) => {
            let line = format!(
                "nudge shown rule={} trigger={} level={}",
                effect.rule_id,
                trigger_code(effect.trigger),
                effect.level
            );
            log_line(state, &line);
        }
        Err(_) => log_line(state, "card show failed"),
    }
}

/// Shows `spec` as the single active card (dropping any previous handle).
fn show_card(
    state: &mut AppState,
    spec: CardSpec,
    rule_id: Option<String>,
    preview: bool,
    now: Instant,
) -> Result<(), SurfaceError> {
    let handle = CardHandle::show(spec, |_event| {})?;
    state.active_card = Some(CardCtx {
        handle,
        rule_id,
        shown_at: now,
        preview,
    });
    Ok(())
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
///
/// Our own windows (Today/Settings) are never counted as user activity: they
/// set `self_foreground`, keep the previous external app for display, and the
/// activity gate drops to inactive so no time is attributed while configuring.
fn set_foreground(state: &mut AppState, snapshot: AppSnapshot) {
    if is_own_process(&snapshot.exe, &state.own_exe) {
        state.activity.self_foreground = true;
        return;
    }
    state.activity.self_foreground = false;
    if state.activity.foreground.as_ref() == Some(&snapshot) {
        return;
    }
    // A different foreground exe invalidates any focused browser observation:
    // the previous browser's fresh domain must never be attributed to another
    // browser (e.g. Firefox, which has no companion).
    let exe_changed = state
        .activity
        .foreground
        .as_ref()
        .is_some_and(|previous| previous.exe != snapshot.exe);
    if exe_changed && let Some(ext) = state.ext.as_ref() {
        let mut ext = bridge::lock(ext);
        bridge::clear_focused_observation(&mut ext);
    }
    if state.log.enabled() {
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

/// How often the lazy meeting-app guard may enumerate processes.
const MEETING_SAMPLE_INTERVAL: Duration = Duration::from_secs(2);

/// Samples running conferencing processes, lazily and throttled.
fn refresh_meeting(state: &mut AppState, now: Instant) {
    if should_sample_meeting(now, state.meeting_checked_at) {
        state.activity.meeting_active = meeting::meeting_app_running();
        state.meeting_checked_at = Some(now);
    }
}

/// Whether the meeting-app guard is due for a fresh process snapshot.
fn should_sample_meeting(now: Instant, last: Option<Instant>) -> bool {
    last.is_none_or(|at| now.saturating_duration_since(at) >= MEETING_SAMPLE_INTERVAL)
}

/// Recomputes idle seconds, QUNS state and the activity flag.
fn refresh_activity(state: &mut AppState) {
    let idle_seconds = idle::idle_seconds();
    let notification_state = session::user_notification_state().ok();
    let idle_threshold_seconds = configured_idle_threshold(state);
    let active = !state.activity.self_foreground
        && is_user_active(
            state.is_paused(),
            state.suspended,
            state.locked,
            state.session_active,
            notification_state,
            IdleSample {
                seconds: idle_seconds,
                threshold_seconds: idle_threshold_seconds,
            },
            state.activity.foreground.is_some(),
        );
    state.activity.idle_seconds = idle_seconds;
    state.activity.notification_state = notification_state;
    state.activity.active = active;
}

/// Keeps the tray icon and tooltip in sync; only sends NIM_MODIFY when the
/// tooltip text actually changed (TrayIcon compares against the last applied tip).
fn refresh_tray(state: &mut AppState) {
    let site = current_site(state, Instant::now());
    let desired = tray::tooltip_text(
        state.is_paused(),
        state
            .activity
            .foreground
            .as_ref()
            .map(|app| app.exe.as_str()),
        site.as_deref(),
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
    if mouse_message == WM_LBUTTONUP {
        open_today(state);
        return;
    }
    if mouse_message != WM_RBUTTONUP && mouse_message != WM_CONTEXTMENU {
        return;
    }
    let autostart_enabled = autostart::is_autostart_enabled().unwrap_or(false);
    let Some(tray) = state.tray.as_ref() else {
        return;
    };
    // The popup runs with TPM_RETURNCMD, so the chosen command id comes back
    // directly; WM_COMMAND from any other menu source uses the same dispatch.
    // TrackPopupMenu runs a modal loop while this handler holds the state
    // borrow; wndproc turns away re-entrant messages via the RefCell.
    let command = tray.show_menu(state.is_paused(), autostart_enabled);
    handle_menu_command(state, command);
}

/// Dispatches a tray menu command id.
fn handle_menu_command(state: &mut AppState, command: u32) {
    match command {
        tray::MENU_TODAY => open_today(state),
        tray::MENU_SETTINGS => open_settings(state),
        tray::MENU_PAUSE => toggle_pause(state, Instant::now()),
        tray::MENU_RELOAD_CONFIG => reload_config(state),
        tray::MENU_OPEN_CONFIG => open_config_folder(state),
        tray::MENU_AUTOSTART => toggle_autostart(state),
        tray::MENU_NUDGE_NOW => nudge_me_now(state),
        tray::MENU_STOP_TODAY => stop_for_today(state),
        tray::MENU_EXPORT_DATA => export_data(state),
        tray::MENU_DELETE_DATA => delete_all_data(state),
        tray::MENU_EXIT => exit_app(state),
        _ => {}
    }
}

fn toggle_pause(state: &mut AppState, now: Instant) {
    state.paused_until = toggled_pause(now, state.paused_until);
    let paused = state.paused_until.is_some();
    if paused {
        // Hide any visible card immediately; closing it is not a user dismissal.
        state.active_card = None;
    }
    refresh_activity(state);
    refresh_tray(state);
    refresh_today(state, Instant::now());
    log_line(
        state,
        if paused {
            "paused for 1h"
        } else {
            "resumed by user"
        },
    );
}

/// Persists the snapshot immediately (best effort, never panics).
fn persist_now(state: &mut AppState) {
    let err = state
        .runtime
        .as_mut()
        .and_then(|runtime| runtime.maybe_save(Instant::now(), true));
    if let Some(err) = err {
        log_line(state, &err);
    }
}

/// Site for the tray tooltip: only a browser with a fresh, focused extension
/// observation. Never includes URLs or titles.
fn current_site(state: &AppState, now: Instant) -> Option<String> {
    let exe = state.activity.foreground.as_ref()?.exe.as_str();
    let ext = state.ext.as_ref()?;
    let ext = bridge::lock(ext);
    bridge::effective_site(exe, &ext, now).map(str::to_owned)
}

/// Builds the Today-window view model from current activity and rule status.
fn today_model(state: &AppState, now: Instant) -> TodayViewModel {
    let current = if state.activity.self_foreground {
        "StillOnTask window — not counted".to_owned()
    } else {
        match state.activity.foreground.as_ref() {
            Some(app) => match current_site(state, now) {
                Some(site) => format!("{} · {}", app.exe, site),
                None => app.exe.clone(),
            },
            None => "No activity".to_owned(),
        }
    };
    let (rules, note) = match state.runtime.as_ref() {
        Some(runtime) => {
            let config = runtime.engine().config();
            let rules = runtime
                .engine()
                .rule_status()
                .into_iter()
                .map(|status| TodayRule {
                    label: rule_label(config, &status.rule_id),
                    id: status.rule_id,
                    used_sec: status.usage_sec,
                    limit_sec: status.limit_sec,
                    give_ins: status.give_ins,
                    level: status.level,
                })
                .collect();
            let note = runtime
                .config_error()
                .map(|label| format!("Config error ({label}) — using defaults"));
            (rules, note)
        }
        None => (Vec::new(), None),
    };
    TodayViewModel {
        current,
        paused: state.is_paused(),
        note,
        rules,
    }
}

/// Opens the Today window, or refreshes it when already open.
fn open_today(state: &mut AppState) {
    if state.runtime.is_none() {
        log_line(state, "today open skipped (no runtime)");
        return;
    }
    if let Some(handle) = state.today.as_ref() {
        if handle.is_open() {
            handle.update(today_model(state, Instant::now()));
            log_line(state, "today refreshed");
            return;
        }
        state.today = None;
    }
    let model = today_model(state, Instant::now());
    match TodayWindow::show(model) {
        Ok(handle) => {
            state.today = Some(handle);
            log_line(state, "today opened");
        }
        Err(_) => log_line(state, "today open failed"),
    }
}

/// Pushes the current view model into the open Today window, or drops the
/// handle once the user closed the window.
fn refresh_today(state: &mut AppState, now: Instant) {
    let Some(handle) = state.today.as_ref() else {
        return;
    };
    if !handle.is_open() {
        state.today = None;
        log_line(state, "today closed");
        return;
    }
    if state.runtime.is_some() {
        handle.update(today_model(state, now));
    }
}

/// Opens the Settings window, or refreshes it when already open.
fn open_settings(state: &mut AppState) {
    let Some(runtime) = state.runtime.as_ref() else {
        log_line(state, "settings open skipped (no runtime)");
        return;
    };
    let autostart_enabled = autostart::is_autostart_enabled().unwrap_or(false);
    let current_config = runtime.engine().config().clone();
    if let Some(handle) = state.settings.as_ref() {
        if handle.is_open() {
            let model = settings_map::to_model(&current_config, autostart_enabled);
            handle.update(model);
            log_line(state, "settings refreshed");
            return;
        }
        state.settings = None;
    }
    let config_path = runtime.config_path().to_path_buf();
    let model = settings_map::to_model(&current_config, autostart_enabled);
    let flag = Arc::new(AtomicBool::new(false));
    let flag_for_save = Arc::clone(&flag);
    let base = current_config;
    let exe_path = std::env::current_exe().ok();
    let callback: SaveCallback = Box::new(move |edited: SettingsModel| {
        match settings_map::apply_save(
            &config_path,
            &base,
            &edited,
            autostart_enabled,
            exe_path.as_deref(),
        ) {
            Ok(_) => {
                flag_for_save.store(true, Ordering::SeqCst);
                Ok(())
            }
            Err(message) => Err(message),
        }
    });
    match SettingsWindow::show(model, callback) {
        Ok(handle) => {
            state.settings = Some(handle);
            state.settings_flag = flag;
            log_line(state, "settings opened");
        }
        Err(_) => log_line(state, "settings open failed"),
    }
}

/// Drains Settings window state on each tick: drops a closed handle and
/// reloads the config after a successful save from the window. Never pushes
/// the model back into an open Settings window, so a draft is not clobbered.
fn poll_settings(state: &mut AppState) {
    if let Some(handle) = state.settings.as_ref()
        && !handle.is_open()
    {
        state.settings = None;
        log_line(state, "settings closed");
    }
    if !state.settings_flag.swap(false, Ordering::SeqCst) {
        return;
    }
    let result = match state.runtime.as_mut() {
        Some(runtime) => runtime.reload_config().map_err(|err| err.log_summary()),
        None => Err("no runtime".to_owned()),
    };
    match result {
        Ok(()) => {
            log_line(state, "config reloaded (settings saved)");
            refresh_today(state, Instant::now());
        }
        Err(summary) => {
            log_line(state, &format!("config reload failed: {summary}"));
            if let Some(tray) = state.tray.as_mut() {
                tray.show_balloon("StillOnTask", "Config error — keeping previous rules");
            }
        }
    }
}

/// Pushes the live config into the open Settings window after an external
/// reload, or drops the handle once it has closed.
fn sync_open_settings(state: &mut AppState) {
    let Some(handle) = state.settings.as_ref() else {
        return;
    };
    if !handle.is_open() {
        state.settings = None;
        return;
    }
    let Some(runtime) = state.runtime.as_ref() else {
        return;
    };
    let autostart_enabled = autostart::is_autostart_enabled().unwrap_or(false);
    let model = settings_map::to_model(runtime.engine().config(), autostart_enabled);
    if handle.update(model) {
        log_line(state, "settings refreshed");
    }
}

fn reload_config(state: &mut AppState) {
    let Some(runtime) = state.runtime.as_mut() else {
        return;
    };
    let (ok, line) = match runtime.reload_config() {
        Ok(()) => (true, "config reloaded".to_owned()),
        Err(err) => (
            false,
            format!("config reload failed: {}", err.log_summary()),
        ),
    };
    log_line(state, &line);
    if ok {
        sync_open_settings(state);
    } else if let Some(tray) = state.tray.as_mut() {
        tray.show_balloon("StillOnTask", "Config error — keeping previous rules");
    }
    refresh_today(state, Instant::now());
}

fn open_config_folder(state: &mut AppState) {
    let paths = match AppPaths::from_env() {
        Ok(paths) => paths,
        Err(err) => {
            log_line(state, &err);
            return;
        }
    };
    if let Err(err) = std::fs::create_dir_all(&paths.root) {
        log_line(
            state,
            &format!("open config folder: create dir failed: {err}"),
        );
        return;
    }
    match open_folder(&paths.root) {
        Ok(()) => log_line(state, "config folder opened"),
        Err(err) => log_line(state, &format!("open config folder failed: {err}")),
    }
}

/// Confirmation text for "Export data…": states plainly that the export is
/// unencrypted and names the destination file.
fn export_confirm_text(path: &Path) -> String {
    format!(
        "Export writes plaintext usage data (rule ids, usage seconds and snapshots; no URLs or titles) to:\n{}\n\nAnyone who can read this file can see it. Continue?",
        path.display()
    )
}

/// Warning Yes/No dialog (default No) owned by our hidden window.
fn confirm_warning(hwnd: HWND, title: &str, text: &str) -> bool {
    let text_wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let title_wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    // MessageBoxW runs a modal loop on this thread while the caller holds the
    // RefCell state borrow; re-entrant wndproc messages are turned away.
    // SAFETY: both wide buffers are NUL-terminated UTF-16 and outlive the call;
    // `hwnd` is our live hidden window.
    let result = unsafe {
        MessageBoxW(
            Some(hwnd),
            PCWSTR(text_wide.as_ptr()),
            PCWSTR(title_wide.as_ptr()),
            MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
        )
    };
    result == IDYES
}

/// "Export data…": confirm the plaintext warning, then write `<root>/export.json`.
fn export_data(state: &mut AppState) {
    let Some(runtime) = state.runtime.as_ref() else {
        log_line(state, "export skipped (no runtime)");
        return;
    };
    let path = runtime.export_path();
    let text = export_confirm_text(&path);
    if !confirm_warning(state.hwnd, "Export data", &text) {
        log_line(state, "export cancelled");
        return;
    }
    let result = match state.runtime.as_ref() {
        Some(runtime) => runtime.export_data(),
        None => return,
    };
    match result {
        Ok(written) => {
            log_line(state, &format!("data exported to {}", written.display()));
            if let Some(tray) = state.tray.as_mut() {
                let text = format!("Data exported to {}", written.display());
                tray.show_balloon("StillOnTask", &text);
            }
        }
        Err(err) => {
            log_line(state, &format!("data export failed: {err}"));
            if let Some(tray) = state.tray.as_mut() {
                tray.show_balloon("StillOnTask", "Export failed");
            }
        }
    }
}

/// "Delete all data…": confirm, reset the encrypted store and engine, and
/// report the outcome. The config file is never modified.
fn delete_all_data(state: &mut AppState) {
    if state.runtime.is_none() {
        log_line(state, "delete skipped (no runtime)");
        return;
    }
    if !confirm_warning(state.hwnd, "Delete all data", DELETE_CONFIRM_TEXT) {
        log_line(state, "delete cancelled");
        return;
    }
    let result = match state.runtime.as_mut() {
        Some(runtime) => runtime.reset_data(),
        None => return,
    };
    match result {
        Ok(()) => {
            state.pending = None;
            state.active_card = None;
            refresh_today(state, Instant::now());
            log_line(state, "data deleted");
            if let Some(tray) = state.tray.as_mut() {
                tray.show_balloon("StillOnTask", "All data deleted.");
            }
        }
        Err(err) => {
            log_line(state, &format!("data delete failed: {err}"));
            if let Some(tray) = state.tray.as_mut() {
                tray.show_balloon("StillOnTask", "Delete failed");
            }
        }
    }
}

/// Opens `path` in Explorer through `ShellExecuteW` (no child process of ours).
fn open_folder(path: &Path) -> Result<(), String> {
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` is a NUL-terminated UTF-16 path that outlives the call;
    // the "open" verb on a directory launches Explorer with no parameters.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    let code = result.0 as isize;
    if code > 32 {
        Ok(())
    } else {
        Err(format!("ShellExecuteW returned {code}"))
    }
}

/// Flips the per-user auto-start entry; only an explicit menu click enables it.
fn toggle_autostart(state: &mut AppState) {
    let enabled = autostart::is_autostart_enabled().unwrap_or(false);
    let exe = match std::env::current_exe() {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(err) => {
            log_line(state, &format!("autostart: current exe unavailable: {err}"));
            return;
        }
    };
    match autostart::set_autostart(!enabled, &exe) {
        Ok(()) => log_line(
            state,
            if enabled {
                "autostart disabled"
            } else {
                "autostart enabled"
            },
        ),
        Err(err) => log_line(state, &format!("autostart update failed: {err}")),
    }
}

fn nudge_me_now(state: &mut AppState) {
    if state.runtime.is_none() {
        return;
    }
    let gate = show_gate(state);
    if !show_allowed(&gate) {
        log_line(state, "preview skipped (gate closed)");
        return;
    }
    // Only one card at a time: the preview replaces any visible card.
    state.active_card = None;
    let spec = preview_card_spec();
    match show_card(state, spec, None, true, Instant::now()) {
        Ok(()) => log_line(state, "preview shown"),
        Err(_) => log_line(state, "preview show failed"),
    }
}

fn stop_for_today(state: &mut AppState) {
    if let Some(runtime) = state.runtime.as_mut() {
        runtime.engine_mut().stop_for_today();
        runtime.mark_dirty();
    }
    state.pending = None;
    if state.active_card.is_some() {
        state.active_card = None;
    }
    refresh_today(state, Instant::now());
    log_line(state, "stopped for today");
}

fn exit_app(state: &mut AppState) {
    persist_now(state);
    quit(0);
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
            state.active_card = None;
            refresh_activity(state);
            persist_now(state);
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

fn log_line(state: &AppState, line: &str) {
    state.log.line(line);
}

fn flush_log(state: &AppState) {
    state.log.flush();
}

fn log_tick(state: &AppState) {
    if !state.log.enabled() {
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
    fn own_process_windows_never_count_as_activity() {
        assert!(is_own_process("stillontask.exe", "stillontask.exe"));
        assert!(is_own_process("StillOnTask.EXE", "stillontask.exe"));
        assert!(!is_own_process("chrome.exe", "stillontask.exe"));
        assert!(!is_own_process("", "stillontask.exe"));
        assert!(!is_own_process("stillontask.exe", ""));
        assert!(current_process_exe_name().ends_with(".exe"));
    }

    #[test]
    fn meeting_guard_is_sampled_lazily_and_throttled() {
        let t0 = Instant::now();
        assert!(should_sample_meeting(t0, None));
        assert!(!should_sample_meeting(
            t0 + Duration::from_millis(1_999),
            Some(t0)
        ));
        assert!(should_sample_meeting(t0 + Duration::from_secs(2), Some(t0)));
        // A future timestamp saturates elapsed to zero: no extra sample.
        assert!(!should_sample_meeting(
            t0,
            Some(t0 + Duration::from_secs(5))
        ));
    }

    #[allow(clippy::too_many_arguments)]
    fn active(
        paused: bool,
        suspended: bool,
        locked: bool,
        session_active: bool,
        notification_state: Option<NotificationState>,
        idle_seconds: u64,
        threshold_seconds: u64,
        has_foreground: bool,
    ) -> bool {
        is_user_active(
            paused,
            suspended,
            locked,
            session_active,
            notification_state,
            IdleSample {
                seconds: idle_seconds,
                threshold_seconds,
            },
            has_foreground,
        )
    }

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
        assert!(active(false, false, false, true, quns_ok, 0, 60, true));
        assert!(active(false, false, false, true, None, 59, 60, true));

        // Each single blocker turns activity off.
        assert!(!active(true, false, false, true, quns_ok, 0, 60, true));
        assert!(!active(false, true, false, true, quns_ok, 0, 60, true));
        assert!(!active(false, false, true, true, quns_ok, 0, 60, true));
        assert!(!active(false, false, false, false, quns_ok, 0, 60, true));
        assert!(!active(false, false, false, true, quns_ok, 60, 60, true));
        assert!(!active(false, false, false, true, quns_ok, 0, 60, false));
        assert!(!active(
            false,
            false,
            false,
            true,
            Some(NotificationState::NotPresent),
            0,
            60,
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
            assert!(active(false, false, false, true, Some(state), 5, 60, true));
        }
        // QUNS_NOT_PRESENT (lock screen, screensaver, inactive session) is not active.
        assert!(!active(
            false,
            false,
            false,
            true,
            Some(NotificationState::NotPresent),
            0,
            60,
            true
        ));
    }

    #[test]
    fn idle_threshold_is_taken_from_config() {
        let quns = Some(NotificationState::AcceptsNotifications);
        // A 15 s threshold goes idle at 15 s instead of the old hard-coded 60 s.
        assert!(active(false, false, false, true, quns, 14, 15, true));
        assert!(!active(false, false, false, true, quns, 15, 15, true));
        // A 300 s threshold stays active well past 60 s.
        assert!(active(false, false, false, true, quns, 299, 300, true));
        assert!(!active(false, false, false, true, quns, 300, 300, true));
    }

    #[test]
    fn configured_idle_threshold_uses_runtime_config_or_default() {
        let mut state = AppState::new(Logger::default(), None);
        assert_eq!(
            configured_idle_threshold(&state),
            DEFAULT_IDLE_THRESHOLD_SECONDS
        );

        let dir = tempfile::tempdir().expect("tempdir");
        let paths = AppPaths::from_local_app_data(dir.path());
        std::fs::create_dir_all(&paths.root).expect("mkdir");
        std::fs::write(
            &paths.config,
            "schema = 1\n[app]\nidle_threshold_sec = 15\n",
        )
        .expect("config");
        let (runtime, _) = Runtime::open(paths);
        assert!(runtime.config_error().is_none());
        state.runtime = Some(runtime);
        assert_eq!(configured_idle_threshold(&state), 15);
    }

    #[test]
    fn state_cell_rejects_reentrant_borrow_while_held() {
        let cell = RefCell::new(AppState::new(Logger::default(), None));
        let held = try_borrow_state(&cell).expect("first borrow");
        assert!(
            try_borrow_state(&cell).is_none(),
            "re-entrant borrow must be rejected, not alias"
        );
        drop(held);
        assert!(try_borrow_state(&cell).is_some());
    }

    #[test]
    fn refused_snooze_is_logged_and_not_recorded() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = AppPaths::from_local_app_data(dir.path());
        paths::ensure_default_config(&paths).expect("config");
        let (mut rt, _) = Runtime::open(paths);
        let wall = Now::at(2026, 1, 12, 10, 0, 0);
        let five_more = CardEvent::Button(BTN_FIVE_MORE.to_owned());

        for _ in 0..2 {
            let granted = apply_card_event(&mut rt, &five_more, "social-30", wall, 0);
            assert_eq!(granted.0, "card action=five_more");
            assert_eq!(granted.1.as_deref(), Some("social-30"));
            assert!(!granted.2);
        }
        let status = rt
            .engine()
            .rule_status_for("social-30")
            .expect("rule status");
        assert_eq!(status.snoozes_used, 2);

        // Third snooze is refused: logged, no Snoozed action recorded, no drop.
        let refused = apply_card_event(&mut rt, &five_more, "social-30", wall, 0);
        assert_eq!(refused.0, "snooze refused");
        assert_eq!(refused.1, None);
        assert!(!refused.2);
        let status = rt
            .engine()
            .rule_status_for("social-30")
            .expect("rule status");
        assert_eq!(status.snoozes_used, 2);

        // Other actions continue to work.
        let done = apply_card_event(
            &mut rt,
            &CardEvent::Button(BTN_DONE.to_owned()),
            "social-30",
            wall,
            0,
        );
        assert_eq!(done.0, "card action=done");
        assert!(done.2);
    }

    #[test]
    fn data_dialogs_and_first_run_tip_explain_scope_without_target_names() {
        let path = Path::new(r"C:\Users\Ada\AppData\Local\StillOnTask\export.json");
        let export = export_confirm_text(path);
        for needle in [
            "plaintext",
            "rule ids",
            "usage seconds",
            "snapshots",
            "no URLs or titles",
            r"C:\Users\Ada\AppData\Local\StillOnTask\export.json",
        ] {
            assert!(export.contains(needle), "missing {needle:?}: {export}");
        }
        for needle in [
            "Delete all StillOnTask usage history and encryption keys?",
            "This cannot be undone.",
            "Your config.toml rules are kept.",
        ] {
            assert!(
                DELETE_CONFIRM_TEXT.contains(needle),
                "{DELETE_CONFIRM_TEXT}"
            );
        }
        assert!(FIRST_RUN_TIP.contains("Left-click for Today"));
        assert!(FIRST_RUN_TIP.encode_utf16().count() <= 255);
        for forbidden in ["social-30", "video-45", "x.com", "youtube.com"] {
            assert!(!export.contains(forbidden));
            assert!(!DELETE_CONFIRM_TEXT.contains(forbidden));
            assert!(!FIRST_RUN_TIP.contains(forbidden));
        }
    }
}
