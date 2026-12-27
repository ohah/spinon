use std::num::NonZeroU64;
use std::sync::Arc;

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, HostParent, OwnerId};

use super::{
    RuntimeConfirmedFrameError, RuntimeConfirmedFrameRegistry, RuntimePresentationToken,
    RuntimeRenderSnapshot, RuntimeSurfaceGeneration,
};
use crate::RuntimeRenderKey;

/// 한 세션의 UI 등록부와 JS 소유자 사이에서 공유할 불투명 식별자다.
#[derive(Clone, Debug)]
pub struct RuntimeButtonSession(Arc<()>);

#[derive(Clone, Copy, Debug)]
pub(super) struct ButtonGeometry {
    origin_px: [f32; 2],
    target: HostNodeHandle,
    owner: OwnerId,
}

/// 한 번 선택한 입력이다. 처리 시점에 좌표나 대상을 다시 고르지 않는다.
#[derive(Debug)]
pub struct RuntimeButtonClick {
    token: RuntimePresentationToken,
    key: RuntimeRenderKey,
    sequence: NonZeroU64,
    point_css_px: [f32; 2],
    target: HostNodeHandle,
    owner: OwnerId,
}

/// 단일 버튼의 제출·선택·전달 단계에서 처리하지 못한 이유다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeButtonInputError {
    Frame(RuntimeConfirmedFrameError),
    InputSequenceExhausted,
    NoPresentedFrame,
    InvalidFrameTransform,
    StaleRuntimeGeneration,
    StaleDocumentGeneration,
    DocumentRevisionMismatch,
    OutsideViewport,
    HitMiss,
    TargetDetached,
    OwnerMismatch,
    InvalidButtonRoot,
}

impl RuntimeConfirmedFrameRegistry {
    /// 같은 런타임을 식별할 때만 복제한다. 런타임 재생성 시 등록부도 새로 만든다.
    pub fn button_session(&self) -> RuntimeButtonSession {
        RuntimeButtonSession(Arc::clone(&self.registry_identity))
    }

    /// HostRoot 바로 아래의 HTML 버튼과 배율·원점을 제출 시점에 고정한다.
    pub fn submit_button(
        &mut self,
        snapshot: Arc<RuntimeRenderSnapshot>,
        document: &HostDocumentSnapshot,
        target: HostNodeHandle,
        origin_px: [f32; 2],
    ) -> Result<RuntimePresentationToken, RuntimeButtonInputError> {
        use RuntimeButtonInputError as Error;
        let key = snapshot.key();
        if key.generation() != document.generation() || target.generation() != key.generation() {
            return Err(Error::StaleDocumentGeneration);
        }
        if key.document_revision() != document.document_revision()
            || key.render_tree_revision() != document.render_tree_revision()
        {
            return Err(Error::DocumentRevisionMismatch);
        }
        let node = document.node(target).ok_or(Error::TargetDetached)?;
        if document.parent(target) != Some(HostParent::Root)
            || !matches!(node.kind(), HostNodeKind::Element(element)
                if element.namespace() == "http://www.w3.org/1999/xhtml" && element.local_name() == "button")
        {
            return Err(Error::InvalidButtonRoot);
        }
        if !origin_px.iter().all(|v| v.is_finite()) || snapshot.page_scale_transform().is_none() {
            return Err(Error::InvalidFrameTransform);
        }
        self.submit_frame(
            snapshot,
            Some(ButtonGeometry {
                origin_px,
                target,
                owner: node.owner(),
            }),
        )
        .map_err(Error::Frame)
    }

    /// 표시 확인과 직렬화된 UI 입력 시점에 물리 좌표를 CSS 좌표로 한 번 변환한다.
    pub fn select_button(
        &mut self,
        generation: RuntimeSurfaceGeneration,
        point_px: [f32; 2],
    ) -> Result<RuntimeButtonClick, RuntimeButtonInputError> {
        use RuntimeButtonInputError as Error;
        let sequence = self
            .next_input_sequence
            .ok_or(Error::InputSequenceExhausted)?;
        self.next_input_sequence = sequence.get().checked_add(1).and_then(NonZeroU64::new);
        if self.next_frame_id.is_none() {
            return Err(Error::Frame(RuntimeConfirmedFrameError::FrameIdExhausted));
        }
        if generation != self.surface_generation {
            return Err(Error::Frame(
                RuntimeConfirmedFrameError::StaleSurfaceGeneration,
            ));
        }
        let frame = self
            .current_confirmed
            .as_ref()
            .ok_or(Error::NoPresentedFrame)?;
        let button = frame.button.ok_or(Error::HitMiss)?;
        let scale = frame
            .snapshot
            .page_scale_transform()
            .ok_or(Error::InvalidFrameTransform)?
            .physical_scale();
        let viewport = frame.snapshot.viewport_css_px();
        if !point_px.iter().all(|v| v.is_finite()) {
            return Err(Error::InvalidFrameTransform);
        }
        let axis = |point: f32, origin: f32, size: f32| -> Result<f32, Error> {
            let css = (f64::from(point) - f64::from(origin)) / f64::from(scale);
            if css < 0. || css >= f64::from(size) || css as f32 >= size {
                return Err(Error::OutsideViewport);
            }
            Ok(css as f32)
        };
        let x = axis(point_px[0], button.origin_px[0], viewport.width())?;
        let y = axis(point_px[1], button.origin_px[1], viewport.height())?;
        if frame.hit_test_css_point(x, y) != Some(button.target.id()) {
            return Err(Error::HitMiss);
        }
        Ok(RuntimeButtonClick {
            token: frame.token.clone(),
            key: frame.snapshot.key(),
            sequence,
            point_css_px: [x, y],
            target: button.target,
            owner: button.owner,
        })
    }
}

impl RuntimeButtonClick {
    /// 다른 등록부가 발행한 입력은 대기열에 넣기 전에 거부한다.
    pub fn belongs_to(&self, session: &RuntimeButtonSession) -> bool {
        self.token.belongs_to(&session.0)
    }

    pub fn token(&self) -> &RuntimePresentationToken {
        &self.token
    }
    pub const fn key(&self) -> RuntimeRenderKey {
        self.key
    }
    pub const fn sequence(&self) -> NonZeroU64 {
        self.sequence
    }
    pub const fn point_css_px(&self) -> [f32; 2] {
        self.point_css_px
    }
    pub const fn target(&self) -> HostNodeHandle {
        self.target
    }
    pub const fn owner(&self) -> OwnerId {
        self.owner
    }

    /// 소유 스레드에서 처리기 조회 직전에 호출한다. 새 revision 자체는 거부 사유가 아니다.
    pub fn into_connected_target(
        self,
        session: &RuntimeButtonSession,
        document: &HostDocumentSnapshot,
        owner: OwnerId,
    ) -> Result<HostNodeHandle, RuntimeButtonInputError> {
        use RuntimeButtonInputError as Error;
        if !self.belongs_to(session) {
            return Err(Error::StaleRuntimeGeneration);
        }
        if self.key.generation() != document.generation() {
            return Err(Error::StaleDocumentGeneration);
        }
        if document.document_revision().get() < self.key.document_revision().get()
            || document.render_tree_revision().get() < self.key.render_tree_revision().get()
        {
            return Err(Error::DocumentRevisionMismatch);
        }
        if self.owner != owner {
            return Err(Error::OwnerMismatch);
        }
        let node = document.node(self.target).ok_or(Error::TargetDetached)?;
        if node.owner() != owner {
            return Err(Error::OwnerMismatch);
        }
        if document.parent(self.target) != Some(HostParent::Root) {
            return Err(Error::TargetDetached);
        }
        Ok(self.target)
    }
}

#[cfg(test)]
#[path = "button_tests.rs"]
mod tests;
