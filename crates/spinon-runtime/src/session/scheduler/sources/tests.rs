use super::*;
use crate::session::scheduler::EnqueueError;
use TaskPriority::{Background, UserBlocking, UserVisible};
use serde_json::Value;
use std::time::Instant;

fn report(scheduler: &TaskScheduler) -> Value {
    serde_json::from_str(&scheduler.try_report().unwrap()).unwrap()
}

fn send(
    scheduler: &TaskScheduler,
    target: DispatchTarget,
    priority: TaskPriority,
) -> Result<(), EnqueueError> {
    let (reply, _) = std::sync::mpsc::sync_channel(1);
    scheduler.try_enqueue(
        priority,
        Command::Dispatch {
            sequence: 1,
            trace_cookie: 1,
            target,
            caller_thread_id: 0,
            reply,
        },
        0,
        0,
    )
}

#[test]
fn sources_map_at_the_queue_and_external_calls_keep_the_requested_rank() {
    for p in [UserBlocking, UserVisible, Background] {
        for source in [Source::Script, Source::External, Source::Modules] {
            assert_eq!(source.priority(p), p);
        }
        for source in [
            Source::Button,
            Source::Text,
            Source::Presented,
            Source::Viewport,
        ] {
            assert_eq!(source.priority(p), UserBlocking);
        }
        for source in [Source::Style, Source::Snapshot] {
            assert_eq!(source.priority(p), UserVisible);
        }
    }
    for scheduler in [
        TaskScheduler::with_frames(),
        TaskScheduler::weighted_frames(),
    ] {
        assert!(send(&scheduler, DispatchTarget::External(3), Background).is_ok());
        assert!(
            send(
                &scheduler,
                DispatchTarget::Viewport(4321., 100.),
                Background
            )
            .is_ok()
        );
        assert!(send(&scheduler, DispatchTarget::External(4), UserVisible).is_ok());
        let initial = report(&scheduler);
        assert!(!initial.to_string().contains("4321"));
        assert_eq!(initial["depth"], json!([1, 1, 1]));
        assert_eq!(initial["peak"], 3);
        assert_eq!(initial["commands"]["external"]["accepted"], 2);
        assert_eq!(initial["commands"]["viewport"]["accepted"], 1);
        let Some(ReadyTask::Command(item)) = scheduler.receive(None) else {
            panic!("명령이 필요하다")
        };
        assert!(matches!(
            item.command,
            Command::Dispatch {
                target: DispatchTarget::Viewport(..),
                ..
            }
        ));
        assert_eq!(report(&scheduler)["depth"], json!([0, 1, 1]));
        scheduler.reject_pending(-1, "작업자 실패");
        let end = report(&scheduler);
        assert_eq!(end["depth"], json!([0, 0, 0]));
        assert_eq!(
            end["commands"]["external"],
            json!({"accepted":2,"removed":0,"failed":2,"full":0})
        );
        assert_eq!(end["commands"]["viewport"]["removed"], 1);
        assert!(matches!(
            scheduler.receive(Some(Instant::now())),
            Some(ReadyTask::Timer)
        ));
        assert_eq!(report(&scheduler)["selected"]["timer"], 1);
        scheduler.stop();
        assert_eq!(report(&scheduler)["stopped"], true);
    }
}

#[test]
fn pressure_distinguishes_refused_and_removed_commands_without_waiting() {
    let scheduler = TaskScheduler::new();
    {
        let _held = scheduler.state.lock().unwrap();
        assert!(scheduler.try_report().is_none());
    }
    for id in 0..QUEUE_CAPACITY {
        assert!(send(&scheduler, DispatchTarget::External(id as i32), UserVisible).is_ok());
    }
    assert!(matches!(
        send(&scheduler, DispatchTarget::Viewport(0., 1.), UserBlocking),
        Err(EnqueueError::Full)
    ));
    let full = report(&scheduler);
    assert_eq!(full["peak"], QUEUE_CAPACITY);
    assert_eq!(full["depth"], json!([0, QUEUE_CAPACITY, 0]));
    assert_eq!(full["commands"]["viewport"]["full"], 1);
    assert_eq!(full["commands"]["viewport"]["accepted"], 0);
    scheduler.stop();
    assert!(matches!(
        send(&scheduler, DispatchTarget::External(1), UserVisible),
        Err(EnqueueError::Stopped)
    ));
    while scheduler.receive(None).is_some() {}
    let end = report(&scheduler);
    assert_eq!(end["commands"]["external"]["removed"], QUEUE_CAPACITY);
    assert_eq!(end["commands"]["external"]["full"], 0);
    assert_eq!(end["depth"], json!([0, 0, 0]));
    assert_eq!(end["peak"], QUEUE_CAPACITY);
    let mut value = u64::MAX;
    bump(&mut value);
    assert_eq!(value, u64::MAX);
}

#[cfg(feature = "cli-document-style")]
#[test]
fn style_refresh_is_visible_even_if_submitted_as_input() {
    let scheduler = TaskScheduler::for_document();
    assert!(
        send(
            &scheduler,
            DispatchTarget::AppStyle("sensitive-value".into()),
            UserBlocking
        )
        .is_ok()
    );
    let snapshot = report(&scheduler);
    assert_eq!(snapshot["depth"], json!([0, 1, 0]));
    assert_eq!(snapshot["commands"]["style"]["accepted"], 1);
    assert!(!snapshot.to_string().contains("sensitive-value"));
}
