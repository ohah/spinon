use std::collections::{BTreeMap, BTreeSet};

use parley::{
    InlineBoxKind, Layout,
    layout::{BreakLines, BreakReason, BreakerState, YieldData},
    style::Brush,
};
use spinon_core::NodeId;

use super::{inline_boxes::InlineBoundary, line_marks::LineMark, run_styles::EMPTY_BOX_ADVANCE};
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

/// 줄에 놓은 시작 여백입니다.
struct PlacedStart<'a> {
    x: f32,
    boundary: &'a InlineBoundary,
    /// 앞줄의 끝에 남는지 여부
    stays: bool,
    /// 앞의 글이 이미 줄을 넘었는지 여부
    is_outside: bool,
}

/// 한 줄을 채우는 동안 바뀌는 값입니다. 줄을 처음부터 다시 채울 때 함께 되돌립니다.
#[derive(Default)]
struct LineProgress<'a> {
    /// 이 줄에 놓은 여백
    used: f32,
    /// 앞 낱말만 남기고 다음 줄로 보낸 여백
    moved: f32,
    /// 다음 줄로 넘어갈 수 있는 시작 여백
    starts: Vec<PlacedStart<'a>>,
    /// 마지막 글자의 끝과, 그때까지 놓은 여백. 앞의 글에 붙은 빈 요소도 글로 본다.
    text_end: (f32, f32),
    /// 마지막 글자의 끝과 그 앞에 놓은 여백을 더한 자리
    word_end: f32,
    /// `word_end`에 바로 뒤에서 끝나는 요소의 여백까지 더한 자리
    closed_end: f32,
    /// 공백뿐인 요소 앞에 있는 글자의 끝
    before_space: Option<f32>,
    /// 마지막에 놓은 상자의 끝
    box_end: Option<f32>,
    box_overflows: bool,
    /// 바로 다음에 놓을 상자가 줄을 넘어도 되는 너비
    overhang: f32,
    /// 다음 낱말과 함께 넘어갈 수 있는 빈 요소의 자리와, 그때 있던 시작 여백의 개수와 상태
    before_empty: Option<(f32, usize, BreakerState)>,
    /// 강제 줄바꿈 바로 앞에 있는 빈 요소를 놓기 전의 상태
    before_last: Option<BreakerState>,
    /// 새 줄의 처음에서 사라지는 공백의 끝과 그 공백의 위치
    dropped_end: Option<(f32, usize)>,
    /// 줄을 나눌 수 없는 글 뒤에서 끝나는 음수 여백. 그 글까지는 이만큼 줄을 넘어도 된다.
    loose: f32,
}

impl LineProgress<'_> {
    /// `x`에 다음 낱말과 함께 넘어갈 수 있는 빈 요소가 있으면 그 앞으로 되돌릴 상태를 꺼냅니다.
    fn split_before_empty(&mut self, x: f32) -> Option<BreakerState> {
        let (_, kept, state) = self.before_empty.take_if(|(at, _, _)| *at == x)?;
        self.starts.truncate(kept);
        Some(state)
    }
}

/// 강제 줄바꿈 바로 앞에 있는 빈 요소까지만 놓고 줄을 끝냅니다. `state`는 그 요소를 놓기 전의 상태입니다.
fn end_after_empty<B: Brush>(breaker: &mut BreakLines<'_, B>, state: BreakerState) {
    breaker.revert_to(state);
    breaker.break_next_with_length(1);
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
        let mut place = LineProgress::default();
        let (mut shortened, mut overflows) = (false, false);
        let mut shortened_by_empty = false;
        let mut in_word = false;
        let mut returns = false;
        // 마지막에 놓은 상자가 비었으면 여백 때문에 그 상자만 다음 줄로 보낼 때 앞의 상자까지 보내지 않는다.
        let mut step = 1.0 / 128.0;
        breaker.state_mut().set_line_max_advance(limit + indent);
        let line = loop {
            match breaker.break_next() {
                Some(YieldData::InlineBoxBreak(item)) => {
                    let boundary = &boundaries[&item.inline_box_id];
                    if place.text_end.0 != item.advance {
                        place.text_end = (item.advance, place.used);
                        place.word_end = item.advance + place.used;
                        place.closed_end = place.word_end;
                    }
                    if boundary.mark == Some(LineMark::LastEmptyBeforeBreak) {
                        place.before_last = Some(breaker.state().clone());
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, 0.0, 0.0);
                        continue;
                    }
                    if let Some(LineMark::Loose(width)) = boundary.mark {
                        place.loose = width;
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, 0.0, 0.0);
                        state.set_line_max_advance(limit - place.used + width + indent);
                        continue;
                    }
                    if boundary.mark == Some(LineMark::EndsAfterSpace) {
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, 0.0, 0.0);
                        if item.advance + place.used > full {
                            breaker.break_next_with_length(1);
                            break None;
                        }
                        continue;
                    }
                    if boundary.mark == Some(LineMark::AfterDroppedSpace) {
                        place.dropped_end = Some((item.advance, boundary.text_index - 1));
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, 0.0, 0.0);
                        continue;
                    }
                    if let Some(LineMark::BoxOverhang(width)) = boundary.mark {
                        place.overhang = width;
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, 0.0, 0.0);
                        state.set_line_max_advance(
                            limit - place.used + place.loose + width + indent,
                        );
                        continue;
                    }
                    if boundary.mark == Some(LineMark::SplitsBeforeEmpty) {
                        let stays = !place.box_overflows && !boundary.after_unwrapped;
                        if place.closed_end > full && stays {
                            // 공백이 줄 밖으로 나갔으면 다음 낱말을 품은 요소도 이 줄에서 시작한다.
                            place.starts.clear();
                        } else if !returns && item.advance > 0.0 {
                            place.before_empty =
                                Some((item.advance, place.starts.len(), breaker.state().clone()));
                        }
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, 0.0, 0.0);
                        // 바로 뒤의 빈 요소는 줄을 넘어도 매달리지 않으므로, 음수를 넣으면 여기서 줄이 끝난다.
                        state.set_line_max_advance(if returns { -1.0 } else { f32::MAX });
                        continue;
                    }
                    if let Some(size) = boundary.placed {
                        // 상자는 바로 앞의 글자로 이미 이 줄에 놓였다. 앞에서 시작한 여백도 줄에 남는다.
                        place.starts.clear();
                        place.box_end = Some(item.advance);
                        let overhang = std::mem::take(&mut place.overhang);
                        place.box_overflows |= item.advance + place.used > full + overhang;
                        step = if size.width == 0.0 {
                            EMPTY_BOX_ADVANCE / 2.0
                        } else {
                            1.0 / 128.0
                        };
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, size.ascent, size.descent);
                        if overhang > 0.0 {
                            state.set_line_max_advance(limit - place.used + place.loose + indent);
                        }
                        continue;
                    }
                    if let Some(element) = boundary.empty_element
                        && element.is_detached
                    {
                        // 공백 뒤에 있는 글이 없는 요소는 줄을 넘어도 그 줄에 남는다. 다음 글자부터 줄을 나눈다.
                        place.used += boundary.width;
                        let is_outside = item.advance + place.used > full;
                        place.box_overflows |= is_outside && place.box_end == Some(item.advance);
                        if is_outside && let Some(state) = place.split_before_empty(item.advance) {
                            returns = true;
                            breaker.revert_to(state);
                            continue;
                        }
                        if is_outside && element.ends_line && place.box_end == Some(item.advance) {
                            // 상자 뒤에서 줄을 넘은 요소는 남고 줄바꿈 문자만 다음 줄로 넘어간다.
                            if let Some(state) = place.before_last.take() {
                                end_after_empty(&mut breaker, state);
                                break None;
                            }
                        }
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, 0.0, 0.0);
                        state.set_line_max_advance(limit - place.used + place.loose + indent);
                        continue;
                    }
                    if boundary.is_space && boundary.is_start {
                        place.before_space = Some(place.word_end);
                    }
                    let ends_outside = boundary.group_width.is_some_and(|width| {
                        item.advance > limit + place.loose - place.used - width
                    });
                    // 상자 뒤에서는 언제나 줄을 나눌 수 있으므로 상자는 이 줄에 두고 여백만 보낸다.
                    let after_box = boundary.is_start && place.box_end == Some(item.advance);
                    if ends_outside && !shortened && !boundary.breaks_before && !after_box {
                        // 여백이 들어가지 않으면 그 앞의 낱말부터 다음 줄로 보낸다.
                        shortened = true;
                        shortened_by_empty = boundary.empty_element.is_some();
                        // 공백뿐인 요소의 공백까지는 들어가고 끝나는 여백이 넘치면 그 앞의 낱말을 보낸다.
                        let before_space = place.before_space.filter(|_| {
                            boundary.is_space && !boundary.is_start && place.word_end <= full
                        });
                        limit = before_space.unwrap_or(place.word_end);
                        limit -= if place.box_end == Some(item.advance) {
                            step
                        } else {
                            1.0 / 128.0
                        };
                        place = LineProgress::default();
                        breaker.revert_to(start.clone());
                        breaker.state_mut().set_line_max_advance(limit + indent);
                        continue;
                    }
                    // 낱말만으로 이미 넘친 줄에는 여백도 남는다.
                    let word_fits =
                        item.advance > 0.0 && place.text_end.0 + place.text_end.1 <= full;
                    // 줄에 낱말 하나만 있고 요소의 첫 텍스트 노드가 공백뿐이면 여백은 넘친 채로 남는다. 상자
                    // 뒤에서는 요소가 통째로 공백일 때만 남는다.
                    if ends_outside
                        && boundary.before_collapsible
                        && (word_fits && (!boundary.leads_with_space || boundary.before_dropped)
                            || after_box && !boundary.is_space)
                    {
                        // 앞 낱말만 이 줄에 두고 여백과 뒤의 글자를 다음 줄로 보낸다.
                        limit = item.advance + place.used;
                        place.moved += boundary.width;
                        separated.on_next_line.extend(boundary.owners.last());
                        let state = breaker.state_mut();
                        state.append_inline_box_to_line(item.advance, 0.0, 0.0);
                        state.set_line_max_advance(limit - place.used + place.loose + indent);
                        continue;
                    }
                    if ends_outside {
                        // 앞에 나눌 자리가 없으면 넘친 채로 둔다.
                        limit = full;
                        overflows = true;
                    }
                    let was_outside = item.advance + place.used > full + place.loose;
                    place.used += boundary.width;
                    if !boundary.is_start && place.box_end == Some(item.advance) {
                        place.box_overflows |= item.advance + place.used > full;
                    }
                    // 공백뿐인 요소의 여백은 넘쳐도 뒤의 요소를 이 줄에 붙들지 않는다.
                    if !boundary.is_start && boundary.empty_element.is_none() && !boundary.is_space
                    {
                        place.closed_end = item.advance + place.used;
                    }
                    if let Some(element) = boundary.empty_element {
                        if in_word && element.ends_line && item.advance + place.used > full {
                            // 낱말 안에서밖에 나눌 수 없어서 넘친 요소 뒤에서도 줄바꿈 문자만 넘어간다.
                            if let Some(state) = place.before_last.take() {
                                end_after_empty(&mut breaker, state);
                                break None;
                            }
                        }
                        // 앞의 글에 붙은 요소는 글처럼 줄에 남는다.
                        place.text_end = (item.advance, place.used);
                    }
                    let outside = overflows || place.text_end.0 + place.text_end.1 > limit;
                    // 문단보다 넓은 상자 바로 뒤에서는 공백이 있어도 줄이 끝난다.
                    let outside = outside && !place.box_overflows;
                    let stays = boundary.is_start && boundary.follows_space && outside;
                    if boundary.is_start && !boundary.before_break {
                        place.starts.push(PlacedStart {
                            x: item.advance,
                            boundary,
                            stays,
                            is_outside: was_outside,
                        });
                    }
                    let (ascent, descent) = if stays { boundary.strut } else { (0.0, 0.0) };
                    let state = breaker.state_mut();
                    state.append_inline_box_to_line(item.advance, ascent, descent);
                    state.set_line_max_advance(limit - place.used + place.loose + indent);
                }
                Some(YieldData::LineBreak(line)) => {
                    if line.reason == BreakReason::Regular
                        && let Some(state) = place.split_before_empty(line.metrics.advance)
                    {
                        // 다음 낱말이 들어가지 않았으면 그 낱말을 품은 요소의 앞에서 줄을 나눈다.
                        returns = true;
                        breaker.revert_to(state);
                        continue;
                    }
                    if line.reason == BreakReason::Emergency && shortened_by_empty {
                        // 낱말 안에서밖에 나눌 수 없으면 빈 요소는 넘친 채로 낱말에 남는다.
                        shortened_by_empty = false;
                        in_word = true;
                        limit = full;
                        place = LineProgress::default();
                        breaker.revert_to(start.clone());
                        breaker.state_mut().set_line_max_advance(limit + indent);
                        continue;
                    }
                    break Some(line);
                }
                Some(YieldData::MaxHeightExceeded(_)) | None => {
                    breaker.finish();
                    return separated;
                }
            }
        };
        previous = Some(
            line.as_ref()
                .map_or(BreakReason::Regular, |line| line.reason),
        );
        // 줄의 끝에 남은 시작 여백은 다음 글자를 따라간다. 강제로 바꾼 줄에서는 줄바꿈 문자가
        // 그 뒤에 있으므로 여백도 줄에 남는다.
        carried = place.moved;
        for start in place.starts {
            let PlacedStart {
                x, boundary, stays, ..
            } = start;
            let may_drop = boundary.before_dropped || boundary.after_unwrapped && start.is_outside;
            let is_dropped = may_drop
                && place.dropped_end.is_some_and(|(end, space)| {
                    space == boundary.text_index
                        && line
                            .as_ref()
                            .is_some_and(|line| end == line.metrics.advance)
                });
            let follows = line.as_ref().is_some_and(|line| {
                let is_forced = matches!(line.reason, BreakReason::None | BreakReason::Explicit);
                (x == line.metrics.advance || is_dropped) && !is_forced
            });
            if !follows {
                continue;
            }
            if stays {
                separated.on_previous_line.extend(boundary.owners.last());
            } else {
                if is_dropped {
                    separated.on_next_line.extend(boundary.owners.last());
                }
                carried += boundary.width;
            }
        }
    }
    breaker.finish();
    separated
}
