//! 글이 없는 인라인 요소를 문단의 글자로 나타냅니다.
//!
//! 요소마다 너비가 없는 공백 하나를 넣어 자리를 표시합니다. 표시의 앞뒤에 있는 공백은 표시가 없을 때처럼 하나로
//! 합칩니다.

use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

use spinon_core::NodeId;

use super::{NormalizedText, SourceCharacter, push_character, push_suppressed_sources};
use crate::{
    BOX_CHARACTER, ParagraphInput, TextDirection, TextSourceRange, wrapping::BREAK_CHARACTER,
};

/// 글이 없는 요소가 문단에서 차지하는 자리의 글자입니다. 접힌 공백처럼 너비가 없습니다.
pub(super) const EMPTY_ELEMENT: char = ' ';

impl NormalizedText {
    /// 이 위치의 글자부터 이어진 글이 없는 요소를 건너뛴 위치입니다.
    pub(crate) fn skip_empties(&self, mut index: usize) -> usize {
        while self.empties.contains(&index) {
            index += EMPTY_ELEMENT.len_utf8();
        }
        index
    }

    /// 이 위치의 바로 앞에 이어진 글이 없는 요소를 빼고 난 위치입니다.
    pub(crate) fn before_empties(&self, mut index: usize) -> usize {
        while index > 0 && self.empties.contains(&(index - 1)) {
            index -= 1;
        }
        index
    }

    /// 요소의 안에 글이 없는지 여부입니다.
    pub(crate) fn is_empty_range(&self, range: &Range<usize>) -> bool {
        self.skip_empties(range.start) >= range.end
    }

    /// 글이 없는 요소 가운데, 바로 앞에서 시작해 뒤의 글자까지 이어지는 요소의 안에 있는 것입니다.
    pub(crate) fn leading_empties(&self) -> BTreeSet<usize> {
        let mut ranges = BTreeMap::<_, Range<usize>>::new();
        let mut owned = BTreeSet::new();
        for source in self.sources.iter().filter(|_| !self.empties.is_empty()) {
            let mut range = source.paragraph_utf8.clone();
            if range.is_empty() {
                continue;
            }
            // 합친 공백은 앞에 있는 요소가 가진다.
            if !owned.insert(range.start) {
                range.start = range.end;
            }
            for owner in &source.inline_ancestors {
                let known = ranges.entry(*owner).or_insert_with(|| range.clone());
                known.start = known.start.min(range.start);
                known.end = known.end.max(range.end);
            }
        }
        let ranges = ranges.into_values();
        let ranges = ranges
            .filter(|range| self.empties.contains(&range.start) && !self.is_empty_range(range));
        ranges
            .flat_map(|range| range.start..self.skip_empties(range.start))
            .collect()
    }

    /// `leading_empties`에서 공백 뒤에 처음 나오는 것입니다. 줄에 자리가 남았는지에 따라 앞에서 줄을 나눌 수 있습니다.
    pub(crate) fn splitting_empties(&self) -> BTreeSet<usize> {
        let leading = self.leading_empties();
        let is_first = |index: &usize| !index.checked_sub(1).is_some_and(|i| leading.contains(&i));
        let after_space = |index: &usize| {
            self.text[..self.before_empties(*index)].ends_with([' ', '\t', BOX_CHARACTER])
        };
        let starts = leading.iter().copied().filter(is_first);
        starts.filter(after_space).collect()
    }
}

/// 두 글자 사이에서 접히는 공백과 글이 없는 요소입니다.
pub(super) struct Gap {
    /// 이 사이에 공백 하나를 이미 놓았는지 여부
    pub(super) has_space: bool,
    /// 놓은 공백에서 줄을 나눌 수 없는지 여부. 줄을 나누는 요소의 공백이 합쳐지면 그 자리에서 나눈다.
    pub(super) needs_break: bool,
    /// 줄을 나누는 글자를 마지막으로 넣은 텍스트 노드
    pub(super) broken_in: Option<NodeId>,
    /// 요소마다 처음과 마지막 글자의 번호
    pub(super) bounds: BTreeMap<NodeId, (usize, usize)>,
}

impl Gap {
    /// 접힌 공백을 버립니다. 공백밖에 없던 요소는 글이 없는 요소로 남깁니다. `spaces`에는 글자의 번호도 있습니다.
    pub(super) fn suppress(
        &mut self,
        result: &mut NormalizedText,
        spaces: &[(usize, SourceCharacter)],
    ) {
        let first = spaces.first().map_or(0, |(index, _)| *index);
        for (index, space) in spaces {
            if !self.has_space || !self.push_break(result, space) {
                push_suppressed_sources(result, std::slice::from_ref(space));
            }
            self.keep_blank_elements(result, first, *index, space);
        }
    }

    /// 이어진 공백을 하나로 합칩니다. 앞에 있는 공백이 자리를 차지하고, 뒤에 있는 공백밖에 없던 요소는 글이 없는
    /// 요소로 남깁니다.
    pub(super) fn collapse(
        &mut self,
        result: &mut NormalizedText,
        spaces: &[(usize, SourceCharacter)],
    ) {
        let (first, first_space) = &spaces[0];
        push_character(result, first_space, ' ');
        self.has_space = true;
        self.needs_break = !first_space.white_space.wraps();
        let shared = result.text.len() - 1..result.text.len();
        for (index, space) in &spaces[1..] {
            if self.push_break(result, space) {
                // 이 공백이 줄을 나누는 글자를 가진다.
            } else if shared.end == result.text.len() {
                result.sources.push(TextSourceRange {
                    node: space.node,
                    source_utf16: space.source_utf16.clone(),
                    paragraph_utf8: shared.clone(),
                    inline_ancestors: space.inline_ancestors.clone(),
                });
            } else {
                push_suppressed_sources(result, std::slice::from_ref(space));
            }
            self.keep_blank_elements(result, first + 1, *index, space);
        }
    }

    /// 놓은 공백에서 줄을 나눌 수 없고 이 공백에서는 나눌 수 있으면, 줄을 나누는 글자를 넣고 `true`를 돌려줍니다.
    /// 텍스트 노드마다 하나씩 넣습니다.
    fn push_break(&mut self, result: &mut NormalizedText, space: &SourceCharacter) -> bool {
        let is_new = self.broken_in != Some(space.node);
        let is_needed = self.needs_break && space.white_space.wraps() && is_new;
        if is_needed {
            push_character(result, space, BREAK_CHARACTER);
            self.broken_in = Some(space.node);
        }
        is_needed
    }

    /// `first`번째 글자 뒤에서 시작해 이 공백에서 끝나는 요소가 있으면 글이 없는 요소로 남깁니다.
    fn keep_blank_elements(
        &self,
        result: &mut NormalizedText,
        first: usize,
        index: usize,
        space: &SourceCharacter,
    ) {
        let mut owners = space.inline_ancestors.iter();
        if owners.any(|owner| {
            let (start, end) = self.bounds[owner];
            first <= start && end == index
        }) {
            push_empty_element(result, space);
        }
    }
}

pub(super) fn push_empty_element(result: &mut NormalizedText, source: &SourceCharacter) {
    result.empties.insert(result.text.len());
    push_character(result, source, EMPTY_ELEMENT);
}

/// 문단이나 마지막 강제 줄바꿈 뒤에 글이 없는 요소만 있으면 줄을 만들지 않습니다. 가로로 여백이나 테두리가
/// 있으면 줄을 만듭니다.
pub(super) fn drop_empty_line(input: &ParagraphInput, result: &mut NormalizedText) {
    let start = result.text.rfind('\n').map_or(0, |index| index + 1);
    let mut line = start..result.text.len();
    if line.is_empty() || !line.all(|index| result.empties.contains(&index)) {
        return;
    }
    let sources = result.sources.iter();
    let mut sources = sources.filter(|source| source.paragraph_utf8.end > start);
    let has_edge = |owner: &NodeId| {
        let Some(style) = input.inline_styles.get(owner) else {
            return false;
        };
        // 앞줄에서 시작한 요소는 끝나는 쪽만 이 줄에 있다.
        let mut before = result.sources.iter().filter(|source| {
            let text = &source.paragraph_utf8;
            !text.is_empty() && text.start < start
        });
        if !before.any(|source| source.inline_ancestors.contains(owner)) {
            return !style.is_flat();
        }
        if style.starts_on_right(input.style.direction == TextDirection::Rtl) {
            !style.is_flat_on_left()
        } else {
            !style.is_flat_on_right()
        }
    };
    if sources.any(|source| source.inline_ancestors.iter().any(has_edge)) {
        return;
    }
    result.text.truncate(start);
    result.empties.retain(|index| *index < start);
    for source in &mut result.sources {
        let range = &mut source.paragraph_utf8;
        *range = range.start.min(start)..range.end.min(start);
    }
}
