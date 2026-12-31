//! Real named-pipe integration tests (Windows only, same process, two threads).
#![cfg(windows)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use sot_bridge::{
    BridgeError, ClientMessage, Hello, HelloAck, HostMessage, Observation, PipeClient, PipeError,
    PipeServer, Reason, Status, StatusCode, read_frame, write_frame,
};

static COUNTER: AtomicU32 = AtomicU32::new(0);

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
