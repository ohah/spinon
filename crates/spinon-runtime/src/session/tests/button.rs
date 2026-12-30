use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

use spinon_core::{EnvironmentRevision, HostDocumentSnapshot, StyleRevision};
use spinon_render::{
    CssRect, CssSize, RuntimeButtonClick, RuntimeButtonInputError as Target,
    RuntimeConfirmedFrameRegistry as Registry, RuntimePaint, RuntimeRenderBox, RuntimeRenderKey,
    RuntimeRenderSnapshot, RuntimeSurfaceGeneration,
};

use super::{
    CallbackState, FakeV8Runtime, OK, QUEUE_CAPACITY, RuntimeSession, eval, new_session,
    wait_until_active,
};
use crate::host::DocumentBatchOperation as Op;
use crate::{
    RuntimeButtonAdmissionError as Admission, RuntimeButtonDispatchError as Delivery,
    RuntimeButtonReply,
};

const EXTERNAL: i32 = 47;

pub(super) fn eval_fixture(runtime: &FakeV8Runtime, source: &[u8]) -> i32 {
    // 모의 V8의 eval 콜백 안에서만 소유 스레드가 접근한다.
    let bridge = &mut unsafe { &mut *(runtime.user_data as *mut CallbackState) }.document;
    let result = match source {
        b"button:mount" | b"button:dom" => {
            let ops = [
                Op::CreateElement {
                    id: EXTERNAL,
                    namespace: "http://www.w3.org/1999/xhtml".into(),
                    name: "button".into(),
                },
                Op::Append {
                    parent: 0,
                    node: EXTERNAL,
                },
            ];
            if source == b"button:mount" {
                bridge.commit_renderer(&ops)
            } else {
                bridge.commit(&ops)
            }
        }
        b"button:remove" => bridge.commit_renderer(&[Op::Remove {
            parent: 0,
            node: EXTERNAL,
        }]),
        b"button:error" => {
            runtime.reject_next_click.store(true, Ordering::Release);
            return 0;
        }
        _ => return -1,
    };
    if result.is_err() {
        return -1;
    }
    *runtime.button_document.lock().unwrap() = Some(bridge.snapshot());
    0
}

fn read<T>(session: &RuntimeSession, f: impl FnOnce(&FakeV8Runtime) -> T) -> T {
    let control = super::super::lock(&session.control);
    // 이 잠금을 유지하는 동안 actor는 모의 런타임 포인터를 해제할 수 없다.
    f(unsafe { &*(control.runtime.unwrap() as *const FakeV8Runtime) })
}

fn generation() -> RuntimeSurfaceGeneration {
    RuntimeSurfaceGeneration::new(1).unwrap()
}
fn click(registry: &mut Registry) -> RuntimeButtonClick {
    registry.select_button(generation(), [1., 1.]).unwrap()
}

fn mounted(command: &str) -> (Arc<RuntimeSession>, Registry) {
    let session = Arc::new(new_session());
    let mut reg = session.create_button_registry(generation(), 2).unwrap();
    assert_eq!(eval(&session, command).status, OK);
    let document: HostDocumentSnapshot = read(&session, |r| {
        r.button_document.lock().unwrap().clone().unwrap()
    });
    let node = document.root_children().next().unwrap();
    assert_ne!(node.id().get(), EXTERNAL as u64);
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let item = RuntimeRenderBox::new(
        node.id(),
        CssRect::new(0., 0., 10., 10.).unwrap(),
        RuntimePaint::None,
        0,
    );
    let frame = RuntimeRenderSnapshot::new(key, CssSize::new(50., 50.).unwrap(), vec![item])
        .unwrap()
        .with_page_scale_transform(1., 1.)
        .unwrap();
    let token = reg
        .submit_button(Arc::new(frame), &document, node, [0., 0.])
        .unwrap();
    reg.confirm_presented(&token).unwrap();
    (session, reg)
}

fn result(reply: Receiver<RuntimeButtonReply>) -> RuntimeButtonReply {
    reply.recv_timeout(Duration::from_secs(2)).unwrap()
}

fn block(session: &Arc<RuntimeSession>) -> thread::JoinHandle<i32> {
    let worker = session.clone();
    let thread = thread::spawn(move || eval(&worker, "hang").status);
    wait_until_active(session);
    thread
}

#[test]
fn admitted_click_uses_js_key_and_reports_exception_once_then_recovers() {
    let (session, mut reg) = mounted("button:mount");
    assert_eq!(eval(&session, "button:error").status, OK);
    let first = result(session.try_dispatch_button(click(&mut reg)).unwrap());
    assert_eq!(first.sequence.get(), 1);
    assert_eq!(first.frame_id.get(), 1);
    assert!(matches!(first.result, Err(Delivery::JavaScript(_))));
    let second = result(session.try_dispatch_button(click(&mut reg)).unwrap());
    assert_eq!(second.result, Ok(()));
    assert_eq!(second.sequence.get(), 2);
    let operations = read(&session, |r| r.operation_order.lock().unwrap().clone());
    assert_eq!(operations, ["dispatch:47", "dispatch:47"]);
}

#[test]
fn no_second_binding_or_cross_session_or_out_of_order_admission() {
    let (session, mut reg) = mounted("button:mount");
    let (_other, mut foreign) = mounted("button:mount");
    assert!(matches!(
        session.create_button_registry(generation(), 1),
        Err(Admission::AlreadyBound)
    ));
    assert_eq!(
        session
            .try_dispatch_button(click(&mut foreign))
            .unwrap_err(),
        Admission::StaleRuntimeGeneration
    );
    let older = click(&mut reg);
    assert_eq!(
        result(session.try_dispatch_button(click(&mut reg)).unwrap()).result,
        Ok(())
    );
    assert_eq!(
        session.try_dispatch_button(older).unwrap_err(),
        Admission::InputOutOfOrder
    );
}

#[test]
fn receiver_drop_never_blocks_the_worker() {
    let (session, mut reg) = mounted("button:mount");
    let running = block(&session);
    drop(session.try_dispatch_button(click(&mut reg)).unwrap());
    assert_eq!(session.cancel(), OK);
    assert_eq!(running.join().unwrap(), super::ERR_CANCELLED);
    assert_eq!(
        result(session.try_dispatch_button(click(&mut reg)).unwrap()).result,
        Ok(())
    );
}

#[test]
fn target_is_checked_on_owner_after_earlier_queued_mutations() {
    let (session, mut reg) = mounted("button:mount");
    let running = block(&session);
    let earlier = session.clone();
    let mutation = thread::spawn(move || {
        earlier
            .eval("button:remove", super::TaskPriority::UserBlocking)
            .status
    });
    super::wait_for_queue_len(&session, 1);
    let reply = session.try_dispatch_button(click(&mut reg)).unwrap();
    assert_eq!(reply.try_recv().unwrap_err(), TryRecvError::Empty);
    assert_eq!(session.cancel(), OK);
    running.join().unwrap();
    assert_eq!(mutation.join().unwrap(), OK);
    assert_eq!(
        result(reply).result,
        Err(Delivery::Target(Target::TargetDetached))
    );
    assert!(read(&session, |r| r
        .operation_order
        .lock()
        .unwrap()
        .is_empty()));
    let (dom, mut reg) = mounted("button:dom");
    assert_eq!(
        result(dom.try_dispatch_button(click(&mut reg)).unwrap()).result,
        Err(Delivery::Target(Target::OwnerMismatch))
    );
}

#[test]
fn a_blocked_isolate_accepts_exactly_the_remaining_capacity_and_closes_pending_clicks() {
    let (session, mut reg) = mounted("button:mount");
    let running = block(&session);
    let replies = (0..QUEUE_CAPACITY)
        .map(|_| session.try_dispatch_button(click(&mut reg)).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        session.try_dispatch_button(click(&mut reg)).unwrap_err(),
        Admission::QueueFull
    );
    let snapshot: serde_json::Value =
        serde_json::from_str(&session.try_scheduler_report().unwrap()).unwrap();
    assert_eq!(snapshot["depth"], serde_json::json!([QUEUE_CAPACITY, 0, 0]));
    assert_eq!(snapshot["commands"]["button"]["accepted"], QUEUE_CAPACITY);
    assert_eq!(snapshot["commands"]["button"]["full"], 1);
    assert!(
        replies
            .iter()
            .all(|rx| matches!(rx.try_recv(), Err(TryRecvError::Empty)))
    );
    session.shutdown().unwrap();
    running.join().unwrap();
    for (index, reply) in replies.into_iter().enumerate() {
        let value = result(reply);
        assert_eq!(value.sequence.get(), index as u64 + 1);
        assert_eq!(value.result, Err(Delivery::SessionClosing));
    }
    assert_eq!(
        session.try_dispatch_button(click(&mut reg)).unwrap_err(),
        Admission::SessionClosing
    );
}

#[test]
fn contended_locks_never_wait_for_a_callback_or_a_queue_slot() {
    let (session, mut reg) = mounted("button:mount");
    let mut refused = || {
        let caller = session.clone();
        let input = click(&mut reg);
        let (tx, rx) = std::sync::mpsc::channel();
        let task = thread::spawn(move || tx.send(caller.try_dispatch_button(input)).unwrap());
        let outcome = rx.recv_timeout(Duration::from_secs(2)).unwrap();
        task.join().unwrap();
        assert_eq!(outcome.unwrap_err(), Admission::QueueFull);
    };
    {
        let _guard = session.submission.lock().unwrap();
        refused();
    }
    {
        let _guard = session.control.lock().unwrap();
        refused();
    }
    {
        let _guard = session.scheduler.state.lock().unwrap();
        refused();
    }
    assert_eq!(
        result(session.try_dispatch_button(click(&mut reg)).unwrap())
            .sequence
            .get(),
        4
    );
}

#[test]
fn touch_exception_releases_without_a_js_timer_or_another_command() {
    let (session, _registry) = mounted("button:mount");
    let doc = read(&session, |r| {
        r.button_document.lock().unwrap().clone().unwrap()
    });
    let id = doc.root_children().next().unwrap().id();
    let key = RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let (send, received) = std::sync::mpsc::channel();
    assert_eq!(
        session.register_document_wakeup(Arc::new(move || {
            let _ = send.send(());
        })),
        OK
    );
    assert_eq!(session.set_timers_paused(true), OK);
    let action = session.try_dispatch_presented(key, id).unwrap();
    assert_eq!(action.status, OK);
    assert!(!action.report.contains("touch_activated=true"));
    assert_eq!(eval(&session, "button:error").status, OK);
    let response = session.try_dispatch_touch(key, id).unwrap();
    assert_ne!(response.status, OK);
    assert!(response.report.contains("touch_activated=true"));
    assert!(response.report.contains("host_document_changed=false"));
    received.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(eval(&session, "button:remove").status, OK);
    assert!(session.try_dispatch_touch(key, id).is_err());
    assert_eq!(
        read(&session, |r| r.operation_order.lock().unwrap().clone()),
        ["activate:47", "activate:47"]
    );
    session.shutdown().unwrap();
    assert!(received.try_recv().is_err());
}

#[test]
fn presented_activation_is_distinct_from_numeric_dispatch_and_rejects_stale_input() {
    let (session, _registry) = mounted("button:mount");
    let doc = read(&session, |r| {
        r.button_document.lock().unwrap().clone().unwrap()
    });
    let id = doc.root_children().next().unwrap().id();
    let key = RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    assert_eq!(
        session
            .dispatch(EXTERNAL, super::TaskPriority::UserBlocking)
            .status,
        OK
    );
    assert_eq!(eval(&session, "button:error").status, OK);
    // JS에서 실패한 호출을 미전달로 분류하면 터치가 두 번 실행된다.
    let failed = session.try_dispatch_presented(key, id).unwrap();
    assert_ne!(failed.status, OK);
    assert_eq!(session.dispatch_presented(key, id).status, OK);
    assert_eq!(eval(&session, "button:remove").status, OK);
    assert!(session.try_dispatch_presented(key, id).is_err());
    assert_ne!(session.dispatch_presented(key, id).status, OK);
    let operations = read(&session, |r| r.operation_order.lock().unwrap().clone());
    assert_eq!(operations, ["dispatch:47", "activate:47", "activate:47"]);
    // 오래된 노드까지 간 요청과 큐 앞에서 거절한 입력을 혼동하지 않는다.
    assert_ne!(session.dispatch_text(key, id, vec![1]).status, OK);
    assert_ne!(
        session.dispatch_text(key, id, vec![1; 1_048_577]).status,
        OK
    );
    assert_ne!(session.dispatch_viewport(0., 0.).status, OK);
    assert_eq!(session.dispatch_viewport(0., 100.).status, OK);
    session.shutdown().unwrap();
    let stats: serde_json::Value =
        serde_json::from_str(&session.try_scheduler_report().unwrap()).unwrap();
    for (name, n) in [
        ("presented", 4),
        ("text", 1),
        ("viewport", 1),
        ("external", 1),
    ] {
        assert_eq!(stats["commands"][name]["accepted"], n);
        assert_eq!(stats["commands"][name]["removed"], n);
        assert_eq!(stats["commands"][name]["failed"], 0);
    }
}
