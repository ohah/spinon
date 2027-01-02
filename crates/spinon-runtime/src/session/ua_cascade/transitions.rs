//! 진행 중인 전환을 프레임마다 새 시각의 값으로 다시 계산하도록 요청합니다.
//!
//! 문서가 그대로여도 스타일 번호를 올려 새 장면을 만듭니다. 입력과 조회는 같은 문서에서 시각만 다른 장면을 모두
//! 현재 장면으로 봅니다. 그렇지 않으면 전환 중에 누른 버튼이 오래된 장면의 입력으로 버려집니다.

use super::{
    RuntimeLayoutCompleted, RuntimeLayoutState, RuntimeUaCascadeCompleted, RuntimeUaCascadeHandle,
    State, request_latest,
};
use spinon_core::{HostDocumentSnapshot, StyleRevision};
use spinon_render::RuntimeRenderKey;
use spinon_style::StyleTransitions;
use std::sync::Arc;
#[cfg(test)]
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// 전환의 시각을 재는 시계입니다. 세션을 만든 때부터 흐른 초를 씁니다.
pub(super) struct Clock {
    origin: Instant,
    #[cfg(test)]
    fixed: Mutex<Option<f64>>,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            origin: Instant::now(),
            #[cfg(test)]
            fixed: Mutex::new(None),
        }
    }
}

impl Clock {
    /// `age`만큼 전의 시각입니다.
    pub(super) fn before(&self, age: Duration) -> f64 {
        #[cfg(test)]
        if let Some(time) = *super::lock(&self.fixed) {
            return time - age.as_secs_f64();
        }
        self.origin.elapsed().saturating_sub(age).as_secs_f64()
    }
}

/// 계산 스레드가 보관하는 전환입니다. 게시한 화면의 전환만 다음 계산으로 이어집니다.
#[derive(Default)]
pub(super) struct TransitionHistory {
    generation: u64,
    pub(super) time: f64,
    shown: StyleTransitions,
    next: Option<StyleTransitions>,
}

impl TransitionHistory {
    /// 문서를 바꾸면 이전 문서의 요소와 견주지 않습니다.
    pub(super) fn begin(&mut self, generation: u64, time: f64) {
        if self.generation != generation {
            *self = Self {
                generation,
                ..Self::default()
            };
        }
        self.time = time;
        self.next = None;
    }

    pub(super) fn shown(&self) -> &StyleTransitions {
        &self.shown
    }

    /// 한 요청을 여러 번 계산하면 마지막 계산만 남깁니다.
    pub(super) fn set_next(&mut self, next: StyleTransitions) {
        self.next = Some(next);
    }

    pub(super) fn next_change(&self) -> Option<f64> {
        self.next.as_ref().and_then(StyleTransitions::next_change)
    }

    /// 계산한 화면을 게시했으면 다음 계산의 기준으로 삼고, 아니면 버립니다.
    pub(super) fn finish(&mut self, published: bool) {
        let next = self.next.take();
        if let Some(next) = next.filter(|_| published) {
            self.shown = next;
        }
    }
}

/// 전환의 직전 시각에 게시한 결과입니다.
pub(super) type EarlierSample = (Arc<RuntimeUaCascadeCompleted>, Arc<RuntimeLayoutCompleted>);

/// 프레임 신호를 받은 뒤 할 일입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::session) enum TransitionFrame {
    /// 진행 중인 전환이 없습니다.
    Idle,
    /// 계산이 끝나지 않았거나 지연 시간이 남아 다음 프레임에 다시 확인합니다.
    Waiting,
    /// 새 값을 계산하도록 요청했습니다. 그 장면을 그린 뒤 다음 프레임을 요청합니다.
    Requested,
}

impl State {
    /// 같은 문서와 환경에서 전환의 시각만 다를 수 있는 스타일 번호인지 여부입니다.
    pub(super) fn is_current_sample(&self, style: StyleRevision) -> bool {
        self.requested
            .is_some_and(|request| (self.first_sample..=request.style_revision).contains(&style))
    }

    fn document_of(&self, key: RuntimeRenderKey) -> Option<&Arc<HostDocumentSnapshot>> {
        let request = self.requested?;
        self.document.as_ref().filter(|document| {
            document.generation() == key.generation()
                && document.document_revision() == key.document_revision()
                && document.render_tree_revision() == key.render_tree_revision()
                && request.environment_revision == key.environment_revision().get()
        })
    }
}

impl RuntimeUaCascadeHandle {
    /// 장면을 만든 문서입니다. 문서나 환경이 바뀌었으면 `None`입니다.
    pub(in crate::session) fn document_for_scene(
        &self,
        key: RuntimeRenderKey,
    ) -> Option<Arc<HostDocumentSnapshot>> {
        let state = super::lock(&self.shared.state);
        let document = state.document_of(key)?;
        state
            .is_current_sample(key.style_revision())
            .then(|| Arc::clone(document))
    }

    /// 더 새로 그릴 장면이 없는지 여부입니다. 전환의 새 값을 요청했으면 같은 문서의 장면도 오래된 것입니다.
    pub(in crate::session) fn is_latest_scene(&self, key: RuntimeRenderKey) -> bool {
        let state = super::lock(&self.shared.state);
        state.document_of(key).is_some()
            && state
                .requested
                .is_some_and(|request| request.style_revision == key.style_revision())
    }

    pub(in crate::session) fn has_transitions(&self) -> bool {
        super::lock(&self.shared.state).next_change.is_some()
    }

    /// `age` 전에 시작한 프레임의 값으로 다시 계산하도록 요청합니다. 잠금을 기다리지 않습니다.
    pub(in crate::session) fn advance_transitions(&self, age: Duration) -> TransitionFrame {
        let time = self.shared.clock.before(age);
        let Ok(mut state) = self.shared.state.try_lock() else {
            return TransitionFrame::Waiting;
        };
        if state.closing || !state.worker_available {
            return TransitionFrame::Idle;
        }
        let Some(next) = state.next_change else {
            return TransitionFrame::Idle;
        };
        if state.layout_status == RuntimeLayoutState::Pending || next > time {
            return TransitionFrame::Waiting;
        }
        let Some(revision) = state.style_revision.checked_next() else {
            return TransitionFrame::Idle;
        };
        let first_sample = state.first_sample;
        let earlier = state.completed.take().zip(state.layout_completed.take());
        let document = state.document.clone();
        state.style_revision = revision;
        request_latest(&self.shared, &mut state, document, false);
        state.first_sample = first_sample;
        state.earlier = earlier;
        state.sample_time = Some(time);
        TransitionFrame::Requested
    }

    #[cfg(test)]
    pub(in crate::session) fn fix_clock(&self, time: f64) {
        *super::lock(&self.shared.clock.fixed) = Some(time);
    }
}
