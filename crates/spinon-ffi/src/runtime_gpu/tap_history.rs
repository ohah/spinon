#[cfg(test)]
mod tests;

use super::presentation::css_point;
use spinon_core::{HostDocumentSnapshot, HostNodeKind, NodeId};
use spinon_render::{RuntimeRenderBox, RuntimeRenderSnapshot};
use std::collections::VecDeque;
use std::sync::Arc;

// 작은 문서에서는 더 많은 연속 제출을 비교하되, 기존 네 장의 노드·상자 예산을 넘지 않는다.
const MAX_FRAMES: usize = 16;
const MAX_NODES: usize = 256;
const HISTORY_BUDGET: usize = 4 * MAX_NODES;

struct Frame {
    revision: u64,
    sequence: u64,
    doc: Arc<HostDocumentSnapshot>,
    scene: Arc<RuntimeRenderSnapshot>,
}

impl Frame {
    fn button_at(&self, point: [f32; 2]) -> Option<(NodeId, &RuntimeRenderBox)> {
        let [x, y] = css_point(&self.scene, point);
        let id = self.scene.hit_test_element(x, y)?;
        let handle = self.doc.connected_handle(id)?;
        let HostNodeKind::Element(button) = self.doc.node(handle)?.kind() else {
            return None;
        };
        if button.local_name() != "button"
            || button.attributes().iter().any(|(name, value)| {
                name.namespace().is_none()
                    && match name.local_name() {
                        "disabled" | "data-spinon-back" => true,
                        "id" => matches!(
                            value.to_string_lossy().as_str(),
                            "spinon-camera-permission"
                                | "spinon-haptic-selection"
                                | "spinon-file-picker"
                        ),
                        _ => false,
                    }
            })
            || self.scene.box_place(id).map().is_some()
        {
            return None;
        }
        Some((id, self.scene.boxes().iter().find(|b| b.node_id() == id)?))
    }
}

#[derive(Default)]
pub(super) struct TapHistory(VecDeque<Frame>);

impl TapHistory {
    pub(super) fn remember(
        &mut self,
        revision: u64,
        sequence: u64,
        doc: Arc<HostDocumentSnapshot>,
        scene: Arc<RuntimeRenderSnapshot>,
    ) {
        if revision == 0
            || doc.node_count() > MAX_NODES
            || scene.boxes().len() > MAX_NODES
            || !scene.images().is_empty()
        {
            self.0.clear();
            return;
        }
        if self
            .0
            .back()
            .is_some_and(|last| last.revision.checked_add(1) != Some(revision))
        {
            self.0.clear();
        }
        // 가장 새 결과부터 두 한도를 모두 만족하는 연속 구간만 남긴다.
        let mut nodes = doc.node_count();
        let mut boxes = scene.boxes().len();
        let mut keep = 0;
        for frame in self.0.iter().rev().take(MAX_FRAMES - 1) {
            nodes += frame.doc.node_count();
            boxes += frame.scene.boxes().len();
            if nodes > HISTORY_BUDGET || boxes > HISTORY_BUDGET {
                break;
            }
            keep += 1;
        }
        self.0.drain(..self.0.len() - keep);
        self.0.push_back(Frame {
            revision,
            sequence,
            doc,
            scene,
        });
    }

    // 처음과 끝 사이의 잠깐 가림이나 바뀐 대상도 거절한다.
    pub(super) fn matches(&self, from: u64, to: u64, sequence: u64, point: [f32; 2]) -> bool {
        if from == 0 || from >= to || point.iter().any(|v| !v.is_finite() || *v < 0.) {
            return false;
        }
        let Some(current) = self.0.back() else {
            return false;
        };
        if current.revision != to || current.sequence != sequence {
            return false;
        }
        self.continuous(current, from, point, 1)
    }

    // 소유 스레드가 JS를 실행하기 전에 거절해 호스트가 한 번 더 그린 장면이다.
    // 메인 화면 순번은 아직 발행하지 않았으므로 보관한 마지막 결과도 함께 비교한다.
    pub(super) fn still_matches(
        &self,
        revisions: [u64; 2],
        sequence: u64,
        point: [f32; 2],
        doc: Arc<HostDocumentSnapshot>,
        scene: Arc<RuntimeRenderSnapshot>,
    ) -> bool {
        let [from, to] = revisions;
        if from == 0
            || from > to
            || point.iter().any(|v| !v.is_finite() || *v < 0.)
            || !self
                .0
                .back()
                .is_some_and(|f| f.revision == to && sequence > f.sequence)
        {
            return false;
        }
        self.continuous(
            &Frame {
                revision: to,
                sequence,
                doc,
                scene,
            },
            from,
            point,
            0,
        )
    }

    fn continuous(&self, current: &Frame, from: u64, point: [f32; 2], skip: usize) -> bool {
        let Some((id, bounds)) = current.button_at(point) else {
            return false;
        };
        let Some(node) = current.doc.connected_handle(id) else {
            return false;
        };
        let text = current.doc.text_content(node);
        let key = current.scene.key();
        for item in self.0.iter().rev().skip(skip) {
            if item.scene.key().generation() != key.generation()
                || item.scene.key().scroll_state_revision() != key.scroll_state_revision()
                || item.scene.page_scale_transform() != current.scene.page_scale_transform()
                || item.scene.viewport_css_px() != current.scene.viewport_css_px()
                || item.button_at(point) != Some((id, bounds))
                || item.doc.node(node) != current.doc.node(node)
                || item.doc.text_content(node) != text
            {
                return false;
            }
            if item.revision == from {
                return true;
            }
        }
        false
    }
}
