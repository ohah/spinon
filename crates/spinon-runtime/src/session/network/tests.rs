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
            data: None,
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
