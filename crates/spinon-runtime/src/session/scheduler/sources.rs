use super::{Command, QUEUE_CAPACITY, ReadyTask, TaskPriority, TaskScheduler};
use crate::session::{DispatchTarget, RuntimeSession, modules::Input};
use serde_json::json;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy)]
pub(in crate::session) enum Source {
    Script,
    Modules,
    External,
    Button,
    Presented,
    Text,
    Viewport,
    Style,
    Snapshot,
}

const SOURCES: [(Source, &str); 9] = [
    (Source::Script, "script"),
    (Source::Modules, "modules"),
    (Source::External, "external"),
    (Source::Button, "button"),
    (Source::Presented, "presented"),
    (Source::Text, "text"),
    (Source::Viewport, "viewport"),
    (Source::Style, "style"),
    (Source::Snapshot, "snapshot"),
];

impl Source {
    // 직접 제출하는 스크립트·모듈·외부 이벤트만 호출자가 등급을 고를 수 있다.
    pub(super) fn priority(self, requested: TaskPriority) -> TaskPriority {
        match self {
            Self::Button | Self::Presented | Self::Text | Self::Viewport => {
                TaskPriority::UserBlocking
            }
            Self::Style | Self::Snapshot => TaskPriority::UserVisible,
            Self::Script | Self::Modules | Self::External => requested,
        }
    }
}

impl Command {
    pub(super) fn source(&self) -> Source {
        match self {
            Self::Button(_) => Source::Button,
            Self::Eval { source, .. } => match source {
                Input::Script(_) => Source::Script,
                Input::Modules { .. } => Source::Modules,
            },
            Self::Dispatch { target, .. } => match target {
                DispatchTarget::External(_) => Source::External,
                DispatchTarget::Presented { .. } => Source::Presented,
                DispatchTarget::Text(..) | DispatchTarget::Selection(..) => Source::Text,
                DispatchTarget::Viewport(..) => Source::Viewport,
                #[cfg(feature = "cli-document-style")]
                DispatchTarget::AppStyle(_) => Source::Style,
            },
            #[cfg(any(
                feature = "s05-button-input-fixture-test",
                feature = "c14-1-live-v8-fixture-test",
                feature = "c11-1-grid-column-flow-mixed-cross-axis-fixture-test",
                feature = "c11-1-grid-intrinsic-tracks-fixture-test",
                feature = "c11-4-grid-track-sizing-fixture-test"
            ))]
            Self::SnapshotDocumentForFixture { .. } => Source::Snapshot,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Counts {
    accepted: u64,
    full: u64,
    removed: u64,
    failed: u64,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Pressure {
    commands: [Counts; SOURCES.len()],
    peak: usize,
    timers: u64,
    frames: u64,
    pub(super) closed_signals: crate::session::frames::FrameSignals,
    network: u64,
    settings: u64,
}

fn bump(n: &mut u64) {
    *n = n.saturating_add(1);
}

impl Pressure {
    pub(super) fn accepted(&mut self, source: Source, depth: usize) {
        self.peak = self.peak.max(depth);
        bump(&mut self.commands[source as usize].accepted);
    }

    pub(super) fn full(&mut self, source: Source) {
        bump(&mut self.commands[source as usize].full);
    }

    pub(super) fn failed(&mut self, command: &Command) {
        bump(&mut self.commands[command.source() as usize].failed);
    }

    pub(super) fn selected(&mut self, task: &ReadyTask) {
        match task {
            ReadyTask::Command(queued) => {
                bump(&mut self.commands[queued.command.source() as usize].removed)
            }
            ReadyTask::Timer => bump(&mut self.timers),
            ReadyTask::Frame(_) => bump(&mut self.frames),
            #[cfg(feature = "network-host")]
            ReadyTask::Network(_) => bump(&mut self.network),
            #[cfg(feature = "settings-host")]
            ReadyTask::Settings(_) => bump(&mut self.settings),
        }
    }
}

impl TaskScheduler {
    pub(in crate::session) fn try_report(&self) -> Option<String> {
        self.try_sample().map(|(_, counts)| counts.to_string())
    }

    fn try_sample(&self) -> Option<(bool, serde_json::Value)> {
        // 스케줄러를 쥔 동안에는 고정 크기 계수만 복사한다. 보고서 생성은 잠금 밖에서 한다.
        let (pressure, depth, stopped, weighted, signals, pending) = {
            let state = self.state.try_lock().ok()?;
            (
                state.pressure,
                state.queue.depths(),
                state.stopped,
                state.cycle.is_some(),
                state
                    .frames
                    .as_ref()
                    .map_or(state.pressure.closed_signals, |s| s.signals),
                state
                    .frames
                    .as_ref()
                    .is_some_and(|s| s.ready_at().is_some()),
            )
        };
        let mut commands = serde_json::Map::new();
        for (source, name) in SOURCES {
            let counts = pressure.commands[source as usize];
            commands.insert(
                name.into(),
                json!({
                    "accepted": counts.accepted, "full": counts.full,
                    "removed": counts.removed, "failed": counts.failed,
                }),
            );
        }
        let mut report = json!({
            "version":"0.1.0-draft",
            "capacity":QUEUE_CAPACITY, "peak":pressure.peak, "depth":depth,
            "stopped":stopped, "commands":commands,
            "selected":{
                "timer":pressure.timers, "frame":pressure.frames,
                "network":pressure.network, "settings":pressure.settings,
            },
        });
        // 신호가 한 번도 없으면 이전 보고서의 필드 구성을 유지한다.
        if signals.accepted != 0 || signals.rejected != 0 {
            report["frameSignals"] = json!({
                "accepted":signals.accepted, "replaced":signals.replaced,
                "discarded":signals.discarded, "rejected":signals.rejected,
                "pending":u8::from(pending),
            });
        }
        Some((weighted, report))
    }
}

impl RuntimeSession {
    /// 개발 조사에서 가중 순환 여부와 출처별 통계를 같은 잠금 구간에서 얻습니다.
    #[cfg(feature = "cli-document-inspect")]
    pub fn try_scheduler_sample(&self) -> Option<(bool, serde_json::Value)> {
        self.scheduler.try_sample()
    }

    /// 명령 출처별 대기열 통계를 반환합니다. 경합 중에는 기다리지 않고 None을 반환합니다.
    pub fn try_scheduler_report(&self) -> Option<String> {
        self.scheduler.try_report()
    }
}
