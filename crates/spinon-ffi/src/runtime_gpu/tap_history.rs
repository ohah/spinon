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

struct Button<'a> {
    id: NodeId,
    bounds: &'a RuntimeRenderBox,
    /// 변환한 상자는 자리만으로 같은 버튼인지 알 수 없다.
    is_transformed: bool,
}

impl Frame {
    // 전환의 시각만 다르면 문서의 번호는 같고 스타일의 번호만 다르다.
    fn differs_only_in_style(&self, other: &Self) -> bool {
        let (key, other) = (self.scene.key(), other.scene.key());
        key.document_revision() == other.document_revision()
            && key.render_tree_revision() == other.render_tree_revision()
            && key.environment_revision() == other.environment_revision()
            && key.style_revision() != other.style_revision()
    }

    fn button_at(&self, point: [f32; 2]) -> Option<Button<'_>> {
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
        {
            return None;
        }
        Some(Button {
            id,
            bounds: self.scene.boxes().iter().find(|b| b.node_id() == id)?,
            is_transformed: self.scene.box_place(id).map().is_some(),
        })
    }
}

// 개발 호스트가 같은 판정에서 읽는 거절 사유다. 기존 C 함수는 0과 1만 돌려준다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub(super) enum TapRefusal {
    Invalid = -1,
    NotPresented = -2,
    History = -3,
    Revision = -4,
    Environment = -5,
    NotButton = -6,
    Target = -7,
    RenderBox = -8,
    Content = -9,
    NewScene = -10,
    Superseded = -11,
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

    // 보관한 마지막 장면보다 새 제출이 보이면 문서를 얻은 뒤에만 다시 비교한다.
    pub(super) fn check(
        &self,
        from: u64,
        to: u64,
        sequence: u64,
        point: [f32; 2],
    ) -> Result<(), TapRefusal> {
        let current = self.last_frame([from, to], point)?;
        if sequence > current.sequence {
            return Err(TapRefusal::NewScene);
        }
        if sequence != current.sequence || from == to {
            return Err(TapRefusal::Revision);
        }
        self.continuous(current, from, point, 1)
    }

    fn last_frame(&self, [from, to]: [u64; 2], point: [f32; 2]) -> Result<&Frame, TapRefusal> {
        if from == 0 || from > to || point.iter().any(|v| !v.is_finite() || *v < 0.) {
            return Err(TapRefusal::Invalid);
        }
        let current = self.0.back().ok_or(TapRefusal::History)?;
        if current.revision != to {
            return Err(TapRefusal::Revision);
        }
        Ok(current)
    }

    // JS 실행 직전에 거절되어 다시 그린 경우에는 마지막 보관 장면도 비교한다.
    pub(super) fn check_redraw(
        &self,
        revisions: [u64; 2],
        sequence: u64,
        point: [f32; 2],
        doc: Arc<HostDocumentSnapshot>,
        scene: Arc<RuntimeRenderSnapshot>,
    ) -> Result<(), TapRefusal> {
        let last = self.last_frame(revisions, point)?;
        if sequence <= last.sequence {
            return Err(TapRefusal::Revision);
        }
        self.continuous(
            &Frame {
                revision: last.revision,
                sequence,
                doc,
                scene,
            },
            revisions[0],
            point,
            0,
        )
    }

    // 최신 장면부터 거슬러 올라간다. 중간에만 바뀐 대상도 첫 불일치에서 멈춘다.
    fn continuous(
        &self,
        current: &Frame,
        from: u64,
        point: [f32; 2],
        skip: usize,
    ) -> Result<(), TapRefusal> {
        let button = current.button_at(point).ok_or(TapRefusal::NotButton)?;
        let id = button.id;
        let node = current
            .doc
            .connected_handle(id)
            .ok_or(TapRefusal::NotButton)?;
        let text = current.doc.text_content(node);
        let key = current.scene.key();
        for item in self.0.iter().rev().skip(skip) {
            if item.scene.key().generation() != key.generation()
                || item.scene.key().scroll_state_revision() != key.scroll_state_revision()
                || item.scene.page_scale_transform() != current.scene.page_scale_transform()
                || item.scene.viewport_css_px() != current.scene.viewport_css_px()
            {
                return Err(TapRefusal::Environment);
            }
            let prior = item.button_at(point).ok_or(TapRefusal::NotButton)?;
            // 전환 중인 버튼은 프레임마다 색과 자리가 다르다. 같은 문서에서 같은 점을 누르면 받는다.
            if !item.differs_only_in_style(current) {
                if prior.is_transformed || button.is_transformed {
                    return Err(TapRefusal::NotButton);
                }
                if prior.id == id && prior.bounds != button.bounds {
                    return Err(TapRefusal::RenderBox);
                }
            }
            if prior.id != id {
                return Err(TapRefusal::Target);
            }
            if item.doc.node(node) != current.doc.node(node) || item.doc.text_content(node) != text
            {
                return Err(TapRefusal::Content);
            }
            if item.revision == from {
                return Ok(());
            }
        }
        Err(TapRefusal::History)
    }
}
