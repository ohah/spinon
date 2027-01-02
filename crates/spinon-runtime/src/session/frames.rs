use super::actor::wake_document;
use super::scheduler::TaskScheduler;
use super::ua_cascade::{TransitionFrame, TransitionWork};
use super::{
    ERR_ARGUMENT, ERR_CLOSED, ERR_QUEUE_FULL, OK, RuntimeCssProfile, RuntimeSession, lock,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

type FrameWake = Arc<dyn Fn(u64) + Send + Sync>;

#[derive(Clone, Copy)]
pub(super) struct FramePulse {
    received: Instant,
    age_us: u64,
}

impl FramePulse {
    pub(super) fn age_us(self) -> u64 {
        let waited = u64::try_from(self.received.elapsed().as_micros()).unwrap_or(u64::MAX);
        self.age_us.saturating_add(waited)
    }
}

struct PendingFrame {
    ready: Instant,
    pulse: FramePulse,
}

#[derive(Clone, Copy, Default)]
pub(super) struct FrameSignals {
    pub(super) accepted: u64,
    pub(super) replaced: u64,
    pub(super) discarded: u64,
    pub(super) rejected: u64,
}

#[derive(Default)]
pub(super) struct FrameSource {
    pub(super) signals: FrameSignals,
    epoch: u64,
    active: bool,
    last_id: u64,
    requested: bool,
    observing: bool,
    submitted: bool,
    /// 그린 장면에 진행 중인 전환이 있습니다. JS를 부르지 않고 스타일만 다시 계산합니다.
    animating: bool,
    /// 그린 장면까지 생긴 전환 이벤트를 문서에 보내야 합니다.
    has_events: bool,
    notified: bool,
    wake: Option<FrameWake>,
    pending: Option<PendingFrame>,
}

impl FrameSource {
    // 알림은 잠금을 놓은 뒤 호출한다. 전달 중 세대가 바뀌면 호스트가 무시한다.
    fn notification(&mut self) -> Option<(FrameWake, u64)> {
        if !self.active
            || !(self.needs_script() || self.animating)
            || self.notified
            || self.pending.is_some()
        {
            return None;
        }
        let wake = self.wake.clone()?;
        self.notified = true;
        Some((wake, self.epoch))
    }

    /// 프레임 신호를 JS에 전달해야 하는지 여부입니다.
    fn needs_script(&self) -> bool {
        self.requested || self.submitted || self.has_events
    }

    pub(super) fn ready_at(&self) -> Option<Instant> {
        self.pending.as_ref().map(|pending| pending.ready)
    }

    pub(super) fn take(&mut self) -> Option<FramePulse> {
        let pending = self.pending.take()?;
        self.notified = false;
        self.requested = false;
        self.submitted = false;
        self.has_events = false;
        Some(pending.pulse)
    }

    pub(super) fn discard_pending(&mut self) {
        if self.pending.take().is_some() {
            self.signals.discarded = self.signals.discarded.saturating_add(1);
        }
    }

    fn set_epoch(&mut self, epoch: u64) -> i32 {
        if self.active && epoch == self.epoch {
            return OK;
        }
        if epoch != 0 && epoch <= self.epoch {
            return ERR_ARGUMENT;
        }
        self.discard_pending();
        self.notified = false;
        self.active = epoch != 0;
        if self.active {
            self.epoch = epoch;
            self.last_id = 0;
        }
        OK
    }

    fn submit(&mut self, epoch: u64, id: u64, age_us: u64) -> i32 {
        if !self.active || epoch != self.epoch || id <= self.last_id {
            self.signals.rejected = self.signals.rejected.saturating_add(1);
            return ERR_ARGUMENT;
        }
        self.signals.accepted = self.signals.accepted.saturating_add(1);
        self.last_id = id;
        if self.animating && !self.needs_script() && self.pending.is_none() {
            // 전환만 기다린 신호는 JS 대기열에 넣지 않는다.
            self.notified = false;
            return OK;
        }
        // 새 신호가 대기 순서를 뒤로 밀지 않도록 첫 접수 시각을 유지한다.
        // 콜백의 경과 시간은 마지막 신호를 받은 뒤부터 더한다.
        let received = Instant::now();
        let pulse = FramePulse { received, age_us };
        if let Some(pending) = &mut self.pending {
            self.signals.replaced = self.signals.replaced.saturating_add(1);
            pending.pulse = pulse;
        } else {
            self.pending = Some(PendingFrame {
                ready: received,
                pulse,
            });
        }
        OK
    }
}

impl TaskScheduler {
    pub(super) fn update_frame_requests(&self, requested: bool, observing: bool) {
        let notify = {
            let mut state = lock(&self.state);
            let Some(source) = &mut state.frames else {
                return;
            };
            source.requested = requested;
            source.observing = observing;
            source.submitted &= observing;
            source.notification()
        };
        if let Some((wake, epoch)) = notify {
            wake(epoch);
        }
    }
}

impl RuntimeSession {
    /// 장면과 렌더러 잠금을 해제한 뒤 호출한다. 관찰 대상이나 진행 중인 전환, 보낼 전환 이벤트가 있을 때만 한 번
    /// 요청한다.
    pub fn notify_layout_submitted(&self) {
        let TransitionWork {
            is_animating,
            has_events,
        } = self.ua_cascade.handle().transition_work();
        let notify = {
            let mut state = lock(&self.scheduler.state);
            if state.stopped {
                return;
            }
            let Some(source) = state.frames.as_mut() else {
                return;
            };
            source.animating = is_animating;
            source.has_events |= has_events;
            source.submitted |= source.observing;
            if !source.observing && !is_animating && !source.has_events {
                return;
            }
            source.notification()
        };
        if let Some((wake, epoch)) = notify {
            wake(epoch);
        }
    }

    /// 활성화 전에 OS 프레임을 한 번씩 요청할 알림을 설치한다.
    pub fn register_frame_wakeup(&self, wake: Arc<dyn Fn(u64) + Send + Sync>) -> i32 {
        let control = lock(&self.control);
        let mut state = lock(&self.scheduler.state);
        if control.closing || state.stopped {
            return ERR_CLOSED;
        }
        let Some(source) = &mut state.frames else {
            return ERR_ARGUMENT;
        };
        if source.active || source.wake.is_some() {
            return ERR_ARGUMENT;
        }
        source.wake = Some(wake);
        OK
    }

    /// 플랫폼 프레임 신호를 공급하는 호스트용 세션이다. 최초 상태는 보류다.
    pub fn new_with_animation_frames() -> Result<(Self, String), String> {
        Self::start(
            RuntimeCssProfile::Default,
            None,
            None,
            TaskScheduler::with_frames(),
        )
    }

    /// 세 등급의 대기 작업을 8, 4, 1회씩 순환 선택하는 프레임 세션입니다.
    pub fn new_with_weighted_animation_frames() -> Result<(Self, String), String> {
        Self::start(
            RuntimeCssProfile::Default,
            None,
            None,
            TaskScheduler::weighted_frames(),
        )
    }

    /// 양수 세대는 활성화, 0은 보류다. 보류 전 세대는 재사용할 수 없다.
    pub fn set_frame_epoch(&self, epoch: u64) -> i32 {
        let control = lock(&self.control);
        if control.closing {
            return ERR_CLOSED;
        }
        let mut state = lock(&self.scheduler.state);
        if state.stopped {
            return ERR_CLOSED;
        }
        let Some(source) = &mut state.frames else {
            return ERR_ARGUMENT;
        };
        let result = source.set_epoch(epoch);
        if result != OK {
            return result;
        }
        let notify = source.notification();
        drop(state);
        drop(control);
        if let Some((wake, epoch)) = notify {
            wake(epoch);
        }
        OK
    }

    /// UI 스레드에서 대기하지 않는다. 프레임의 경과 시간은 마이크로초 단위다.
    pub fn try_submit_frame(&self, epoch: u64, id: u64, age_us: u64) -> i32 {
        let Ok(control) = self.control.try_lock() else {
            return ERR_QUEUE_FULL;
        };
        if control.closing {
            return ERR_CLOSED;
        }
        let Ok(mut state) = self.scheduler.state.try_lock() else {
            return ERR_QUEUE_FULL;
        };
        if state.stopped {
            return ERR_CLOSED;
        }
        let Some(source) = state.frames.as_mut() else {
            return ERR_ARGUMENT;
        };
        let animating = source.animating;
        let result = source.submit(epoch, id, age_us);
        if result != OK {
            return result;
        }
        self.scheduler.wake();
        drop(state);
        drop(control);
        if animating {
            self.advance_transitions(Duration::from_micros(age_us));
        }
        OK
    }

    /// 전환의 새 값을 요청하면 화면 갱신을 알린다. 아직 바꿀 값이 없으면 다음 프레임을 다시 요청한다.
    fn advance_transitions(&self, age: Duration) {
        let frame = self.ua_cascade.handle().advance_transitions(age);
        let notify = {
            let mut state = lock(&self.scheduler.state);
            let Some(source) = state.frames.as_mut() else {
                return;
            };
            source.animating = frame == TransitionFrame::Waiting;
            source.notification()
        };
        if frame == TransitionFrame::Requested {
            wake_document(&self.control);
        }
        if let Some((wake, epoch)) = notify {
            wake(epoch);
        }
    }
}
