#![cfg_attr(not(test), windows_subsystem = "windows")]
//! `stillontask-nm.exe` — native-messaging host launched by the browser for the
//! StillOnTask companion extension.
//!
//! Flow:
//! 1. Authorise the caller from argv (Chromium origin or Firefox add-on ID)
//!    against a compiled allowlist. Unauthorised callers get exit code 3 and
//!    nothing on stdout.
//! 2. Connect to `\\.\pipe\StillOnTask.<user SID>` within 500 ms and verify the
//!    server process (image base name `stillontask.exe`, same Windows session).
//!    If the app is not running, write one `status: app_not_running` frame to
//!    stdout, flush and exit 0. A server that fails verification is reported as
//!    `status: host_error` and the pipe is closed.
//! 3. Otherwise relay frames between browser stdio and the pipe: stdin → pipe
//!    (validated: first frame `hello`, then `observation` with increasing `seq`;
//!    length capped at 16 KiB by the bridge), pipe → stdout (validated as
//!    `hello_ack` / `status`).
//!
//! No database, config, tray, network, elevation or child processes. Stdout is
//! reserved for protocol frames; a panic hook guarantees panics never print
//! there, and diagnostics are debug-only and written to stderr.
//!
//! Subsystem: built as a Windows GUI-subsystem executable
//! (`windows_subsystem = "windows"`) so launching it never flashes a console
//! window. Browsers pass explicit stdin/stdout pipes, which the GUI subsystem
//! inherits unchanged; integration tests and PowerShell/cmd redirection verify
//! that stdout framing still works. If stdout were ever unavailable with this
//! subsystem, switching to the console subsystem is a one-line change here.

mod auth;
#[cfg(windows)]
mod sid;

use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

use sot_bridge::{
    BridgeError, ClientMessage, HostMessage, PeerPolicy, PipeClient, PipeError, SeqGuard, Status,
    StatusCode, read_frame_or_eof, write_frame,
};

use crate::auth::authorize_process_args;

/// Normal shutdown: clean EOF, app not running, or the other side closed.
const EXIT_OK: u8 = 0;
/// Protocol violation while connected: a `status: host_error` frame was sent.
const EXIT_PROTOCOL: u8 = 2;
/// Origin not allowlisted (or unparseable argv): nothing was written to stdout.
const EXIT_FORBIDDEN: u8 = 3;

/// Budget for reaching the pipe server; matches the design's 500 ms.
const CONNECT_TIMEOUT_MS: u32 = 500;

/// Debug-build-only override for the pipe name, used by integration tests.
/// Release builds never read it.
#[cfg(debug_assertions)]
const PIPE_NAME_ENV: &str = "STILLONTASK_PIPE_NAME";

/// Debug-build-only extra server image names (semicolon-separated base names)
/// accepted by the server verification, so integration tests can serve the pipe
/// from the test binary. Release builds never read it.
#[cfg(debug_assertions)]
const ALLOW_TEST_SERVER_ENV: &str = "STILLONTASK_ALLOW_TEST_SERVER";

fn main() -> ExitCode {
    install_panic_hook();
    ExitCode::from(run())
}

/// A panic must never corrupt the stdout protocol stream or leak payloads.
fn install_panic_hook() {
    std::panic::set_hook(Box::new(|_| {
        // Only stderr, only in debug builds, and no panic payload (it could
        // contain an observation). Release builds stay silent.
        #[cfg(debug_assertions)]
        {
            let _ = writeln!(io::stderr(), "stillontask-nm: internal panic");
        }
    }));
}

fn run() -> u8 {
    // Non-Unicode arguments can never match the allowlist.
    let mut args = Vec::new();
    for arg in std::env::args_os().skip(1) {
        match arg.into_string() {
            Ok(text) => args.push(text),
            Err(_) => return EXIT_FORBIDDEN,
        }
    }

    if authorize_process_args(&args).is_err() {
        // Unauthorised: exit non-zero and write nothing at all to stdout.
        return EXIT_FORBIDDEN;
    }

    let Some(pipe_name) = resolve_pipe_name() else {
        return report_status_and_exit(StatusCode::AppNotRunning);
    };
    let client = match connect_to_tray(&pipe_name) {
        Ok(client) => client,
        // App closed / pipe missing / server busy for the whole budget.
        Err(PipeError::Unavailable) => return report_status_and_exit(StatusCode::AppNotRunning),
        // Peer verification failure, access denied, etc.: never relay to a pipe
        // whose server is not the StillOnTask tray image.
        Err(_) => return report_status_and_exit(StatusCode::HostError),
    };

    relay(client)
}

/// Policy for verifying the tray end of the pipe: production accepts only
/// `stillontask.exe` in the same session. Debug builds additionally accept the
/// image base names listed in `STILLONTASK_ALLOW_TEST_SERVER` (the host
/// integration tests run the pipe server from the test binary).
fn connect_policy() -> PeerPolicy {
    #[cfg(debug_assertions)]
    {
        let mut policy = PeerPolicy::client_default();
        if let Ok(extra) = std::env::var(ALLOW_TEST_SERVER_ENV) {
            policy.allowed_images.extend(
                extra
                    .split(';')
                    .map(str::trim)
                    .filter(|name| !name.is_empty() && !name.contains(['\\', '/']))
                    .map(str::to_owned),
            );
        }
        policy
    }
    #[cfg(not(debug_assertions))]
    {
        PeerPolicy::client_default()
    }
}

/// Connects to the tray pipe and verifies the server process image and session.
fn connect_to_tray(pipe_name: &str) -> Result<PipeClient, PipeError> {
    PipeClient::connect_verified_with_policy(pipe_name, CONNECT_TIMEOUT_MS, &connect_policy())
}

/// Pipe name: test override in debug builds, otherwise the per-user SID name.
fn resolve_pipe_name() -> Option<String> {
    #[cfg(debug_assertions)]
    if let Some(name) = std::env::var_os(PIPE_NAME_ENV) {
        let name = name.to_string_lossy().into_owned();
        if !name.is_empty() {
            return Some(name);
        }
    }
    default_pipe_name()
}

#[cfg(windows)]
fn default_pipe_name() -> Option<String> {
    sid::current_user_sid_string().map(|sid| sot_bridge::pipe_name_for(&sid))
}

#[cfg(not(windows))]
fn default_pipe_name() -> Option<String> {
    None
}

/// Builds the single `status` frame used on the pre-relay paths.
fn write_status<W: Write>(writer: &mut W, code: StatusCode) -> Result<(), BridgeError> {
    HostMessage::Status(Status::new(code)).write_to(writer)
}

/// Writes one status frame to stdout, flushes, and returns [`EXIT_OK`].
fn report_status_and_exit(code: StatusCode) -> u8 {
    let stdout = io::stdout();
    let mut lock = stdout.lock();
    let _ = write_status(&mut lock, code);
    EXIT_OK
}

/// Writes one status frame to a shared stdout handle (relay threads).
fn write_status_shared(stdout: &Mutex<io::Stdout>, code: StatusCode) -> io::Result<()> {
    let mut guard = stdout
        .lock()
        .map_err(|_| io::Error::other("stdout lock poisoned"))?;
    write_status(&mut *guard, code).map_err(io::Error::other)
}

/// Sends `status: host_error` and returns the protocol-violation exit code.
///
/// `fatal` is raised first so the other pump stops relaying: any in-flight
/// stdout frame finishes under the stdout lock, then `host_error` is written,
/// and nothing is written after it.
fn protocol_error(stdout: &Mutex<io::Stdout>, fatal: &AtomicBool) -> u8 {
    fatal.store(true, Ordering::SeqCst);
    let _ = write_status_shared(stdout, StatusCode::HostError);
    EXIT_PROTOCOL
}

/// Pumps frames in both directions until either side closes or fails.
///
/// Two blocking threads share one overlapped pipe endpoint (`Arc<PipeClient>`):
/// the stdin thread writes frames to the pipe while the pipe thread reads from
/// it. The first thread to finish sends its exit code and `main` returns,
/// which ends the process and the other blocked thread. All stdout writes go
/// through one mutex so concurrent frames can never interleave.
fn relay(client: PipeClient) -> u8 {
    let client = Arc::new(client);
    let stdout = Arc::new(Mutex::new(io::stdout()));
    // Set once a `host_error` is being emitted, so no relayed frame follows it.
    let fatal = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel::<u8>();

    let stdin_client = Arc::clone(&client);
    let stdin_stdout = Arc::clone(&stdout);
    let stdin_fatal = Arc::clone(&fatal);
    let stdin_tx = tx.clone();
    thread::spawn(move || {
        let code = pump_stdin(&stdin_client, &stdin_stdout, &stdin_fatal);
        let _ = stdin_tx.send(code);
    });

    let pipe_stdout = Arc::clone(&stdout);
    thread::spawn(move || {
        pump_pipe(&client, &pipe_stdout, &fatal, tx);
    });

    // Wait for the first side to finish and propagate its exit code.
    rx.recv().unwrap_or(EXIT_OK)
}

/// stdin (browser) → validated → pipe (tray).
fn pump_stdin(client: &PipeClient, stdout: &Mutex<io::Stdout>, fatal: &AtomicBool) -> u8 {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut hello_seen = false;
    let mut seqs = SeqGuard::new();

    loop {
        let payload = match read_frame_or_eof(&mut input) {
            Ok(Some(payload)) => payload,
            Ok(None) => return EXIT_OK, // browser closed the port cleanly
            // Partial length prefix or truncated payload: corrupt input.
            Err(BridgeError::Io(err)) if err.kind() == io::ErrorKind::UnexpectedEof => {
                return protocol_error(stdout, fatal);
            }
            // Other stdin failures: nothing useful left to relay.
            Err(BridgeError::Io(_)) => return EXIT_OK,
            // Zero or oversized length prefix, rejected before allocating.
            Err(_) => return protocol_error(stdout, fatal),
        };

        // Decoding validates the schema, version fields, domain shape, the
        // domain/reason XOR, and the focus/reason consistency.
        let message = match ClientMessage::from_json_bytes(&payload) {
            Ok(message) => message,
            Err(_) => return protocol_error(stdout, fatal),
        };
        match &message {
            ClientMessage::Hello(_) if !hello_seen => hello_seen = true,
            ClientMessage::Observation(observation) if hello_seen => {
                if seqs.accept(observation.seq).is_err() {
                    return protocol_error(stdout, fatal);
                }
            }
            // Observation before hello, a second hello, or anything else.
            _ => return protocol_error(stdout, fatal),
        }

        // Relay the validated bytes verbatim. `&PipeClient` implements Write
        // with overlapped I/O, so this write never waits on the reader thread.
        let mut writer = client;
        if write_frame(&mut writer, &payload).is_err() {
            // Pipe closed: the tray went away. Exit quietly; the pipe reader
            // observes the same disconnect.
            return EXIT_OK;
        }
    }
}

/// pipe (tray) → validated host message → stdout (browser).
fn pump_pipe(
    client: &PipeClient,
    stdout: &Mutex<io::Stdout>,
    fatal: &AtomicBool,
    tx: Sender<u8>,
) -> u8 {
    let code = loop {
        let mut reader = client;
        let payload = match read_frame_or_eof(&mut reader) {
            Ok(Some(payload)) => payload,
            // Clean EOF or a broken pipe means the tray closed the connection.
            Ok(None) => break EXIT_OK,
            Err(BridgeError::Io(_)) => break EXIT_OK,
            // Invalid framing from the server side.
            Err(_) => break protocol_error(stdout, fatal),
        };

        // Only valid host → extension messages may reach the browser.
        if HostMessage::from_json_bytes(&payload).is_err() {
            break protocol_error(stdout, fatal);
        }

        let written = match stdout.lock() {
            Ok(mut out) => {
                // A host_error from the stdin pump may have been queued first.
                if fatal.load(Ordering::SeqCst) {
                    break EXIT_OK;
                }
                write_frame(&mut *out, &payload)
            }
            Err(_) => break EXIT_OK,
        };
        if written.is_err() {
            break EXIT_OK; // stdout closed: the browser is gone
        }
    };
    let _ = tx.send(code);
    code
}
