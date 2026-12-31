//! Real named-pipe integration tests (Windows only, same process, two threads).
#![cfg(windows)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use sot_bridge::{
    BridgeError, ClientMessage, Hello, HelloAck, HostMessage, Observation, PeerPolicy, PipeClient,
    PipeError, PipeHub, PipeServer, Reason, Status, StatusCode, VerifiedClient, read_frame,
    read_frame_or_eof, write_frame,
};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// File name of this integration-test binary, e.g. `pipe_roundtrip-<hash>.exe`.
fn test_exe_name() -> String {
    std::env::current_exe()
        .expect("current exe")
        .file_name()
        .expect("exe file name")
        .to_string_lossy()
        .into_owned()
}

/// Test policy accepting this test binary as the peer (both client and server).
fn test_peer_policy() -> PeerPolicy {
    PeerPolicy::allow([test_exe_name()])
}

fn recv_within<T: Send + 'static>(rx: &mpsc::Receiver<T>, what: &str) -> T {
    rx.recv_timeout(Duration::from_secs(5))
        .unwrap_or_else(|_| panic!("timed out waiting for {what}"))
}

/// Unique per-test pipe name (never reuses the production `StillOnTask.<SID>` name).
fn unique_pipe_name(tag: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!(
        r"\\.\pipe\StillOnTask.test.{tag}.{}.{nanos}.{n}",
        std::process::id()
    )
}

fn sample_observation(
    seq: u64,
    domain: Option<&str>,
    reason: Option<Reason>,
    focused: bool,
) -> Observation {
    Observation {
        v: 1,
        seq,
        ts_ms: 1_798_710_012_500 + seq,
        domain: domain.map(str::to_owned),
        reason,
        audible: domain.is_some(),
        focused,
    }
}

#[test]
fn hello_and_observations_roundtrip_over_named_pipe() {
    let name = unique_pipe_name("roundtrip");
    let server = PipeServer::bind(&name).expect("bind test pipe");

    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept client");

        // First frame: hello.
        let first = conn.recv_frame::<ClientMessage>().expect("read hello");
        let ClientMessage::Hello(hello) = first else {
            panic!("expected hello, got {first:?}");
        };
        assert_eq!(hello, Hello::new("0.1.0"));

        // Reply with the typed helper.
        conn.send_frame(&HostMessage::HelloAck(HelloAck::new("0.1.0")))
            .expect("send ack");

        // Two observations: one domain, one explicit-null reason.
        let obs1 = conn.recv_frame::<ClientMessage>().expect("read obs1");
        let obs2 = conn.recv_frame::<ClientMessage>().expect("read obs2");
        assert_eq!(
            obs1,
            ClientMessage::Observation(sample_observation(1, Some("example.com"), None, true))
        );
        assert_eq!(
            obs2,
            ClientMessage::Observation(sample_observation(2, None, Some(Reason::Incognito), true))
        );

        // Send a status frame for the second read to exercise both host variants.
        conn.send_frame(&HostMessage::Status(Status::new(StatusCode::HostError)))
            .expect("send status");
        // Dropping `conn` closes the server side of the pipe.
    });

    // A few milliseconds may pass between bind and connect; the pipe exists as
    // soon as `bind` returns, so a short timeout is plenty.
    let client = PipeClient::connect(&name, 500).expect("connect to test pipe");
    client
        .send_frame(&ClientMessage::Hello(Hello::new("0.1.0")))
        .expect("send hello");

    let ack = client.recv_frame::<HostMessage>().expect("read ack");
    assert_eq!(ack, HostMessage::HelloAck(HelloAck::new("0.1.0")));

    client
        .send_frame(&ClientMessage::Observation(sample_observation(
            1,
            Some("example.com"),
            None,
            true,
        )))
        .expect("send obs1");
    client
        .send_frame(&ClientMessage::Observation(sample_observation(
            2,
            None,
            Some(Reason::Incognito),
            true,
        )))
        .expect("send obs2");

    let status = client.recv_frame::<HostMessage>().expect("read status");
    assert_eq!(
        status,
        HostMessage::Status(Status::new(StatusCode::HostError))
    );

    server_thread.join().expect("server thread");
}

#[test]
fn pipe_handles_multiple_frames_and_max_size_payload() {
    let name = unique_pipe_name("large");
    let server = PipeServer::bind(&name).expect("bind test pipe");

    let server_thread = thread::spawn(move || {
        let mut conn = server.accept().expect("accept client");
        for expected in 0..3u8 {
            let frame = read_frame(&mut conn).expect("read raw frame");
            assert_eq!(frame[0], expected);
        }
        // Reply with a frame just under the cap (valid JSON would not fit, the
        // transport itself must not care about JSON).
        let payload = vec![b'x'; sot_bridge::MAX_FRAME_BYTES - 2];
        write_frame(&mut conn, &payload).expect("write large frame");
    });

    let mut client = PipeClient::connect(&name, 1000).expect("connect");
    for i in 0..3u8 {
        let payload = vec![i; 16];
        write_frame(&mut client, &payload).expect("write raw frame");
    }
    let reply = read_frame(&mut client).expect("read large reply");
    assert_eq!(reply.len(), sot_bridge::MAX_FRAME_BYTES - 2);
    assert!(reply.iter().all(|b| *b == b'x'));

    server_thread.join().expect("server thread");
}

#[test]
fn connecting_to_a_missing_pipe_is_unavailable_quickly() {
    let name = unique_pipe_name("missing");
    let started = Instant::now();
    match PipeClient::connect(&name, 200) {
        Err(PipeError::Unavailable) => {}
        other => panic!("expected Unavailable, got {other:?}"),
    }
    // ERROR_FILE_NOT_FOUND fails fast; at most the timeout plus scheduling slack.
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "took {:?}",
        started.elapsed()
    );
}

#[test]
fn first_instance_flag_rejects_a_second_server_on_the_same_name() {
    let name = unique_pipe_name("squat");
    let first = PipeServer::bind(&name).expect("first bind succeeds");
    match PipeServer::bind(&name) {
        Err(PipeError::AlreadyExists) => {}
        other => panic!("expected AlreadyExists, got {other:?}"),
    }
    // The failed second bind must not have disturbed the first instance.
    drop(first);
    // Once the first instance is gone the name can be bound again.
    let _rebound = PipeServer::bind(&name).expect("rebind after drop");
}

#[test]
fn oversized_length_header_never_allocates_payload_on_a_pipe() {
    let name = unique_pipe_name("oversize");
    let server = PipeServer::bind(&name).expect("bind test pipe");

    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept client");
        let err = conn.recv_frame::<ClientMessage>().unwrap_err();
        assert!(matches!(err, BridgeError::TooLarge { len } if len == 1_000_000));
    });

    let mut client = PipeClient::connect(&name, 500).expect("connect");
    // Raw header claiming a 1,000,000-byte payload; no payload follows.
    use std::io::Write;
    client.write_all(&1_000_000u32.to_le_bytes()).unwrap();
    client.flush().unwrap();

    server_thread.join().expect("server thread");
}

#[test]
fn second_client_times_out_while_the_only_instance_is_busy() {
    let name = unique_pipe_name("busy");
    let server = PipeServer::bind(&name).expect("bind test pipe");

    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept first client");
        let hello = conn.recv_frame::<ClientMessage>().expect("read hello");
        assert!(matches!(hello, ClientMessage::Hello(_)));
        // Keep the one instance busy longer than the second client's timeout.
        thread::sleep(Duration::from_millis(500));
    });

    let first = PipeClient::connect(&name, 500).expect("first client connects");
    first
        .send_frame(&ClientMessage::Hello(Hello::new("0.1.0")))
        .expect("send hello");

    let started = Instant::now();
    match PipeClient::connect(&name, 150) {
        Err(PipeError::Unavailable) => {}
        other => panic!("expected Unavailable while busy, got {other:?}"),
    }
    let elapsed = started.elapsed();
    assert!(
        elapsed >= Duration::from_millis(130),
        "should wait out the timeout, took {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(2),
        "should not overshoot the timeout, took {elapsed:?}"
    );

    server_thread.join().expect("server thread");
    drop(first);
}

#[test]
fn concurrent_reader_and_writer_share_one_endpoint() {
    use std::sync::Arc;

    let name = unique_pipe_name("full-duplex");
    let server = PipeServer::bind(&name).expect("bind test pipe");
    let server_thread = thread::spawn(move || {
        let conn = server.accept().expect("accept client");
        // Reply immediately (our writer is not blocked by a pending read).
        conn.send_frame(&HostMessage::HelloAck(HelloAck::new("0.1.0")))
            .expect("send ack");
        let hello = conn.recv_frame::<ClientMessage>().expect("read hello");
        assert_eq!(hello, ClientMessage::Hello(Hello::new("0.1.0")));
    });

    let client = Arc::new(PipeClient::connect(&name, 500).expect("connect"));
    let writer = Arc::clone(&client);
    let writer_thread = thread::spawn(move || {
        writer
            .send_frame(&ClientMessage::Hello(Hello::new("0.1.0")))
            .expect("send hello");
    });

    // The main thread is already blocked in a read on the shared endpoint while
    // the writer thread sends; this deadlocks with synchronous pipe handles.
    let ack = client.recv_frame::<HostMessage>().expect("read ack");
    assert_eq!(ack, HostMessage::HelloAck(HelloAck::new("0.1.0")));

    writer_thread.join().expect("writer thread");
    server_thread.join().expect("server thread");
}

#[test]
fn connect_succeeds_after_a_delayed_bind() {
    let name = unique_pipe_name("late");
    let name_for_thread = name.clone();

    let server_thread = thread::spawn(move || {
        thread::sleep(Duration::from_millis(120));
        let server = PipeServer::bind(&name_for_thread).expect("bind late");
        let conn = server.accept().expect("accept");
        // Prove the connection is live.
        let hello = conn.recv_frame::<ClientMessage>().expect("recv hello");
        assert!(matches!(hello, ClientMessage::Hello(_)));
    });

    // First attempt happens before the server exists -> ERROR_FILE_NOT_FOUND ->
    // Unavailable (the host reports app_not_running; the extension retries).
    match PipeClient::connect(&name, 500) {
        Err(PipeError::Unavailable) => {}
        other => panic!("expected Unavailable before server exists, got {other:?}"),
    }

    // Wait for the server, then a fresh connect succeeds.
    thread::sleep(Duration::from_millis(200));
    let client = PipeClient::connect(&name, 500).expect("connect after late bind");
    client
        .send_frame(&ClientMessage::Hello(Hello::new("0.1.0")))
        .expect("send hello");

    server_thread.join().expect("server thread");
}

#[test]
fn hub_serves_two_concurrent_clients_with_echo() {
    let name = unique_pipe_name("hub-concurrent");
    let hub = Arc::new(PipeHub::bind_with_policy(&name, test_peer_policy()).expect("bind hub"));
    let server_hub = Arc::clone(&hub);
    let (accepted_tx, accepted_rx) = mpsc::channel();
    let hub_thread = thread::spawn(move || {
        let mut workers = Vec::new();
        for _ in 0..2 {
            let client = server_hub.accept().expect("accept client");
            accepted_tx.send(()).unwrap();
            workers.push(thread::spawn(move || {
                loop {
                    let mut reader = &client;
                    let Ok(payload) = read_frame_or_eof(&mut reader) else {
                        break;
                    };
                    let Some(payload) = payload else {
                        break;
                    };
                    let mut writer = &client;
                    write_frame(&mut writer, &payload).expect("echo frame");
                }
            }));
        }
        for worker in workers {
            worker.join().expect("echo worker");
        }
    });

    // First client connects, is accepted, and stays open.
    let first = PipeClient::connect_verified_with_policy(&name, 1500, &test_peer_policy())
        .expect("first client");
    recv_within(&accepted_rx, "first accept");
    let hello = ClientMessage::Hello(Hello::new("0.1.0"));
    first.send_frame(&hello).expect("send first frame");
    assert_eq!(
        first.recv_frame::<ClientMessage>().expect("first echo"),
        hello
    );

    // Second client connects while the first is still connected: this only
    // works because the hub created the next listening instance right away.
    let second = PipeClient::connect_verified_with_policy(&name, 1500, &test_peer_policy())
        .expect("second client");
    recv_within(&accepted_rx, "second accept");
    let obs = ClientMessage::Observation(sample_observation(1, Some("example.com"), None, true));
    second.send_frame(&obs).expect("send second frame");
    assert_eq!(
        second.recv_frame::<ClientMessage>().expect("second echo"),
        obs
    );

    // The first connection is still alive and independent of the second.
    let status = HostMessage::Status(Status::new(StatusCode::HostError));
    first.send_frame(&status).expect("send status frame");
    assert_eq!(
        first.recv_frame::<HostMessage>().expect("status echo"),
        status
    );

    drop(first);
    drop(second);
    hub_thread.join().expect("hub thread");
}

#[test]
fn hub_rejects_wrong_client_image_and_keeps_serving() {
    let name = unique_pipe_name("hub-wrong-client");
    // Production policy: only `stillontask-nm.exe` (this test binary differs).
    let hub = Arc::new(PipeHub::bind(&name).expect("bind with production policy"));
    assert_ne!(
        test_exe_name().to_ascii_lowercase(),
        "stillontask-nm.exe",
        "test must run under a different image name"
    );

    for attempt in 0..2 {
        let accept_hub = Arc::clone(&hub);
        let accept_thread = thread::spawn(move || accept_hub.accept());
        let client = PipeClient::connect(&name, 1500).expect("connect");
        match accept_thread.join().expect("accept thread") {
            Err(PipeError::PeerRejected) => {}
            Ok(_) => panic!("attempt {attempt}: test binary must not pass the client policy"),
            Err(other) => panic!("attempt {attempt}: expected PeerRejected, got {other:?}"),
        }
        // The hub closed the rejected connection. The second iteration proves
        // the hub created its next listening instance and keeps serving.
        let mut reader = &client;
        match read_frame_or_eof(&mut reader) {
            Ok(None) => {}
            other => {
                panic!("attempt {attempt}: rejected connection should be closed, got {other:?}")
            }
        }
    }
}

#[test]
fn verified_client_rejects_unlisted_server_and_accepts_allowed_name() {
    let name = unique_pipe_name("client-verify");
    // Server side accepts the test image so connections reach the worker.
    let hub = Arc::new(PipeHub::bind_with_policy(&name, test_peer_policy()).expect("bind hub"));
    let (accepted_tx, accepted_rx) = mpsc::channel();
    let server_hub = Arc::clone(&hub);
    let server_thread = thread::spawn(move || {
        let mut workers = Vec::new();
        for _ in 0..2 {
            let client = server_hub.accept().expect("accept");
            accepted_tx.send(()).unwrap();
            workers.push(thread::spawn(move || {
                // The rejected client sends nothing and closes: read gets EOF.
                if let Ok(message) = client.recv_frame::<ClientMessage>() {
                    assert_eq!(message, ClientMessage::Hello(Hello::new("0.1.0")));
                    client
                        .send_frame(&HostMessage::HelloAck(HelloAck::new("0.1.0")))
                        .expect("send ack");
                }
            }));
        }
        for worker in workers {
            worker.join().expect("worker");
        }
    });

    assert_ne!(
        test_exe_name().to_ascii_lowercase(),
        "stillontask.exe",
        "test must run under a different image name"
    );
    // Production client policy expects `stillontask.exe`: the test server is rejected.
    match PipeClient::connect_verified(&name, 1500) {
        Err(PipeError::PeerRejected) => {}
        other => panic!("expected PeerRejected under production policy, got {other:?}"),
    }
    recv_within(&accepted_rx, "accept rejected client");

    // With a policy that allows the test image name, verification succeeds.
    let client = PipeClient::connect_verified_with_policy(&name, 1500, &test_peer_policy())
        .expect("verified connect");
    recv_within(&accepted_rx, "accept verified client");
    client
        .send_frame(&ClientMessage::Hello(Hello::new("0.1.0")))
        .expect("send hello");
    assert_eq!(
        client.recv_frame::<HostMessage>().expect("read ack"),
        HostMessage::HelloAck(HelloAck::new("0.1.0"))
    );
    drop(client);
    server_thread.join().expect("server thread");
}

#[test]
fn hub_bind_fails_closed_when_the_name_is_squatted() {
    let name = unique_pipe_name("hub-squat");
    let squatter = PipeServer::bind(&name).expect("squatting server");
    match PipeHub::bind(&name) {
        Err(PipeError::AlreadyExists) => {}
        other => panic!("expected AlreadyExists, got {other:?}"),
    }
    match PipeHub::bind_with_policy(&name, test_peer_policy()) {
        Err(PipeError::AlreadyExists) => {}
        other => panic!("expected AlreadyExists, got {other:?}"),
    }
    drop(squatter);
    let hub =
        PipeHub::bind_with_policy(&name, test_peer_policy()).expect("bind after squatter exits");
    drop(hub);
    // Dropping the hub releases the name for a fresh bind.
    let _rebound =
        PipeHub::bind_with_policy(&name, test_peer_policy()).expect("rebind after hub drop");
}

#[test]
fn hub_is_send_and_stop_unblocks_accept() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<PipeHub>();
    assert_send_sync::<VerifiedClient>();

    let name = unique_pipe_name("hub-stop");
    let hub = Arc::new(PipeHub::bind_with_policy(&name, test_peer_policy()).expect("bind"));
    let (started_tx, started_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let accept_hub = Arc::clone(&hub);
    let accept_thread = thread::spawn(move || {
        started_tx.send(()).unwrap();
        let _ = done_tx.send(accept_hub.accept());
    });
    recv_within(&started_rx, "accept thread start");
    // Give the thread a moment to enter the blocking connect. `stop` works
    // whether or not it has, so this only makes exercising the cancel path likely.
    thread::sleep(Duration::from_millis(50));
    hub.stop();

    match recv_within(&done_rx, "accept to return after stop") {
        Err(PipeError::Closed) => {}
        Ok(_) => panic!("accept must not return a client after stop"),
        Err(other) => panic!("expected Closed, got {other:?}"),
    }
    accept_thread.join().expect("accept thread");

    // The stopped hub released its listening instance: the name is free again.
    let _rebound = PipeHub::bind_with_policy(&name, test_peer_policy()).expect("rebind after stop");
    drop(hub);
}
