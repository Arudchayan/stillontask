//! Foreground window → application identity.
//!
//! Resolution is read-only and uses the minimum access rights
//! (`PROCESS_QUERY_LIMITED_INFORMATION`). Failures fall back to `unknown`
//! instead of elevating or panicking. Window titles are read for in-memory
//! display/debug only and must never be persisted.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetClassNameW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
};
use windows::core::{PCWSTR, PWSTR};

use crate::session;

/// Executable name used when the image path cannot be queried.
pub const UNKNOWN_EXE: &str = "unknown";
/// Window class of the frame that hosts UWP apps.
pub const UWP_FRAME_CLASS: &str = "ApplicationFrameWindow";
/// Process image that owns the UWP frame window.
pub const UWP_FRAME_EXE: &str = "applicationframehost.exe";
/// Child class prefix of the real UWP app window.
pub const UWP_CORE_CLASS_PREFIX: &str = "Windows.UI.Core.";

/// Snapshot of the foreground application. Titles stay in memory only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSnapshot {
    /// Lowercase executable basename, e.g. `chrome.exe`, or [`UNKNOWN_EXE`].
    pub exe: String,
    /// Owning process id (the real app for UWP-hosted windows).
    pub pid: u32,
    /// Window caption; untrusted, in-memory only, never persisted.
    pub window_title: Option<String>,
    /// Window class (the child's class for resolved UWP apps).
    pub class_name: String,
    /// Whether the foreground window covers its monitor (maximize excluded).
    pub is_fullscreen: bool,
}

/// One enumerated child of a UWP frame window, used by [`select_uwp_child`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildCandidate {
    pub pid: u32,
    pub class_name: String,
    pub exe: Option<String>,
}

/// Lowercase basename of a Windows or POSIX-style image path.
pub fn exe_basename(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}

/// True when the window is a `ApplicationFrameWindow` owned by `ApplicationFrameHost.exe`.
pub fn is_uwp_frame(class_name: &str, exe: &str) -> bool {
    class_name == UWP_FRAME_CLASS && exe.eq_ignore_ascii_case(UWP_FRAME_EXE)
}

/// Picks the real app window among the children of a UWP frame.
///
/// Only children owned by a foreign, non-zero PID qualify. Preference order:
/// 1. class starting with `Windows.UI.Core.` (the UWP core window);
/// 2. a child whose image resolved to something other than the frame host;
/// 3. any other foreign child.
pub fn select_uwp_child(frame_pid: u32, candidates: &[ChildCandidate]) -> Option<&ChildCandidate> {
    let foreign = || {
        candidates
            .iter()
            .filter(move |c| c.pid != 0 && c.pid != frame_pid)
    };
    let has_app_exe = |c: &&ChildCandidate| {
        c.exe
            .as_deref()
            .is_some_and(|exe| !exe.is_empty() && !exe.eq_ignore_ascii_case(UWP_FRAME_EXE))
    };
    foreign()
        .find(|c| c.class_name.starts_with(UWP_CORE_CLASS_PREFIX))
        .or_else(|| foreign().find(has_app_exe))
        .or_else(|| foreign().next())
}

fn window_text(hwnd: HWND) -> Option<String> {
    let mut buf = [0u16; 512];
    // SAFETY: `hwnd` is a window handle; the buffer is valid for `buf.len()` u16s.
    // GetWindowTextW on a foreign top-level window reads only its caption and
    // does not send WM_GETTEXT, so it cannot hang on a busy process.
    let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
    if len <= 0 {
        return None;
    }
    let text = String::from_utf16_lossy(&buf[..(len as usize).min(buf.len())]);
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn window_class(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    // SAFETY: `hwnd` is a window handle; the buffer is valid for `buf.len()` u16s.
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..(len as usize).min(buf.len())])
}

/// Full image path of `pid` via `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`
/// and `QueryFullProcessImageNameW`. Returns `None` for protected, elevated or
/// otherwise unreadable processes without requesting more rights.
pub fn process_image_path(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    // SAFETY: OpenProcess takes no pointers; the returned handle is closed below.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: `buf` is valid for writes of `len` u16s; `len` is updated in place.
    let result = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
    };
    // SAFETY: `handle` was returned by OpenProcess and is not used afterwards.
    let _ = unsafe { CloseHandle(handle) };
    result.ok()?;
    let len = (len as usize).min(buf.len());
    if len == 0 {
        return None;
    }
    Some(String::from_utf16_lossy(&buf[..len]))
}

fn enumerate_child_candidates(frame: HWND, frame_pid: u32) -> Vec<ChildCandidate> {
    let mut out = Vec::new();
    let mut after: Option<HWND> = None;
    loop {
        // SAFETY: `frame` is a live window handle; `after` is either null or the
        // previous child returned by FindWindowExW. Null class/title filters are valid.
        let Ok(child) =
            (unsafe { FindWindowExW(Some(frame), after, PCWSTR::null(), PCWSTR::null()) })
        else {
            break;
        };
        // SAFETY: `child` was just returned by FindWindowExW.
        let pid = unsafe { GetWindowThreadProcessId(child, None) };
        if pid != 0 {
            let exe = if pid != frame_pid {
                process_image_path(pid).map(|path| exe_basename(&path))
            } else {
                None
            };
            out.push(ChildCandidate {
                pid,
                class_name: window_class(child),
                exe,
            });
        }
        after = Some(child);
    }
    out
}

/// Resolves a specific window handle. Returns `None` only when the handle is
/// null/invalid or has no owning process; an unreadable process image yields
/// `exe = "unknown"` rather than dropping the sample.
pub fn snapshot_for_window(hwnd: HWND) -> Option<AppSnapshot> {
    if hwnd.0.is_null() {
        return None;
    }
    let mut pid = 0u32;
    // SAFETY: `hwnd` is a window handle; `pid` is a valid out pointer.
    let thread_id = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if thread_id == 0 || pid == 0 {
        return None;
    }

    let window_title = window_text(hwnd);
    let frame_class = window_class(hwnd);
    let mut exe = process_image_path(pid)
        .map(|path| exe_basename(&path))
        .unwrap_or_else(|| UNKNOWN_EXE.to_owned());
    let mut class_name = frame_class;
    let mut resolved_pid = pid;

    if is_uwp_frame(&class_name, &exe) {
        let candidates = enumerate_child_candidates(hwnd, pid);
        if let Some(child) = select_uwp_child(pid, &candidates) {
            resolved_pid = child.pid;
            class_name.clone_from(&child.class_name);
            exe = child.exe.clone().unwrap_or_else(|| UNKNOWN_EXE.to_owned());
        }
    }

    Some(AppSnapshot {
        exe,
        pid: resolved_pid,
        window_title,
        class_name,
        is_fullscreen: session::window_is_fullscreen(hwnd),
    })
}

/// Snapshot of the current foreground window, or `None` when none exists.
pub fn foreground_app() -> Option<AppSnapshot> {
    // SAFETY: GetForegroundWindow has no preconditions and may return NULL.
    let hwnd = unsafe { GetForegroundWindow() };
    snapshot_for_window(hwnd)
}

fn process_id_of_window(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    // SAFETY: `hwnd` is a window handle (possibly stale, which yields 0); `pid`
    // is a valid out pointer.
    let thread_id = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if thread_id == 0 { 0 } else { pid }
}

/// How long a resolved process identity (pid, exe, class) may be reused for the
/// same top-level window and owning PID. Title and fullscreen state are always
/// re-read; after this bound the identity is resolved from scratch so PID/HWND
/// reuse, UWP child attach or a transient `unknown` can never stick.
const IDENTITY_TTL: Duration = Duration::from_secs(4);

fn cache_is_fresh(captured_at: Instant, now: Instant, ttl: Duration) -> bool {
    now.saturating_duration_since(captured_at) < ttl
}

#[derive(Debug, Clone)]
struct CachedIdentity {
    hwnd: HWND,
    /// PID owning `hwnd` (the frame host for UWP frames), used to validate the cache.
    window_pid: u32,
    /// Resolved app PID stored in snapshots (the real app for UWP frames).
    pid: u32,
    exe: String,
    class_name: String,
    captured_at: Instant,
}

/// Foreground resolver with a one-entry, time-bounded identity cache.
///
/// Process metadata (`OpenProcess` + `QueryFullProcessImageNameW` + class name)
/// is stable for a window's lifetime, so the 1 Hz reconciliation tick reuses it
/// while the same window and owning PID stay in front. Window title and
/// fullscreen state are re-read on every call. Hook-driven and resume/unlock
/// resolution uses [`ForegroundResolver::resolve_window`], which bypasses the
/// cache.
#[derive(Debug)]
pub struct ForegroundResolver {
    cached: Option<CachedIdentity>,
}

impl Default for ForegroundResolver {
    fn default() -> Self {
        Self::new()
    }
}

impl ForegroundResolver {
    pub fn new() -> Self {
        Self { cached: None }
    }

    /// Resolves the current foreground window, reusing the cached identity when
    /// the same window/PID is still in front and the cache is fresh.
    pub fn resolve(&mut self) -> Option<AppSnapshot> {
        // SAFETY: GetForegroundWindow has no preconditions and may return NULL.
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            return None;
        }
        let window_pid = process_id_of_window(hwnd);
        if window_pid == 0 {
            return None;
        }
        let now = Instant::now();
        if let Some(cached) = &self.cached
            && cached.hwnd == hwnd
            && cached.window_pid == window_pid
            // An unresolved UWP frame is re-resolved every tick so a late child
            // attach (typically within ~1 s) is picked up immediately.
            && cached.class_name != UWP_FRAME_CLASS
            && cache_is_fresh(cached.captured_at, now, IDENTITY_TTL)
        {
            return Some(AppSnapshot {
                exe: cached.exe.clone(),
                pid: cached.pid,
                window_title: window_text(hwnd),
                class_name: cached.class_name.clone(),
                is_fullscreen: session::window_is_fullscreen(hwnd),
            });
        }
        self.resolve_window(hwnd)
    }

    /// Resolves `hwnd` from scratch and refreshes the cached identity.
    pub fn resolve_window(&mut self, hwnd: HWND) -> Option<AppSnapshot> {
        let snapshot = snapshot_for_window(hwnd)?;
        let window_pid = process_id_of_window(hwnd);
        if window_pid != 0 {
            self.cached = Some(CachedIdentity {
                hwnd,
                window_pid,
                pid: snapshot.pid,
                exe: snapshot.exe.clone(),
                class_name: snapshot.class_name.clone(),
                captured_at: Instant::now(),
            });
        }
        Some(snapshot)
    }

    /// Drops the cached identity; the next [`ForegroundResolver::resolve`] does
    /// a full lookup.
    pub fn invalidate(&mut self) {
        self.cached = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn child(pid: u32, class_name: &str, exe: Option<&str>) -> ChildCandidate {
        ChildCandidate {
            pid,
            class_name: class_name.to_owned(),
            exe: exe.map(str::to_owned),
        }
    }

    #[test]
    fn exe_basename_lowercases_and_strips_directories() {
        assert_eq!(
            exe_basename(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            "chrome.exe"
        );
        assert_eq!(
            exe_basename(r"C:\Windows\System32\ApplicationFrameHost.EXE"),
            UWP_FRAME_EXE
        );
        assert_eq!(exe_basename("C:/Games/Some Game/game.exe"), "game.exe");
        assert_eq!(exe_basename("Notepad.exe"), "notepad.exe");
        assert_eq!(exe_basename(""), "");
    }

    #[test]
    fn uwp_frame_detection_requires_both_class_and_host_image() {
        assert!(is_uwp_frame(
            "ApplicationFrameWindow",
            "applicationframehost.exe"
        ));
        assert!(is_uwp_frame(
            "ApplicationFrameWindow",
            "ApplicationFrameHost.exe"
        ));
        assert!(!is_uwp_frame("ApplicationFrameWindow", "calculator.exe"));
        assert!(!is_uwp_frame("Notepad", "applicationframehost.exe"));
    }

    #[test]
    fn uwp_child_requires_a_foreign_process() {
        let only_same_pid = vec![
            child(
                100,
                "Windows.UI.Core.CoreWindow",
                Some("applicationframehost.exe"),
            ),
            child(0, "Windows.UI.Core.CoreWindow", None),
        ];
        assert_eq!(select_uwp_child(100, &only_same_pid), None);
        assert_eq!(select_uwp_child(100, &[]), None);
    }

    #[test]
    fn uwp_child_prefers_core_window_over_other_children() {
        let candidates = vec![
            child(100, "ApplicationFrameInputSinkWindow", None),
            child(200, "SomeHelper", Some("helper.exe")),
            child(300, "Windows.UI.Core.CoreWindow", Some("calculator.exe")),
            child(400, "Windows.UI.Core.CoreWindow", Some("photos.exe")),
        ];
        let picked = select_uwp_child(100, &candidates).expect("a foreign child");
        assert_eq!(picked.pid, 300);
        assert_eq!(picked.exe.as_deref(), Some("calculator.exe"));
    }

    #[test]
    fn uwp_child_falls_back_to_foreign_child_with_real_exe_then_any() {
        let with_exe = vec![
            child(
                100,
                "Windows.UI.Core.CoreWindow",
                Some("applicationframehost.exe"),
            ),
            child(
                200,
                "ApplicationFrameInputSinkWindow",
                Some("applicationframehost.exe"),
            ),
            child(300, "CoreWindow", None),
            child(400, "CustomChild", Some("widget.exe")),
        ];
        assert_eq!(select_uwp_child(100, &with_exe).map(|c| c.pid), Some(400));

        let no_exe = vec![
            child(200, "Windows.UI.Core.CoreWindow", None),
            child(300, "CustomChild", Some("widget.exe")),
        ];
        assert_eq!(select_uwp_child(100, &no_exe).map(|c| c.pid), Some(200));

        let bare = vec![child(200, "SomeChild", None)];
        assert_eq!(select_uwp_child(100, &bare).map(|c| c.pid), Some(200));
    }

    #[test]
    fn identity_cache_freshness_respects_ttl() {
        let now = Instant::now();
        assert!(cache_is_fresh(now, now, IDENTITY_TTL));
        assert!(cache_is_fresh(
            now,
            now + Duration::from_millis(3_999),
            IDENTITY_TTL
        ));
        assert!(!cache_is_fresh(now, now + IDENTITY_TTL, IDENTITY_TTL));
        assert!(!cache_is_fresh(
            now,
            now + Duration::from_secs(10),
            IDENTITY_TTL
        ));
        // A clock skewed "backwards" relative to the capture is treated as fresh.
        let earlier = now.checked_sub(Duration::from_secs(1)).unwrap_or(now);
        assert!(cache_is_fresh(earlier, now, Duration::from_secs(4)));
    }

    #[test]
    fn live_resolver_returns_consistent_identity_across_calls() {
        let mut resolver = ForegroundResolver::new();
        // SAFETY: GetForegroundWindow has no preconditions and may return NULL.
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            return;
        }
        let first = resolver.resolve();
        resolver.invalidate();
        let second = resolver.resolve();
        if let (Some(a), Some(b)) = (first, second) {
            assert_eq!(a.pid, b.pid);
            assert_eq!(a.exe, b.exe);
            assert_eq!(a.class_name, b.class_name);
        }
    }

    #[test]
    fn live_foreground_resolution_never_panics() {
        // A real desktop always has a foreground window; a service session may
        // not. Either way the call must return cleanly with a usable snapshot.
        if let Some(app) = foreground_app() {
            assert!(!app.exe.is_empty());
            assert!(app.pid != 0);
        }
    }
}
