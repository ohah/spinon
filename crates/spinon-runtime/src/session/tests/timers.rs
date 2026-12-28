use super::{
    Command, ERR_CLOSED, FakeV8Runtime, OK, TaskPriority, TaskScheduler, eval, new_session,
    wait_for_queue_len, wait_until_active,
};
use crate::session::SpinonV8Runtime;
use crate::session::scheduler::ReadyTask;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

#[unsafe(no_mangle)]
pub extern "C" fn spinon_v8_runtime_enable_tasks(_runtime: *mut SpinonV8Runtime) -> i32 {
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn spinon_v8_runtime_take_diagnostics(
    _runtime: *mut SpinonV8Runtime,
) -> *const std::ffi::c_char {
    std::ptr::null()
}

#[unsafe(no_mangle)]
pub extern "C" fn spinon_v8_runtime_timer_delay_us(runtime: *mut SpinonV8Runtime) -> i64 {
    let runtime = unsafe { &*runtime.cast::<FakeV8Runtime>() };
    let timer = runtime.timer.lock().unwrap();
    let Some((due, _)) = timer.as_ref() else {
        return i64::MAX;
    };
    let now = Instant::now();
    if *due > now {
        (*due - now).as_micros() as i64
    } else {
        -((now - *due).as_micros() as i64)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn spinon_v8_runtime_run_timer(runtime: *mut SpinonV8Runtime) -> i32 {
    let runtime = unsafe { &*runtime.cast::<FakeV8Runtime>() };
    let Some((_, action)) = runtime.timer.lock().unwrap().take() else {
        return 1;
    };
    runtime.operation_order.lock().unwrap().push(action.clone());
    if action == "timer:hang" {
        while !runtime.terminated.load(Ordering::Acquire) {
            thread::sleep(Duration::from_millis(1));
        }
        runtime.was_terminated.store(true, Ordering::Release);
        return -1;
    }
    if action == "timer:error" {
        return -1;
    }
    0
}

#[test]
fn timer_competes_at_its_due_time_and_never_overtakes_input() {
    let scheduler = TaskScheduler::new();
    let push = |priority, node_id| {
        let (reply, _) = std::sync::mpsc::sync_channel(1);
        let command = Command::Dispatch {
            sequence: 1,
            trace_cookie: 1,
            target: crate::session::DispatchTarget::External(node_id),
            caller_thread_id: 0,
            reply,
        };
        assert!(scheduler.try_enqueue(priority, command, 0, 0).is_ok());
    };
    push(TaskPriority::Background, 1);
    push(TaskPriority::UserVisible, 2);
    let due = Instant::now();
    let deadline = Some(due);
    while Instant::now() <= due {
        thread::yield_now();
    }
    push(TaskPriority::UserVisible, 3);
    push(TaskPriority::UserBlocking, 4);
    let take = |at| match scheduler.receive(at) {
        Some(ReadyTask::Command(task)) => match task.command {
            Command::Dispatch {
                target: crate::session::DispatchTarget::External(node_id),
                ..
            } => node_id,
            _ => panic!("입력 명령이 필요합니다"),
        },
        #[cfg(feature = "network-host")]
        Some(ReadyTask::Network(_)) => panic!("기본 세션에 전송 결과가 없습니다"),
        #[cfg(feature = "settings-host")]
        Some(ReadyTask::Settings(_)) => panic!("기본 세션에 설정 결과가 없습니다"),
        Some(ReadyTask::Frame(_)) => panic!("기본 세션에 프레임 요청이 없습니다"),
        Some(ReadyTask::Timer) => 0,
        None => -1,
    };
    assert_eq!(
        [
            take(deadline),
            take(deadline),
            take(deadline),
            take(None),
            take(None)
        ],
        [4, 2, 0, 3, 1]
    );
    scheduler.stop();
    assert_eq!(take(deadline), -1);
}

#[test]
fn timer_timeout_wakes_an_idle_scheduler() {
    let scheduler = TaskScheduler::new();
    let deadline = Instant::now() + Duration::from_millis(3);
    assert!(matches!(
        scheduler.receive(Some(deadline)),
        Some(ReadyTask::Timer)
    ));
    assert!(Instant::now() >= deadline);
}

#[test]
fn pending_timer_does_not_hold_input_or_shutdown() {
    let session = new_session();
    assert_eq!(eval(&session, "timer:later").status, OK);
    let before = Instant::now();
    assert_eq!(session.dispatch(17, TaskPriority::UserBlocking).status, OK);
    session.shutdown().unwrap();
    assert!(before.elapsed() < Duration::from_secs(5));
}

#[test]
fn timer_errors_are_reported_once_without_changing_next_eval_status() {
    let session = new_session();
    assert_eq!(eval(&session, "timer:error").status, OK);
    let next = session.eval("next", TaskPriority::Background);
    assert_eq!(next.status, OK);
    assert!(
        next.report.contains("timer_failures=1 timer_status=-4"),
        "{}",
        next.report
    );
    assert!(next.report.contains("fake JavaScript error"));
    assert!(!eval(&session, "later").report.contains("timer_failures"));
}

#[test]
fn timer_cancellation_preserves_the_next_command() {
    let session = new_session();
    assert_eq!(eval(&session, "timer:hang").status, OK);
    wait_until_active(&session);
    assert_eq!(session.cancel(), OK);
    let next = eval(&session, "after");
    assert_eq!(next.status, OK);
    assert!(
        next.report.contains("timer_failures=1 timer_status=-8"),
        "{}",
        next.report
    );
}

#[test]
fn shutdown_interrupts_running_timer_and_replies_to_already_queued_work() {
    let session = Arc::new(new_session());
    assert_eq!(eval(&session, "timer:hang").status, OK);
    wait_until_active(&session);
    let pending = Arc::clone(&session);
    let request = thread::spawn(move || eval(&pending, "pending"));
    wait_for_queue_len(&session, 1);
    session.shutdown().unwrap();
    assert_eq!(request.join().unwrap().status, ERR_CLOSED);
}

#[test]
fn paused_overdue_timer_waits_for_resume_and_does_not_block_commands() {
    let session = new_session();
    for _ in 0..2 {
        assert_eq!(session.set_timers_paused(true), OK);
    }
    assert_eq!(eval(&session, "timer:error").status, OK);
    let before = session.eval("paused", TaskPriority::Background);
    assert_eq!(before.status, OK);
    assert!(!before.report.contains("timer_failures="));
    for _ in 0..2 {
        assert_eq!(session.set_timers_paused(false), OK);
    }
    let after = session.eval("resumed", TaskPriority::Background);
    assert!(after.report.contains("timer_failures=1 timer_status=-4"));
    assert!(!eval(&session, "again").report.contains("timer_failures="));
}

#[test]
fn resume_wakes_the_owner_without_new_input_and_pause_never_cancels_active_js() {
    let session = new_session();
    assert_eq!(session.set_timers_paused(true), OK);
    assert_eq!(eval(&session, "timer:hang").status, OK);
    assert_eq!(session.eval("paused", TaskPriority::Background).status, OK);
    assert_eq!(session.set_timers_paused(false), OK);
    wait_until_active(&session);
    assert_eq!(session.set_timers_paused(true), OK);
    assert_eq!(session.cancel(), OK);
    let after = eval(&session, "paused-again");
    assert_eq!(after.status, OK);
    assert!(after.report.contains("timer_status=-8"));
}

#[test]
fn shutdown_wakes_paused_owner_and_refuses_late_resume() {
    let session = new_session();
    assert_eq!(session.set_timers_paused(true), OK);
    assert_eq!(eval(&session, "timer:hang").status, OK);
    session.shutdown().unwrap();
    assert_eq!(session.set_timers_paused(false), ERR_CLOSED);
    let scheduler = TaskScheduler::new();
    scheduler.stop();
    assert!(!scheduler.set_timers_paused(true));
}
