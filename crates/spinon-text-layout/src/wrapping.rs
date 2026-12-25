//! 인라인 요소마다 다른 `white-space`와 `word-break`, `overflow-wrap`을 글자마다 적용합니다.
//!
//! 두 글자 사이에서 줄을 나눌 수 있는지는 앞 글자를 감싼 요소가 정합니다. 앞 글자의 요소가 줄을 나누지 않으면, 그
//! 사이에서 끝나는 요소의 바깥에서 정합니다.

use std::collections::BTreeMap;

use spinon_core::NodeId;

use crate::{
    BOX_CHARACTER, OverflowWrapMode, ParagraphInput, TextSourceRange, WhiteSpaceMode,
    WordBreakMode, normalize::NormalizedText,
};

mod spaces;

/// 글자에 적용하는 공백과 줄바꿈 규칙입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WrapStyle {
    pub(crate) white_space: WhiteSpaceMode,
    pub(crate) word_break: WordBreakMode,
    pub(crate) overflow_wrap: OverflowWrapMode,
}

impl WrapStyle {
    /// 바깥 요소부터 놓은 `owners`의 가장 안쪽 요소에 적용하는 규칙입니다.
    pub(crate) fn of(input: &ParagraphInput, owners: &[NodeId]) -> Self {
        let mut own = owners.iter().rev();
        if let Some(style) = own.find_map(|owner| input.inline_run_styles.get(owner)) {
            return Self {
                white_space: style.white_space,
                word_break: style.word_break,
                overflow_wrap: style.overflow_wrap,
            };
        }
        Self {
            white_space: input.style.white_space,
            word_break: input.style.word_break,
            overflow_wrap: input.style.overflow_wrap,
        }
    }

    /// 줄을 나눌 수 있는지 여부입니다.
    pub(crate) fn wraps(self) -> bool {
        self.white_space.wraps()
    }

    /// 이어진 공백을 하나로 합치는지 여부입니다.
    pub(crate) fn collapses_spaces(self) -> bool {
        !self.white_space.preserves_spaces()
    }

    /// 줄을 나누는 자리의 공백이 줄 밖으로 나가는지 여부입니다.
    pub(crate) fn hangs_spaces(self) -> bool {
        self.collapses_spaces() || self.white_space == WhiteSpaceMode::PreWrap
    }

    /// 다른 자리가 없을 때 글자 사이에서 줄을 나누는 방법입니다.
    pub(crate) fn emergency(self) -> OverflowWrapMode {
        if self.word_break == WordBreakMode::BreakWord {
            // `word-break:break-word`는 `overflow-wrap`의 값과 관계없이 `anywhere`와 같다.
            OverflowWrapMode::Anywhere
        } else {
            self.overflow_wrap
        }
    }
}

/// 줄을 나누지 않는 요소의 공백에 다른 요소의 공백이 합쳐졌을 때, 그 자리에서 줄을 나누게 하는 글자입니다. 너비가
/// 없습니다.
pub(crate) const BREAK_CHARACTER: char = '\u{200b}';

/// 글자 하나와 그 글자를 감싼 요소입니다.
struct Character {
    start: usize,
    /// 글자가 있는 텍스트 노드
    node: Option<NodeId>,
    owners: Vec<NodeId>,
}

/// 문단의 글자마다 적용하는 규칙입니다.
pub(crate) struct Wrapping {
    paragraph: WrapStyle,
    /// 문단과 규칙이 다른 요소가 있을 때만 채웁니다.
    characters: Vec<Character>,
    styles: BTreeMap<NodeId, WrapStyle>,
}

/// 두 글자 사이에서 줄을 나누는 규칙입니다.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Boundary {
    /// 앞 글자의 요소와, 줄을 나누지 않는 요소가 끝난 뒤에 이어지는 바깥 요소의 규칙입니다. 이 가운데 하나라도 나눌 수
    /// 있다고 하면 나눕니다.
    pub(crate) rules: Vec<BreakRule>,
    /// 글자의 종류와 관계없이 나눕니다.
    pub(crate) always: bool,
    /// 다른 자리가 없을 때 여기에서 줄을 나누는 방법입니다.
    pub(crate) emergency: OverflowWrapMode,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BreakRule {
    pub(crate) style: WrapStyle,
    /// 앞 글자가 줄을 나누지 않는 요소에 있어서, 요소가 끝난 자리에서 정하는지 여부입니다.
    pub(crate) after_element: bool,
}

impl Boundary {
    fn new(rules: Vec<BreakRule>) -> Self {
        let modes = [OverflowWrapMode::Anywhere, OverflowWrapMode::BreakWord];
        let emergency = modes
            .into_iter()
            .find(|mode| rules.iter().any(|rule| rule.style.emergency() == *mode));
        Self {
            rules,
            always: false,
            emergency: emergency.unwrap_or(OverflowWrapMode::Normal),
        }
    }

    pub(crate) fn may_wrap(&self) -> bool {
        self.always || !self.rules.is_empty() || self.emergency != OverflowWrapMode::Normal
    }
}

impl Wrapping {
    /// 모든 글자가 문단의 규칙을 따릅니다.
    pub(crate) fn uniform(input: &ParagraphInput) -> Self {
        Self {
            paragraph: WrapStyle::of(input, &[]),
            characters: Vec::new(),
            styles: BTreeMap::new(),
        }
    }

    pub(crate) fn new(input: &ParagraphInput, text: &str, sources: &[TextSourceRange]) -> Self {
        let mut result = Self::uniform(input);
        let paragraph = result.paragraph;
        let owners = sources.iter().flat_map(|source| &source.inline_ancestors);
        for owner in owners {
            let style = || WrapStyle::of(input, std::slice::from_ref(owner));
            result.styles.entry(*owner).or_insert_with(style);
        }
        if result.styles.values().all(|style| *style == paragraph) {
            return result;
        }
        let mut sources = sources
            .iter()
            .filter(|source| !source.paragraph_utf8.is_empty())
            .peekable();
        for (start, _) in text.char_indices() {
            while sources
                .peek()
                .is_some_and(|source| source.paragraph_utf8.end <= start)
            {
                sources.next();
            }
            let own = sources
                .peek()
                .filter(|source| source.paragraph_utf8.start <= start);
            let node = own.map(|source| source.node);
            let owners = own.map(|source| source.inline_ancestors.clone());
            result.characters.push(Character {
                start,
                node,
                owners: owners.unwrap_or_default(),
            });
        }
        result
    }

    /// 문단과 규칙이 다른 요소가 있는지 여부입니다.
    pub(crate) fn is_mixed(&self) -> bool {
        !self.characters.is_empty()
    }

    fn style_of(&self, owners: &[NodeId]) -> WrapStyle {
        let own = owners.last().and_then(|owner| self.styles.get(owner));
        own.copied().unwrap_or(self.paragraph)
    }

    fn character(&self, start: usize) -> Option<&Character> {
        let index = self
            .characters
            .binary_search_by_key(&start, |character| character.start);
        index.ok().map(|index| &self.characters[index])
    }

    /// 이 위치에서 시작하는 글자의 규칙입니다.
    pub(crate) fn at(&self, start: usize) -> WrapStyle {
        self.character(start)
            .map_or(self.paragraph, |character| self.style_of(&character.owners))
    }
}

impl NormalizedText {
    /// 두 글자 사이에서 줄을 나누는 규칙입니다. 위치는 두 글자가 시작하는 곳입니다.
    pub(crate) fn boundary(&self, left: usize, right: usize) -> Boundary {
        let wrapping = &self.wrapping;
        if let Some(before) = self.before_dropped_space(left) {
            return before;
        }
        let characters = wrapping.character(left).zip(wrapping.character(right));
        let Some((before, after)) = characters else {
            return Boundary::new(own_rule(wrapping.paragraph));
        };
        // 글이 없는 요소는 그 앞의 글자로 정한다.
        let last = match self.empties.contains(&left) {
            true => self.text[..self.before_empties(left)].chars().next_back(),
            false => self.text[left..].chars().next(),
        };
        let after_space = matches!(last, Some(' ' | '\t'));
        let mut style = wrapping.at(left);
        let mut rules = own_rule(style);
        // 상자나 줄을 나누는 글자 뒤에서는 공백이 이어져도 나눈다.
        let is_loose = matches!(last, Some(BOX_CHARACTER | BREAK_CHARACTER));
        let mut before_space = style.wraps() && is_loose;
        let shared = shared_owners(&before.owners, &after.owners);
        for depth in (shared..before.owners.len()).rev() {
            let outer = wrapping.style_of(&before.owners[..depth]);
            if style.wraps() {
                // 줄을 나누는 요소가 끝나고 바로 공백이 이어지면 그 공백의 앞에서도 나눈다. 다른 요소가 바로 시작하면
                // 나누지 않는다.
                let is_followed = depth > shared || shared == after.owners.len();
                let keeps_spaces = outer.white_space == WhiteSpaceMode::PreWrap;
                before_space |= is_followed && (after_space || !keeps_spaces);
            } else if outer.wraps() && !after_space {
                rules.push(BreakRule {
                    style: outer,
                    after_element: true,
                });
            }
            style = outer;
        }
        Boundary {
            always: before_space && self.is_unwrapped_space(right)
                || self.breaks_around_spaces(left, right),
            ..Boundary::new(rules)
        }
    }

    /// 앞에서 줄을 나눌 수 없는 글자가 이어지는 구간의 처음입니다.
    pub(crate) fn unwrapped_start(&self, mut start: usize) -> usize {
        while let Some(before) = self.previous(start)
            && !self.boundary(before, start).may_wrap()
            && !self.text[before..].starts_with('\n')
        {
            start = before;
        }
        start
    }

    /// 바로 앞에 있는 글자의 위치입니다.
    fn previous(&self, start: usize) -> Option<usize> {
        let before = self.text[..start].chars().next_back();
        before.map(|before| start - before.len_utf8())
    }

    /// 이 글자 바로 뒤에서 줄을 나눌 수 있는지 여부입니다.
    pub(crate) fn wraps_after(&self, start: usize) -> bool {
        // 글이 없는 요소의 뒤에서 나눌지는 앞뒤의 글자를 보고 따로 정한다.
        if self.wrapping.at(start).wraps() || self.empties.contains(&start) {
            return true;
        }
        let next = self.text[start..].chars().next();
        let next = start + next.map_or(0, char::len_utf8);
        next < self.text.len() && self.boundary(start, next).may_wrap()
    }

    /// 다른 자리가 없을 때 이 글자의 앞에서 줄을 나누는 방법입니다.
    pub(crate) fn emergency_before(&self, start: usize) -> OverflowWrapMode {
        self.previous(start)
            .map_or(OverflowWrapMode::Normal, |before| {
                self.boundary(before, start).emergency
            })
    }
}

fn own_rule(style: WrapStyle) -> Vec<BreakRule> {
    let rule = BreakRule {
        style,
        after_element: false,
    };
    Vec::from_iter(style.wraps().then_some(rule))
}

/// 두 글자를 함께 감싼 요소의 수입니다.
fn shared_owners(left: &[NodeId], right: &[NodeId]) -> usize {
    let pairs = left.iter().zip(right);
    pairs.take_while(|(left, right)| left == right).count()
}
