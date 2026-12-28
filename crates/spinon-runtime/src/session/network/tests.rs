use super::transport::{BODY_LIMIT, META_LIMIT, origin, parse};
use crate::session::lock;
use crate::session::scheduler::{ReadyTask, TaskScheduler};
use serde_json::json;
use std::time::{Duration, Instant};

#[test]
fn origins_are_canonical_and_plaintext_requires_a_local_port() {
    assert!(origin("https://example.org").is_some());
    assert!(origin("http://127.0.0.1:12345").is_some());
    for bad in [
        "file:///x",
        "http://example.org",
        "https://user@example.org",
        "https://example.org/a",
        "https://example.org:443",
        "https://example.org#end",
        "http://127.0.0.1:0",
        "http://127.0.0.1",
        "http://127.0.0.2:1000",
        "http://localhost:8080",
    ] {
        assert!(origin(bad).is_none(), "{bad}");
    }
}

#[test]
fn native_validation_does_not_depend_on_the_js_checks() {
    let allowed = origin("https://example.org").unwrap();
    let accepts = |url: &str, method: &str, headers: serde_json::Value, body: &[u8]| {
        let meta = json!({"url":url,"method":method,"headers":headers});
        parse(&allowed, meta.to_string().as_bytes(), body).is_some()
    };
    let address = "https://example.org/next?x=1#flag";
    assert!(accepts(address, "GET", json!({"accept":"text/plain"}), &[]));
    assert!(accepts(address, "HEAD", json!({}), &[]));
    assert!(accepts(address, "POST", json!({}), &vec![1; BODY_LIMIT]));
    assert!(!accepts(
        address,
        "POST",
        json!({}),
        &vec![1; BODY_LIMIT + 1]
    ));
    assert!(!accepts(address, "GET", json!({}), b"x"));
    assert!(!accepts(address, "DELETE", json!({}), &[]));
    for bad in [
        "blob:https://example.org/id",
        "https://example.org.evil/a",
        "https://example.org:8443",
        "https://u@example.org",
        "http://example.org",
    ] {
        assert!(!accepts(bad, "GET", json!({}), &[]));
    }
    for bad in [
        json!({"cookie":"a"}),
        json!({"authorization":"b"}),
        json!({"accept":"a\r\nb"}),
        json!({"host":"x"}),
    ] {
        assert!(!accepts(address, "GET", bad, &[]));
    }
    assert!(parse(&allowed, &vec![0; META_LIMIT + 1], &[]).is_none());
}

#[test]
fn replies_wait_while_paused_and_cancellation_removes_queued_results() {
    let scheduler = TaskScheduler::new();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let insert = |id| {
        let mut state = lock(&scheduler.state);
        state.network.replies.push_back(super::Reply {
            ready: Instant::now(),
            id,
            data: super::Part::Failure,
        });
        state.network.active.insert(
            id,
            runtime.spawn(std::future::pending::<()>()).abort_handle(),
        );
    };
    scheduler.set_timers_paused(true);
    insert(1);
    insert(2);
    lock(&scheduler.state).network.cancel(1);
    std::thread::scope(|scope| {
        let (tx, rx) = std::sync::mpsc::channel();
        let scheduler = &scheduler;
        scope.spawn(move || {
            let Some(ReadyTask::Network(reply)) = scheduler.receive(None) else {
                panic!("결과 누락")
            };
            tx.send(reply.id).unwrap();
        });
        let early = rx.recv_timeout(Duration::from_millis(20));
        scheduler.set_timers_paused(false);
        assert!(early.is_err());
        assert_eq!(rx.recv_timeout(Duration::from_secs(1)), Ok(2));
    });
    insert(3);
    scheduler.stop();
    let state = lock(&scheduler.state);
    assert!(state.network.active.is_empty());
    assert!(state.network.replies.is_empty());
}

#[test]
fn pending_bytes_coalesce_by_id_and_slot_survives_until_the_terminal_event() {
    use super::{Part, Queue};
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let mut queue = Queue::default();
    let activate = |queue: &mut Queue, id| {
        queue.active.insert(
            id,
            runtime.spawn(std::future::pending::<()>()).abort_handle(),
        );
    };
    activate(&mut queue, 1);
    activate(&mut queue, 2);
    assert!(!queue.publish(3, Part::Failure));
    for id in 1..=2 {
        assert!(queue.publish(
            id,
            Part::Headers {
                meta: vec![1],
                empty: false
            }
        ));
        assert!(!queue.take().unwrap().data.terminal());
        assert!(queue.active.contains_key(&id));
    }
    for i in 0..4096 {
        assert!(queue.publish(1, Part::Bytes(vec![(i % 251) as u8])));
        assert!(queue.publish(2, Part::Bytes(vec![11])));
    }
    assert_eq!(queue.replies.len(), 2);
    assert!(queue.publish(1, Part::End));
    assert!(queue.publish(2, Part::Failure));
    queue.cancel(2);
    assert!(!queue.publish(2, Part::End));
    let Part::Bytes(bytes) = queue.take().unwrap().data else {
        panic!("바이트 누락")
    };
    assert_eq!(
        bytes,
        (0..4096).map(|i| (i % 251) as u8).collect::<Vec<_>>()
    );
    assert!(queue.active.contains_key(&1));
    assert!(matches!(queue.take().unwrap().data, Part::End));
    assert!(queue.active.is_empty());
    assert!(queue.replies.is_empty());
    activate(&mut queue, 3);
    assert!(queue.publish(
        3,
        Part::Headers {
            meta: vec![2],
            empty: true
        }
    ));
    assert!(queue.take().unwrap().data.terminal());
    assert!(queue.active.is_empty());
}

#[test]
fn server_waits_for_reader_before_finishing_the_body() {
    use super::Part;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = std::sync::mpsc::channel();
    let server = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut request = [0; 2048];
        assert_ne!(socket.read(&mut request).unwrap(), 0);
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nab")
            .unwrap();
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        socket.write_all(b"cd").unwrap();
    });
    let meta = json!({"method":"GET","url":address,"headers":{}});
    let request = parse(&origin(&address).unwrap(), meta.to_string().as_bytes(), &[]).unwrap();
    let mut seen = Vec::new();
    let mut started = false;
    let mut ended = false;
    let runner = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runner.block_on(async {
        let client = super::transport::client().unwrap();
        super::transport::send(client, request, |part| {
            match part {
                Part::Headers { meta, empty } => {
                    assert!(!started && !empty);
                    assert_eq!(
                        serde_json::from_slice::<serde_json::Value>(&meta).unwrap()["status"],
                        200
                    );
                    started = true;
                }
                Part::Bytes(bytes) => {
                    assert!(started && !ended);
                    seen.extend_from_slice(&bytes);
                    if seen == b"ab" {
                        tx.send(()).unwrap();
                    }
                }
                Part::End => {
                    assert_eq!(seen, b"abcd");
                    ended = true;
                }
                Part::Failure => panic!("예상하지 않은 전송 실패"),
            }
            true
        })
        .await
        .unwrap();
    });
    server.join().unwrap();
    assert!(ended);
}
