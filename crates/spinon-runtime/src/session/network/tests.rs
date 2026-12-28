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
        super::transport::send(client, request, None, |part| {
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
                Part::Ready | Part::Failure => panic!("예상하지 않은 전송 실패"),
            }
            true
        })
        .await
        .unwrap();
    });
    server.join().unwrap();
    assert!(ended);
}

#[test]
fn streaming_only_accepts_post_without_initial_bytes() {
    let url = origin("https://example.org").unwrap();
    let accepts = |method: &str, stream: serde_json::Value, bytes: &[u8]| {
        let meta = json!({"url":url.as_str(),"method":method,"stream":stream,"headers":{}});
        parse(&url, meta.to_string().as_bytes(), bytes).is_some()
    };
    assert!(accepts("POST", json!(true), b""));
    assert!(!accepts("GET", json!(true), b""));
    assert!(!accepts("POST", json!("true"), b""));
    assert!(!accepts("POST", json!(true), b"a"));
}

#[test]
fn one_upload_frame_per_demand_until_explicit_end() {
    use super::{Queue, upload::Upload};
    use http_body::Body;
    use std::pin::Pin;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use std::task::{Context, Waker};

    let seen = Arc::new(AtomicUsize::new(0));
    let count = seen.clone();
    let (tx, mut rx) = Upload::pair(move || {
        count.fetch_add(1, Ordering::Relaxed);
        true
    });
    let mut queue = Queue::default();
    queue.uploads.insert(1, tx);
    let mut cx = Context::from_waker(Waker::noop());
    let mut next = || Pin::new(&mut rx).poll_frame(&mut cx);
    assert!(!queue.supply(1, false, b"a"));
    assert!(next().is_pending() && next().is_pending());
    assert_eq!(seen.load(Ordering::Relaxed), 1);
    let grant = |q: &mut Queue| q.uploads.get_mut(&1).unwrap().request();
    assert!(grant(&mut queue));
    assert!(!grant(&mut queue));
    assert!(!queue.supply(1, true, b"x"));
    assert!(!queue.supply(1, false, &vec![0; BODY_LIMIT + 1]));
    assert!(queue.supply(1, false, &vec![1; BODY_LIMIT]));
    assert!(!queue.supply(1, true, b""));
    let std::task::Poll::Ready(Some(Ok(frame))) = next() else {
        panic!("송신 누락")
    };
    assert_eq!(frame.data_ref().unwrap().len(), BODY_LIMIT);
    for _ in 1..4096 {
        assert!(next().is_pending());
        assert!(grant(&mut queue));
        assert!(!queue.supply(1, false, b"x"));
        assert!(queue.supply(1, false, b""));
        assert!(matches!(next(), std::task::Poll::Ready(Some(Ok(_)))));
    }
    assert!(next().is_pending());
    assert!(grant(&mut queue));
    assert!(!queue.supply(1, false, b""));
    assert!(queue.supply(1, true, b""));
    assert!(!queue.supply(1, true, b""));
    assert!(matches!(next(), std::task::Poll::Ready(None)));
    assert!(queue.uploads.is_empty());
    assert!(rx.is_end_stream());
}

#[test]
fn cancelling_a_waiting_sender_is_not_eof() {
    use super::{Queue, upload::Upload};
    use http_body::Body;
    use std::pin::Pin;
    use std::task::{Context, Poll, Waker};
    let mut q = Queue::default();
    let mut cx = Context::from_waker(Waker::noop());
    for id in 1..=2 {
        let (tx, mut rx) = Upload::pair(|| true);
        q.uploads.insert(id, tx);
        assert!(Pin::new(&mut rx).poll_frame(&mut cx).is_pending());
        if id == 1 {
            q.cancel(id)
        } else {
            q.stop()
        }
        assert!(matches!(
            Pin::new(&mut rx).poll_frame(&mut cx),
            Poll::Ready(Some(Err(_)))
        ));
        assert!(!rx.is_end_stream());
        assert!(!q.supply(id, true, b""));
    }
}

#[test]
fn png_check_rejects_bad_input_before_publication() {
    let png = include_bytes!("../../../../../tests/fixtures/resources/c14-1-png-basic.png");
    let validate = |bytes: &[u8]| unsafe { super::validate_png(bytes.as_ptr(), bytes.len()) };
    assert_eq!(validate(png), 0);
    assert_eq!(unsafe { super::validate_png(std::ptr::null(), 80) }, -1);
    for end in [0, 32, 33, png.len() - 2] {
        assert_eq!(validate(&png[..end]), -1);
    }
    for offset in [0, 12, 16, 20, 24, 25, 28, 29, png.len() - 1] {
        let mut invalid = png.to_vec();
        invalid[offset] ^= 128;
        assert_eq!(validate(&invalid), -1);
    }
    let mut oversized = png.to_vec();
    oversized.resize(262_145, 0);
    assert_eq!(validate(&oversized), -1);
}

#[test]
fn remote_png_must_end_at_last_scanline() {
    use super::png_rows;
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;

    let chunks = |rows: &[u8], extra: &[u8]| {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(rows).unwrap();
        let mut compressed = encoder.finish().unwrap();
        compressed.extend_from_slice(extra);
        // 행 검사만 분리한다. 실제 PNG의 CRC는 앞뒤 단계에서 대조한다.
        let mut bytes = Vec::new();
        for piece in compressed.chunks(3) {
            bytes.extend_from_slice(&(piece.len() as u32).to_be_bytes());
            bytes.extend_from_slice(b"IDAT");
            bytes.extend_from_slice(piece);
            bytes.extend_from_slice(&[0; 4]);
        }
        bytes.extend_from_slice(b"\0\0\0\0IEND\0\0\0\0");
        bytes
    };
    let rows = [0, 1, 2, 3, 4, 5, 6, 7];
    let valid = chunks(&rows, &[]);
    assert!(png_rows(&valid, 4, 2));
    for n in 0..valid.len() {
        assert!(!png_rows(&valid[..n], 4, 2));
    }
    assert!(!png_rows(&valid, 4, 1));
    assert!(!png_rows(&valid, 4, 3));
    assert!(!png_rows(&chunks(&rows, &[1]), 4, 2));
    assert!(!png_rows(&chunks(&[5; 8], &[]), 4, 2));
    assert!(!png_rows(&chunks(&[0; 9], &[]), 4, 2));
}

#[test]
fn weighted_network_replies_wait_for_resume_then_share_the_timer_slot() {
    let scheduler = TaskScheduler::weighted_frames();
    let due = Instant::now();
    scheduler.set_timers_paused(true);
    lock(&scheduler.state)
        .network
        .replies
        .push_back(super::Reply {
            ready: due,
            id: 3,
            data: super::Part::Failure,
        });
    let (reply, _) = std::sync::mpsc::sync_channel(1);
    let cmd = crate::session::Command::Dispatch {
        sequence: 1,
        trace_cookie: 0,
        caller_thread_id: 0,
        reply,
        target: crate::session::DispatchTarget::External(5),
    };
    assert!(
        scheduler
            .try_enqueue(crate::TaskPriority::Background, cmd, 0, 0)
            .is_ok()
    );
    assert!(matches!(
        scheduler.receive(Some(due)),
        Some(ReadyTask::Command(_))
    ));
    scheduler.set_timers_paused(false);
    assert!(matches!(scheduler.receive(Some(due)), Some(ReadyTask::Network(reply)) if reply.id==3));
    let stats: serde_json::Value = serde_json::from_str(&scheduler.try_report().unwrap()).unwrap();
    assert_eq!(stats["selected"]["network"], 1);
    assert_eq!(stats["depth"], serde_json::json!([0, 0, 0]));
    assert!(matches!(
        scheduler.receive(Some(due)),
        Some(ReadyTask::Timer)
    ));
}
