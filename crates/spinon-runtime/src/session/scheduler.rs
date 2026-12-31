use super::frames::{FramePulse, FrameSource};
use super::report::append_early_error_context;
use super::trace::{TraceSection, send_reply};
use super::{Command, OperationResponse, QUEUE_CAPACITY, TaskPriority, lock};
use spinon_core::PriorityQueue;
use std::sync::{Condvar, Mutex};
use std::time::Instant;

pub(super) struct SchedulerState {
    pub(super) queue: PriorityQueue<QueuedCommand>,
    pub(super) stopped: bool,
    timers_paused: bool,
    cycle: Option<usize>,
    pressure: sources::Pressure,
    pub(super) frames: Option<FrameSource>,
    #[cfg(feature = "network-host")]
    pub(super) network: super::network::Queue,
    #[cfg(feature = "settings-host")]
    pub(super) settings: std::collections::VecDeque<super::settings::Reply>,
}

mod select;
mod sources;

pub(super) enum ReadyTask {
    Command(QueuedCommand),
    Timer,
    Frame(FramePulse),
    #[cfg(feature = "network-host")]
    Network(super::network::Reply),
    #[cfg(feature = "settings-host")]
    Settings(super::settings::Reply),
}

pub(super) struct QueuedCommand {
    pub(super) command: Command,
    pub(super) enqueued_at: Instant,
    pub(super) submission_lock_wait_us: u128,
    pub(super) control_lock_wait_us: u128,
    pub(super) scheduler_lock_wait_us: u128,
}

pub(super) struct TaskScheduler {
    pub(super) state: Mutex<SchedulerState>,
    available: Condvar,
    #[cfg(feature = "network-host")]
    pub(super) origin: Option<url::Url>,
    #[cfg(feature = "settings-host")]
    pub(super) settings: Option<super::settings::Store>,
}

pub(super) enum EnqueueError {
    Full,
    Stopped,
}

#[derive(Debug)]
pub(super) struct TapExpired;

impl TaskScheduler {
    pub(super) fn new() -> Self {
        Self {
            state: Mutex::new(SchedulerState {
                queue: PriorityQueue::new(),
                stopped: false,
                timers_paused: false,
                cycle: None,
                pressure: Default::default(),
                frames: None,
                #[cfg(feature = "network-host")]
                network: Default::default(),
                #[cfg(feature = "settings-host")]
                settings: Default::default(),
            }),
            available: Condvar::new(),
            #[cfg(feature = "network-host")]
            origin: None,
            #[cfg(feature = "settings-host")]
            settings: None,
        }
    }

    pub(super) fn with_frames() -> Self {
        let scheduler = Self::new();
        lock(&scheduler.state).frames = Some(FrameSource::default());
        scheduler
    }

    pub(super) fn for_document() -> Self {
        if cfg!(feature = "weighted-app-scheduler") {
            Self::weighted_frames()
        } else {
            Self::with_frames()
        }
    }

    pub(super) fn weighted_frames() -> Self {
        let scheduler = Self::with_frames();
        lock(&scheduler.state).cycle = Some(0);
        scheduler
    }

    pub(super) fn policy_name(&self) -> &'static str {
        if lock(&self.state).cycle.is_some() {
            "weighted-8-4-1-fifo"
        } else {
            "strict-priority-fifo"
        }
    }

    pub(super) fn wake(&self) {
        self.available.notify_one();
    }

    pub(super) fn try_enqueue(
        &self,
        priority: TaskPriority,
        command: Command,
        submission_lock_wait_us: u128,
        control_lock_wait_us: u128,
    ) -> Result<(), EnqueueError> {
        let _trace = TraceSection::new(c"SpinonR05:scheduler-enqueue");
        let lock_started_at = Instant::now();
        let mut state = lock(&self.state);
        let scheduler_lock_wait_us = lock_started_at.elapsed().as_micros();
        self.enqueue_locked(
            &mut state,
            priority,
            command,
            submission_lock_wait_us,
            control_lock_wait_us,
            scheduler_lock_wait_us,
        )
    }

    pub(super) fn enqueue_button(
        &self,
        button: Box<super::button::QueuedButton>,
    ) -> Result<(), EnqueueError> {
        let mut state = self.state.try_lock().map_err(|_| EnqueueError::Full)?;
        self.enqueue_locked(
            &mut state,
            TaskPriority::UserBlocking,
            Command::Button(button),
            0,
            0,
            0,
        )
    }

    fn enqueue_locked(
        &self,
        state: &mut SchedulerState,
        priority: TaskPriority,
        command: Command,
        submission_lock_wait_us: u128,
        control_lock_wait_us: u128,
        scheduler_lock_wait_us: u128,
    ) -> Result<(), EnqueueError> {
        if state.stopped {
            return Err(EnqueueError::Stopped);
        }
        let source = command.source();
        if state.queue.len() >= QUEUE_CAPACITY {
            state.pressure.full(source);
            return Err(EnqueueError::Full);
        }

        state.queue.push(
            source.priority(priority),
            QueuedCommand {
                command,
                // 큐 잠금과 용량 검사를 통과한 뒤, 삽입 직전에 기록해 잠금 대기를 제외합니다.
                enqueued_at: Instant::now(),
                submission_lock_wait_us,
                control_lock_wait_us,
                scheduler_lock_wait_us,
            },
        );
        state.pressure.accepted(source, state.queue.len());
        self.available.notify_one();
        Ok(())
    }

    pub(super) fn set_timers_paused(&self, paused: bool) -> bool {
        let mut state = lock(&self.state);
        if state.stopped {
            return false;
        }
        if state.timers_paused != paused {
            state.timers_paused = paused;
            self.available.notify_one();
        }
        true
    }

    #[cfg(test)]
    pub(super) fn receive(&self, deadline: Option<Instant>) -> Option<ReadyTask> {
        self.receive_until(deadline, None)
            .expect("탭 기한이 없습니다")
    }

    pub(super) fn receive_until(
        &self,
        deadline: Option<Instant>,
        tap_deadline: Option<Instant>,
    ) -> Result<Option<ReadyTask>, TapExpired> {
        let mut state = lock(&self.state);
        loop {
            // 만료된 타이머는 만료 시각에 들어온 일반 작업 하나로 간주한다.
            // 한 건 처리 뒤에는 입력·해제·종료와 다음 만료 시각을 다시 확인한다.
            // 보류 중에는 지난 기한으로 즉시 깨어나는 반복도 막는다.
            // 재개 통지를 받으면 호출 때 받은 원래 기한과 다시 비교한다.
            let deadline = deadline.filter(|_| !state.timers_paused);
            let now = Instant::now();
            // 탭 해제는 JS 타이머 중단이나 연속 입력의 영향을 받지 않는다.
            if !state.stopped && tap_deadline.is_some_and(|due| due <= now) {
                return Err(TapExpired);
            }
            if let Some(task) = state.select(deadline, now) {
                state.pressure.selected(&task);
                return Ok(Some(task));
            }
            if state.stopped {
                return Ok(None);
            }
            let deadline = deadline.into_iter().chain(tap_deadline).min();

            let _trace = TraceSection::new(c"SpinonR05:actor-condvar-wait");
            state = if let Some(due) = deadline {
                self.available
                    .wait_timeout(state, due.saturating_duration_since(now))
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .0
            } else {
                self.available
                    .wait(state)
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
            };
        }
    }

    pub(super) fn stop(&self) {
        let mut state = lock(&self.state);
        state.stopped = true;
        // 깨우기 콜백은 해제하고, 마지막 대기의 폐기까지 포함한 숫자만 보관한다.
        if let Some(mut source) = state.frames.take() {
            source.discard_pending();
            state.pressure.closed_signals = source.signals;
        }
        #[cfg(feature = "network-host")]
        state.network.stop();
        #[cfg(feature = "settings-host")]
        state.settings.clear();
        self.available.notify_all();
    }

    pub(super) fn reject_pending(&self, status: i32, report: &str) {
        let mut state = lock(&self.state);
        while let Some(command) = state.queue.pop_next() {
            state.pressure.failed(&command.command);
            let (sequence, trace_cookie, operation, caller_thread_id, reply) = match command.command
            {
                Command::Button(button) => {
                    button.reject(super::RuntimeButtonDispatchError::Worker);
                    continue;
                }
                Command::Eval {
                    sequence,
                    trace_cookie,
                    caller_thread_id,
                    reply,
                    ..
                } => (sequence, trace_cookie, "eval", caller_thread_id, reply),
                Command::Dispatch {
                    sequence,
                    trace_cookie,
                    caller_thread_id,
                    reply,
                    ..
                } => (sequence, trace_cookie, "dispatch", caller_thread_id, reply),
                #[cfg(any(
                    feature = "s05-button-input-fixture-test",
                    feature = "c14-1-live-v8-fixture-test",
                    feature = "c11-1-grid-column-flow-mixed-cross-axis-fixture-test",
                    feature = "c11-1-grid-intrinsic-tracks-fixture-test",
                    feature = "c11-4-grid-track-sizing-fixture-test"
                ))]
                Command::SnapshotDocumentForFixture { reply } => {
                    let _ = reply.send(Err(format!("{report} status={status}")));
                    continue;
                }
            };
            let mut response = OperationResponse {
                status,
                report: report.to_owned(),
            };
            append_early_error_context(
                &mut response,
                sequence,
                trace_cookie,
                operation,
                caller_thread_id,
                None,
            );
            send_reply(reply, response, trace_cookie);
        }
    }
}
