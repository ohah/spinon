//! 줄 안의 요소를 기준으로 절대 위치 상자를 놓습니다.
//!
//! 이런 요소에는 배치 노드가 없습니다. 문단을 배치한 뒤에 요소의 첫 조각과 마지막 조각으로 기준 영역을 구하고, 놓은 상자의
//! 좌표는 문단을 담은 블록이 가집니다.

use std::collections::{BTreeSet, HashMap};

use spinon_core::NodeId;
use spinon_text_layout::{
    InlineBoxFragment, ParagraphInput, TextCaret, TextDirection, TextLayoutSnapshot, TextSource,
};
use taffy::{
    ContainingBlockClaims, Direction, LayoutOutput as TaffyLayoutOutput, NodeId as TaffyNodeId,
    OofCandidate, OofPositioningArea, Point, Size, compute_oof_layout_for_area,
};

use super::{CalcLayoutTree, out_of_flow::AnchoredBox};
use crate::{LayoutError, LayoutInput, LayoutPosition};

/// 절대 위치 상자의 기준이 되는 인라인 요소입니다.
#[derive(Clone, Copy, PartialEq)]
struct InlineContainer {
    paragraph: TaffyNodeId,
    node: NodeId,
}

#[derive(Default)]
pub(super) struct InlineContainers {
    /// `position`을 정한 인라인 요소
    positioned: BTreeSet<NodeId>,
    /// 절대 위치 상자마다의 기준. 글 사이의 상자 안에 있는 것은 문단에 그 상자를 놓을 때 적는다.
    containers: HashMap<TaffyNodeId, InlineContainer>,
}

impl InlineContainers {
    pub(super) fn collect(
        input: &LayoutInput,
        paragraphs: &HashMap<TaffyNodeId, ParagraphInput>,
        anchored: &HashMap<TaffyNodeId, Vec<AnchoredBox>>,
    ) -> Self {
        let sources = paragraphs.values().flat_map(|paragraph| &paragraph.sources);
        let elements = sources.flat_map(|source| &source.inline_ancestors);
        let is_positioned = |node: &&NodeId| {
            let positioning = input.positioning.get(node);
            positioning.is_some_and(|it| it.position == LayoutPosition::Relative)
        };
        let mut found = Self {
            positioned: elements.filter(is_positioned).copied().collect(),
            containers: HashMap::new(),
        };
        for item in anchored.values().flatten() {
            if let Some(paragraph) = item.paragraph {
                found.contain(&[item.child], paragraph, &item.anchor.inline_ancestors);
            }
        }
        found
    }

    /// 바깥에 기준이 되는 인라인 요소가 있으면 상자마다 적어 둡니다. `ancestors`는 바깥 요소부터 놓습니다.
    pub(super) fn contain(
        &mut self,
        boxes: &[TaffyNodeId],
        paragraph: TaffyNodeId,
        ancestors: &[NodeId],
    ) {
        let mut ancestors = ancestors.iter().rev();
        if let Some(&node) = ancestors.find(|node| self.positioned.contains(node)) {
            let container = InlineContainer { paragraph, node };
            let boxes = boxes.iter().map(|&child| (child, container));
            self.containers.extend(boxes);
        }
    }
}

impl CalcLayoutTree {
    /// 이 블록의 문단에 든 인라인 요소를 기준으로 삼는 상자를 배치하고 돌려줍니다. 나머지는 `output`에 남깁니다.
    pub(super) fn place_in_inlines(
        &mut self,
        block: TaffyNodeId,
        output: &mut TaffyLayoutOutput,
    ) -> Result<Vec<TaffyNodeId>, LayoutError> {
        let mut hoisted = Vec::new();
        if self.inline_containers.positioned.is_empty() || output.oof_candidates.is_empty() {
            return Ok(hoisted);
        }
        let mut groups: Vec<(InlineContainer, Vec<OofCandidate>)> = Vec::new();
        for &candidate in output.oof_candidates.take().as_slice() {
            let container = self.inline_containers.containers.get(&candidate.node);
            let container = container
                .filter(|container| self.node(block).children.contains(&container.paragraph));
            let Some(&container) = container else {
                output.oof_candidates.push(candidate);
                continue;
            };
            match groups.iter_mut().find(|(known, _)| *known == container) {
                Some((_, boxes)) => boxes.push(candidate),
                None => groups.push((container, vec![candidate])),
            }
        }
        for (container, boxes) in groups {
            let (area, direction) = self.inline_area(block, container, &boxes[0])?;
            let claims = ContainingBlockClaims {
                absolute: true,
                fixed: false,
            };
            let mut placed =
                compute_oof_layout_for_area(self, block, &boxes, area, direction, claims);
            hoisted.append(&mut placed.hoisted);
            output.oof_candidates.append(&mut placed.unclaimed);
        }
        Ok(hoisted)
    }

    /// 인라인 요소가 만드는 기준 영역과 글의 방향입니다. 첫 줄 조각의 시작하는 쪽 위에서 마지막 줄 조각의 끝나는 쪽
    /// 아래까지이고, 테두리는 뺍니다. 끝이 시작보다 앞에 있으면 너비가 0입니다. `candidate`는 이 요소를 기준으로 놓을 첫
    /// 상자입니다.
    fn inline_area(
        &self,
        block: TaffyNodeId,
        container: InlineContainer,
        candidate: &OofCandidate,
    ) -> Result<(OofPositioningArea, Direction), LayoutError> {
        let InlineContainer { paragraph, node } = container;
        let input = &self.text_paragraphs[&paragraph];
        let style = input.inline_styles.get(&node).copied().unwrap_or_default();
        let is_paragraph_rtl = input.style.direction == TextDirection::Rtl;
        let is_rtl = match style.direction {
            TextDirection::Auto => is_paragraph_rtl,
            direction => direction == TextDirection::Rtl,
        };
        let direction = if is_rtl {
            Direction::Rtl
        } else {
            Direction::Ltr
        };
        let place = self.node(paragraph).layout;
        let layouts = self.text_layouts.borrow();
        let layout = layouts
            .get(&paragraph)
            .and_then(|by_width| super::text::measured_at(by_width, place.size.width))
            .ok_or(LayoutError::TextLayoutWidthMismatch(input.node))?;
        let fragments = layout.inline_boxes.iter().filter(|item| item.node == node);
        let mut fragments: Vec<_> = fragments.cloned().collect();
        let lines = fragments.iter().map(|item| item.line_index);
        let (Some(mut first), Some(mut last)) = (lines.clone().min(), lines.max()) else {
            // 글이 없는 줄에 놓인 요소는 크기가 없고, 상자의 원래 자리와 같은 곳에 있다.
            let Point { x, y } = candidate.static_position;
            let area = OofPositioningArea {
                size: Size::ZERO,
                offset: Point {
                    x: x.area.start,
                    y: y.area.start,
                },
            };
            return Ok((area, direction));
        };
        // 상자만 놓인 줄에도 요소의 조각이 있다.
        if let Some((line, x)) = self.line_of_boxes(block, container, layout, last)? {
            let from = fragments[fragments.len() - 1].line_index;
            let mut item = fragments[fragments.len() - 1].clone();
            item.rect.y += layout.lines[line].baseline - layout.lines[from].baseline;
            (item.rect.x, item.rect.width, item.line_index) = (x, 0.0, line);
            if self.starts_next_line(container, layout, last) {
                fragments.clear();
                first = line;
            }
            last = line;
            fragments.push(item);
        }
        let sides = |line: usize| {
            let items = fragments.iter().filter(move |item| item.line_index == line);
            let side = |of: fn(&InlineBoxFragment) -> f32| items.clone().map(of);
            [
                side(|item| item.rect.x).fold(f32::INFINITY, f32::min),
                side(|item| item.rect.y).fold(f32::INFINITY, f32::min),
                side(|item| item.rect.x + item.rect.width).fold(f32::NEG_INFINITY, f32::max),
                side(|item| item.rect.y + item.rect.height).fold(f32::NEG_INFINITY, f32::max),
            ]
        };
        let (start, end) = (sides(first), sides(last));
        // 요소의 방향이 문단과 다르면 Chrome은 좌우의 테두리를 빼지 않는다.
        let border = style.border;
        let [left, right] = if is_rtl == is_paragraph_rtl {
            [border.left, border.right]
        } else {
            [0.0; 2]
        };
        let (x, width) = if is_paragraph_rtl {
            let (from, to) = (end[0] + left, start[2] - right);
            (from.min(to), (to - from).max(0.0))
        } else {
            let (from, to) = (start[0] + left, end[2] - right);
            (from, (to - from).max(0.0))
        };
        let top = start[1] + border.top;
        let height = (end[3] - border.bottom - top).max(0.0);
        let moved = self.inline_offset(paragraph, node);
        let area = OofPositioningArea {
            size: Size { width, height },
            offset: Point {
                x: place.location.x + moved.x + x,
                y: place.location.y + moved.y + top,
            },
        };
        Ok((area, direction))
    }

    /// 요소의 글이 모두 끝난 뒤에 흐름을 벗어난 상자가 다음 줄에 놓이면, 그 줄과 가로 자리입니다. `last`는 요소의 글이
    /// 놓인 마지막 줄입니다.
    fn line_of_boxes(
        &self,
        block: TaffyNodeId,
        container: InlineContainer,
        layout: &TextLayoutSnapshot,
        last: usize,
    ) -> Result<Option<(usize, f32)>, LayoutError> {
        let InlineContainer { paragraph, node } = container;
        if self.starts_next_line(container, layout, last) {
            let line = &layout.lines[last + 1];
            let is_rtl = layout.direction == TextDirection::Rtl;
            let width = if is_rtl { line.visible_width } else { 0.0 };
            return Ok(Some((last + 1, line.visible_x + width)));
        }
        let sources = &self.text_paragraphs[&paragraph].sources;
        let ended = sources
            .iter()
            .rposition(|source| source.inline_ancestors.contains(&node));
        let boxes = self.anchored_boxes.get(&block).into_iter().flatten();
        let mut boxes = boxes.rev().filter(|item| {
            item.paragraph == Some(paragraph)
                && item.anchor.inline_ancestors.contains(&node)
                && Some(item.anchor.preceding) > ended
        });
        let Some(item) = boxes.next() else {
            return Ok(None);
        };
        let Some(TextCaret {
            x: Some(x),
            line_top,
            ..
        }) = self.caret(paragraph, &item.anchor)?
        else {
            return Ok(None);
        };
        let line = layout
            .lines
            .iter()
            .position(|line| line.line_top == line_top);
        Ok(line.filter(|line| *line > last).map(|line| (line, x)))
    }

    /// 글이 없는 요소가 줄 끝의 공백 뒤에 있어서, 안에 든 상자와 함께 다음 줄로 넘어가는지 여부입니다.
    fn starts_next_line(
        &self,
        InlineContainer { paragraph, node }: InlineContainer,
        layout: &TextLayoutSnapshot,
        line: usize,
    ) -> bool {
        let sources = self.text_paragraphs[&paragraph].sources.iter();
        let mut inside = sources.filter(|source| source.inline_ancestors.contains(&node));
        let width = layout.inline_boxes.iter().filter(|item| item.node == node);
        let is_empty = inside.all(TextSource::is_empty_element)
            && width.map(|item| item.rect.width).sum::<f32>() == 0.0;
        let place = layout.sources.iter().find(|source| source.node == node);
        let (Some(place), Some(next)) = (place, layout.lines.get(line + 1)) else {
            return false;
        };
        let range = &place.paragraph_utf8;
        is_empty && range.end == next.text_range.start && layout.text[..range.start].ends_with(' ')
    }
}
