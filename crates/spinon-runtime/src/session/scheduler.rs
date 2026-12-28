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
    pub(super) frames: Option<FrameSource>,
    #[cfg(feature = "network-host")]
    pub(super) network: super::network::Queue,
    #[cfg(feature = "settings-host")]
    pub(super) settings: std::collections::VecDeque<super::settings::Reply>,
}

#[cfg(any(feature = "network-host", feature = "settings-host"))]
impl SchedulerState {
    fn can_deliver(&self, ready: Instant, deadline: Option<Instant>) -> bool {
        !self.stopped
            && !self.timers_paused
            && deadline.is_none_or(|due| ready <= due)
            && self
                .frames
                .as_ref()
                .and_then(|source| source.pending)
                .is_none_or(|frame| ready <= frame.received)
            && self.queue.front(TaskPriority::UserBlocking).is_none()
            && self
                .queue
                .front(TaskPriority::UserVisible)
                .is_none_or(|command| ready <= command.enqueued_at)
    }
}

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

impl TaskScheduler {
    pub(super) fn new() -> Self {
        Self {
            state: Mutex::new(SchedulerState {
                queue: PriorityQueue::new(),
                stopped: false,
                timers_paused: false,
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
        if state.queue.len() >= QUEUE_CAPACITY {
            return Err(EnqueueError::Full);
        }

        state.queue.push(
            priority,
            QueuedCommand {
                command,
                // 큐 잠금과 용량 검사를 통과한 뒤, 삽입 직전에 기록해 잠금 대기를 제외합니다.
                enqueued_at: Instant::now(),
                submission_lock_wait_us,
                control_lock_wait_us,
                scheduler_lock_wait_us,
            },
        );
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

    #[cfg(feature = "settings-host")]
    fn settings_first(&self, state: &SchedulerState, ready: Instant) -> bool {
        #[cfg(feature = "network-host")]
        {
            state
                .network
                .replies
                .front()
                .is_none_or(|other| ready <= other.ready)
        }
        #[cfg(not(feature = "network-host"))]
        {
            let _ = (state, ready);
            true
        }
    }

    pub(super) fn receive(&self, deadline: Option<Instant>) -> Option<ReadyTask> {
        let mut state = lock(&self.state);
        loop {
            // 만료된 타이머는 만료 시각에 들어온 일반 작업 하나로 간주한다.
            // 한 건 처리 뒤에는 입력·해제·종료와 다음 만료 시각을 다시 확인한다.
            // 보류 중에는 지난 기한으로 즉시 깨어나는 반복도 막는다.
            // 재개 통지를 받으면 호출 때 받은 원래 기한과 다시 비교한다.
            let deadline = deadline.filter(|_| !state.timers_paused);
            let now = Instant::now();
            #[cfg(feature = "settings-host")]
            if let Some(reply) = state.settings.front()
                && self.settings_first(&state, reply.ready)
                && state.can_deliver(reply.ready, deadline)
                && let Some(reply) = state.settings.pop_front()
            {
                return Some(ReadyTask::Settings(reply));
            }
            #[cfg(feature = "network-host")]
            if let Some(reply) = state.network.replies.front()
                && state.can_deliver(reply.ready, deadline)
                && let Some(reply) = state.network.take()
            {
                return Some(ReadyTask::Network(reply));
            }
            // 입력을 우선하고, 그 외에는 먼저 준비된 화면 신호·타이머·일반 작업을 고른다.
            if !state.stopped
                && let Some(frame) = state.frames.as_ref().and_then(|source| source.pending)
                && deadline.is_none_or(|due| frame.received < due)
                && state.queue.front(TaskPriority::UserBlocking).is_none()
                && state
                    .queue
                    .front(TaskPriority::UserVisible)
                    .is_none_or(|command| frame.received < command.enqueued_at)
            {
                if let Some(source) = &mut state.frames {
                    source.selected();
                }
                return Some(ReadyTask::Frame(frame));
            }
            if !state.stopped
                && let Some(due) = deadline
                && due <= now
                && state.queue.front(TaskPriority::UserBlocking).is_none()
                && state
                    .queue
                    .front(TaskPriority::UserVisible)
                    .is_none_or(|command| command.enqueued_at > due)
            {
                return Some(ReadyTask::Timer);
            }
            if let Some(command) = state.queue.pop_next() {
                return Some(ReadyTask::Command(command));
            }
            if state.stopped {
                return None;
            }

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
        state.frames = None;
        #[cfg(feature = "network-host")]
        state.network.stop();
        #[cfg(feature = "settings-host")]
        state.settings.clear();
        self.available.notify_all();
    }

    pub(super) fn reject_pending(&self, status: i32, report: &str) {
        let mut state = lock(&self.state);
        while let Some(command) = state.queue.pop_next() {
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
