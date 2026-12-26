//! 글 사이에 놓은 이미지와 `inline-block` 상자를 문단과 함께 배치합니다.
//!
//! 상자의 크기는 Taffy가 정하고 줄은 글 배치 엔진이 나눕니다. 상자는 문단에서 한 글자처럼 다룹니다.

use std::collections::BTreeMap;

use spinon_core::NodeId;
use spinon_text_layout::{ParagraphBoxSize, ParagraphInput, TextDirection, TextLayoutSnapshot};
use taffy::{
    AvailableSpace, Baselines, CoreStyle, Dimension, Display, Layout,
    LayoutInput as TaffyLayoutInput, LayoutOutput as TaffyLayoutOutput, LayoutPartialTree, Line,
    NodeId as TaffyNodeId, OofCandidates, Point, Rect, RequestedAxis, ResolveOrZero, RunMode, Size,
    SizingMode,
};

use super::CalcLayoutTree;
use crate::{LayoutBlockKind, LayoutError, compact_taffy_style::CompactTaffyStyle};

/// 줄에 놓기 전에 배치한 상자입니다.
struct SizedBox {
    id: TaffyNodeId,
    node: NodeId,
    margin: Rect<f32>,
    output: TaffyLayoutOutput,
}

impl CalcLayoutTree {
    /// 글 사이의 상자가 문서의 부모 안에서 놓인 문단의 자리입니다. 다른 상자에는 0입니다.
    pub(crate) fn paragraph_origin(&self, id: NodeId) -> Point<f32> {
        let paragraph = self.box_paragraphs.get(&self.engine_id(id));
        paragraph.map_or(Point::ZERO, |&id| self.node(id).layout.location)
    }

    /// 상자가 든 문단을 배치합니다. 재귀하는 함수의 스택을 늘리지 않도록 따로 둡니다.
    #[inline(never)]
    pub(super) fn compute_paragraph_with_boxes(
        &mut self,
        id: TaffyNodeId,
        inputs: TaffyLayoutInput,
    ) -> TaffyLayoutOutput {
        match self.layout_paragraph_with_boxes(id, inputs) {
            Ok(output) => output,
            Err(error) => {
                self.record_error(error);
                TaffyLayoutOutput::DEFAULT
            }
        }
    }

    fn layout_paragraph_with_boxes(
        &mut self,
        id: TaffyNodeId,
        inputs: TaffyLayoutInput,
    ) -> Result<TaffyLayoutOutput, LayoutError> {
        let mut paragraph = self.text_paragraphs[&id].clone();
        let width = match (inputs.known_dimensions.width, inputs.available_space.width) {
            (Some(width), _) => width,
            (None, AvailableSpace::MinContent) => {
                self.intrinsic_width(id, &mut paragraph, AvailableSpace::MinContent)?
            }
            (None, AvailableSpace::MaxContent) => {
                self.intrinsic_width(id, &mut paragraph, AvailableSpace::MaxContent)?
            }
            (None, AvailableSpace::Definite(limit)) => {
                let widest =
                    self.intrinsic_width(id, &mut paragraph, AvailableSpace::MaxContent)?;
                if widest <= limit {
                    widest
                } else {
                    self.intrinsic_width(id, &mut paragraph, AvailableSpace::MinContent)?
                        .max(limit)
                }
            }
        };
        let width = width.max(0.0) + 0.0;
        let only_width = inputs.axis == RequestedAxis::Horizontal;
        if inputs.run_mode != RunMode::PerformLayout && only_width {
            let size = Size { width, height: 0.0 };
            return Ok(TaffyLayoutOutput::from_sizes(size, Rect::ZERO));
        }

        let boxes = self.size_boxes(id, &mut paragraph, width, inputs.parent_size);
        let text = self.layout_text(&paragraph, width)?;
        let size = Size {
            width,
            height: inputs.known_dimensions.height.unwrap_or(text.height),
        };
        let mut output = TaffyLayoutOutput::from_sizes_and_baselines(
            size,
            Rect::ZERO,
            Baselines {
                first: text.lines.first().map(|line| line.baseline),
                last: text.counted_lines().last().map(|line| line.baseline),
            },
        );
        if inputs.run_mode == RunMode::PerformLayout {
            let content = Size {
                width: Some(width),
                height: inputs.parent_size.height,
            };
            self.move_inlines(id, content);
            output.oof_candidates = self.place_boxes(id, boxes, &text, content)?;
            let mut layouts = self.text_layouts.borrow_mut();
            layouts.entry(id).or_default().insert(width.to_bits(), text);
        }
        Ok(output)
    }

    /// 상자마다 가장 좁거나 넓은 너비를 재서 문단의 너비를 구합니다.
    fn intrinsic_width(
        &mut self,
        id: TaffyNodeId,
        paragraph: &mut ParagraphInput,
        space: AvailableSpace,
    ) -> Result<f32, LayoutError> {
        for child in self.node(id).children.clone() {
            let output = self.compute_box(child, None, Size::NONE, space, RunMode::ComputeSize);
            let margin = self.box_margin(child, None);
            let size = self.box_size(child, paragraph);
            size.width = output.size.width + margin.left + margin.right;
        }
        let engine = self.text_layout_engine.as_ref();
        let engine = engine.ok_or(LayoutError::MissingTextLayoutEngine(paragraph.node))?;
        let sizes = engine
            .borrow_mut()
            .intrinsic_inline_sizes(paragraph)
            .map_err(LayoutError::TextLayout)?;
        Ok(match space {
            AvailableSpace::MinContent => sizes.min_content(),
            _ => sizes.max_content(),
        })
    }

    /// 문단의 너비에 맞춰 상자를 배치하고, 기준선의 위아래로 차지하는 크기를 문단에 적습니다.
    fn size_boxes(
        &mut self,
        id: TaffyNodeId,
        paragraph: &mut ParagraphInput,
        width: f32,
        parent: Size<Option<f32>>,
    ) -> Vec<SizedBox> {
        let parent = Size {
            width: Some(width),
            height: parent.height,
        };
        let mut boxes = Vec::new();
        for child in self.node(id).children.clone() {
            let margin = self.box_margin(child, parent.width);
            let space = (width - margin.left - margin.right).max(0.0);
            let known = self.shrink_to_fit(child, parent, space);
            let space = AvailableSpace::Definite(space);
            let output = self.compute_box(child, known, parent, space, RunMode::PerformLayout);
            let baseline = self.box_baseline(child, &output, parent.width);
            let size = self.box_size(child, paragraph);
            *size = ParagraphBoxSize {
                width: output.size.width + margin.left + margin.right,
                ascent: margin.top + baseline.unwrap_or(output.size.height + margin.bottom),
                descent: baseline.map_or(0.0, |y| output.size.height - y + margin.bottom),
                margin_left: margin.left,
                is_break: false,
            };
            boxes.push(SizedBox {
                id: child,
                node: self.box_node(child),
                margin,
                output,
            });
        }
        boxes
    }

    /// 너비를 정하지 않은 상자를 내용에 맞추되 남은 너비를 넘지 않게 합니다. 이미지의 크기는 배치하면서
    /// 정하므로 `None`입니다.
    fn shrink_to_fit(
        &mut self,
        id: TaffyNodeId,
        parent: Size<Option<f32>>,
        space: f32,
    ) -> Option<f32> {
        let node = self.node(id);
        let width = node.style.size().width;
        if node.replaced_sizing.is_some() {
            return None;
        }
        let mut measure = |space| {
            let output = self.compute_box(id, None, parent, space, RunMode::ComputeSize);
            output.size.width
        };
        if !width.is_auto() && !width.is_sizing_keyword() {
            return Some(measure(AvailableSpace::Definite(space)));
        }
        if width == Dimension::min_content() {
            return Some(measure(AvailableSpace::MinContent));
        }
        let widest = measure(AvailableSpace::MaxContent);
        if width == Dimension::max_content() || widest <= space {
            return Some(widest);
        }
        Some(measure(AvailableSpace::MinContent).max(space))
    }

    fn compute_box(
        &mut self,
        id: TaffyNodeId,
        known: Option<f32>,
        parent: Size<Option<f32>>,
        space: AvailableSpace,
        run_mode: RunMode,
    ) -> TaffyLayoutOutput {
        let inputs = TaffyLayoutInput {
            run_mode,
            sizing_mode: SizingMode::InherentSize,
            axis: if run_mode == RunMode::PerformLayout {
                RequestedAxis::Both
            } else {
                RequestedAxis::Horizontal
            },
            known_dimensions: Size {
                width: known,
                height: None,
            },
            known_dimensions_are_definite: Size {
                width: true,
                height: true,
            },
            parent_size: parent,
            available_space: Size {
                width: space,
                height: AvailableSpace::MaxContent,
            },
            vertical_margins_are_collapsible: Line::FALSE,
        };
        self.compute_child_layout(id, inputs)
    }

    fn box_margin(&self, id: TaffyNodeId, basis: Option<f32>) -> Rect<f32> {
        let resolve = |value, basis| self.resolve_calc_value(value, basis);
        self.node(id).style.margin().resolve_or_zero(basis, resolve)
    }

    fn box_node(&self, id: TaffyNodeId) -> NodeId {
        let node = self.node(id).spinon_node;
        node.expect("글 사이의 상자는 문서의 요소이다")
    }

    fn box_size<'a>(
        &self,
        id: TaffyNodeId,
        paragraph: &'a mut ParagraphInput,
    ) -> &'a mut ParagraphBoxSize {
        let size = paragraph.boxes.get_mut(&self.box_node(id));
        size.expect("문단은 자식 상자를 모두 가진다")
    }

    /// 글의 기준선에 맞출 자리입니다. `None`이면 바깥 여백의 아래쪽 끝을 맞춥니다.
    ///
    /// `inline-block`은 마지막 줄을, `inline-flex`와 `inline-grid`는 첫 줄을 맞춥니다. 넘친 내용을 자르는
    /// `inline-block`은 `button`일 때만 줄을 맞추고, 상자 밖으로 나간 줄은 상자의 끝으로 봅니다. 글이 없는
    /// `button`은 안쪽 여백 위의 끝을 맞춥니다.
    fn box_baseline(
        &self,
        id: TaffyNodeId,
        output: &TaffyLayoutOutput,
        basis: Option<f32>,
    ) -> Option<f32> {
        let node = self.node(id);
        let height = output.size.height;
        let is_button = self.inline_buttons.contains(&id);
        let clips = node.style.overflow().y.is_scroll_container();
        if clips && node.style.display() == Display::Block && !is_button {
            return None;
        }
        if is_button && node.line_y.is_none() {
            let resolve = |value, basis| self.resolve_calc_value(value, basis);
            let padding = node.style.padding().resolve_or_zero(basis, resolve);
            let border = node.style.border().resolve_or_zero(basis, resolve);
            return Some(height - padding.bottom - border.bottom);
        }
        let line = node.line_y;
        line.map(|y| if clips { y.clamp(0.0, height) } else { y })
    }

    /// 상자의 위쪽 끝에서 잰 줄의 자리를 적어 둡니다. 자식을 모두 배치한 뒤에 부릅니다.
    ///
    /// `inline-block`은 가장 마지막에 있는 줄을 씁니다. 그 자리에 Flex나 Grid, `-webkit-box`가 있으면 첫 줄을 쓰고, 넘친
    /// 내용을 자르는 블록이 있으면 그 블록의 아래쪽 끝을 씁니다.
    pub(super) fn record_line_y(&mut self, id: TaffyNodeId, output: &TaffyLayoutOutput) {
        let node = self.node(id);
        // Flex와 Grid, `-webkit-box`는 첫 줄을 쓴다.
        let is_block = |style: &CompactTaffyStyle| {
            style.display() == Display::Block && style.block_kind != LayoutBlockKind::WebkitBox
        };
        let is_flow = is_block(&node.style) && !node.children.is_empty();
        let line = if !is_block(&node.style) {
            output.baselines.first
        } else if !is_flow || self.text_paragraphs.contains_key(&id) {
            output.baselines.last
        } else {
            node.children.iter().rev().find_map(|&child| {
                let child = self.node(child);
                let (style, height) = (&child.style, child.layout.size.height);
                if style.display() == Display::None || style.position().is_out_of_flow() {
                    return None;
                }
                let line = match (style.overflow().y.is_scroll_container(), is_block(style)) {
                    (true, true) => Some(height),
                    (true, false) => child.line_y.map(|y| y.clamp(0.0, height)),
                    (false, _) => child.line_y,
                };
                line.map(|y| child.layout.location.y - child.relative.y + y)
            })
        };
        self.node_mut(id).line_y = line;
    }

    fn layout_text(
        &self,
        paragraph: &ParagraphInput,
        width: f32,
    ) -> Result<TextLayoutSnapshot, LayoutError> {
        let engine = self.text_layout_engine.as_ref();
        let engine = engine.ok_or(LayoutError::MissingTextLayoutEngine(paragraph.node))?;
        let mut engine = engine.borrow_mut();
        let layout = engine.layout_paragraph(paragraph, width);
        layout.map_err(LayoutError::TextLayout)
    }

    /// 줄에서 정해진 자리에 상자를 놓고, 이 문단이 기준이 아닌 절대 위치 자손을 모읍니다.
    fn place_boxes(
        &mut self,
        id: TaffyNodeId,
        boxes: Vec<SizedBox>,
        text: &TextLayoutSnapshot,
        content: Size<Option<f32>>,
    ) -> Result<OofCandidates, LayoutError> {
        let width = content.width;
        let paragraph = &self.text_paragraphs[&id];
        let is_rtl = paragraph.style.direction == TextDirection::Rtl;
        let sources = paragraph.sources.iter();
        let sources = sources.filter(|source| paragraph.boxes.contains_key(&source.node));
        // 상자를 담은 인라인 요소. 바깥 요소부터 놓는다.
        let around = sources.map(|source| (source.node, source.inline_ancestors.clone()));
        let around: BTreeMap<_, _> = around.collect();
        let mut candidates = OofCandidates::new();
        for (order, mut item) in boxes.into_iter().enumerate() {
            let mut placed = text.placed_boxes.iter();
            let placed = placed.find(|placed| placed.node == item.node);
            let placed = placed.ok_or(LayoutError::MissingComputedLayout(item.node))?;
            let resolve = |value, basis| self.resolve_calc_value(value, basis);
            let style = &self.node(item.id).style;
            // 바깥의 인라인 요소가 옮겨 가면 상자도 함께 간다.
            let own = self.inline_inset_offset(style.inset(), content, is_rtl);
            let outer = around.get(&item.node).and_then(|around| around.last());
            let outer = outer.map_or(Point::ZERO, |&node| self.inline_offset(id, node));
            let layout = Layout {
                order: u32::try_from(order).map_err(|_| LayoutError::TooManyNodes)?,
                location: Point {
                    x: placed.rect.x + item.margin.left + own.x + outer.x,
                    y: placed.rect.y + item.margin.top + own.y + outer.y,
                },
                size: item.output.size,
                scrollbar_size: Size::ZERO,
                border: style.border().resolve_or_zero(width, resolve),
                padding: style.padding().resolve_or_zero(width, resolve),
                margin: item.margin,
            };
            if !item.output.oof_candidates.is_empty() {
                let inside = item.output.oof_candidates.as_slice().iter();
                let inside: Vec<_> = inside.map(|candidate| candidate.node).collect();
                if let Some(ancestors) = around.get(&item.node) {
                    self.inline_containers.contain(&inside, id, ancestors);
                }
                item.output.oof_candidates.translate(layout.location);
                candidates.append(&mut item.output.oof_candidates);
            }
            self.set_unrounded_layout(item.id, &layout);
        }
        Ok(candidates)
    }
}
