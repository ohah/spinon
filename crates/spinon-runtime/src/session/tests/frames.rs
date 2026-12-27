use super::{FakeV8Runtime, RuntimeSession, TaskPriority, eval, new_session, wait_until_active};
use crate::session::{ERR_ARGUMENT, ERR_CLOSED, ERR_QUEUE_FULL, OK, SpinonV8Runtime};
use std::sync::Arc;
use std::thread;

#[unsafe(no_mangle)]
pub extern "C" fn spinon_v8_runtime_enable_frames(_: *mut SpinonV8Runtime) -> i32 {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn spinon_v8_runtime_run_frame(runtime: *mut SpinonV8Runtime, age_us: u64) -> i32 {
    let runtime = unsafe { &*runtime.cast::<FakeV8Runtime>() };
    runtime
        .operation_order
        .lock()
        .unwrap()
        .push(format!("frame:{age_us}"));
    -1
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
