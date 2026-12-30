use super::super::{Command, ReadyTask, TaskScheduler, lock};
use super::TaskPriority::{Background, UserBlocking, UserVisible};
use crate::session::DispatchTarget;
use std::time::{Duration, Instant};

fn push(scheduler: &TaskScheduler, class: usize, id: i32) {
    let (reply, _) = std::sync::mpsc::sync_channel(1);
    let command = Command::Dispatch {
        sequence: id as u64,
        trace_cookie: 0,
        target: DispatchTarget::External(id),
        caller_thread_id: 0,
        reply,
    };
    let priority = [UserBlocking, UserVisible, Background][class];
    assert!(scheduler.try_enqueue(priority, command, 0, 0).is_ok());
}

fn id(task: Option<ReadyTask>) -> i32 {
    if let Some(ReadyTask::Command(task)) = task
        && let Command::Dispatch {
            target: DispatchTarget::External(id),
            ..
        } = task.command
    {
        return id;
    }
    panic!("외부 작업 누락")
}

#[test]
fn actual_selector_matches_the_independent_continuous_arrival_model() {
    for (scheduler, expected) in [
        (TaskScheduler::new(), [4096, 0, 0]),
        (TaskScheduler::weighted_frames(), [2521, 1260, 315]),
    ] {
        let mut counts = [0; 3];
        for class in 0..3 {
            push(&scheduler, class, class as i32);
            push(&scheduler, class, class as i32 + 3);
        }
        for turn in 1..=4096 {
            let tag = id(scheduler.receive(None));
            let class = tag as usize % 3;
            assert_eq!(tag / 3, counts[class]);
            if class == 2 && counts[class] == 0 {
                assert_eq!(turn, 13);
            }
            counts[class] += 1;
            push(&scheduler, class, tag + 6);
        }
        assert_eq!(counts, expected);
        scheduler.stop();
        for _ in 0..6 {
            id(scheduler.receive(None));
        }
        assert!(scheduler.receive(None).is_none());
    }
}

#[test]
fn no_reachable_cycle_skips_a_continuously_ready_class() {
    // 모든 위치와 준비 조합에 실제 큐를 적용해 한 단계 전이표를 만든다.
    let mut transitions = [[(0, 0); 8]; 13];
    for (start, choices) in transitions.iter_mut().enumerate() {
        for (mask, edge) in choices.iter_mut().enumerate().skip(1) {
            let scheduler = TaskScheduler::weighted_frames();
            lock(&scheduler.state).cycle = Some(start);
            for class in 0..3 {
                if mask & (1 << class) != 0 {
                    push(&scheduler, class, class as i32);
                }
            }
            let chosen = id(scheduler.receive(None)) as usize;
            let next = lock(&scheduler.state).cycle.unwrap();
            *edge = (chosen, next);
        }
    }
    // 특정 등급이 아직 선택되지 않은 모든 경로의 다음 위치를 합집합으로 누적한다.
    for (class, limit) in [6, 10, 13].into_iter().enumerate() {
        let mut remaining = [true; 13];
        for _ in 0..limit {
            assert!(remaining.contains(&true));
            let mut next = [false; 13];
            for (start, choices) in transitions.iter().enumerate() {
                for (mask, &(chosen, end)) in choices.iter().enumerate() {
                    if remaining[start] && mask & (1 << class) != 0 && chosen != class {
                        next[end] = true;
                    }
                }
            }
            remaining = next;
        }
        assert_eq!(remaining, [false; 13]);
    }
}

#[test]
fn expired_timers_share_visible_turns_and_empty_waits_do_not_spend_a_turn() {
    let scheduler = TaskScheduler::weighted_frames();
    for i in 0..9 {
        push(&scheduler, 0, i);
    }
    let due = Instant::now();
    for i in 0..8 {
        assert_eq!(id(scheduler.receive(Some(due))), i);
    }
    assert!(matches!(
        scheduler.receive(Some(due)),
        Some(ReadyTask::Timer)
    ));
    assert_eq!(
        id(scheduler.receive(Some(due + Duration::from_secs(20)))),
        8
    );
    let mut state = lock(&scheduler.state);
    assert_eq!(state.cycle, Some(1));
    assert!(state.select(None, Instant::now()).is_none());
    assert_eq!(state.cycle, Some(1));
}

#[test]
fn tap_expiry_does_not_consume_a_timer_or_an_input_turn() {
    let scheduler = TaskScheduler::weighted_frames();
    let now = Instant::now();
    push(&scheduler, 0, 77);
    assert!(scheduler.receive_until(Some(now), Some(now)).is_err());
    assert_eq!(id(scheduler.receive(None)), 77);
    assert!(scheduler.set_timers_paused(true));
    assert!(scheduler.receive_until(Some(now), Some(now)).is_err());
    assert!(scheduler.set_timers_paused(false));
    assert!(matches!(
        scheduler.receive_until(Some(now), None),
        Ok(Some(ReadyTask::Timer))
    ));
    scheduler.stop();
    assert!(matches!(scheduler.receive_until(None, Some(now)), Ok(None)));
}

#[test]
fn only_document_sessions_follow_the_build_policy() {
    let name = if cfg!(feature = "weighted-app-scheduler") {
        "weighted-8-4-1-fifo"
    } else {
        "strict-priority-fifo"
    };
    assert_eq!(TaskScheduler::for_document().policy_name(), name);
    assert_eq!(TaskScheduler::new().policy_name(), "strict-priority-fifo");
    assert_eq!(
        TaskScheduler::with_frames().policy_name(),
        "strict-priority-fifo"
    );
    assert_eq!(
        TaskScheduler::weighted_frames().policy_name(),
        "weighted-8-4-1-fifo"
    );
}
