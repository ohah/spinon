use super::HostDocumentBridge;
use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostParent, NodeId};
use std::time::{Duration, Instant};

// Chrome 터치 해제 뒤의 표본 사이에서 고른 값이다. 표시 프레임 수를 보장하지 않는다.
const TAP_INTERVAL: Duration = Duration::from_millis(150);

#[derive(Debug)]
pub(super) struct ActiveTap {
    target: HostNodeHandle,
    ancestors: Vec<HostNodeHandle>,
    expires: Instant,
}

impl HostDocumentBridge {
    fn ancestors(&self, target: HostNodeHandle) -> impl Iterator<Item = HostNodeHandle> + '_ {
        std::iter::successors(Some(target), |node| match self.document.parent(*node) {
            Some(HostParent::Node(parent)) => Some(parent),
            _ => None,
        })
        .skip(1)
    }

    // 제출 장면의 소유권과 버전을 검사한 뒤 호출한다. 클릭 대상과 적중 요소는 다를 수 있다.
    pub(crate) fn begin_tap(&mut self, node: NodeId, now: Instant) {
        if let Some(&target) = self.external_ids.keys().find(|h| h.id() == node)
            && self.document.is_connected(target)
        {
            self.active_tap = Some(ActiveTap {
                target,
                ancestors: self.ancestors(target).collect(),
                expires: now + TAP_INTERVAL,
            });
        }
    }

    // JS의 커밋이 성공한 경우에만 이전 경로를 폐기한다. 재연결되더라도 복구하지 않는다.
    pub(super) fn check_tap_path(&mut self) {
        if let Some(tap) = &self.active_tap
            && (!self.document.is_connected(tap.target)
                || self.ancestors(tap.target).ne(tap.ancestors.iter().copied()))
        {
            self.active_tap = None;
        }
    }

    pub(super) fn tap_snapshot(&self) -> HostDocumentSnapshot {
        let snapshot = self.document.snapshot();
        match &self.active_tap {
            Some(tap) => snapshot.with_tap_activation(tap.target),
            None => snapshot,
        }
    }

    pub(crate) fn tap_deadline(&self) -> Option<Instant> {
        self.active_tap.as_ref().map(|tap| tap.expires)
    }

    pub(crate) fn release_tap(&mut self) {
        self.active_tap = None;
    }
}
