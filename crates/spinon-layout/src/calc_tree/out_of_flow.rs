//! 기본 HTML에서 흐름을 벗어난 상자를 놓습니다.
//!
//! 기준 상자와 크기는 Taffy가 정합니다. 위치를 정하지 않은 상자가 글 사이에 있으면, 원래 있던 자리를
//! 글줄에서 찾아 Taffy에 넘깁니다.

use std::{collections::BTreeSet, ops::Range};

use spinon_core::NodeId;
use spinon_text_layout::{
    ParagraphInput, TextAlignMode, TextCaret, TextDirection, TextLayoutSnapshot, TextSource,
};
use taffy::{
    AxisStaticEdge, AxisStaticPosition, CoreStyle, Display, LayoutOutput as TaffyLayoutOutput,
    LayoutPartialTree, NodeId as TaffyNodeId, Point, ResolveOrZero,
};

use super::CalcLayoutTree;
use crate::{LayoutError, TextAnchor};

/// 글 사이에 원래 자리가 있는 상자입니다.
pub(super) struct AnchoredBox {
    pub(super) child: TaffyNodeId,
    /// 앞뒤의 글을 배치한 문단입니다.
    pub(super) paragraph: Option<TaffyNodeId>,
    pub(super) anchor: TextAnchor,
}

/// 흐름을 벗어난 상자의 앞에 있는 글입니다. 상자밖에 없어서 글이 없는 요소로 남긴 바깥 요소는 뺍니다.
fn preceding<'a>(
    input: &'a ParagraphInput,
    anchor: &'a TextAnchor,
) -> impl DoubleEndedIterator<Item = &'a TextSource> {
    let sources = input.sources[..anchor.preceding].iter();
    sources.filter(|source| {
        !(source.is_empty_element() && anchor.inline_ancestors.contains(&source.node))
    })
}

impl CalcLayoutTree {
    /// 기준 상자가 문서의 부모와 다를 수 있어서 `positioned_descendants`로 좌표를 모을 상자입니다.
    pub(crate) fn is_hoisted(&self, id: NodeId) -> bool {
        let style = &self.node(self.engine_id(id)).style;
        self.native_positions
            && style.position().is_out_of_flow()
            && style.display() != Display::None
    }

    /// 이 상자를 기준으로 놓은 자손입니다. 좌표는 이 상자의 왼쪽 위에서 잽니다.
    pub(crate) fn positioned_descendants(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let hoisted = self.node(self.engine_id(id)).hoisted_children.iter();
        let hoisted = hoisted.filter(|_| self.native_positions);
        hoisted.filter_map(|&child| self.node(child).spinon_node)
    }

    /// 글 사이에 있던 상자의 자리를 글줄에서 찾습니다. 블록의 자식을 모두 배치한 뒤에 부릅니다.
    pub(super) fn place_anchored_boxes(
        &self,
        block: TaffyNodeId,
        parent_width: Option<f32>,
        output: &mut TaffyLayoutOutput,
    ) -> Result<(), LayoutError> {
        let Some(boxes) = self.anchored_boxes.get(&block) else {
            return Ok(());
        };
        let width = output.size.width;
        for item in boxes {
            let mut candidates = output.oof_candidates.as_mut_slice().iter_mut();
            let Some(candidate) = candidates.find(|candidate| candidate.node == item.child) else {
                continue;
            };
            let origin = item.paragraph.map(|id| self.node(id).layout.location);
            // 옮긴 인라인 요소 안에 있던 상자는 원래 자리도 함께 옮긴다.
            let around = item.anchor.inline_ancestors.last();
            let moved = match (item.paragraph, around) {
                (Some(paragraph), Some(&node)) => self.inline_offset(paragraph, node),
                _ => Point::ZERO,
            };
            for (area, moved) in [
                (&mut candidate.static_position.x.area, moved.x),
                (&mut candidate.static_position.y.area, moved.y),
            ] {
                area.start += moved;
                area.end += moved;
            }
            let caret = match item.paragraph {
                Some(paragraph) => self.caret(paragraph, &item.anchor)?,
                None => None,
            };
            if let (Some(paragraph), Some(origin), Some(caret)) = (item.paragraph, origin, caret) {
                let below = !item.anchor.is_inline_level
                    && (!caret.starts_line || self.follows_box(paragraph, &item.anchor));
                let y = if below {
                    caret.line_bottom
                } else {
                    caret.line_top
                };
                candidate.static_position.y =
                    AxisStaticPosition::from_edge(origin.y + y + moved.y, AxisStaticEdge::Start);
            }
            if !item.anchor.is_inline_level {
                continue;
            }
            let is_rtl = caret.map_or(item.anchor.style.direction == TextDirection::Rtl, |caret| {
                caret.is_rtl
            });
            let x = match (origin, caret.and_then(|caret| caret.x)) {
                (Some(origin), Some(x)) => {
                    let edges = match (item.paragraph, caret) {
                        (Some(paragraph), Some(caret)) => {
                            self.inline_edges_before(paragraph, &item.anchor, &caret)?
                        }
                        _ => 0.0,
                    };
                    origin.x + if is_rtl { x - edges } else { x + edges }
                }
                // 마지막 줄바꿈 뒤에 있는 상자는 들여 쓰지 않는다.
                _ => {
                    let indents = caret.is_none();
                    self.empty_line_edge(block, parent_width, width, &item.anchor, indents)
                }
            };
            let edge = if is_rtl {
                AxisStaticEdge::End
            } else {
                AxisStaticEdge::Start
            };
            candidate.static_position.x = AxisStaticPosition::from_edge(x + moved.x, edge);
        }
        Ok(())
    }

    /// 문단의 최종 너비로 배치한 글에서 상자가 있던 자리를 찾습니다.
    pub(super) fn caret(
        &self,
        paragraph: TaffyNodeId,
        anchor: &TextAnchor,
    ) -> Result<Option<TextCaret>, LayoutError> {
        let input = &self.text_paragraphs[&paragraph];
        let opens = Self::opens_after_text(input, anchor);
        let preceding = preceding(input, anchor);
        // 배경이나 여백이 없는 빈 요소는 줄을 차지하지 않는다.
        let boxed = &input.vertical_aligns.boxed;
        let preceding = preceding.filter(|source| {
            !source.is_empty_element()
                || source
                    .inline_ancestors
                    .iter()
                    .any(|node| boxed.contains(node))
        });
        let preceding: Vec<_> = preceding.map(|source| source.node).collect();
        let white_space = input.white_space_in(&anchor.inline_ancestors);
        self.with_text_layout(paragraph, |layout| {
            layout.caret_after(&preceding, white_space, opens)
        })
    }

    /// 바로 앞의 글과 상자 사이에서 시작하는 요소가 있거나, 상자의 자리에서 줄을 나눌 수 있는지 여부입니다.
    fn opens_after_text(input: &ParagraphInput, anchor: &TextAnchor) -> bool {
        let at = input.sources.get(anchor.preceding);
        let size = at.and_then(|source| input.boxes.get(&source.node));
        if size.is_some_and(|size| size.is_break) {
            return true;
        }
        let before = preceding(input, anchor).last();
        before.is_some_and(|source| {
            let mut around = anchor.inline_ancestors.iter();
            source.is_empty_element() || around.any(|node| !source.inline_ancestors.contains(node))
        })
    }

    /// 문단의 최종 너비로 배치한 글을 읽습니다.
    fn with_text_layout<T>(
        &self,
        paragraph: TaffyNodeId,
        read: impl FnOnce(&TextLayoutSnapshot) -> T,
    ) -> Result<T, LayoutError> {
        let layouts = self.text_layouts.borrow();
        let width = self.node(paragraph).layout.size.width;
        let layout = layouts
            .get(&paragraph)
            .and_then(|by_width| super::text::measured_at(by_width, width));
        let node = self.text_paragraphs[&paragraph].node;
        layout
            .map(read)
            .ok_or(LayoutError::TextLayoutWidthMismatch(node))
    }

    /// 상자를 담은 요소 가운데 상자 바로 앞에서 시작해, 줄에 자기 상자를 만든 것이 있는지 여부입니다.
    fn follows_box(&self, paragraph: TaffyNodeId, anchor: &TextAnchor) -> bool {
        let input = &self.text_paragraphs[&paragraph];
        let mut around = anchor.inline_ancestors.iter();
        around.any(|node| {
            let mut preceding = preceding(input, anchor);
            input.vertical_aligns.boxed.contains(node)
                && !preceding.any(|source| source.inline_ancestors.contains(node))
        })
    }

    /// 앞 글자의 끝에서 상자까지 지나는 인라인 요소의 여백과 테두리입니다. 그 사이에 글이 없는 요소가 있으면 양쪽을 모두
    /// 셉니다. 앞줄의 글에서 끝나는 여백은 앞줄에 남아 있습니다.
    fn inline_edges_before(
        &self,
        paragraph: TaffyNodeId,
        anchor: &TextAnchor,
        caret: &TextCaret,
    ) -> Result<f32, LayoutError> {
        let input = &self.text_paragraphs[&paragraph];
        let is_rtl = input.style.direction == TextDirection::Rtl;
        let edges = |nodes: &[NodeId], is_left: bool| -> f32 {
            let styles = nodes.iter().map(|node| input.inline_styles.get(node));
            let styles = styles.map(|style| style.copied().unwrap_or_default());
            styles
                .map(|style| {
                    if is_left {
                        style.left_edge()
                    } else {
                        style.right_edge()
                    }
                })
                .sum()
        };
        let passed = preceding(input, anchor).map(|source| source.node);
        let passed: BTreeSet<_> = passed.collect();
        self.with_text_layout(paragraph, |layout| {
            let glyphs = layout.runs.iter().flat_map(|run| &run.glyphs);
            // 글이 없는 요소나, 앞의 공백과 합쳐진 공백만 든 요소는 너비가 없는 글자로 남는다.
            let is_empty = |range: &Range<usize>| {
                let mut glyphs = glyphs.clone();
                let glyph = glyphs.find(|glyph| glyph.cluster_text_range == *range);
                layout.text[range.clone()] == *" " && glyph.is_none_or(|glyph| glyph.advance == 0.0)
            };
            let mut sum = 0.0;
            let mut next = &anchor.inline_ancestors[..];
            let sources = layout.sources.iter().enumerate();
            for (index, source) in sources.rev() {
                let range = &source.paragraph_utf8;
                // 여러 요소의 공백이 하나로 합쳐지면 앞에 있는 요소가 그 공백을 가진다.
                let mut earlier = layout.sources[..index].iter();
                if !passed.contains(&source.node)
                    || range.is_empty()
                    || earlier.any(|other| other.paragraph_utf8 == *range)
                {
                    continue;
                }
                let before = &source.inline_ancestors[..];
                let shared = before.iter().zip(next).take_while(|(a, b)| a == b);
                let shared = shared.count();
                sum += edges(&next[shared..], !is_rtl);
                if range.end <= caret.line_start {
                    return sum;
                }
                if !is_empty(range) {
                    // 글의 방향이 문단과 다르면 끝나는 여백은 글의 반대쪽에 있다.
                    let is_beside = caret.is_rtl == is_rtl;
                    return sum
                        + if is_beside {
                            edges(&before[shared..], is_rtl)
                        } else {
                            0.0
                        };
                }
                sum += edges(&before[shared..], is_rtl);
                next = before;
            }
            sum + edges(next, !is_rtl)
        })
    }

    /// 글이 없는 자리에서 정렬과 들여쓰기로 정한 곳입니다. Chrome처럼 첫 줄이 아니어도 들여 씁니다.
    fn empty_line_edge(
        &self,
        block: TaffyNodeId,
        parent_width: Option<f32>,
        width: f32,
        anchor: &TextAnchor,
        indents: bool,
    ) -> f32 {
        let style = &self.node(block).style;
        let resolve = |value, basis| self.resolve_calc_value(value, basis);
        let padding = style.padding().resolve_or_zero(parent_width, resolve);
        let border = style.border().resolve_or_zero(parent_width, resolve);
        let left = padding.left + border.left;
        let content = (width - left - padding.right - border.right).max(0.0);
        let text = &anchor.style;
        let is_rtl = text.direction == TextDirection::Rtl;
        let offset = match text.text_align {
            TextAlignMode::Center => content / 2.0,
            TextAlignMode::Left => 0.0,
            TextAlignMode::Right => content,
            TextAlignMode::End if is_rtl => 0.0,
            TextAlignMode::End => content,
            TextAlignMode::Start | TextAlignMode::Justify if is_rtl => content,
            TextAlignMode::Start | TextAlignMode::Justify => 0.0,
        };
        let indent = text.text_indent + text.text_indent_percent * content;
        let indent = if indents { indent } else { 0.0 };
        left + offset + if is_rtl { -indent } else { indent }
    }
}
