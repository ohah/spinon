use super::scheduler::TaskScheduler;
use super::{
    ERR_ARGUMENT, ERR_CLOSED, ERR_QUEUE_FULL, OK, RuntimeCssProfile, RuntimeSession, lock,
};
use std::time::Instant;

#[derive(Clone, Copy)]
pub(super) struct FramePulse {
    pub(super) received: Instant,
    age_us: u64,
}

impl FramePulse {
    pub(super) fn age_us(self) -> u64 {
        let waited = u64::try_from(self.received.elapsed().as_micros()).unwrap_or(u64::MAX);
        self.age_us.saturating_add(waited)
    }
}

#[derive(Default)]
pub(super) struct FrameSource {
    epoch: u64,
    active: bool,
    last_id: u64,
    pub(super) pending: Option<FramePulse>,
}

impl FrameSource {
    fn set_epoch(&mut self, epoch: u64) -> i32 {
        if self.active && epoch == self.epoch {
            return OK;
        }
        if epoch != 0 && epoch <= self.epoch {
            return ERR_ARGUMENT;
        }
        self.pending = None;
        self.active = epoch != 0;
        if self.active {
            self.epoch = epoch;
            self.last_id = 0;
        }
        OK
    }

    fn submit(&mut self, epoch: u64, id: u64, age_us: u64) -> i32 {
        if !self.active || epoch != self.epoch || id <= self.last_id {
            return ERR_ARGUMENT;
        }
        self.last_id = id;
        self.pending = Some(FramePulse {
            received: Instant::now(),
            age_us,
        });
        OK
    }
}

impl RuntimeSession {
    /// 플랫폼 프레임 신호를 공급하는 호스트용 세션이다. 최초 상태는 보류다.
    pub fn new_with_animation_frames() -> Result<(Self, String), String> {
        Self::start(
            RuntimeCssProfile::Default,
            None,
            None,
            TaskScheduler::with_frames(),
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
        state
            .frames
            .as_mut()
            .map_or(ERR_ARGUMENT, |source| source.set_epoch(epoch))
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
        let result = source.submit(epoch, id, age_us);
        if result == OK {
            self.scheduler.wake();
        }
        result
    }
}
