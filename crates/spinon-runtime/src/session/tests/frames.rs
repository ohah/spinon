use super::{FakeV8Runtime, RuntimeSession, TaskPriority, eval, new_session, wait_until_active};
use crate::host::{DocumentBatchOperation, HostDocumentBridge};
use crate::session::{ERR_ARGUMENT, ERR_CLOSED, ERR_QUEUE_FULL, OK, SpinonV8Runtime};
use crate::v8::TransitionMessage;
use spinon_core::HostNodeKind;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[unsafe(no_mangle)]
pub extern "C" fn spinon_v8_runtime_enable_frames(_: *mut SpinonV8Runtime) -> i32 {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn spinon_v8_runtime_has_frames(_: *mut SpinonV8Runtime) -> i32 {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn spinon_v8_runtime_observes_layout(_: *mut SpinonV8Runtime) -> i32 {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn spinon_v8_runtime_run_frame(
    runtime: *mut SpinonV8Runtime,
    age_us: u64,
    transitions: *const TransitionMessage,
    transition_count: usize,
) -> i32 {
    let runtime = unsafe { &*runtime.cast::<FakeV8Runtime>() };
    let mut order = runtime.operation_order.lock().unwrap();
    for index in 0..transition_count {
        let event = unsafe { &*transitions.add(index) };
        let property =
            unsafe { std::slice::from_raw_parts(event.property.cast(), event.property_length) };
        let property = std::str::from_utf8(property).unwrap();
        let name = ["run", "start", "end", "cancel"][usize::from(event.kind)];
        let (node, place, elapsed) = (event.node, event.place, event.elapsed);
        order.push(format!("{name}:{node}:{place}:{property}:{elapsed}"));
    }
    order.push(format!("frame:{age_us}"));
    -1
}

fn first_div(doc: &HostDocumentBridge) -> i32 {
    let snapshot = doc.snapshot();
    let mut nodes = 1..=doc.node_count() as i32;
    nodes
        .find(|&id| {
            let kind = snapshot.node(doc.handle(id).unwrap()).unwrap().kind();
            matches!(kind, HostNodeKind::Element(element) if element.local_name() == "div")
        })
        .unwrap()
}

/// 실제 V8처럼 소유 스레드에서 세션의 문서를 바꿉니다.
pub(super) fn set_first_div_class(document: usize, class: &[u8]) {
    let document = unsafe { &mut *(document as *mut HostDocumentBridge) };
    let value = std::str::from_utf8(class).unwrap();
    let node = first_div(document);
    document
        .commit_renderer(&[DocumentBatchOperation::SetAttribute {
            node,
            name: "class".into(),
            value: value.encode_utf16().collect(),
        }])
        .unwrap();
}

fn with_frames() -> Arc<RuntimeSession> {
    Arc::new(RuntimeSession::new_with_animation_frames().unwrap().0)
}

fn blocked(session: &Arc<RuntimeSession>) -> thread::JoinHandle<()> {
    let runtime = session.clone();
    let worker = thread::spawn(move || {
        eval(&runtime, "hang");
    });
    wait_until_active(session);
    worker
}

#[test]
fn only_frame_sessions_accept_signals_and_only_after_activation() {
    let basic = new_session();
    assert_eq!(basic.set_frame_epoch(1), ERR_ARGUMENT);
    assert_eq!(basic.try_submit_frame(1, 1, 0), ERR_ARGUMENT);
    let session = with_frames();
    assert_eq!(session.try_submit_frame(0, 1, 0), ERR_ARGUMENT);
    assert_eq!(session.set_frame_epoch(1), OK);
    assert_eq!(session.try_submit_frame(1, 0, 0), ERR_ARGUMENT);
    let mut guard = session.control.lock().unwrap();
    assert_eq!(session.try_submit_frame(1, 1, 0), ERR_QUEUE_FULL);
    guard.closing = true;
    drop(guard);
    assert_eq!(session.set_frame_epoch(2), ERR_CLOSED);
    assert_eq!(session.try_submit_frame(1, 1, 0), ERR_CLOSED);
    session.control.lock().unwrap().closing = false;
    let held = session.scheduler.state.lock().unwrap();
    assert_eq!(session.try_submit_frame(1, 1, 0), ERR_QUEUE_FULL);
    drop(held);
    session.shutdown().unwrap();
    assert_eq!(session.set_frame_epoch(2), ERR_CLOSED);
    assert_eq!(session.try_submit_frame(1, 1, 0), ERR_CLOSED);
    // 잠금 경합 두 건과 종료 후 거절은 신호를 검사한 횟수에 더하지 않는다.
    let counts: serde_json::Value =
        serde_json::from_str(&session.try_scheduler_report().unwrap()).unwrap();
    assert_eq!(
        counts["frameSignals"],
        serde_json::json!({
            "accepted":0, "replaced":0, "discarded":0, "rejected":2, "pending":0
        })
    );
    assert_eq!(counts["stopped"], true);
}

#[test]
fn pause_discards_waiting_signal_and_rejects_old_epoch_after_resume() {
    let session = with_frames();
    let running = blocked(&session);
    assert_eq!(session.set_frame_epoch(7), OK);
    assert_eq!(session.try_submit_frame(7, 3, 0), OK);
    assert_eq!(session.set_frame_epoch(0), OK);
    assert_eq!(session.set_frame_epoch(0), OK);
    assert_eq!(session.try_submit_frame(7, 4, 0), ERR_ARGUMENT);
    assert_eq!(session.set_frame_epoch(7), ERR_ARGUMENT);
    assert_eq!(session.set_frame_epoch(8), OK);
    assert_eq!(session.try_submit_frame(7, 5, 0), ERR_ARGUMENT);
    assert_eq!(session.cancel(), OK);
    running.join().unwrap();
    assert!(
        !session
            .eval("after", TaskPriority::Background)
            .report
            .contains("frame_failures")
    );
}

#[test]
fn waiting_frames_keep_latest_signal_and_input_precedes_frame() {
    let session = with_frames();
    let running = blocked(&session);
    assert_eq!(session.set_frame_epoch(1), OK);
    assert_eq!(session.try_submit_frame(1, 2, 0), OK);
    assert_eq!(session.try_submit_frame(1, 3, 900_000), OK);
    assert_eq!(session.set_frame_epoch(1), OK);
    assert_eq!(session.try_submit_frame(1, 3, 100), ERR_ARGUMENT);
    assert_eq!(session.try_submit_frame(1, 1, 100), ERR_ARGUMENT);
    let caller = session.clone();
    let input = thread::spawn(move || caller.dispatch(17, TaskPriority::UserBlocking));
    super::wait_for_queue_len(&session, 1);
    assert_eq!(session.cancel(), OK);
    running.join().unwrap();
    assert!(!input.join().unwrap().report.contains("frame_failures"));
    let result = session.eval("after", TaskPriority::Background);
    assert_eq!(result.status, OK);
    assert!(result.report.contains("frame_failures=1 frame_status=-4"));
    assert!(!result.report.contains("timer_failures="));
    assert!(!eval(&session, "again").report.contains("frame_failures"));
    let control = session.control.lock().unwrap();
    let runtime = unsafe { &*(control.runtime.unwrap() as *const FakeV8Runtime) };
    let log = runtime.operation_order.lock().unwrap();
    assert_eq!(log[0], "dispatch:17");
    assert!(
        log[1]
            .strip_prefix("frame:")
            .unwrap()
            .parse::<u64>()
            .unwrap()
            >= 900_000
    );
}

#[test]
fn replacing_frame_before_worker_resumes_keeps_its_position() {
    for session in [
        with_frames(),
        Arc::new(
            RuntimeSession::new_with_weighted_animation_frames()
                .unwrap()
                .0,
        ),
    ] {
        let running = blocked(&session);
        assert_eq!(session.set_frame_epoch(1), OK);
        let queue = |script: &'static str, depth| {
            let caller = session.clone();
            let handle = thread::spawn(move || eval(&caller, script));
            super::wait_for_queue_len(&session, depth);
            handle
        };
        let before = queue("before", 1);
        assert_eq!(session.try_submit_frame(1, 1, u64::MAX), OK);
        let after = queue("after", 2);
        assert_eq!(session.try_submit_frame(1, 2, 900_000), OK);
        assert_eq!(session.cancel(), OK);
        running.join().unwrap();
        let before = before.join().unwrap();
        let after = after.join().unwrap();
        let again = eval(&session, "again");
        assert_eq!((before.status, after.status, again.status), (OK, OK, OK));
        assert!(!before.report.contains("frame_failures"));
        assert!(after.report.contains("frame_failures=1 frame_status=-4"));
        assert!(!again.report.contains("frame_failures"));

        {
            let control = session.control.lock().unwrap();
            let runtime = unsafe { &*(control.runtime.unwrap() as *const FakeV8Runtime) };
            let log = runtime.operation_order.lock().unwrap();
            assert_eq!(log.len(), 4);
            assert_eq!(log[0], "eval:before");
            let age = log[1]
                .strip_prefix("frame:")
                .unwrap()
                .parse::<u64>()
                .unwrap();
            assert!((900_000..u64::MAX).contains(&age));
            assert_eq!(log[2..], ["eval:after", "eval:again"]);
        }
        session.shutdown().unwrap();
        let stats: serde_json::Value =
            serde_json::from_str(&session.scheduler.try_report().unwrap()).unwrap();
        assert_eq!(stats["selected"]["frame"], 1);
        assert_eq!(stats["depth"], serde_json::json!([0, 0, 0]));
    }
}

#[test]
fn frame_notifications_stop_at_idle_and_restart_only_for_live_requests() {
    let session = with_frames();
    let running = blocked(&session);
    let (tx, rx) = std::sync::mpsc::channel();
    let weak = Arc::downgrade(&session);
    let notify = Arc::new(move |epoch| {
        let session = weak.upgrade().unwrap();
        assert!(session.scheduler.state.try_lock().is_ok());
        assert!(session.control.try_lock().is_ok());
        tx.send(epoch).unwrap();
    });
    assert_eq!(session.register_frame_wakeup(notify), OK);
    let register = || session.register_frame_wakeup(Arc::new(|_| {}));
    assert_eq!(register(), ERR_ARGUMENT);
    let requests = |active| session.scheduler.update_frame_requests(active, false);
    requests(true);
    requests(false);
    assert_eq!(session.set_frame_epoch(1), OK);
    assert!(rx.try_recv().is_err());
    requests(true);
    requests(true);
    assert_eq!(session.set_frame_epoch(1), OK);
    assert_eq!(rx.try_recv(), Ok(1));
    assert!(rx.try_recv().is_err());
    assert_eq!(session.try_submit_frame(1, 5, 0), OK);
    requests(true);
    assert_eq!(session.set_frame_epoch(0), OK);
    assert_eq!(session.set_frame_epoch(2), OK);
    assert_eq!(rx.try_recv(), Ok(2));
    assert!(rx.try_recv().is_err());
    assert_eq!(session.try_submit_frame(1, 6, 0), ERR_ARGUMENT);
    requests(false);
    assert_eq!(session.set_frame_epoch(0), OK);
    assert_eq!(session.set_frame_epoch(3), OK);
    assert!(rx.try_recv().is_err());
    assert_eq!(session.cancel(), OK);
    running.join().unwrap();
    session.shutdown().unwrap();
    assert_eq!(register(), ERR_CLOSED);
    requests(true);
    assert!(rx.try_recv().is_err());
}

#[test]
fn layout_observers_wait_for_submission_and_coalesce_while_inactive() {
    let session = with_frames();
    let running = blocked(&session);
    let (tx, rx) = std::sync::mpsc::channel();
    let weak = Arc::downgrade(&session);
    assert_eq!(
        session.register_frame_wakeup(Arc::new(move |epoch| {
            assert!(weak.upgrade().unwrap().scheduler.state.try_lock().is_ok());
            tx.send(epoch).unwrap();
        })),
        OK
    );
    let watch = |active| session.scheduler.update_frame_requests(false, active);
    assert_eq!(session.set_frame_epoch(1), OK);
    session.notify_layout_submitted();
    watch(true);
    assert!(rx.try_recv().is_err());
    session.notify_layout_submitted();
    session.notify_layout_submitted();
    watch(true);
    assert_eq!(rx.try_recv(), Ok(1));
    assert!(rx.try_recv().is_err());
    assert_eq!(session.try_submit_frame(1, 1, 0), OK);
    session
        .scheduler
        .state
        .lock()
        .unwrap()
        .frames
        .as_mut()
        .unwrap()
        .take()
        .unwrap();
    watch(true);
    assert!(rx.try_recv().is_err());
    assert_eq!(session.set_frame_epoch(0), OK);
    session.notify_layout_submitted();
    assert!(rx.try_recv().is_err());
    assert_eq!(session.set_frame_epoch(2), OK);
    assert_eq!(rx.try_recv(), Ok(2));
    watch(false);
    session.notify_layout_submitted();
    assert_eq!(session.set_frame_epoch(0), OK);
    assert_eq!(session.set_frame_epoch(3), OK);
    assert!(rx.try_recv().is_err());
    assert_eq!(session.cancel(), OK);
    running.join().unwrap();
    session.shutdown().unwrap();
    session.notify_layout_submitted();
    assert!(rx.try_recv().is_err());
}

#[test]
fn weighted_frames_keep_only_the_last_pulse_and_get_a_visible_slot() {
    let (session, report) = RuntimeSession::new_with_weighted_animation_frames().unwrap();
    assert!(report.contains("queue_policy=weighted-8-4-1-fifo"));
    let session = Arc::new(session);
    // 일반 등급으로 시작한 차단 작업이 순환 위치를 9로 옮긴다.
    let running = blocked(&session);
    assert_eq!(session.set_frame_epoch(1), OK);
    assert_eq!(session.try_submit_frame(1, 1, 0), OK);
    assert_eq!(session.try_submit_frame(1, 2, 900_000), OK);
    let caller = session.clone();
    let input = thread::spawn(move || caller.dispatch(17, TaskPriority::UserBlocking));
    super::wait_for_queue_len(&session, 1);
    assert_eq!(session.cancel(), OK);
    running.join().unwrap();
    assert!(input.join().unwrap().report.contains("frame_failures=1"));
    assert!(!eval(&session, "after").report.contains("frame_failures"));
    let control = session.control.lock().unwrap();
    let runtime = unsafe { &*(control.runtime.unwrap() as *const FakeV8Runtime) };
    let log = runtime.operation_order.lock().unwrap();
    assert!(
        log[0]
            .strip_prefix("frame:")
            .unwrap()
            .parse::<u64>()
            .unwrap()
            >= 900_000
    );
    assert_eq!(log[1], "dispatch:17");
    drop(log);
    drop(control);
    session.shutdown().unwrap();
    let stats: serde_json::Value =
        serde_json::from_str(&session.scheduler.try_report().unwrap()).unwrap();
    assert_eq!(stats["selected"]["frame"], 1);
    assert_eq!(stats["commands"]["external"]["removed"], 1);
}

const FADE: &str = r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body { margin:0 }
div { width:100px; height:40px; opacity:0; transition:opacity 1s linear }
.on { opacity:1 }
.late { opacity:1; transition-delay:1s }
</style></head><body><div></div></body></html>"#;

/// 전환만 진행 중인 프레임은 JS를 부르지 않는다. 장면을 그릴 때마다 다음 프레임을 한 번 요청하고 끝나면 멈춘다.
#[test]
fn a_transition_recomputes_styles_once_per_submitted_scene() {
    let (session, _) = RuntimeSession::new_runtime_gpu_app(FADE).unwrap();
    let cascade = session.ua_cascade.handle();
    let (frame_sender, frames) = std::sync::mpsc::channel();
    let (document_sender, documents) = std::sync::mpsc::channel();
    let wake = Arc::new(move |epoch| frame_sender.send(epoch).unwrap());
    assert_eq!(session.register_frame_wakeup(wake), OK);
    let wake = Arc::new(move || document_sender.send(()).unwrap());
    assert_eq!(session.register_document_wakeup(wake), OK);
    cascade.fix_clock(0.);
    session
        .set_ua_cascade_environment(320., 480., 1., spinon_style::CssMediaEnvironment::MOBILE)
        .unwrap();
    assert_eq!(session.set_frame_epoch(1), OK);

    // 같은 HTML로 만든 문서는 노드의 번호가 같다.
    let doc = HostDocumentBridge::new_with_root_html(FADE).unwrap();
    let node = first_div(&doc);
    let id = doc.handle(node).unwrap().id();
    let opacity = || {
        let layout = session.wait_for_layout_snapshot(Duration::from_secs(8));
        assert!(layout.error.is_none(), "{:?}", layout.error);
        let completed = session.ua_cascade_snapshot().completed.unwrap();
        let styles = &completed.roots[0].styles.elements;
        let style = styles.iter().find(|style| style.node_id == id).unwrap();
        style.properties["opacity"].parse::<f64>().unwrap()
    };
    let set_class = |name: &str| {
        let response = session.eval(&format!("class:{name}"), TaskPriority::UserBlocking);
        assert_eq!(response.status, OK);
    };
    set_class("t");
    assert_eq!(opacity(), 0.);
    session.notify_layout_submitted();
    assert!(frames.try_recv().is_err());

    set_class("on");
    assert_eq!(opacity(), 0.);
    session.notify_layout_submitted();
    session.notify_layout_submitted();
    assert_eq!(frames.try_recv(), Ok(1));
    assert!(frames.try_recv().is_err());

    // 대기열에 머문 시간은 빼고 프레임이 시작한 시각의 값을 쓴다.
    cascade.fix_clock(0.26);
    assert_eq!(session.try_submit_frame(1, 1, 10_000), OK);
    assert_eq!(documents.try_recv(), Ok(()));
    assert!((opacity() - 0.25).abs() < 1e-6);
    // 새 장면을 그리기 전에는 다음 프레임을 요청하지 않는다.
    assert!(frames.try_recv().is_err());
    session.notify_layout_submitted();
    assert_eq!(frames.try_recv(), Ok(1));

    // 앱을 멈춘 동안에도 시각은 흐른다.
    assert_eq!(session.set_frame_epoch(0), OK);
    cascade.fix_clock(0.75);
    assert_eq!(session.try_submit_frame(1, 2, 0), ERR_ARGUMENT);
    assert_eq!(session.set_frame_epoch(2), OK);
    assert_eq!(frames.try_recv(), Ok(2));
    assert_eq!(session.try_submit_frame(2, 1, 0), OK);
    assert_eq!(opacity(), 0.75);
    session.notify_layout_submitted();
    assert_eq!(frames.try_recv(), Ok(2));
    cascade.fix_clock(1.5);
    assert_eq!(session.try_submit_frame(2, 2, 0), OK);
    assert_eq!(opacity(), 1.);
    assert_eq!(documents.try_iter().count(), 2);
    // 끝난 화면을 그린 뒤 이벤트를 보낼 프레임만 한 번 더 받는다.
    session.notify_layout_submitted();
    assert_eq!(frames.try_recv(), Ok(2));
    assert_eq!(session.try_submit_frame(2, 3, 0), OK);
    let wait_for_script = |count: usize| {
        let runtime = session.control.lock().unwrap().runtime.unwrap();
        let runtime = unsafe { &*(runtime as *const FakeV8Runtime) };
        let started = std::time::Instant::now();
        loop {
            let order = runtime.operation_order.lock().unwrap().clone();
            let frame_count = order.iter().filter(|row| row.starts_with("frame:")).count();
            if frame_count == count {
                let events = order.into_iter().filter(|row| !row.starts_with("frame:"));
                return events.collect::<Vec<_>>();
            }
            assert!(started.elapsed() < Duration::from_secs(8), "{order:?}");
            thread::sleep(Duration::from_millis(1));
        }
    };
    // 가운데 프레임 두 번에서는 JS를 부르지 않았다.
    let sent = ["run", "start", "end"];
    let elapsed = ["0", "0", "1"];
    let sent = sent.iter().zip(elapsed);
    let sent: Vec<_> = sent
        .map(|(kind, elapsed)| format!("{kind}:{node}:0:opacity:{elapsed}"))
        .collect();
    assert_eq!(wait_for_script(2), sent);
    assert!(frames.try_recv().is_err());
    session.notify_layout_submitted();
    assert!(frames.try_recv().is_err());

    // 지연이 남은 동안에는 다시 계산하지 않고 다음 프레임만 요청한다.
    set_class("");
    opacity();
    cascade.fix_clock(3.);
    set_class("late");
    opacity();
    let before = session.ua_cascade_snapshot().requested;
    session.notify_layout_submitted();
    assert_eq!(frames.try_recv(), Ok(2));
    // 보류한 동안 보내지 못한 이벤트는 재개한 뒤에 보낸다.
    assert_eq!(session.set_frame_epoch(0), OK);
    assert_eq!(session.set_frame_epoch(3), OK);
    assert_eq!(frames.try_recv(), Ok(3));
    cascade.fix_clock(3.5);
    assert_eq!(session.try_submit_frame(3, 1, 0), OK);
    assert_eq!(frames.recv_timeout(Duration::from_secs(8)), Ok(3));
    let events = wait_for_script(3);
    assert_eq!(events.last().unwrap(), &format!("run:{node}:0:opacity:0"));
    assert!(documents.try_recv().is_err());
    assert_eq!(session.ua_cascade_snapshot().requested, before);
    session.shutdown().unwrap();
    assert!(frames.try_recv().is_err());
}
