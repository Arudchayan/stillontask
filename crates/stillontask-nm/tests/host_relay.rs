//! Integration tests for `stillontask-nm.exe`: spawn the real (GUI-subsystem)
//! binary with piped stdio and talk to it the way a browser and the tray would.
#![cfg(windows)]

use std::io::Cursor;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use sot_bridge::{
    ClientMessage, Hello, HelloAck, HostMessage, Observation, PipeServer, Reason, Status,
    StatusCode, write_frame,
};

const EXE: &str = env!("CARGO_BIN_EXE_stillontask-nm");
/// Must match the pinned allowlist compiled into the binary (`auth.rs`).
const PINNED_ORIGIN: &str = "chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/";
const OTHER_ORIGIN: &str = "chrome-extension://bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb/";
const PIPE_ENV: &str = "STILLONTASK_PIPE_NAME";
const ORIGIN_ENV: &str = "STILLONTASK_PINNED_ORIGIN";
const ALLOW_TEST_SERVER_ENV: &str = "STILLONTASK_ALLOW_TEST_SERVER";

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn unique_pipe(tag: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!(
        r"\\.\pipe\StillOnTask.test.nm.{tag}.{}.{nanos}.{n}",
        std::process::id()
    )
}

/// `Command` with piped stdio and a clean environment for the test overrides.
fn host_command() -> Command {
    let mut cmd = Command::new(EXE);
    cmd.env_remove(ORIGIN_ENV)
        .env_remove(PIPE_ENV)
        .env_remove(ALLOW_TEST_SERVER_ENV)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

/// Image base name of this integration-test binary: the pipe server in these
/// tests, accepted by the debug host only when `STILLONTASK_ALLOW_TEST_SERVER`
/// lists it.
fn test_server_image() -> String {
    std::env::current_exe()
        .expect("current exe")
        .file_name()
        .expect("exe file name")
        .to_string_lossy()
        .into_owned()
}

/// `host_command` that lets the debug host accept this test binary as the pipe
/// server (replaces the production `stillontask.exe` server image check).
fn host_command_with_test_server() -> Command {
    let mut cmd = host_command();
    cmd.env(ALLOW_TEST_SERVER_ENV, test_server_image());
    cmd
}

fn observation(
    seq: u64,
    domain: Option<&str>,
    reason: Option<Reason>,
    focused: bool,
) -> ClientMessage {
    ClientMessage::Observation(Observation {
        v: 1,
        seq,
        ts_ms: 1_798_710_012_500 + seq,
        domain: domain.map(str::to_owned),
        reason,
        audible: domain.is_some(),
        focused,
    })
}

/// The relay tests need the debug-build-only pipe-name override.
fn require_debug_override() -> bool {
    if cfg!(debug_assertions) {
        true
    } else {
        eprintln!("skipping: needs a debug build for the STILLONTASK_PIPE_NAME override");
        false
    }
}

#[test]
fn missing_app_yields_one_app_not_running_frame_and_exit_zero() {
    if !require_debug_override() {
        return;
    }
    let pipe = unique_pipe("absent");
    let child = host_command()
        .arg(PINNED_ORIGIN)
        .arg("--parent-window=0")
        .env(PIPE_ENV, &pipe)
        .spawn()
        .unwrap();
    let output = child.wait_with_output().unwrap();

    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut cursor = Cursor::new(output.stdout);
    let frame = HostMessage::read_from(&mut cursor).expect("status frame");
    assert_eq!(
        frame,
        HostMessage::Status(Status::new(StatusCode::AppNotRunning))
    );
    assert_eq!(
        HostMessage::read_from_or_eof(&mut cursor).unwrap(),
        None,
        "exactly one frame"
    );
}

#[test]
fn hello_ack_and_observations_relay_between_stdio_and_pipe() {
    if !require_debug_override() {
        return;
    }
    let pipe = unique_pipe("relay");
    let server = PipeServer::bind(&pipe).expect("bind test pipe");
    let mut child = host_command_with_test_server()
        .arg(PINNED_ORIGIN)
        .arg("--parent-window=0")
        .env(PIPE_ENV, &pipe)
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();

    // The "tray" side: accept the host's pipe connection, answer hello, collect observations.
    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept host");
        let hello = conn.recv_frame::<ClientMessage>().expect("read hello");
        assert_eq!(hello, ClientMessage::Hello(Hello::new("0.1.0")));
        conn.send_frame(&HostMessage::HelloAck(HelloAck::new("0.1.0")))
            .expect("send ack");

        let obs1 = conn.recv_frame::<ClientMessage>().expect("read obs1");
        let obs2 = conn.recv_frame::<ClientMessage>().expect("read obs2");
        let obs3 = conn.recv_frame::<ClientMessage>().expect("read obs3");
        (obs1, obs2, obs3)
    });

    // The "browser" side: hello first, then observations via stdout/stdin.
    ClientMessage::Hello(Hello::new("0.1.0"))
        .write_to(&mut stdin)
        .expect("send hello");
    let ack = HostMessage::read_from(&mut stdout).expect("read ack");
    assert_eq!(ack, HostMessage::HelloAck(HelloAck::new("0.1.0")));

    observation(1, Some("example.com"), None, true)
        .write_to(&mut stdin)
        .expect("send obs1");
    observation(2, None, Some(Reason::Incognito), true)
        .write_to(&mut stdin)
        .expect("send obs2");
    observation(3, None, Some(Reason::NotFocused), false)
        .write_to(&mut stdin)
        .expect("send obs3");

    let (obs1, obs2, obs3) = server_thread.join().expect("server thread");
    assert_eq!(obs1, observation(1, Some("example.com"), None, true));
    assert_eq!(obs2, observation(2, None, Some(Reason::Incognito), true));
    assert_eq!(obs3, observation(3, None, Some(Reason::NotFocused), false));

    // Closing stdin (the browser closed the port) ends the host cleanly.
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty(), "no status frame on clean EOF");
}

#[test]
fn clean_stdin_eof_without_frames_exits_zero_and_writes_nothing() {
    if !require_debug_override() {
        return;
    }
    let pipe = unique_pipe("eof");
    let server = PipeServer::bind(&pipe).expect("bind test pipe");
    let mut child = host_command_with_test_server()
        .arg(PINNED_ORIGIN)
        .env(PIPE_ENV, &pipe)
        .spawn()
        .unwrap();
    let stdin = child.stdin.take().unwrap();

    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept host");
        // The host closes the pipe as it exits: either clean EOF or a broken-pipe error.
        let _ = conn.recv_frame::<ClientMessage>();
    });

    drop(stdin);
    let output = child.wait_with_output().unwrap();
    server_thread.join().expect("server thread");
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
}

#[test]
fn observation_before_hello_yields_host_error_and_exit_two() {
    if !require_debug_override() {
        return;
    }
    let pipe = unique_pipe("nohello");
    let server = PipeServer::bind(&pipe).expect("bind test pipe");
    let mut child = host_command_with_test_server()
        .arg(PINNED_ORIGIN)
        .env(PIPE_ENV, &pipe)
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();

    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept host");
        // Hold the connection open until the host exits; nothing valid is relayed.
        let _ = conn.recv_frame::<ClientMessage>();
    });

    observation(1, Some("example.com"), None, true)
        .write_to(&mut stdin)
        .expect("send obs without hello");
    let reply = HostMessage::read_from(&mut stdout).expect("read host_error");
    assert_eq!(
        reply,
        HostMessage::Status(Status::new(StatusCode::HostError))
    );

    let status = child.wait().unwrap();
    server_thread.join().expect("server thread");
    assert_eq!(status.code(), Some(2));
}

#[test]
fn non_increasing_seq_yields_host_error_and_exit_two() {
    if !require_debug_override() {
        return;
    }
    let pipe = unique_pipe("seq");
    let server = PipeServer::bind(&pipe).expect("bind test pipe");
    let mut child = host_command_with_test_server()
        .arg(PINNED_ORIGIN)
        .env(PIPE_ENV, &pipe)
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();

    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept host");
        // Hello and the first (valid) observation are relayed; the bad one is not.
        assert!(matches!(
            conn.recv_frame::<ClientMessage>(),
            Ok(ClientMessage::Hello(_))
        ));
        assert!(
            matches!(conn.recv_frame::<ClientMessage>(), Ok(ClientMessage::Observation(obs)) if obs.seq == 5)
        );
        let _ = conn.recv_frame::<ClientMessage>();
    });

    ClientMessage::Hello(Hello::new("0.1.0"))
        .write_to(&mut stdin)
        .expect("send hello");
    observation(5, Some("example.com"), None, true)
        .write_to(&mut stdin)
        .expect("send obs seq 5");
    observation(5, Some("example.com"), None, true)
        .write_to(&mut stdin)
        .expect("resend obs seq 5");

    let reply = HostMessage::read_from(&mut stdout).expect("read host_error");
    assert_eq!(
        reply,
        HostMessage::Status(Status::new(StatusCode::HostError))
    );

    let status = child.wait().unwrap();
    server_thread.join().expect("server thread");
    assert_eq!(status.code(), Some(2));
}

#[test]
fn oversized_stdin_frame_yields_host_error_and_exit_two() {
    if !require_debug_override() {
        return;
    }
    let pipe = unique_pipe("oversize");
    let server = PipeServer::bind(&pipe).expect("bind test pipe");
    let mut child = host_command_with_test_server()
        .arg(PINNED_ORIGIN)
        .env(PIPE_ENV, &pipe)
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();

    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept host");
        let _ = conn.recv_frame::<ClientMessage>();
    });

    // Length prefix claiming 16385 bytes (one over the 16 KiB cap), no payload.
    use std::io::Write;
    stdin.write_all(&16_385u32.to_le_bytes()).unwrap();
    stdin.flush().unwrap();

    let reply = HostMessage::read_from(&mut stdout).expect("read host_error");
    assert_eq!(
        reply,
        HostMessage::Status(Status::new(StatusCode::HostError))
    );

    let status = child.wait().unwrap();
    server_thread.join().expect("server thread");
    assert_eq!(status.code(), Some(2));
}

#[test]
fn invalid_json_inside_a_valid_frame_yields_host_error_and_exit_two() {
    if !require_debug_override() {
        return;
    }
    let pipe = unique_pipe("badjson");
    let server = PipeServer::bind(&pipe).expect("bind test pipe");
    let mut child = host_command_with_test_server()
        .arg(PINNED_ORIGIN)
        .env(PIPE_ENV, &pipe)
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();

    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept host");
        let _ = conn.recv_frame::<ClientMessage>();
    });

    // Valid frame, unknown kind in the JSON.
    write_frame(&mut stdin, br#"{"v":1,"kind":"heartbeat","seq":1}"#).expect("write bad message");

    let reply = HostMessage::read_from(&mut stdout).expect("read host_error");
    assert_eq!(
        reply,
        HostMessage::Status(Status::new(StatusCode::HostError))
    );

    let status = child.wait().unwrap();
    server_thread.join().expect("server thread");
    assert_eq!(status.code(), Some(2));
}

#[test]
fn untrusted_pipe_server_image_is_reported_as_host_error() {
    if !require_debug_override() {
        return;
    }
    let pipe = unique_pipe("untrusted-server");
    let server = PipeServer::bind(&pipe).expect("bind test pipe");
    // No STILLONTASK_ALLOW_TEST_SERVER: the host accepts only `stillontask.exe`
    // as the pipe server, so this test binary is rejected before any relay.
    let child = host_command()
        .arg(PINNED_ORIGIN)
        .env(PIPE_ENV, &pipe)
        .spawn()
        .unwrap();

    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept host");
        // The host verified the server image, rejected it and closed the pipe.
        let _ = conn.recv_frame::<ClientMessage>();
    });

    let output = child.wait_with_output().unwrap();
    server_thread.join().expect("server thread");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut cursor = Cursor::new(output.stdout);
    let frame = HostMessage::read_from(&mut cursor).expect("status frame");
    assert_eq!(
        frame,
        HostMessage::Status(Status::new(StatusCode::HostError))
    );
    assert_eq!(
        HostMessage::read_from_or_eof(&mut cursor).unwrap(),
        None,
        "exactly one frame"
    );
}

#[test]
fn forbidden_origin_exits_three_with_empty_stdout() {
    for args in [
        vec![OTHER_ORIGIN, "--parent-window=0"],
        // The old placeholder ID is not the pinned ID.
        vec!["chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/"],
        // Pinned ID with an extra path segment or uppercase letters is not pinned.
        vec!["chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/extra/"],
        vec!["chrome-extension://GMHMGDAEINJAAJFEJDJIDGECLAEMMJB/"],
        vec!["chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/"], // 31 chars
        vec!["C:\\some\\manifest.json", "unlisted@example.invalid"],
        vec![], // no arguments at all
    ] {
        let output = host_command()
            .args(&args)
            .env(PIPE_ENV, unique_pipe("forbidden"))
            .spawn()
            .unwrap()
            .wait_with_output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3), "args: {args:?}");
        assert!(
            output.stdout.is_empty(),
            "forbidden caller must get no stdout for {args:?}"
        );
    }
}
