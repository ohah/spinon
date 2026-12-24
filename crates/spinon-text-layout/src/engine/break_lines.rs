use std::collections::{BTreeMap, BTreeSet};

use parley::{
    InlineBoxKind, Layout,
    layout::{BreakReason, YieldData},
    style::Brush,
};
use spinon_core::NodeId;

use super::{inline_boxes::InlineBoundary, run_styles::EMPTY_BOX_ADVANCE};
use crate::TextIndentFlags;

/// 첫 글자와 다른 줄에 시작하는 여백을 놓은 요소입니다.
#[derive(Default)]
pub(super) struct SeparatedStarts {
    /// 글자는 다음 줄로 넘어가고 여백만 앞줄의 끝에 남았습니다.
    pub(super) on_previous_line: BTreeSet<NodeId>,
    /// 첫 공백은 앞줄에 매달리고 여백은 다음 줄로 넘어갔습니다.
    pub(super) on_next_line: BTreeSet<NodeId>,
}

/// 줄마다 적용하는 `text-indent`입니다.
#[derive(Clone, Copy)]
pub(super) struct LineIndent {
    pub(super) amount: f32,
    pub(super) flags: TextIndentFlags,
}

impl LineIndent {
    /// 앞줄을 끝낸 이유에 따라 이 줄을 들여 쓰는 너비를 정합니다. 첫 줄의 앞에는 줄이 없습니다.
    fn after(self, previous: Option<BreakReason>) -> f32 {
        let is_first = match previous {
            None => true,
            Some(BreakReason::Explicit) => self.flags.each_line,
            Some(_) => false,
        };
        if is_first == self.flags.hanging {
            0.0
        } else {
            self.amount
        }
    }
}

/// 인라인 요소의 양 끝에 있는 여백과 테두리를 넣어 줄을 나눕니다.
///
/// Parley는 인라인 상자의 앞뒤에서도 줄을 나눕니다. CSS에서는 이 여백이 글자에 붙어 있으므로
/// 너비가 없는 상자로 넣고, 상자를 만날 때마다 줄에 남은 너비를 줄입니다. 시작하는 쪽의
/// 여백은 다음 글자와, 끝나는 쪽의 여백은 앞 글자와 같은 줄에 놓입니다.
///
/// 공백 옆에서는 Chrome을 따라 다르게 나눕니다. 줄 밖으로 나간 공백 뒤에서 시작하는 요소의 첫
/// 텍스트 노드가 공백뿐이고 앞의 공백과 합쳐졌으면 시작하는 여백을 앞줄의 끝에 남깁니다.
/// 공백으로 시작하는 요소의 여백이 줄을 넘으면 앞 낱말부터 다음 줄로 보내고, 그 낱말이 줄의
/// 처음에 있으면 여백 앞에서 나눕니다.
pub(super) fn break_lines<B: Brush>(
    layout: &mut Layout<B>,
    boundaries: &BTreeMap<u64, InlineBoundary>,
    width: Option<f32>,
    indent: LineIndent,
) -> SeparatedStarts {
    let mut separated = SeparatedStarts::default();
    let has_edges = layout
        .inline_boxes()
        .any(|item| item.kind == InlineBoxKind::CustomOutOfFlow);
    if !has_edges {
        layout.break_all_lines(width);
        return separated;
    }
    let width = width.unwrap_or(f32::MAX);
    let mut breaker = layout.break_lines();
    // 음수 여백이 있으면 줄마다 넣을 수 있는 너비가 문단보다 넓어진다. 정렬은 직접 한다.
    breaker.state_mut().set_layout_max_advance(f32::INFINITY);
    // 앞줄에서 만났지만 글자와 함께 이 줄로 넘어온 시작 여백
    let mut carried = 0.0;
    let mut previous = None;
    while !breaker.is_done() {
        let start = breaker.state().clone();
        // Parley는 줄에 넣을 너비에서 들여쓰기를 직접 뺀다. 여기서 재는 너비에는 들여쓰기가 없다.
        let indent = indent.after(previous);
        let full = width - carried - indent;
        let mut limit = full;
        let mut used = 0.0;
        let (mut shortened, mut overflows) = (false, false);
        let mut starts = Vec::new();
        let mut moved = 0.0;
        // 마지막 글자의 끝과, 그때까지 놓은 여백
        let mut text_end = (0.0, 0.0);
        let mut box_end = None;
        let mut box_overflows = false;
        // 마지막에 놓은 상자가 비었으면 여백 때문에 그 상자만 다음 줄로 보낼 때 앞의 상자까지 보내지 않는다.
        let mut step = 1.0 / 128.0;
        breaker.state_mut().set_line_max_advance(limit + indent);
        let line = loop {
            match breaker.break_next() {
                Some(YieldData::InlineBoxBreak(item)) => {
                    let boundary = &boundaries[&item.inline_box_id];
                    if text_end.0 != item.advance {
                        text_end = (item.advance, used);
                    }
                    if let Some(size) = boundary.placed {
                        // 상자는 바로 앞의 글자로 이미 이 줄에 놓였다. 앞에서 시작한 여백도 줄에 남는다.
                        starts.clear();
                        box_end = Some(item.advance);
                        box_overflows |= item.advance + used > full;
                        step = if size.width == 0.0 {
                            EMPTY_BOX_ADVANCE / 2.0
                        } else {
                            1.0 / 128.0
                        };
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, size.ascent, size.descent);
                        continue;
                    }
                    let ends_outside = boundary
                        .group_width
                        .is_some_and(|width| item.advance > limit - used - width);
                    // 상자 뒤에서는 언제나 줄을 나눌 수 있으므로 상자는 이 줄에 두고 여백만 보낸다.
                    let after_box = boundary.is_start && box_end == Some(item.advance);
                    if ends_outside && !shortened && !boundary.breaks_before && !after_box {
                        // 여백이 들어가지 않으면 그 앞의 낱말부터 다음 줄로 보낸다.
                        shortened = true;
                        limit = item.advance + used;
                        limit -= if box_end == Some(item.advance) {
                            step
                        } else {
                            1.0 / 128.0
                        };
                        used = 0.0;
                        moved = 0.0;
                        text_end = (0.0, 0.0);
                        box_end = None;
                        box_overflows = false;
                        starts.clear();
                        breaker.revert_to(start.clone());
                        breaker.state_mut().set_line_max_advance(limit + indent);
                        continue;
                    }
                    // 낱말만으로 이미 넘친 줄에는 여백도 남는다.
                    let word_fits = item.advance > 0.0 && text_end.0 + text_end.1 <= full;
                    // 줄에 낱말 하나만 있고 요소의 첫 텍스트 노드가 공백뿐이면 여백은 넘친 채로 남는다.
                    let word_fits = word_fits && !boundary.leads_with_space;
                    if ends_outside && boundary.before_collapsible && (word_fits || after_box) {
                        // 앞 낱말만 이 줄에 두고 여백과 뒤의 글자를 다음 줄로 보낸다.
                        limit = item.advance + used;
                        moved += boundary.width;
                        separated.on_next_line.extend(boundary.owners.last());
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, 0.0, 0.0);
                        state.set_line_max_advance(limit - used + indent);
                        continue;
                    }
                    if ends_outside {
                        // 앞에 나눌 자리가 없으면 넘친 채로 둔다.
                        limit = full;
                        overflows = true;
                    }
                    used += boundary.width;
                    if !boundary.is_start && box_end == Some(item.advance) {
                        box_overflows |= item.advance + used > full;
                    }
                    let outside = overflows || text_end.0 + text_end.1 > limit;
                    // 문단보다 넓은 상자 바로 뒤에서는 공백이 있어도 줄이 끝난다.
                    let outside = outside && !box_overflows;
                    let stays = boundary.is_start && boundary.follows_space && outside;
                    if boundary.is_start {
                        starts.push((item.advance, boundary, stays));
                    }
                    let (ascent, descent) = if stays { boundary.strut } else { (0.0, 0.0) };
                    let state = breaker.state_mut();
                    state.append_inline_box_to_line(item.advance, ascent, descent);
                    state.set_line_max_advance(limit - used + indent);
                }
                Some(YieldData::LineBreak(line)) => break line,
                Some(YieldData::MaxHeightExceeded(_)) | None => {
                    breaker.finish();
                    return separated;
                }
            }
        };
        previous = Some(line.reason);
        // 줄의 끝에 남은 시작 여백은 다음 글자를 따라간다. 강제로 바꾼 줄에서는 줄바꿈 문자가
        // 그 뒤에 있으므로 여백도 줄에 남는다.
        carried = moved;
        for (x, boundary, stays) in starts {
            if x != line.metrics.advance
                || matches!(line.reason, BreakReason::None | BreakReason::Explicit)
            {
                continue;
            }
            if stays {
                separated.on_previous_line.extend(boundary.owners.last());
            } else {
                carried += boundary.width;
            }
        }
    }
    breaker.finish();
    separated
}
