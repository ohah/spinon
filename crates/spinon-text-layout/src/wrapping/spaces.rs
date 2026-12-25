//! 요소마다 규칙이 다른 문단에서 줄이 나뉘는 자리에 이어진 공백을 다룹니다.
//!
//! 줄을 나누는 요소의 공백은 줄 밖으로 나가고, 줄을 나누지 않는 요소의 공백은 글자처럼 너비를 셉니다. 접히는 공백은
//! 줄의 처음과 끝에서 사라집니다.

use std::ops::Range;

use super::{BREAK_CHARACTER, Boundary, shared_owners};
use crate::{BOX_CHARACTER, WhiteSpaceMode, normalize::NormalizedText};

impl NormalizedText {
    /// 줄을 나누는 요소의 공백에 줄을 나누지 않는 요소의 공백이 이어질 때, 두 글자 사이에서 나누는지 여부입니다.
    ///
    /// Chrome은 뒤의 공백까지 줄에 놓아 본 다음, 넘치면 이어진 공백의 앞에 있는 나눌 자리로 돌아갑니다. 그 자리부터
    /// 이어진 공백은 줄 끝에 남깁니다. 다만 뒤에 오는 글까지 감싼 요소가 그 사이에서 시작하면 그 요소의 앞에서
    /// 나눕니다.
    pub(super) fn breaks_around_spaces(&self, left: usize, right: usize) -> bool {
        if !self.is_wrapping_space(left) {
            return false;
        }
        let mut first = left;
        while let Some(before) = self.previous(first)
            && self.is_wrapping_space(before)
        {
            first = before;
        }
        let mut rest = self.positions(right..self.text.len());
        let Some(next) = rest.find(|start| !self.is_wrapping_space(*start)) else {
            return false;
        };
        if !self.is_unwrapped_space(next) {
            return false;
        }
        if self.follows_word(first) {
            // 낱말과 한 텍스트 노드에 있는 공백은 낱말의 뒤에서 줄을 나누고 모두 줄 끝에 남긴다.
            return right == next;
        }
        let Some(base) = self.break_before_spaces(first, next) else {
            return false;
        };
        let owners = |start: usize| {
            let own = self.wrapping.character(start);
            own.map_or(&[][..], |own| &own.owners)
        };
        let outside = self.previous(base).map_or(&[][..], owners);
        let is_opened = |owner| !outside.contains(owner) && owners(next).contains(owner);
        let inside = self.positions(base..next).find(|start| {
            let is_kept = self.wrapping.at(*start).white_space == WhiteSpaceMode::PreWrap;
            is_kept && owners(*start).iter().any(is_opened)
        });
        right == inside.unwrap_or(next)
    }

    /// `first`부터 `next` 앞까지 이어진 공백에서 줄을 나눌 수 있는 첫 자리입니다.
    fn break_before_spaces(&self, first: usize, next: usize) -> Option<usize> {
        if let Some(mark) = self.text[first..next].rfind(BREAK_CHARACTER) {
            return Some(first + mark + BREAK_CHARACTER.len_utf8());
        }
        let word = self.previous(first);
        let word = word.filter(|word| !self.text[*word..].starts_with('\n'));
        if let Some(word) = word {
            let is_box = self.text[word..].starts_with(BOX_CHARACTER);
            let follows_box = is_box && self.wrapping.at(word).wraps();
            return (follows_box || self.closes_before_space(word, first)).then_some(first);
        }
        // 줄의 처음에 있는 보존한 공백은 첫 텍스트 노드의 뒤에서 나눌 수 있다.
        let node = |start: usize| self.wrapping.character(start).and_then(|own| own.node);
        let is_kept = self.wrapping.at(first).white_space == WhiteSpaceMode::PreWrap;
        let mut spaces = self.positions(first..next);
        let end = spaces.find(|start| node(*start) != node(first));
        is_kept.then(|| end.unwrap_or(next))
    }

    /// 범위 안에서 글자가 시작하는 위치입니다.
    fn positions(&self, range: Range<usize>) -> impl Iterator<Item = usize> + '_ {
        let characters = self.text[range.clone()].char_indices();
        characters.map(move |(index, _)| range.start + index)
    }

    /// 줄을 나누는 자리에서 줄 밖으로 나가는 공백이거나 글이 없는 요소인지 여부입니다.
    fn is_wrapping_space(&self, start: usize) -> bool {
        let style = self.wrapping.at(start);
        let is_space = self.text[start..].starts_with([' ', '\t']) && style.hangs_spaces();
        self.empties.contains(&start) || style.wraps() && (is_space || self.is_break_mark(start))
    }

    /// 두 글자 사이에서 줄을 나누는 요소가 끝나고 바로 바깥의 공백이 이어지는지 여부입니다.
    fn closes_before_space(&self, left: usize, right: usize) -> bool {
        let characters = self
            .wrapping
            .character(left)
            .zip(self.wrapping.character(right));
        let Some((before, after)) = characters else {
            return false;
        };
        let shared = shared_owners(&before.owners, &after.owners);
        let mut depths = (shared..before.owners.len()).rev();
        depths.any(|depth| {
            let own = self.wrapping.style_of(&before.owners[..=depth]);
            let outer = self.wrapping.style_of(&before.owners[..depth]);
            let is_followed = depth > shared || shared == after.owners.len();
            own.wraps() && is_followed && outer.white_space != WhiteSpaceMode::PreWrap
        })
    }

    /// 이 공백에서 앞으로 이어진 공백이 같은 텍스트 노드의 낱말 뒤에 있는지 여부입니다.
    pub(crate) fn follows_word(&self, start: usize) -> bool {
        let node = self.wrapping.character(start).and_then(|own| own.node);
        let mut before = self.text[..start].char_indices().rev();
        let word = before.find(|(_, value)| !matches!(value, ' ' | '\t'));
        word.is_some_and(|(index, _)| {
            let word = self.wrapping.character(index);
            word.is_some_and(|word| word.node == node)
        })
    }

    /// 줄을 나누지 않는 요소의 접히는 공백은 새 줄의 처음에서 사라집니다. 그래서 공백의 앞에서 나눌 수 있으면 공백의
    /// 뒤에서 나누는 것과 같습니다. 그런 공백이면 그 규칙을 돌려줍니다.
    pub(super) fn before_dropped_space(&self, start: usize) -> Option<Boundary> {
        if !self.is_unwrapped_space(start) || !self.wrapping.at(start).collapses_spaces() {
            return None;
        }
        let before = Boundary {
            rules: Vec::new(),
            ..self.boundary(self.previous(start)?, start)
        };
        before.may_wrap().then_some(before)
    }

    /// 새 줄의 처음에서 사라지는, 줄을 나누지 않는 요소의 공백인지 여부입니다.
    pub(crate) fn is_dropped_space(&self, start: usize) -> bool {
        self.before_dropped_space(start).is_some()
    }

    /// 앞의 낱말에서는 줄을 나눌 수 없는, 접히는 공백인지 여부입니다. 낱말이 넘쳤으면 뒤에서 시작하는 요소는 다음 줄로
    /// 넘어갑니다.
    pub(crate) fn follows_unwrapped_word(&self, start: usize) -> bool {
        let is_own = self.wrapping.is_mixed()
            && self.text[start..].starts_with(' ')
            && self.wrapping.at(start).collapses_spaces()
            && !self.empties.contains(&start);
        let words = self.text[..start].trim_end_matches([' ', BREAK_CHARACTER]);
        let word = words.char_indices().next_back();
        is_own && word.is_some_and(|(index, _)| !self.wrapping.at(index).wraps())
    }

    /// 줄을 나눌 수 없는 글 뒤의 접히는 공백에, 보존한 공백으로 시작하는 요소가 이어지는지 여부입니다. 글이 넘쳤으면
    /// 공백에서 줄을 끝내고 요소를 통째로 다음 줄로 보냅니다.
    pub(crate) fn precedes_kept_element(&self, start: usize) -> bool {
        let next = start + 1;
        if !self.follows_unwrapped_word(start) || !self.wrapping.at(start).wraps() {
            return false;
        }
        let is_kept = |start: usize| self.wrapping.at(start).white_space == WhiteSpaceMode::PreWrap;
        if !self.text[next..].starts_with(' ') || !is_kept(next) {
            return false;
        }
        let mut rest = self.positions(next..self.text.len());
        let word = rest.find(|start| !self.is_wrapping_space(*start));
        let characters = self
            .wrapping
            .character(start)
            .zip(self.wrapping.character(next));
        let word = word.and_then(|word| self.wrapping.character(word));
        characters.zip(word).is_some_and(|((before, space), word)| {
            let mut opened = space.owners.iter();
            opened.any(|owner| !before.owners.contains(owner) && word.owners.contains(owner))
        })
    }

    /// 합쳐진 공백의 자리에서 줄을 나누려고 넣은 글자인지 여부입니다.
    fn is_break_mark(&self, start: usize) -> bool {
        if !self.wrapping.is_mixed() || !self.text[start..].starts_with(BREAK_CHARACTER) {
            return false;
        }
        // 텍스트 노드마다 하나씩 넣었으므로 이어질 수 있다.
        let mut before = self.previous(self.before_empties(start));
        while let Some(index) = before
            && self.text[index..].starts_with(BREAK_CHARACTER)
        {
            before = self.previous(self.before_empties(index));
        }
        before.is_some_and(|before| self.is_unwrapped_space(before))
    }

    /// 줄을 나눈 자리에 이어진 공백 가운데 줄 밖으로 나가는 것이 시작하는 위치입니다. `line`은 줄에 있는 글자의
    /// 범위입니다.
    pub(crate) fn hanging_start(&self, line: Range<usize>) -> usize {
        let mut end = line.end;
        for (index, value) in self.text[line.clone()].char_indices().rev() {
            let start = line.start + index;
            let is_empty = self.empties.contains(&start) || self.is_break_mark(start);
            let style = self.wrapping.at(start);
            let is_space = matches!(value, ' ' | '\t') && style.hangs_spaces();
            if !is_empty && !is_space {
                break;
            }
            end = start;
        }
        end
    }

    /// 바로 뒤에 줄을 나누지 않는 요소의 보존한 공백이 이어지는 공백인지 여부입니다. 줄을 놓을 때는 그 사이에서 나누지만,
    /// 가장 좁은 너비를 잴 때는 나누지 않고 이 공백의 너비도 세지 않습니다.
    pub(crate) fn is_skipped_in_min_content(&self, start: usize) -> bool {
        if !self.wrapping.is_mixed()
            || self.empties.contains(&start)
            || !self.is_wrapping_space(start)
            || !self.follows_word(start)
        {
            return false;
        }
        let mut rest = self.positions(start..self.text.len());
        let next = rest.find(|start| !self.is_wrapping_space(*start));
        next.is_some_and(|next| {
            self.is_unwrapped_space(next) && !self.wrapping.at(next).collapses_spaces()
        })
    }

    /// 줄을 나누지 않는 요소에 있는 공백인지 여부입니다.
    pub(super) fn is_unwrapped_space(&self, start: usize) -> bool {
        self.wrapping.is_mixed()
            && !self.wrapping.at(start).wraps()
            && !self.empties.contains(&start)
            && self.text[start..].starts_with([' ', '\t'])
    }
}
