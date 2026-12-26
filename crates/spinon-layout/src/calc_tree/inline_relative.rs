//! `position:relative`로 옮긴 인라인 요소의 거리를 구합니다.

use std::collections::{BTreeMap, HashMap};

use spinon_core::NodeId;
use spinon_text_layout::{ParagraphInput, TextDirection};
use taffy::{LengthPercentageAuto, NodeId as TaffyNodeId, Point, Rect, Size};

use super::CalcLayoutTree;
use crate::{
    LayoutCalcId, LayoutError, LayoutInput, LayoutLengthPercentage, LayoutPosition,
    taffy_style::to_taffy_inset,
};

/// 옮긴 인라인 요소이거나 그 안에 든 인라인 요소입니다.
#[derive(Clone, Copy)]
struct MovedInline {
    node: NodeId,
    /// 함께 옮긴 바로 바깥 요소
    outer: Option<NodeId>,
    inset: Rect<LengthPercentageAuto>,
}

/// 한 문단에서 옮긴 인라인 요소입니다.
pub(super) struct MovedInlines {
    /// 바깥 요소부터 놓은 요소
    inlines: Vec<MovedInline>,
    /// 배치한 뒤에 구한, 줄에서 옮겨 간 거리
    offsets: BTreeMap<NodeId, Point<f32>>,
}

fn is_moved(input: &LayoutInput, node: NodeId) -> bool {
    let positioning = input.positioning.get(&node);
    positioning.is_some_and(|positioning| {
        let inset = positioning.inset;
        positioning.position == LayoutPosition::Relative
            && [inset.left, inset.top, inset.right, inset.bottom]
                .into_iter()
                .any(|side| side != LayoutLengthPercentage::Auto)
    })
}

/// 옮긴 인라인 요소가 든 문단인지 여부입니다.
pub(super) fn has_moved(input: &LayoutInput, paragraph: &ParagraphInput) -> bool {
    let sources = paragraph.sources.iter();
    let mut elements = sources.flat_map(|source| &source.inline_ancestors);
    elements.any(|node| is_moved(input, *node))
}

/// 옮긴 인라인 요소를 문단마다 모읍니다.
pub(super) fn collect(
    input: &LayoutInput,
    paragraphs: &HashMap<TaffyNodeId, ParagraphInput>,
    handles: &BTreeMap<LayoutCalcId, *const ()>,
) -> Result<HashMap<TaffyNodeId, MovedInlines>, LayoutError> {
    let mut moved = HashMap::new();
    for (&id, paragraph) in paragraphs {
        let mut offsets = BTreeMap::new();
        let mut inlines = Vec::new();
        for source in &paragraph.sources {
            let ancestors = &source.inline_ancestors;
            let Some(first) = ancestors.iter().position(|node| is_moved(input, *node)) else {
                continue;
            };
            let mut outer = None;
            for &node in &ancestors[first..] {
                if offsets.insert(node, Point::ZERO).is_none() {
                    let positioning = input.positioning.get(&node).copied();
                    let inset = positioning.unwrap_or_default().inset;
                    let inset = to_taffy_inset(node, inset, handles)?;
                    inlines.push(MovedInline { node, outer, inset });
                }
                outer = Some(node);
            }
        }
        if !inlines.is_empty() {
            moved.insert(id, MovedInlines { inlines, offsets });
        }
    }
    Ok(moved)
}

impl CalcLayoutTree {
    /// 옮긴 인라인 요소와, 줄에서 옮겨 간 거리입니다.
    pub(crate) fn inline_offsets(&self) -> BTreeMap<NodeId, [f32; 2]> {
        let offsets = self.moved_inlines.values().flat_map(|moved| &moved.offsets);
        let moved = offsets.filter(|(_, offset)| **offset != Point::ZERO);
        moved
            .map(|(node, offset)| (*node, [offset.x, offset.y]))
            .collect()
    }

    /// 인라인 요소가 줄에서 옮겨 간 거리입니다. `move_inlines`를 부른 문단에서만 구할 수 있습니다.
    pub(super) fn inline_offset(&self, paragraph: TaffyNodeId, node: NodeId) -> Point<f32> {
        let moved = self.moved_inlines.get(&paragraph);
        let offset = moved.and_then(|moved| moved.offsets.get(&node));
        offset.copied().unwrap_or(Point::ZERO)
    }

    /// Chrome처럼 화면 픽셀의 1/64보다 작은 부분을 버립니다. 계산하면서 생긴 소수 오차 때문에 한 단위가 모자라지는
    /// 않습니다.
    pub(super) fn truncated(&self, px: f32) -> f32 {
        let engine = self.text_layout_engine.as_ref();
        let unit = 64.0 * engine.map_or(1.0, |engine| engine.borrow().device_scale_factor());
        let count = px * unit;
        let nearest = count.round();
        let is_whole = (count - nearest).abs() < 1.0 / 128.0;
        (if is_whole { nearest } else { count.trunc() }) / unit
    }

    /// 줄에 놓인 것을 옮긴 거리입니다.
    pub(super) fn inline_inset_offset(
        &self,
        inset: Rect<LengthPercentageAuto>,
        content: Size<Option<f32>>,
        is_rtl: bool,
    ) -> Point<f32> {
        let Point { x, y } = self.inset_offset(inset, content, is_rtl);
        Point {
            x: self.truncated(x),
            y: self.truncated(y),
        }
    }

    /// 문단을 배치한 뒤, 문단에 든 인라인 요소가 옮겨 간 거리를 적어 둡니다. 바깥 요소가 옮긴 거리도 더합니다.
    /// `content`는 문단을 담은 블록의 안쪽 크기입니다. 높이가 내용에 달렸으면 `None`이고, 이때 위아래의 백분율은
    /// `auto`와 같습니다.
    pub(super) fn move_inlines(&mut self, paragraph: TaffyNodeId, content: Size<Option<f32>>) {
        let Some(mut moved) = self.moved_inlines.remove(&paragraph) else {
            return;
        };
        let is_rtl = self.text_paragraphs[&paragraph].style.direction == TextDirection::Rtl;
        for MovedInline { node, outer, inset } in &moved.inlines {
            let own = self.inline_inset_offset(*inset, content, is_rtl);
            let outer = outer.map_or(Point::ZERO, |outer| moved.offsets[&outer]);
            let offset = Point {
                x: outer.x + own.x,
                y: outer.y + own.y,
            };
            moved.offsets.insert(*node, offset);
        }
        self.moved_inlines.insert(paragraph, moved);
    }
}
