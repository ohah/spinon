use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

use parley::{InlineBox, InlineBoxKind, VerticalAlign};
use spinon_core::NodeId;

use super::line_marks::{self, EmptyElement, LineMark};

use crate::{
    BOX_CHARACTER, InlineBoxStyle, MAX_INLINE_DEPTH, OverflowWrapMode, ParagraphBoxSize,
    ParagraphInput, TextDirection, TextLayoutError, WhiteSpaceMode, WordBreakMode,
    wrapping::BREAK_CHARACTER,
};

/// 문단 안의 인라인 요소와 그 글자의 범위입니다.
pub(super) struct InlineRange {
    pub(super) node: NodeId,
    pub(super) text: Range<usize>,
    pub(super) depth: usize,
    pub(super) style: InlineBoxStyle,
    /// 줄이 바뀔 때 시작하는 여백만 앞줄의 끝에 남았습니다.
    pub(super) detached_start: bool,
    /// 요소의 첫 공백은 앞줄에 매달리고 시작하는 여백은 다음 줄로 넘어갔습니다.
    pub(super) moved_start: bool,
    /// 요소의 첫 텍스트 노드가 공백뿐이고 앞에 있는 공백과 합쳐졌습니다.
    follows_space: bool,
    order: usize,
    owners: Vec<NodeId>,
}

impl InlineRange {
    pub(super) fn owners(&self) -> &[NodeId] {
        &self.owners
    }

    pub(super) fn is_inside(&self, outer: &Self) -> bool {
        self.depth > outer.depth && self.owners.get(outer.depth) == Some(&outer.node)
    }
}

pub(super) struct PreparedInlineBoxes {
    pub(super) boxes: Vec<InlineBox>,
    pub(super) boundaries: BTreeMap<u64, InlineBoundary>,
    /// 바깥 요소가 안쪽 요소보다 앞에 오도록 문서 순서로 놓습니다.
    pub(super) ranges: Vec<InlineRange>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum InlineEdge {
    End,
    Start,
}

struct InlineBoxEvent {
    index: usize,
    edge: InlineEdge,
    depth: usize,
    order: usize,
    owners: Vec<NodeId>,
    width: f32,
    kind: InlineBoxKind,
    follows_space: bool,
    /// 줄바꿈 바로 뒤에서 끝나는 요소의 여백입니다. 줄바꿈과 같은 줄에 남습니다.
    after_break: bool,
    /// 바로 앞의 글자가 나타내는 상자의 높이
    placed: Option<ParagraphBoxSize>,
    /// 글이 없는 요소의 양쪽 여백을 더한 것입니다.
    is_empty_element: bool,
    mark: Option<LineMark>,
}

impl InlineBoxEvent {
    /// 상자의 높이는 그 상자를 나타내는 글자 바로 뒤에 붙입니다. 요소의 여백은 그다음에 옵니다.
    fn rank(&self) -> (usize, bool, bool) {
        (self.index, self.placed.is_none(), self.after_break)
    }
}

pub(super) struct InlineBoundary {
    pub(super) owners: Vec<NodeId>,
    pub(super) width: f32,
    pub(super) text_index: usize,
    pub(super) is_start: bool,
    /// 이 자리부터 이어지는 여백을 더한 너비입니다. 끝나는 여백과, 바로 뒤에 공백이 오는 시작
    /// 여백은 다음 글자가 없어도 줄을 넘는지 확인해야 합니다.
    pub(super) group_width: Option<f32>,
    /// 낱말 안에서도 줄을 나눌 수 있는 문단에서는 줄을 넘는 시작 여백 바로 앞에서 나눕니다.
    pub(super) breaks_before: bool,
    /// 바로 뒤의 공백이 접히면 시작하는 여백을 공백과 다른 줄에 놓을 수 있습니다.
    pub(super) before_collapsible: bool,
    /// 앞의 공백과 합쳐진 텍스트 노드로 시작하는 요소의 여백입니다.
    pub(super) follows_space: bool,
    /// 요소의 첫 텍스트 노드는 공백뿐이고 뒤에 다른 내용이 이어집니다.
    pub(super) leads_with_space: bool,
    /// 새 줄의 처음에서 사라지는 공백으로 시작하는 요소의 여백입니다. 공백의 앞에서 줄을 나눈 것으로 봅니다.
    pub(super) before_dropped: bool,
    /// 바로 앞의 낱말이 줄을 나누지 않는 요소에 있는지 여부입니다. 그 낱말이 줄을 넘었으면 뒤에서 시작하는 요소는 다음
    /// 줄로 넘어갑니다.
    pub(super) after_unwrapped: bool,
    /// 줄을 나누는 글자로 시작하는 요소의 여백입니다. 그 글자와 함께 앞줄에 남습니다.
    pub(super) before_break: bool,
    /// 공백 말고는 아무것도 없는 요소입니다.
    pub(super) is_space: bool,
    /// 요소의 글꼴과 `line-height`가 기준선의 위아래로 차지하는 크기입니다.
    pub(super) strut: (f32, f32),
    /// Parley에는 공백을 접지 않도록 모두 줄 안의 상자로 넣고, 만든 뒤에 이 종류로 바꿉니다.
    pub(super) kind: InlineBoxKind,
    /// 줄바꿈 바로 뒤에서 끝나는 요소의 여백입니다. 줄바꿈과 같은 줄에 남습니다.
    pub(super) after_break: bool,
    /// 바로 앞의 글자가 나타내는 상자의 높이입니다. 요소의 여백에는 없습니다.
    pub(super) placed: Option<ParagraphBoxSize>,
    /// 글이 없는 요소의 양쪽 여백을 더한 것이거나, 그 요소 바로 뒤에서 끝나는 여백입니다.
    pub(super) empty_element: Option<EmptyElement>,
    /// 바로 뒤에 놓는 빈 요소나 상자의 표시입니다. 표시이면 여백이 없습니다.
    pub(super) mark: Option<LineMark>,
}

pub(super) fn prepare_inline_boxes(
    input: &ParagraphInput,
    normalized: &crate::normalize::NormalizedText,
) -> Result<PreparedInlineBoxes, TextLayoutError> {
    for source in &input.sources {
        if let Some(&too_deep) = source.inline_ancestors.get(MAX_INLINE_DEPTH) {
            return Err(TextLayoutError::UnsupportedInlineDepth(too_deep));
        }
        let mut seen = BTreeSet::new();
        if source
            .inline_ancestors
            .iter()
            .any(|ancestor| !seen.insert(*ancestor))
        {
            return Err(TextLayoutError::InvalidInlineHierarchy(source.node));
        }
    }

    validate_inline_source_order(&normalized.sources)?;

    let mut ranges = BTreeMap::<NodeId, InlineRange>::new();
    let mut next_order = 0;
    let mut owned = BTreeSet::new();
    let sources = normalized.sources.iter();
    let kept = sources.filter(|source| {
        let range = &source.paragraph_utf8;
        !range.is_empty() && owned.insert((range.start, range.end))
    });
    let kept: BTreeSet<_> = kept.map(|source| source.node).collect();
    owned.clear();
    for source in &normalized.sources {
        if source.paragraph_utf8.start > source.paragraph_utf8.end
            || source.paragraph_utf8.end > normalized.text.len()
            || !normalized
                .text
                .is_char_boundary(source.paragraph_utf8.start)
            || !normalized.text.is_char_boundary(source.paragraph_utf8.end)
        {
            return Err(TextLayoutError::InvalidInlineHierarchy(source.node));
        }
        // 여러 요소의 공백이 하나로 합쳐지면 앞에 있는 요소가 그 공백을 가진다.
        let mut text = source.paragraph_utf8.clone();
        let shared = !text.is_empty() && !owned.insert((text.start, text.end));
        if shared {
            text.start = text.end;
        }
        // 합쳐진 공백과의 사이에 글이 없는 요소가 있으면 빈 범위로 남는다.
        let before = normalized.before_empties(text.start);
        let merges = text.is_empty() && before < text.start;
        let merges = shared || merges && normalized.text[..before].ends_with(' ');
        for (depth, &owner) in source.inline_ancestors.iter().enumerate() {
            let owners = source.inline_ancestors[..=depth].to_vec();
            let range = ranges.entry(owner).or_insert_with(|| {
                let order = next_order;
                next_order += 1;
                InlineRange {
                    node: owner,
                    text: text.clone(),
                    depth,
                    style: input.inline_styles.get(&owner).copied().unwrap_or_default(),
                    detached_start: false,
                    moved_start: false,
                    follows_space: merges && !kept.contains(&source.node),
                    order,
                    owners: owners.clone(),
                }
            });
            if range.depth != depth || range.owners != owners {
                return Err(TextLayoutError::InvalidInlineHierarchy(owner));
            }
            range.text.start = range.text.start.min(text.start);
            range.text.end = range.text.end.max(text.end);
        }
    }

    let mut events = Vec::new();
    let is_space = |text: &Range<usize>| {
        normalized.text.get(text.clone()) == Some(" ") && !normalized.empties.contains(&text.start)
    };
    // 요소가 시작하는 쪽과 끝나는 쪽의 여백. 오른쪽에서 왼쪽으로 쓰는 요소에서는 오른쪽 여백이 먼저 온다.
    let edges_of = |style: &InlineBoxStyle| {
        if style.starts_on_right(input.style.direction == TextDirection::Rtl) {
            (style.right_edge(), style.left_edge())
        } else {
            (style.left_edge(), style.right_edge())
        }
    };
    // 공백뿐인 요소는 끝나는 여백이 넘치면 앞의 낱말과 함께 넘어가므로 시작한 자리도 표시한다.
    let marks_start = |style: &InlineBoxStyle, text: &Range<usize>| {
        let (start, end) = edges_of(style);
        start != 0.0 || end != 0.0 && is_space(text)
    };
    // 앞의 공백과 합쳐진 공백으로 시작하는 요소는 여백이 없어도 줄의 끝에 남아 줄 높이를 정할 수 있다.
    // 상자 뒤에서 공백으로 시작하는 요소는 뒤에 다른 글자가 있으면 반대로 다음 줄에서 시작할 수 있다.
    for range in ranges.values() {
        if normalized.is_empty_range(&range.text) {
            continue;
        }
        let style = input.inline_styles.get(&range.node);
        let has_event = style.is_some_and(|style| marks_start(style, &range.text));
        let start = normalized.skip_empties(range.text.start);
        let (before, after) = (
            &normalized.text[..normalized.before_empties(range.text.start)],
            &normalized.text[start..],
        );
        let has_more = range.text.len() > 1;
        let follows_box = before.ends_with(BOX_CHARACTER) && after.starts_with(' ') && has_more;
        let is_separable = range.follows_space || follows_box;
        if is_separable && !has_event {
            events.push(InlineBoxEvent {
                after_break: false,
                placed: None,
                is_empty_element: false,
                mark: None,
                index: range.text.start,
                edge: InlineEdge::Start,
                depth: range.depth,
                order: range.order,
                owners: range.owners.clone(),
                width: 0.0,
                kind: InlineBoxKind::CustomOutOfFlow,
                follows_space: range.follows_space,
            });
        }
    }
    for (&node, &style) in &input.inline_styles {
        if !style.is_valid() || style.is_empty() {
            return Err(TextLayoutError::InvalidInlineBoxStyle(node));
        }
        let Some(range) = ranges.get(&node) else {
            return Err(TextLayoutError::InlineBoxWithoutText(node));
        };
        if range.text.is_empty() {
            if input.sources.iter().any(|source| {
                source.inline_ancestors.contains(&node) && source.text.trim_ascii().is_empty()
            }) {
                // 여백이 없는 빈 줄에만 있던 요소다. 줄과 함께 사라진다.
                continue;
            }
            return Err(TextLayoutError::InlineBoxWithoutText(node));
        }
        if normalized.is_empty_range(&range.text) {
            continue;
        }
        let (start, end) = edges_of(&style);
        let after_break = normalized.text[..range.text.end].ends_with('\n');
        for (edge, index, width) in [
            (InlineEdge::Start, range.text.start, start),
            (
                InlineEdge::End,
                range.text.end - usize::from(after_break),
                end,
            ),
        ] {
            let is_marked = match edge {
                InlineEdge::Start => marks_start(&style, &range.text),
                InlineEdge::End => width != 0.0,
            };
            if is_marked {
                events.push(InlineBoxEvent {
                    after_break: after_break && edge == InlineEdge::End,
                    placed: None,
                    is_empty_element: false,
                    mark: None,
                    index,
                    edge,
                    depth: range.depth,
                    order: range.order,
                    owners: range.owners.clone(),
                    width,
                    kind: InlineBoxKind::CustomOutOfFlow,
                    follows_space: edge == InlineEdge::Start && range.follows_space,
                });
            }
        }
    }
    // 글이 없는 요소는 여백을 모두 더해 요소 뒤에 놓는다. 줄을 나눌 때 앞의 글에 붙는다.
    for &start in &normalized.empties {
        let sources = normalized.sources.iter();
        let mut sources = sources.filter(|source| source.paragraph_utf8.start == start);
        let source = sources.find(|source| !source.paragraph_utf8.is_empty());
        let Some(source) = source else {
            continue;
        };
        let closes = |owner: &&NodeId| {
            ranges.get(*owner).is_some_and(|range| {
                range.text.end == start + 1 && normalized.is_empty_range(&range.text)
            })
        };
        let owners = source.inline_ancestors.iter().filter(closes);
        let styles = owners.filter_map(|owner| input.inline_styles.get(owner));
        let width = styles
            .map(|style| style.left_edge() + style.right_edge())
            .sum();
        events.push(InlineBoxEvent {
            index: start + 1,
            edge: InlineEdge::End,
            depth: usize::MAX,
            order: usize::MAX,
            owners: source.inline_ancestors.clone(),
            width,
            kind: InlineBoxKind::CustomOutOfFlow,
            follows_space: false,
            after_break: false,
            placed: None,
            is_empty_element: true,
            mark: None,
        });
    }
    let ends = events.iter().filter(|event| event.edge == InlineEdge::End);
    let ends: Vec<_> = ends.map(|event| (event.index, event.width)).collect();
    for (index, mark) in line_marks::line_marks(input, normalized, &ends) {
        events.push(InlineBoxEvent {
            index,
            edge: InlineEdge::Start,
            depth: usize::MAX,
            order: usize::MAX,
            owners: Vec::new(),
            width: 0.0,
            kind: InlineBoxKind::CustomOutOfFlow,
            follows_space: false,
            after_break: false,
            placed: None,
            is_empty_element: false,
            mark: Some(mark),
        });
    }
    for tab in &normalized.tab_advances {
        if tab.width == 0.0 {
            continue;
        }
        let edge = if tab.text_index == normalized.text.len()
            || normalized.text.as_bytes().get(tab.text_index) == Some(&b'\n')
        {
            InlineEdge::End
        } else {
            InlineEdge::Start
        };
        events.push(InlineBoxEvent {
            index: tab.text_index,
            edge,
            depth: 0,
            order: usize::MAX,
            owners: Vec::new(),
            width: tab.width,
            kind: InlineBoxKind::InFlow,
            follows_space: false,
            after_break: false,
            placed: None,
            is_empty_element: false,
            mark: None,
        });
    }
    for source in &normalized.sources {
        let Some(&size) = input.boxes.get(&source.node) else {
            continue;
        };
        events.push(InlineBoxEvent {
            index: source.paragraph_utf8.end,
            edge: InlineEdge::End,
            depth: 0,
            order: usize::MAX,
            owners: Vec::new(),
            width: 0.0,
            kind: InlineBoxKind::CustomOutOfFlow,
            follows_space: false,
            after_break: false,
            placed: Some(size),
            is_empty_element: false,
            mark: None,
        });
    }
    events.sort_by(|left, right| {
        left.rank()
            .cmp(&right.rank())
            .then_with(|| match (left.edge, right.edge) {
                (InlineEdge::End, InlineEdge::Start) => std::cmp::Ordering::Less,
                (InlineEdge::Start, InlineEdge::End) => std::cmp::Ordering::Greater,
                (InlineEdge::Start, InlineEdge::Start) => left.depth.cmp(&right.depth),
                (InlineEdge::End, InlineEdge::End) => right.depth.cmp(&left.depth),
            })
            .then_with(|| match (left.edge, right.edge) {
                (InlineEdge::End, InlineEdge::End) => right.order.cmp(&left.order),
                _ => left.order.cmp(&right.order),
            })
    });

    let spaced = ranges.values().filter(|range| {
        let start = range.text.start;
        let sources = normalized.sources.iter();
        let mut inside = sources.filter(|source| source.paragraph_utf8.contains(&start));
        let Some(first) = inside.next() else {
            return false;
        };
        let mut sources = normalized.sources.iter();
        let has_word = sources
            .any(|source| source.node == first.node && source.paragraph_utf8.end > start + 1);
        normalized.text[start..].starts_with(' ') && !has_word
    });
    let spaced: BTreeSet<_> = spaced.map(|range| range.node).collect();
    let mut boxes = Vec::with_capacity(events.len());
    let mut boundaries = BTreeMap::new();
    for (index, event) in events.into_iter().enumerate() {
        let id = u64::try_from(index).map_err(|_| TextLayoutError::InlineBoxIdOverflow)?;
        boxes.push(InlineBox {
            id,
            kind: InlineBoxKind::InFlow,
            index: event.index,
            // 요소의 여백은 줄을 나눌 때와 글자를 놓을 때 직접 더한다.
            width: match event.kind {
                InlineBoxKind::InFlow => event.width,
                _ => 0.0,
            },
            height: 0.0,
            baseline: Some(0.0),
            vertical_align: VerticalAlign::BASELINE,
        });
        let owner = event.owners.last();
        // 글이 없는 요소 바로 뒤에서 끝나는 요소의 여백도 그 요소처럼 놓는다.
        let is_after_empty = event.is_empty_element
            || event.edge == InlineEdge::End
                && event.placed.is_none()
                && event.kind == InlineBoxKind::CustomOutOfFlow
                && event.index > 0
                && normalized.empties.contains(&(event.index - 1));
        let leads_with_space =
            event.edge == InlineEdge::Start && owner.is_some_and(|owner| spaced.contains(owner));
        // 줄을 나누지 않는 글이 넘쳤으면 뒤의 공백과 합쳐진 요소도 앞줄에 남지 않는다.
        let words = normalized.text[..event.index].trim_end_matches([' ', BREAK_CHARACTER]);
        let last_word = words.char_indices().next_back();
        let after_unwrapped = normalized.wrapping.is_mixed()
            && last_word.is_some_and(|(index, _)| !normalized.wrapping.at(index).wraps());
        let range = owner.and_then(|owner| ranges.get(owner));
        let is_space = range.is_some_and(|range| is_space(&range.text));
        boundaries.insert(
            id,
            InlineBoundary {
                owners: event.owners,
                width: event.width,
                text_index: event.index,
                is_start: event.edge == InlineEdge::Start,
                group_width: None,
                breaks_before: false,
                before_collapsible: false,
                follows_space: event.follows_space && !after_unwrapped,
                leads_with_space,
                before_dropped: event.edge == InlineEdge::Start
                    && event.mark.is_none()
                    && normalized.is_dropped_space(event.index),
                after_unwrapped,
                before_break: normalized.text[event.index..].starts_with(BREAK_CHARACTER),
                is_space,
                strut: (0.0, 0.0),
                kind: event.kind,
                after_break: event.after_break,
                placed: event.placed,
                mark: event.mark,
                empty_element: is_after_empty.then(|| EmptyElement::new(normalized, event.index)),
            },
        );
    }
    // 이어서 끝나거나 시작하는 요소의 여백을 뒤에서부터 더한다.
    let wraps_anywhere = |index: usize| {
        let before = normalized.text[..index].chars().next_back();
        let start = index - before.map_or(0, char::len_utf8);
        let style = normalized.wrapping.at(start);
        style.wraps()
            && (style.emergency() != OverflowWrapMode::Normal
                || style.word_break == WordBreakMode::BreakAll)
    };
    let mut group = (usize::MAX, false, 0.0);
    for boundary in boundaries.values_mut().rev() {
        let (index, is_start) = (boundary.text_index, boundary.is_start);
        // 줄바꿈 뒤에서 끝나는 여백은 줄을 넘어도 그대로 둔다.
        if boundary.after_break || boundary.placed.is_some() {
            continue;
        }
        if (group.0, group.1) != (index, is_start) {
            group = (index, is_start, 0.0);
        }
        group.2 += boundary.width;
        let next = normalized.skip_empties(index);
        let rest = &normalized.text[next..];
        if !is_start || rest.starts_with([' ', '\n', BREAK_CHARACTER]) {
            boundary.group_width = Some(group.2);
            boundary.before_collapsible = is_start
                && rest.starts_with(' ')
                && normalized.wrapping.at(next).white_space != WhiteSpaceMode::PreWrap;
            boundary.breaks_before =
                boundary.before_dropped || boundary.before_collapsible && wraps_anywhere(index);
        }
    }
    let mut ranges: Vec<_> = ranges.into_values().collect();
    ranges.sort_by_key(|range| range.order);
    Ok(PreparedInlineBoxes {
        boxes,
        boundaries,
        ranges,
    })
}

fn validate_inline_source_order(sources: &[crate::TextSourceRange]) -> Result<(), TextLayoutError> {
    let mut active_owners = Vec::new();
    let mut closed_owners = BTreeSet::new();

    for source in sources {
        let common_prefix = active_owners
            .iter()
            .zip(&source.inline_ancestors)
            .take_while(|(active, next)| active == next)
            .count();
        closed_owners.extend(active_owners[common_prefix..].iter().copied());

        for &owner in &source.inline_ancestors[common_prefix..] {
            if closed_owners.contains(&owner) {
                return Err(TextLayoutError::InvalidInlineHierarchy(owner));
            }
        }
        active_owners.clone_from(&source.inline_ancestors);
    }

    Ok(())
}
