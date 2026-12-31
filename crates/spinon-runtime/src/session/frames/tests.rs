use super::{FramePulse, TaskScheduler};
use crate::session::scheduler::{EnqueueError, ReadyTask};
use crate::session::{Command, DispatchTarget, ERR_ARGUMENT, OK, TaskPriority};
use TaskPriority::{Background, UserBlocking, UserVisible};
use std::time::Instant;

fn schedulers() -> [TaskScheduler; 2] {
    [
        TaskScheduler::with_frames(),
        TaskScheduler::weighted_frames(),
    ]
}

fn epoch(scheduler: &TaskScheduler, value: u64) {
    let mut state = scheduler.state.lock().unwrap();
    assert_eq!(state.frames.as_mut().unwrap().set_epoch(value), OK);
}

fn submit(scheduler: &TaskScheduler, epoch: u64, id: u64, age_us: u64) -> Instant {
    let mut state = scheduler.state.lock().unwrap();
    let source = state.frames.as_mut().unwrap();
    assert_eq!(source.submit(epoch, id, age_us), OK);
    source.pending.as_ref().unwrap().pulse.received
}

fn push(scheduler: &TaskScheduler, priority: TaskPriority, id: i32) -> Result<(), EnqueueError> {
    let (reply, _) = std::sync::mpsc::sync_channel(1);
    scheduler.try_enqueue(
        priority,
        Command::Dispatch {
            sequence: id as u64,
            trace_cookie: 0,
            target: DispatchTarget::External(id),
            caller_thread_id: 0,
            reply,
        },
        0,
        0,
    )
}

// 비교할 두 접수 시각만 분리한다. 경과 시간에 상한을 두지 않는다.
fn next_tick() {
    let now = Instant::now();
    while Instant::now() == now {
        std::thread::yield_now();
    }
}

fn frame(task: Option<ReadyTask>) -> FramePulse {
    let Some(ReadyTask::Frame(pulse)) = task else {
        panic!("프레임 차례에 다른 작업을 선택함");
    };
    pulse
}

fn sequence(task: Option<ReadyTask>) -> u64 {
    let Some(ReadyTask::Command(command)) = task else {
        panic!("명령 차례에 다른 작업을 선택함");
    };
    let Command::Dispatch { sequence, .. } = command.command else {
        panic!("외부 명령 누락")
    };
    sequence
}

#[test]
fn continuous_replacement_keeps_frame_turns() {
    let mut result = Vec::new();
    for scheduler in schedulers() {
        epoch(&scheduler, 1);
        submit(&scheduler, 1, 1, u64::MAX);
        let mut pending = false;
        let mut commands = 0;
        let mut frames = 0;
        let mut alternates = true;
        for turn in 0..4096 {
            if !pending {
                next_tick();
                assert!(push(&scheduler, UserVisible, commands).is_ok());
                pending = true;
            }
            next_tick();
            let received = submit(&scheduler, 1, turn + 2, turn);
            next_tick();
            let task = scheduler.receive(Some(Instant::now()));
            if let Some(ReadyTask::Frame(pulse)) = task {
                assert_eq!((pulse.received, pulse.age_us), (received, turn));
                alternates &= turn % 2 == 0;
                frames += 1;
            } else {
                assert_eq!(sequence(task), commands as u64);
                alternates &= turn % 2 == 1;
                commands += 1;
                pending = false;
            }
        }
        let counts: serde_json::Value =
            serde_json::from_str(&scheduler.try_report().unwrap()).unwrap();
        assert_eq!(counts["selected"]["frame"], frames);
        assert_eq!(
            counts["frameSignals"],
            serde_json::json!({
               "accepted":4097,"replaced":2048,"discarded":0,"rejected":0,"pending":1
            })
        );
        assert_eq!(counts["commands"]["external"]["removed"], commands);
        result.push((frames, commands, alternates));
        assert_eq!(frame(scheduler.receive(Some(Instant::now()))).age_us, 4095);
        assert!(matches!(
            scheduler.receive(Some(Instant::now())),
            Some(ReadyTask::Timer)
        ));
    }
    assert_eq!(result, [(2048, 2048, true); 2]);
}

#[test]
fn coalescing_orders_timers_by_first_readiness_and_uses_latest_age() {
    for scheduler in schedulers() {
        epoch(&scheduler, 1);
        let first = submit(&scheduler, 1, 1, u64::MAX);
        next_tick();
        let deadline = Instant::now();
        next_tick();
        let last = submit(&scheduler, 1, 2, 42);
        epoch(&scheduler, 1);
        {
            let mut state = scheduler.state.lock().unwrap();
            let source = state.frames.as_mut().unwrap();
            assert_eq!(source.submit(1, 2, 123), ERR_ARGUMENT);
            assert_eq!(source.submit(2, 3, 456), ERR_ARGUMENT);
        }
        let selected = frame(scheduler.receive(Some(deadline)));
        assert_eq!(selected.received, last);
        assert_eq!(selected.age_us, 42);
        assert_ne!(selected.age_us(), u64::MAX);
        // 선택 이후의 신호는 이전 프레임의 차례를 물려받지 않는다.
        let fresh = submit(&scheduler, 1, 3, u64::MAX);
        for due in [first, deadline, fresh] {
            assert!(matches!(
                scheduler.receive(Some(due)),
                Some(ReadyTask::Timer)
            ));
        }
        next_tick();
        assert_eq!(
            frame(scheduler.receive(Some(Instant::now()))).age_us(),
            u64::MAX
        );
    }
}

#[test]
fn epoch_changes_discard_both_position_and_sample() {
    for scheduler in schedulers() {
        for epoch_id in 1..=3 {
            epoch(&scheduler, epoch_id);
            submit(&scheduler, epoch_id, 1, epoch_id);
            if epoch_id == 1 {
                epoch(&scheduler, 0);
            }
            if epoch_id != 3 {
                assert!(push(&scheduler, UserVisible, epoch_id as i32).is_ok());
                next_tick();
            }
        }
        next_tick();
        for id in [1, 2] {
            assert_eq!(sequence(scheduler.receive(Some(Instant::now()))), id);
        }
        assert_eq!(frame(scheduler.receive(Some(Instant::now()))).age_us, 3);
    }
}

#[test]
fn frame_signal_counts_survive_epoch_changes_and_stop() {
    for scheduler in schedulers() {
        let read =
            || serde_json::from_str::<serde_json::Value>(&scheduler.try_report().unwrap()).unwrap();
        assert!(read().get("frameSignals").is_none());
        let verify = |accepted: u64, replaced: u64, discarded: u64, rejected: u64, pending: u64| {
            let counts = read();
            assert_eq!(
                counts["frameSignals"],
                serde_json::json!({
                    "accepted":accepted,"replaced":replaced,"discarded":discarded,
                    "rejected":rejected,"pending":pending
                })
            );
            assert_eq!(
                counts["selected"]["frame"],
                accepted - replaced - discarded - pending
            );
            assert_eq!(counts["depth"], serde_json::json!([0, 0, 0]));
        };
        let reject = |generation, id| {
            let mut state = scheduler.state.lock().unwrap();
            assert_eq!(
                state.frames.as_mut().unwrap().submit(generation, id, 1),
                ERR_ARGUMENT
            );
        };
        reject(1, 1);
        verify(0, 0, 0, 1, 0);
        epoch(&scheduler, 1);
        submit(&scheduler, 1, 1, 0);
        submit(&scheduler, 1, 2, 0);
        epoch(&scheduler, 1);
        reject(1, 2);
        reject(2, 3);
        verify(2, 1, 0, 3, 1);
        epoch(&scheduler, 2);
        verify(2, 1, 1, 3, 0);
        submit(&scheduler, 2, 1, 1);
        epoch(&scheduler, 0);
        epoch(&scheduler, 0);
        reject(2, 2);
        verify(3, 1, 2, 4, 0);
        epoch(&scheduler, 3);
        let ready = submit(&scheduler, 3, 1, 42);
        // 동률이면 타이머가 먼저다. 현재 시각을 다시 읽어 두 값이 다르다고 가정하지 않는다.
        assert!(matches!(
            scheduler.receive(Some(ready)),
            Some(ReadyTask::Timer)
        ));
        verify(4, 1, 2, 4, 1);
        let limit = ready + std::time::Duration::from_secs(2);
        let task = scheduler
            .receive_until(None, Some(limit))
            .expect("프레임 선택 시간 초과");
        assert_eq!(frame(task).age_us, 42);
        verify(4, 1, 2, 4, 0);
        submit(&scheduler, 3, 2, 3);
        verify(5, 1, 2, 4, 1);
        scheduler.stop();
        scheduler.stop();
        verify(5, 1, 3, 4, 0);
        assert_eq!(read()["stopped"], true);
    }
}

#[test]
fn frame_signal_counters_saturate_independently() {
    let scheduler = TaskScheduler::with_frames();
    epoch(&scheduler, 1);
    submit(&scheduler, 1, 1, 0);
    {
        let mut state = scheduler.state.lock().unwrap();
        let source = state.frames.as_mut().unwrap();
        source.signals = super::FrameSignals {
            accepted: u64::MAX,
            replaced: u64::MAX,
            discarded: u64::MAX,
            rejected: u64::MAX,
        };
        assert_eq!(source.submit(1, 1, 0), ERR_ARGUMENT);
        assert_eq!(source.submit(1, 2, 0), OK);
    }
    scheduler.stop();
    let counts: serde_json::Value = serde_json::from_str(&scheduler.try_report().unwrap()).unwrap();
    for name in ["accepted", "replaced", "discarded", "rejected"] {
        assert_eq!(counts["frameSignals"][name], u64::MAX);
    }
    assert_eq!(counts["frameSignals"]["pending"], 0);
}

#[test]
fn full_queue_preserves_priority_and_frame_position() {
    for scheduler in schedulers() {
        epoch(&scheduler, 1);
        submit(&scheduler, 1, 1, 0);
        next_tick();
        for id in 0..64 {
            let priority = match id {
                0..=7 => UserBlocking,
                63 => Background,
                _ => UserVisible,
            };
            assert!(push(&scheduler, priority, id).is_ok());
        }
        assert!(matches!(
            push(&scheduler, UserVisible, 64),
            Err(EnqueueError::Full)
        ));
        next_tick();
        submit(&scheduler, 1, 2, 123);
        let take = || scheduler.receive(Some(Instant::now()));
        for id in 0..8 {
            assert_eq!(sequence(take()), id);
        }
        assert_eq!(frame(take()).age_us, 123);
        let mut expected: Vec<u64> = (8..63).collect();
        if scheduler.policy_name() == "weighted-8-4-1-fifo" {
            expected.insert(3, 63);
        } else {
            expected.push(63);
        }
        for id in expected {
            let limit = Instant::now() + std::time::Duration::from_secs(2);
            let task = scheduler
                .receive_until(None, Some(limit))
                .expect("명령 소진 시간 초과");
            assert_eq!(sequence(task), id);
        }
        let counts: serde_json::Value =
            serde_json::from_str(&scheduler.try_report().unwrap()).unwrap();
        assert_eq!(
            counts["commands"]["external"],
            serde_json::json!({
                "accepted":64, "removed":64, "full":1, "failed":0
            })
        );
        assert_eq!(
            counts["frameSignals"],
            serde_json::json!({
                "accepted":2,"replaced":1,"discarded":0,"rejected":0,"pending":0
            })
        );
        assert_eq!(counts["peak"], 64);
        assert_eq!(counts["selected"]["frame"], 1);
        assert_eq!(counts["depth"], serde_json::json!([0, 0, 0]));
    }
}
