//! Browser companion ingest: consumes site observations relayed by
//! `stillontask-nm.exe` over the per-user named pipe.
//!
//! The pipe thread is detached from the UI: it never blocks the message loop,
//! and extension absence is the normal case (the tray keeps tracking app-only
//! usage). The shared [`ExtState`] is the only data that crosses threads.
//! Log lines are code-only and never contain domains or payload text.
//!
//! The pipe is a [`PipeHub`]: one server instance is always listening, each
//! accepted native-host connection is served on its own small thread, and the
//! clients' images are verified by the hub before data is accepted. One focused
//! client owns the shared site state; unfocused background browsers cannot
//! clobber it. Log lines are code-only and never contain domains or payload text.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use sot_bridge::{
    BridgeError, ClientMessage, HelloAck, HostMessage, PipeClient, PipeError, PipeHub, Reason,
    SeqGuard, Status, StatusCode, read_frame_or_eof,
};

use crate::log::Logger;

/// Executables treated as browsers for site attribution (matched case-insensitively).
const BROWSER_EXES: [&str; 7] = [
    "chrome.exe",
    "msedge.exe",
    "brave.exe",
    "firefox.exe",
    "opera.exe",
    "vivaldi.exe",
    "arc.exe",
];
/// A companion observation is fresh for this long after its last frame
/// (15 s heartbeat plus margin).
pub const EXT_FRESH: Duration = Duration::from_secs(20);
/// Retry delay after a failed pipe bind (doubles up to [`MAX_BIND_BACKOFF`]).
const MIN_BIND_BACKOFF: Duration = Duration::from_millis(100);
const MAX_BIND_BACKOFF: Duration = Duration::from_millis(500);
/// Stack reserve for bridge threads; they only run shallow frame loops.
const BRIDGE_STACK_BYTES: usize = 256 * 1024;
/// Maximum concurrent verified client threads; extra connections are dropped.
const MAX_CLIENT_THREADS: usize = 8;
/// Minimum spacing between frames on one connection (the companion sends at
/// most 10 frames/s plus heartbeats, so 20 ms is generous).
const MIN_FRAME_INTERVAL: Duration = Duration::from_millis(20);
/// Monotonic connection id; 0 is never assigned.
static NEXT_CONN_ID: AtomicU64 = AtomicU64::new(1);

/// Bounded counter of running client threads.
struct ClientSlots {
    active: AtomicUsize,
    max: usize,
}

/// One reserved client slot; releases the count on drop.
struct ClientSlot(Arc<ClientSlots>);

impl ClientSlots {
    fn new(max: usize) -> Self {
        Self {
            active: AtomicUsize::new(0),
            max,
        }
    }

    /// Reserves a slot, or returns `None` when `max` threads are already active.
    fn try_acquire(self: &Arc<Self>) -> Option<ClientSlot> {
        let mut current = self.active.load(Ordering::Relaxed);
        loop {
            if current >= self.max {
                return None;
            }
            match self.active.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Some(ClientSlot(Arc::clone(self))),
                Err(actual) => current = actual,
            }
        }
    }

    #[cfg(test)]
    fn active(&self) -> usize {
        self.active.load(Ordering::Acquire)
    }
}

impl Drop for ClientSlot {
    fn drop(&mut self) {
        self.0.active.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Per-connection frame pacing: true when at least [`MIN_FRAME_INTERVAL`] has
/// elapsed since the previous accepted frame.
fn frame_allowed(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|previous| now.saturating_duration_since(previous) >= MIN_FRAME_INTERVAL)
}

/// Latest extension observation, shared between the bridge thread and the UI.
#[derive(Debug, Clone, Default)]
pub struct ExtState {
    /// Registrable domain of the focused browser tab, when reported.
    pub domain: Option<String>,
    /// Why no domain is reported (incognito, restricted, ...), if given.
    pub reason: Option<Reason>,
    /// Whether the browser window is focused.
    pub focused: bool,
    /// Whether the active tab reports audio.
    pub audible: bool,
    /// Monotonic arrival time of the latest observation frame.
    pub received_at: Option<Instant>,
    /// True while a client is connected and greeted.
    pub connected: bool,
}

/// Locks the shared extension state, recovering from poisoning.
pub fn lock(ext: &Mutex<ExtState>) -> MutexGuard<'_, ExtState> {
    ext.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn lock_owner(owner: &Mutex<Option<u64>>) -> MutexGuard<'_, Option<u64>> {
    owner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Applies one observation from connection `conn_id`.
///
/// A focused report takes ownership and updates the shared state. Unfocused
/// reports from a connection that does not own the state are ignored, so a
/// background browser window cannot overwrite the focused browser's site.
fn apply_observation(
    state: &mut ExtState,
    owner: &mut Option<u64>,
    conn_id: u64,
    obs: sot_bridge::Observation,
    now: Instant,
) {
    if obs.focused {
        *owner = Some(conn_id);
    } else if owner.is_some_and(|current| current != conn_id) {
        return;
    }
    state.domain = obs.domain;
    state.reason = obs.reason;
    state.focused = obs.focused;
    state.audible = obs.audible;
    state.received_at = Some(now);
}

/// Clears shared state only when the disconnecting connection owned it.
/// Returns whether state was cleared.
fn release_connection(state: &mut ExtState, owner: &mut Option<u64>, conn_id: u64) -> bool {
    if *owner != Some(conn_id) {
        return false;
    }
    *owner = None;
    *state = ExtState::default();
    true
}

/// Clears the focused-tab observation while keeping the connection flag.
///
/// Called when the foreground executable changes so a fresh observation from
/// one browser cannot be attributed to a different browser (for example
/// Firefox, which has no companion) until that browser reports again.
pub fn clear_focused_observation(state: &mut ExtState) {
    state.domain = None;
    state.reason = None;
    state.focused = false;
    state.audible = false;
    state.received_at = None;
}

/// Case-insensitive check for the browser executables that can be attributed
/// a site. Paths are reduced to their basename.
pub fn is_browser_exe(exe: &str) -> bool {
    let name = exe.rsplit(['\\', '/']).next().unwrap_or(exe).trim();
    BROWSER_EXES
        .iter()
        .any(|browser| name.eq_ignore_ascii_case(browser))
}

/// Whether an observation received at `received_at` is still fresh at `now`
/// (strictly younger than [`EXT_FRESH`]).
pub fn is_fresh(received_at: Option<Instant>, now: Instant) -> bool {
    received_at.is_some_and(|at| now.saturating_duration_since(at) < EXT_FRESH)
}

/// Site to attribute to the foreground app: only a browser with a fresh,
/// focused extension observation that carries a domain.
pub fn effective_site<'a>(exe: &str, ext: &'a ExtState, now: Instant) -> Option<&'a str> {
    if !is_browser_exe(exe) || !ext.focused || !is_fresh(ext.received_at, now) {
        return None;
    }
    ext.domain.as_deref().filter(|domain| !domain.is_empty())
}

/// Whether a fresh extension observation reports audio for a foreground browser.
pub fn effective_audible(exe: &str, ext: &ExtState, now: Instant) -> bool {
    is_browser_exe(exe) && ext.audible && is_fresh(ext.received_at, now)
}

/// Spawns the bridge ingest thread. Returns `false` when no thread was started
/// (missing SID or spawn failure); the tray then runs without site data.
pub fn spawn(ext: Arc<Mutex<ExtState>>, logger: Logger) -> bool {
    let Some(name) = pipe_name() else {
        logger.line("bridge: unavailable (no user SID)");
        return false;
    };
    let thread_logger = logger.clone();
    let shared = Arc::clone(&ext);
    match thread::Builder::new()
        .name("sot-bridge".to_owned())
        .stack_size(BRIDGE_STACK_BYTES)
        .spawn(move || bridge_loop(&name, &shared, &thread_logger))
    {
        Ok(_) => true,
        Err(_) => {
            logger.line("bridge: thread spawn failed");
            false
        }
    }
}

/// Per-user pipe name `\\.\pipe\StillOnTask.<SID>`.
fn pipe_name() -> Option<String> {
    let sid = crate::sid::current_user_sid_string()?;
    // Never let a malformed SID reach `pipe_name_for` (it panics on bad input).
    if sid.is_empty()
        || sid.len() > 184
        || !sid
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return None;
    }
    Some(sot_bridge::pipe_name_for(&sid))
}

fn bridge_loop(name: &str, ext: &Arc<Mutex<ExtState>>, logger: &Logger) {
    let owner = Arc::new(Mutex::new(None::<u64>));
    let slots = Arc::new(ClientSlots::new(MAX_CLIENT_THREADS));
    let mut bind_failure_logged = false;
    let mut client_limit_logged = false;
    let mut backoff = MIN_BIND_BACKOFF;

    loop {
        // Bind (or re-bind after a broken hub) with capped backoff.
        let hub = loop {
            match PipeHub::bind(name) {
                Ok(hub) => {
                    if bind_failure_logged {
                        logger.line("bridge: pipe bound");
                    }
                    bind_failure_logged = false;
                    break hub;
                }
                Err(err) => {
                    if !bind_failure_logged {
                        logger.line(&format!("bridge: bind failed ({})", pipe_error_kind(&err)));
                        bind_failure_logged = true;
                    }
                    thread::sleep(backoff);
                    backoff = (backoff * 2).min(MAX_BIND_BACKOFF);
                }
            }
        };
        backoff = MIN_BIND_BACKOFF;
        let mut accept_failure_logged = false;

        loop {
            match hub.accept() {
                Ok(client) => {
                    accept_failure_logged = false;
                    let Some(slot) = slots.try_acquire() else {
                        // Over the client cap: closing the verified client drops
                        // the pipe handle without spawning another thread.
                        drop(client);
                        if !client_limit_logged {
                            logger.line("bridge: client limit reached; connection dropped");
                            client_limit_logged = true;
                        }
                        continue;
                    };
                    client_limit_logged = false;
                    let conn_id = NEXT_CONN_ID.fetch_add(1, Ordering::Relaxed);
                    let client_ext = Arc::clone(ext);
                    let client_owner = Arc::clone(&owner);
                    let client_logger = logger.clone();
                    let spawned = thread::Builder::new()
                        .name("sot-bridge-client".to_owned())
                        .stack_size(BRIDGE_STACK_BYTES)
                        .spawn(move || {
                            let _slot = slot;
                            serve_client(
                                &client,
                                &client_ext,
                                &client_logger,
                                conn_id,
                                &client_owner,
                            );
                            let cleared = {
                                let mut state = lock(&client_ext);
                                let mut own = lock_owner(&client_owner);
                                release_connection(&mut state, &mut own, conn_id)
                            };
                            if cleared {
                                client_logger.line("bridge: disconnected");
                            } else {
                                client_logger.line("bridge: client disconnected");
                            }
                        });
                    if spawned.is_err() {
                        // The closure (and its slot) was dropped with the failure.
                        logger.line("bridge: client thread spawn failed");
                    }
                }
                Err(PipeError::Closed) => {
                    // The hub can no longer listen (for example the next
                    // listening instance could not be created). Drop it and
                    // re-enter the bind-with-backoff loop instead of ending the
                    // bridge thread for the rest of the process lifetime.
                    logger.line("bridge: pipe closed; rebinding");
                    break;
                }
                Err(err) => {
                    if !accept_failure_logged {
                        logger.line(&format!(
                            "bridge: accept failed ({})",
                            pipe_error_kind(&err)
                        ));
                        accept_failure_logged = true;
                    }
                    thread::sleep(MIN_BIND_BACKOFF);
                }
            }
        }
        // Brief pause before rebinding so a persistent failure cannot spin.
        thread::sleep(MIN_BIND_BACKOFF);
    }
}

/// Runs one connection: expects `Hello` first, replies `HelloAck`, then ingests
/// observations until the peer closes or breaks the protocol.
fn serve_client(
    client: &PipeClient,
    ext: &Arc<Mutex<ExtState>>,
    logger: &Logger,
    conn_id: u64,
    owner: &Mutex<Option<u64>>,
) {
    match read_message(client) {
        Ok(Some(ClientMessage::Hello(_))) => {}
        Ok(Some(ClientMessage::Observation(_))) => {
            logger.line("bridge: protocol error (hello expected)");
            let _ = client.send_frame(&HostMessage::Status(Status::new(StatusCode::HostError)));
            return;
        }
        Ok(None) => return,
        Err(err) => {
            logger.line(&format!("bridge: bad hello ({})", bridge_error_kind(&err)));
            return;
        }
    }

    let ack = HostMessage::HelloAck(HelloAck::new(env!("CARGO_PKG_VERSION")));
    if client.send_frame(&ack).is_err() {
        logger.line("bridge: hello_ack send failed");
        return;
    }
    lock(ext).connected = true;
    logger.line("bridge: client connected");

    let mut seqs = SeqGuard::new();
    let mut last_frame: Option<Instant> = None;
    loop {
        let message = match read_message(client) {
            Ok(Some(message)) => message,
            Ok(None) => break,
            Err(err) => {
                logger.line(&format!("bridge: read ended ({})", bridge_error_kind(&err)));
                break;
            }
        };
        let now = Instant::now();
        if !frame_allowed(last_frame, now) {
            logger.line("bridge: rate limit exceeded");
            break;
        }
        last_frame = Some(now);
        match message {
            ClientMessage::Observation(obs) => {
                if seqs.accept(obs.seq).is_err() {
                    logger.line("bridge: protocol error (sequence)");
                    break;
                }
                let mut state = lock(ext);
                let mut own = lock_owner(owner);
                apply_observation(&mut state, &mut own, conn_id, obs, now);
            }
            ClientMessage::Hello(_) => {
                logger.line("bridge: protocol error (duplicate hello)");
                break;
            }
        }
    }
}

fn read_message(client: &PipeClient) -> Result<Option<ClientMessage>, BridgeError> {
    let mut reader = client;
    match read_frame_or_eof(&mut reader)? {
        Some(payload) => ClientMessage::from_json_bytes(&payload).map(Some),
        None => Ok(None),
    }
}

fn pipe_error_kind(err: &PipeError) -> &'static str {
    match err {
        PipeError::Unavailable => "unavailable",
        PipeError::AlreadyExists => "already_exists",
        PipeError::InvalidName => "invalid_name",
        PipeError::PeerRejected => "peer_rejected",
        PipeError::Closed => "closed",
        PipeError::Os { .. } => "os",
    }
}

fn bridge_error_kind(err: &BridgeError) -> &'static str {
    match err {
        BridgeError::Io(_) => "io",
        BridgeError::TooLarge { .. } => "too_large",
        BridgeError::BadLength => "bad_length",
        BridgeError::BadJson(_) => "bad_json",
        BridgeError::InvalidMessage(_) => "invalid_message",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sot_bridge::{Hello, Observation as WireObservation, PROTOCOL_VERSION, PipeServer};

    fn ext_with(
        now: Instant,
        domain: Option<&str>,
        focused: bool,
        audible: bool,
        age: Duration,
    ) -> ExtState {
        ExtState {
            domain: domain.map(str::to_owned),
            reason: None,
            focused,
            audible,
            received_at: Some(now.checked_sub(age).unwrap_or(now)),
            connected: true,
        }
    }

    #[test]
    fn browser_detection_is_case_insensitive_and_path_aware() {
        for exe in [
            "chrome.exe",
            "Chrome.EXE",
            "MSEDGE.exe",
            "brave.exe",
            "FIREFOX.exe",
            "opera.exe",
            "Vivaldi.exe",
            "arc.exe",
            r"C:\Program Files\Google\Chrome\Application\Chrome.EXE",
            r"C:\x\CHROME.EXE",
        ] {
            assert!(is_browser_exe(exe), "{exe}");
        }
        for exe in [
            "explorer.exe",
            "notepad.exe",
            "discord.exe",
            "chromium.exe",
            "applicationframehost.exe",
            "unknown",
            "",
            "chrome",
        ] {
            assert!(!is_browser_exe(exe), "{exe}");
        }
    }

    #[test]
    fn freshness_window_is_strictly_twenty_seconds() {
        let now = Instant::now();
        assert!(!is_fresh(None, now));
        assert!(is_fresh(Some(now), now));
        assert!(is_fresh(Some(now - Duration::from_millis(19_999)), now));
        assert!(!is_fresh(Some(now - EXT_FRESH), now));
        assert!(!is_fresh(Some(now - Duration::from_secs(25)), now));
        // A timestamp from the "future" (clock skew) counts as fresh.
        assert!(is_fresh(Some(now + Duration::from_secs(1)), now));
    }

    #[test]
    fn site_selection_requires_browser_focus_freshness_and_a_domain() {
        let now = Instant::now();
        let fresh = ext_with(now, Some("x.com"), true, false, Duration::from_secs(3));
        assert_eq!(effective_site("chrome.exe", &fresh, now), Some("x.com"));
        assert_eq!(effective_site("Chrome.EXE", &fresh, now), Some("x.com"));

        // Not a browser.
        assert_eq!(effective_site("notepad.exe", &fresh, now), None);
        // Not focused.
        let unfocused = ext_with(now, Some("x.com"), false, true, Duration::from_secs(3));
        assert_eq!(effective_site("chrome.exe", &unfocused, now), None);
        // Stale (at and beyond 20 s).
        let stale = ext_with(now, Some("x.com"), true, false, EXT_FRESH);
        assert_eq!(effective_site("chrome.exe", &stale, now), None);
        // No domain, empty domain, or no observation yet.
        let no_domain = ext_with(now, None, true, false, Duration::from_secs(1));
        assert_eq!(effective_site("chrome.exe", &no_domain, now), None);
        let empty = ext_with(now, Some(""), true, false, Duration::from_secs(1));
        assert_eq!(effective_site("chrome.exe", &empty, now), None);
        assert_eq!(
            effective_site("chrome.exe", &ExtState::default(), now),
            None
        );
    }

    #[test]
    fn audible_needs_a_fresh_observation_and_a_browser() {
        let now = Instant::now();
        let loud = ext_with(now, Some("x.com"), true, true, Duration::from_secs(2));
        assert!(effective_audible("msedge.exe", &loud, now));
        assert!(!effective_audible("notepad.exe", &loud, now));
        let stale = ext_with(now, Some("x.com"), true, true, EXT_FRESH);
        assert!(!effective_audible("chrome.exe", &stale, now));
        let quiet = ext_with(now, Some("x.com"), true, false, Duration::from_secs(2));
        assert!(!effective_audible("chrome.exe", &quiet, now));
        assert!(!effective_audible("chrome.exe", &ExtState::default(), now));
    }

    #[test]
    fn bridge_ingest_greets_ingests_and_clears_on_disconnect() {
        let name = format!(r"\\.\pipe\StillOnTask.test-{}", std::process::id());
        let ext = Arc::new(Mutex::new(ExtState::default()));
        let server = PipeServer::bind(&name).expect("bind test pipe");
        let server_ext = Arc::clone(&ext);
        let owner = Arc::new(Mutex::new(None));
        let server_owner = Arc::clone(&owner);
        let server_thread = thread::spawn(move || {
            let client = server.accept().expect("accept");
            serve_client(&client, &server_ext, &Logger::default(), 7, &server_owner);
            drop(client);
            let cleared = {
                let mut state = lock(&server_ext);
                let mut own = server_owner.lock().expect("owner lock");
                release_connection(&mut state, &mut own, 7)
            };
            assert!(cleared);
        });

        let client = PipeClient::connect(&name, 1_000).expect("connect");
        client
            .send_frame(&ClientMessage::Hello(Hello::new("0.1.0")))
            .expect("hello");
        let ack: HostMessage = client.recv_frame().expect("hello_ack");
        match ack {
            HostMessage::HelloAck(ack) => {
                assert_eq!(ack.v, PROTOCOL_VERSION);
                assert_eq!(ack.protocol, PROTOCOL_VERSION);
                assert_eq!(ack.host_version, env!("CARGO_PKG_VERSION"));
            }
            other => panic!("unexpected host message: {other:?}"),
        }

        let observation = WireObservation {
            v: PROTOCOL_VERSION,
            seq: 1,
            ts_ms: 42,
            domain: Some("x.com".to_owned()),
            reason: None,
            audible: true,
            focused: true,
        };
        client
            .send_frame(&ClientMessage::Observation(observation))
            .expect("observation");

        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            {
                let state = lock(&ext);
                if state.domain.as_deref() == Some("x.com") {
                    assert!(state.focused && state.audible && state.connected);
                    assert!(state.received_at.is_some());
                    break;
                }
            }
            assert!(Instant::now() < deadline, "observation was not applied");
            thread::sleep(Duration::from_millis(10));
        }

        drop(client);
        server_thread.join().expect("server thread");
        let state = lock(&ext);
        assert!(!state.connected);
        assert_eq!(state.domain, None);
        assert!(!state.focused && !state.audible);
        assert!(state.received_at.is_none());
    }

    #[test]
    fn clearing_focused_observation_keeps_connection_flag() {
        let now = Instant::now();
        let mut state = ext_with(now, Some("x.com"), true, true, Duration::from_secs(1));
        clear_focused_observation(&mut state);
        assert!(state.connected, "connected flag must survive the clear");
        assert!(!state.focused);
        assert!(!state.audible);
        assert_eq!(state.domain, None);
        assert_eq!(state.reason, None);
        assert_eq!(state.received_at, None);
        assert_eq!(effective_site("chrome.exe", &state, now), None);
        assert!(!effective_audible("chrome.exe", &state, now));
    }

    #[test]
    fn client_slots_are_bounded_and_released_on_drop() {
        let slots = Arc::new(ClientSlots::new(2));
        let first = slots.try_acquire().expect("slot 1");
        let second = slots.try_acquire().expect("slot 2");
        assert_eq!(slots.active(), 2);
        assert!(slots.try_acquire().is_none(), "third slot must be rejected");
        drop(first);
        let third = slots.try_acquire().expect("released slot");
        assert_eq!(slots.active(), 2);
        drop(second);
        drop(third);
        assert_eq!(slots.active(), 0);
        assert!(slots.try_acquire().is_some());
    }

    #[test]
    fn frame_pacing_enforces_minimum_spacing() {
        let t0 = Instant::now();
        assert!(frame_allowed(None, t0));
        assert!(frame_allowed(Some(t0), t0 + MIN_FRAME_INTERVAL));
        assert!(frame_allowed(
            Some(t0),
            t0 + MIN_FRAME_INTERVAL + Duration::from_millis(5)
        ));
        assert!(!frame_allowed(
            Some(t0),
            t0 + MIN_FRAME_INTERVAL - Duration::from_millis(1)
        ));
        assert!(!frame_allowed(Some(t0), t0));
    }

    #[test]
    fn pipe_name_uses_the_current_user_sid() {
        let name = pipe_name().expect("pipe name");
        assert!(name.starts_with(r"\\.\pipe\StillOnTask.S-1-"), "{name}");
    }

    fn obs(
        domain: Option<&str>,
        reason: Option<Reason>,
        focused: bool,
        audible: bool,
    ) -> WireObservation {
        WireObservation {
            v: PROTOCOL_VERSION,
            seq: 1,
            ts_ms: 0,
            domain: domain.map(str::to_owned),
            reason,
            audible,
            focused,
        }
    }

    #[test]
    fn focused_client_owns_site_state_and_release_is_selective() {
        let now = Instant::now();
        let mut state = ExtState::default();
        let mut owner = None;

        // Client 1 focuses x.com and becomes the owner.
        apply_observation(
            &mut state,
            &mut owner,
            1,
            obs(Some("x.com"), None, true, false),
            now,
        );
        assert_eq!(owner, Some(1));
        assert_eq!(state.domain.as_deref(), Some("x.com"));
        assert!(state.focused);

        // An unfocused report from background client 2 must not clobber it.
        apply_observation(
            &mut state,
            &mut owner,
            2,
            obs(None, Some(Reason::NotFocused), false, false),
            now,
        );
        assert_eq!(owner, Some(1));
        assert_eq!(state.domain.as_deref(), Some("x.com"));
        assert!(state.focused);

        // Client 1 loses focus: its own unfocused report clears the state.
        apply_observation(
            &mut state,
            &mut owner,
            1,
            obs(None, Some(Reason::NotFocused), false, false),
            now,
        );
        assert_eq!(owner, Some(1));
        assert_eq!(state.domain, None);
        assert!(!state.focused);
        assert_eq!(state.reason, Some(Reason::NotFocused));

        // Client 2 focuses YouTube and takes ownership.
        apply_observation(
            &mut state,
            &mut owner,
            2,
            obs(Some("youtube.com"), None, true, true),
            now,
        );
        assert_eq!(owner, Some(2));
        assert_eq!(state.domain.as_deref(), Some("youtube.com"));

        // A non-owner disconnecting leaves the owner's state intact.
        assert!(!release_connection(&mut state, &mut owner, 1));
        assert_eq!(owner, Some(2));
        assert_eq!(state.domain.as_deref(), Some("youtube.com"));

        // The owner disconnecting clears the state and ownership.
        assert!(release_connection(&mut state, &mut owner, 2));
        assert_eq!(owner, None);
        assert_eq!(state.domain, None);
        assert!(!state.connected && !state.focused && state.received_at.is_none());
    }
}
