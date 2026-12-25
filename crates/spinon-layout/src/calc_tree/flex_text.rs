use spinon_core::{NodeId, WritingMode};
use taffy::{
    CoreStyle, Display, LayoutPartialTree, LengthPercentageAuto, MaybeResolve,
    NodeId as TaffyNodeId, Point, Rect, ResolveOrZero, Size,
};

use super::{CalcLayoutTree, Node};
use crate::{
    LayoutError,
    flex_baseline::{BaselineMetrics, ContainerBaselines},
};

/// 합성 문단까지 연결한 뒤 Flex 항목에서 블록을 통해 도달하는 문단만 표시합니다.
/// CSS Grid가 기준선을 맞추는 항목이 있으면 Flex 밖에 있어도 그 항목의 문단을 표시합니다.
/// Grid 항목은 배치한 행과 열이 정해진 뒤 두 기준선을 고릅니다.
pub(super) fn mark_paragraphs(
    nodes: &mut [Node],
    paragraphs: &std::collections::HashMap<TaffyNodeId, spinon_text_layout::ParagraphInput>,
    grid_lines: &mut super::grid_baseline::GridLines,
    needs_grid: impl Fn(NodeId) -> bool,
    is_css_grid: impl Fn(NodeId) -> bool,
) {
    let mut pending = Vec::new();
    for i in 0..nodes.len() {
        let node = &nodes[i];
        match node.style.display() {
            Display::Flex => pending.extend(node.children.iter().copied()),
            // 글 사이에 놓은 상자는 안쪽 글의 기준선을 바깥 글에 맞춘다.
            Display::Block if paragraphs.contains_key(&TaffyNodeId::from(i)) => {
                pending.extend(node.children.iter().copied());
            }
            Display::Grid if node.spinon_node.is_some_and(&is_css_grid) => {
                pending.push(TaffyNodeId::from(i));
            }
            _ => continue,
        }
        while let Some(id) = pending.pop() {
            let item = &nodes[usize::from(id)];
            if !matches!(
                item.style.display(),
                Display::Block | Display::FlowRoot | Display::Grid
            ) || item.style.position().is_out_of_flow()
            {
                continue;
            }
            if item.style.display() == Display::Grid {
                // 바깥 Flex에서 이미 지나간 Grid는 안쪽까지 표시했다.
                if item.flex_grid {
                    continue;
                }
                if !item.spinon_node.is_some_and(&needs_grid)
                    && !super::grid_baseline::has_group(item, nodes)
                {
                    continue;
                }
                grid_lines.watch(item);
                nodes[usize::from(id)].flex_grid = true;
            }
            let item = &mut nodes[usize::from(id)];
            if paragraphs.contains_key(&id) {
                item.flex_paragraph = true;
            } else {
                pending.extend(item.children.iter().copied());
            }
        }
    }
}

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

    /// `position:relative`로 옮긴 거리를 적어 둡니다.
    pub(super) fn record_relative(&mut self, id: TaffyNodeId, parent: Size<Option<f32>>) {
        let style = &self.node(id).style;
        let inset = style.inset();
        let is_static = [inset.left, inset.top, inset.right, inset.bottom]
            .iter()
            .all(|side| side.is_auto());
        if style.position().is_out_of_flow() || is_static {
            return;
        }
        self.node_mut(id).relative = self.inset_offset(inset, parent, false);
    }

    /// `parent` 안에서 옮긴 거리입니다. 양쪽을 모두 정하면 위쪽과, 글을 시작하는 쪽을 따릅니다.
    pub(super) fn inset_offset(
        &self,
        inset: Rect<LengthPercentageAuto>,
        parent: Size<Option<f32>>,
        is_rtl: bool,
    ) -> Point<f32> {
        let resolve = |value, basis| self.resolve_calc_value(value, basis);
        let left: Option<f32> = inset.left.maybe_resolve(parent.width, resolve);
        let right: Option<f32> = inset.right.maybe_resolve(parent.width, resolve);
        let top: Option<f32> = inset.top.maybe_resolve(parent.height, resolve);
        let bottom: Option<f32> = inset.bottom.maybe_resolve(parent.height, resolve);
        let (right, bottom) = (right.map(|edge| -edge), bottom.map(|edge| -edge));
        let x = if is_rtl {
            right.or(left)
        } else {
            left.or(right)
        };
        Point {
            x: x.unwrap_or(0.),
            y: top.or(bottom).unwrap_or(0.),
        }
    }

    /// `position:relative`로 옮긴 거리입니다.
    pub(crate) fn relative_offset(&self, id: NodeId) -> Point<f32> {
        self.node(self.engine_id(id)).relative
    }

    /// 정적 위치를 구하는 단계에서는 절대 위치 항목도 흐름에 들어갑니다.
    /// 최종 배치와 같은 판정식을 쓰되 현재 단계에 투영된 스타일을 읽습니다.
    pub(crate) fn is_in_flow(&self, id: NodeId) -> bool {
        let style = &self.node(self.engine_id(id)).style;
        style.display() != Display::None && !style.position().is_out_of_flow()
    }

    pub(crate) fn flow_y(&self, id: NodeId) -> f32 {
        let item = self.node(self.engine_ids[&id]);
        item.layout.location.y - item.relative.y
    }

    /// 최종 좌표에서 문단을 독립적으로 확인합니다. 블록을 벗어날 때만 그 블록의
    /// 이동량과 스크롤 경계를 적용하며 자식이 비어 있으면 다음 형제를 찾습니다.
    pub(crate) fn flex_block_baselines(
        &self,
        node: NodeId,
        containers: &ContainerBaselines,
    ) -> Result<Option<BaselineMetrics>, LayoutError> {
        let root = self.engine_id(node);
        let mut stack = vec![(root, 0, None::<BaselineMetrics>)];
        while let Some((id, next, lines)) = stack.last_mut() {
            let item = self.node(*id);
            let layout = item.layout;
            if matches!(item.style.display(), Display::Flex | Display::Grid) {
                let inner = item
                    .spinon_node
                    .ok_or(LayoutError::MissingComputedLayout(node))?;
                *lines = containers
                    .get(&inner)
                    .ok_or(LayoutError::MissingComputedLayout(inner))?
                    .clone()?;
            } else if item.flex_paragraph {
                let content = layout.size.width
                    - layout.border.left
                    - layout.border.right
                    - layout.padding.left
                    - layout.padding.right;
                *lines =
                    self.paragraph_baselines(*id, content, layout.border.top + layout.padding.top)?;
            } else if let Some(&child) = item.children.get(*next) {
                *next += 1;
                let style = &self.node(child).style;
                if style.display() == Display::None || style.position().is_out_of_flow() {
                    continue;
                }
                if !matches!(item.style.display(), Display::Block | Display::FlowRoot)
                    || !matches!(
                        style.display(),
                        Display::Block | Display::FlowRoot | Display::Flex | Display::Grid
                    )
                {
                    return Err(LayoutError::UnsupportedBaseline {
                        node,
                        reason: "블록과 Flex, Grid 외의 자손 기준선은 지원하지 않습니다",
                    });
                }
                stack.push((child, 0, None));
                continue;
            }
            if item.style.overflow().y.is_scroll_container()
                && let Some(pair) = lines
            {
                let height = layout.size.height;
                pair.first = pair.first.min(height).max(0.);
                pair.last = pair.last.min(height).max(0.);
            }
            let result = *lines;
            stack.pop();
            let Some((_, _, parent)) = stack.last_mut() else {
                return Ok(result);
            };
            if let Some(pair) = result {
                let y = layout.location.y - item.relative.y;
                let inherited = parent.get_or_insert(BaselineMetrics {
                    first: y + pair.first,
                    last: y + pair.last,
                });
                inherited.last = y + pair.last;
            }
        }
        Ok(None)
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
        let lines = snapshot.counted_lines();
        let (Some(first), Some(last)) = (lines.first(), lines.last()) else {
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
