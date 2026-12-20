use spinon_core::{NodeId, WritingMode};
use taffy::{CoreStyle, LayoutPartialTree, NodeId as TaffyNodeId, ResolveOrZero};

use super::CalcLayoutTree;
use crate::{LayoutError, flex_baseline::BaselineMetrics};

impl CalcLayoutTree {
    /// Taffy가 줄 높이를 정하기 전에 최종 주축 너비로 문단의 두 기준선을 구합니다.
    pub(super) fn flex_text_measurement(
        &self,
        id: TaffyNodeId,
        width: f32,
        parent_width: Option<f32>,
    ) -> Result<Option<BaselineMetrics>, LayoutError> {
        let style = &self.node(id).style;
        let resolve = |value, basis| self.resolve_calc_value(value, basis);
        let padding = style.padding().resolve_or_zero(parent_width, resolve);
        let border = style.border().resolve_or_zero(parent_width, resolve);
        let content = width - border.left - border.right - padding.left - padding.right;
        self.paragraph_baselines(id, content, border.top + padding.top)
    }

    /// 위치 검증과 중첩 전파에도 같은 너비로 조판한 줄만 사용합니다.
    pub(crate) fn flex_text_baselines(
        &self,
        node: NodeId,
    ) -> Result<Option<BaselineMetrics>, LayoutError> {
        let id = self.engine_ids[&node];
        if !self.node(id).flex_paragraph {
            return Ok(None);
        }
        let layout = self
            .layout(id)
            .ok_or(LayoutError::MissingComputedLayout(node))?;
        let content = layout.size.width
            - layout.border.left
            - layout.border.right
            - layout.padding.left
            - layout.padding.right;
        self.paragraph_baselines(id, content, layout.border.top + layout.padding.top)
    }

    fn paragraph_baselines(
        &self,
        id: TaffyNodeId,
        content: f32,
        top: f32,
    ) -> Result<Option<BaselineMetrics>, LayoutError> {
        let paragraph = &self.text_paragraphs[&id];
        let node = paragraph.node;
        if paragraph.style.writing_mode != WritingMode::HorizontalTb {
            return Err(LayoutError::UnsupportedBaseline {
                node,
                reason: "Flex 텍스트 기준선은 가로 쓰기만 지원합니다",
            });
        }
        if !content.is_finite() || content < -0.001 || !top.is_finite() {
            return Err(LayoutError::UnsupportedBaseline {
                node,
                reason: "Flex 문단의 사용 너비 또는 시작점이 유효하지 않습니다",
            });
        }
        let width = content.max(0.);
        let key = if width == 0. { 0 } else { width.to_bits() };
        // 고정 크기 항목은 Taffy의 크기 측정 콜백이 생략될 수 있습니다.
        let mut layouts = self.text_layouts.borrow_mut();
        let by_width = layouts.entry(id).or_default();
        if let std::collections::btree_map::Entry::Vacant(slot) = by_width.entry(key) {
            let engine = self
                .text_layout_engine
                .as_ref()
                .ok_or(LayoutError::MissingTextLayoutEngine(node))?;
            let snapshot = engine
                .borrow_mut()
                .layout_paragraph(paragraph, width)
                .map_err(LayoutError::TextLayout)?;
            slot.insert(snapshot);
        }
        let snapshot = &by_width[&key];
        if snapshot.available_width.to_bits() != key {
            return Err(LayoutError::TextLayoutWidthMismatch(node));
        }
        if snapshot.text.is_empty() && snapshot.lines.is_empty() {
            // 모두 접힌 공백은 줄을 만들지 않아 빈 항목과 같은 경계를 사용합니다.
            return Ok(None);
        }
        let (Some(first), Some(last)) = (snapshot.lines.first(), snapshot.lines.last()) else {
            return Err(LayoutError::UnsupportedBaseline {
                node,
                reason: "Flex 텍스트 문단에 기준선을 가진 줄이 없습니다",
            });
        };
        let metrics = BaselineMetrics {
            first: top + first.baseline,
            last: top + last.baseline,
        };
        if !metrics.first.is_finite() || !metrics.last.is_finite() {
            return Err(LayoutError::UnsupportedBaseline {
                node,
                reason: "Flex 문단의 기준선이 유한하지 않습니다",
            });
        }
        Ok(Some(metrics))
    }
}
