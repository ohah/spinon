use super::{ReadyTask, SchedulerState, TaskPriority};
use std::time::Instant;

#[cfg(test)]
mod tests;

// 같은 시각이면 먼저 나열한 출처를 고른다. 기존의 엄격한 선택 순서도 유지한다.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum Visible {
    #[cfg(feature = "settings-host")]
    Settings,
    #[cfg(feature = "network-host")]
    Network,
    Command,
    Timer,
    Frame,
}

const SLOTS: usize = 13;

fn priority(slot: usize) -> TaskPriority {
    match slot {
        0..8 => TaskPriority::UserBlocking,
        8..12 => TaskPriority::UserVisible,
        _ => TaskPriority::Background,
    }
}

impl SchedulerState {
    fn first_visible(&self, deadline: Option<Instant>, now: Instant) -> Option<Visible> {
        [
            #[cfg(feature = "settings-host")]
            self.settings
                .front()
                .filter(|_| !self.timers_paused)
                .map(|r| (r.ready, Visible::Settings)),
            #[cfg(feature = "network-host")]
            self.network
                .replies
                .front()
                .filter(|_| !self.timers_paused)
                .map(|r| (r.ready, Visible::Network)),
            self.queue
                .front(TaskPriority::UserVisible)
                .map(|r| (r.enqueued_at, Visible::Command)),
            deadline
                .filter(|due| *due <= now)
                .map(|due| (due, Visible::Timer)),
            self.frames
                .as_ref()
                .and_then(|s| s.pending)
                .map(|f| (f.received, Visible::Frame)),
        ]
        .into_iter()
        .flatten()
        .min()
        .map(|(_, entry)| entry)
    }

    fn take_visible(&mut self, source: Visible) -> Option<ReadyTask> {
        match source {
            #[cfg(feature = "settings-host")]
            Visible::Settings => self.settings.pop_front().map(ReadyTask::Settings),
            #[cfg(feature = "network-host")]
            Visible::Network => self.network.take().map(ReadyTask::Network),
            Visible::Command => self
                .queue
                .pop(TaskPriority::UserVisible)
                .map(ReadyTask::Command),
            Visible::Timer => Some(ReadyTask::Timer),
            Visible::Frame => {
                let source = self.frames.as_mut()?;
                let frame = source.pending?;
                source.selected();
                Some(ReadyTask::Frame(frame))
            }
        }
    }

    pub(super) fn select(&mut self, deadline: Option<Instant>, now: Instant) -> Option<ReadyTask> {
        if self.stopped {
            return self.queue.pop_next().map(ReadyTask::Command);
        }
        let visible = self.first_visible(deadline, now);
        let Some(cursor) = self.cycle else {
            return self
                .queue
                .pop(TaskPriority::UserBlocking)
                .map(ReadyTask::Command)
                .or_else(|| visible.and_then(|v| self.take_visible(v)))
                .or_else(|| {
                    self.queue
                        .pop(TaskPriority::Background)
                        .map(ReadyTask::Command)
                });
        };
        // 등급이 비어 있어도 다음 바퀴의 몫은 당겨 쓰지 않는다.
        for step in 0..SLOTS {
            let slot = (cursor + step) % SLOTS;
            let task = match priority(slot) {
                TaskPriority::UserVisible => visible.and_then(|v| self.take_visible(v)),
                class => self.queue.pop(class).map(ReadyTask::Command),
            };
            if task.is_some() {
                self.cycle = Some((slot + 1) % SLOTS);
                return task;
            }
        }
        None
    }
}
