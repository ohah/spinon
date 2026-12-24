//! 글이 없는 요소와 상자 옆에서 줄을 나눌 때 쓰는 표시입니다.

use crate::{
    BOX_CHARACTER, ParagraphInput, TextSourceRange, WhiteSpaceMode, normalize::NormalizedText,
};

/// 글이 없는 요소나 상자의 바로 앞에 두는 표시입니다. 여백이 아닙니다.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum LineMark {
    /// 다음 낱말이 줄에 들어가지 않으면 뒤에 있는 빈 요소의 앞에서 줄을 나눕니다.
    SplitsBeforeEmpty,
    /// 뒤에 있는 빈 요소의 바로 뒤가 강제 줄바꿈입니다. 요소가 줄을 넘으면 줄바꿈 문자만 다음 줄로 넘어갈 수
    /// 있습니다.
    LastEmptyBeforeBreak,
    /// 상자의 바로 뒤에서 끝나는 음수 여백입니다. 상자가 이만큼 줄을 넘어도 들어가는 것으로 봅니다.
    BoxOverhang(f32),
}

/// 글이 없는 요소가 앞뒤의 글과 이어진 모양입니다.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct EmptyElement {
    /// 앞이 공백이나 줄의 처음이어서, 줄을 넘어도 앞의 낱말과 함께 넘어가지 않습니다.
    pub(super) is_detached: bool,
    /// 바로 뒤가 줄을 나눌 수 있는 문단의 강제 줄바꿈입니다.
    pub(super) ends_line: bool,
}

impl EmptyElement {
    /// `index`는 요소를 나타내는 글자의 바로 뒤입니다.
    pub(super) fn new(input: &ParagraphInput, normalized: &NormalizedText, index: usize) -> Self {
        let start = index - 1;
        let first = normalized.before_empties(start);
        let before = normalized.text[..first].chars().next_back();
        let after = normalized.text[normalized.skip_empties(start)..]
            .chars()
            .next();
        let after_box = before == Some(BOX_CHARACTER);
        let may_break = after_box || matches!(before, None | Some(' ' | '\t' | '\n'));
        Self {
            is_detached: match after {
                // 문단의 끝에서는 줄을 넘어도 다시 나누지 않는다.
                None => true,
                Some('\n') => before.is_none() || after_box,
                Some(' ' | '\t') => may_break,
                // 바로 뒤가 글자이면 그 글자를 놓을 때 나눌 자리를 찾는다.
                Some(_) => true,
            },
            ends_line: wraps(input) && normalized.text[index..].starts_with('\n'),
        }
    }
}

fn wraps(input: &ParagraphInput) -> bool {
    !matches!(
        input.style.white_space,
        WhiteSpaceMode::NoWrap | WhiteSpaceMode::Pre | WhiteSpaceMode::PreWithTabSize(_)
    )
}

/// 문단에 넣을 표시와 그 위치입니다. `ends`는 끝나는 여백과 글이 없는 요소의 위치와 너비입니다.
pub(super) fn line_marks(
    input: &ParagraphInput,
    normalized: &NormalizedText,
    ends: &[(usize, f32)],
) -> Vec<(usize, LineMark)> {
    let empties = normalized.empties.iter().copied();
    let is_last = |index: &usize| normalized.text[index + 1..].starts_with('\n');
    let last = empties.filter(|index| wraps(input) && is_last(index));
    let last = last.map(|index| (index, LineMark::LastEmptyBeforeBreak));
    let splits = normalized.splitting_empties().into_iter();
    let splits = splits.map(|index| (index, LineMark::SplitsBeforeEmpty));
    let marks = last.chain(splits);
    marks
        .chain(box_overhangs(input, normalized, ends))
        .collect()
}

/// 상자의 바로 뒤에서 끝나는 여백의 합이 음수인 상자를 찾습니다. 상자의 위치와 함께 돌려줍니다.
///
/// Chrome은 상자가 줄을 넘었는지를 뒤에서 끝나는 여백까지 놓은 다음에 봅니다. 상자와의 사이에 공백이 하나 있어도
/// 같습니다. 글이 없는 요소의 여백도 넣지만, 그 뒤에 글자나 상자가 바로 이어지면 넣지 않습니다.
fn box_overhangs(
    input: &ParagraphInput,
    normalized: &NormalizedText,
    ends: &[(usize, f32)],
) -> Vec<(usize, LineMark)> {
    if !ends.iter().any(|(_, width)| *width < 0.0) {
        return Vec::new();
    }
    let sources = normalized.sources.iter();
    let boxes = sources.filter(|source| input.boxes.contains_key(&source.node));
    let overhang = |source: &TextSourceRange| {
        let end = source.paragraph_utf8.end;
        let next = normalized.skip_empties(end);
        let rest = &normalized.text[next..];
        let has_empty = next > end;
        if has_empty && !rest.is_empty() && !rest.starts_with([' ', '\n']) {
            return None;
        }
        let last = next + usize::from(!has_empty && rest.starts_with(' '));
        let near = ends
            .iter()
            .filter(|(index, _)| (end..=last).contains(index));
        let width: f32 = near.map(|(_, width)| width).sum();
        let mark = LineMark::BoxOverhang(-width);
        (width < 0.0).then_some((source.paragraph_utf8.start, mark))
    };
    boxes.filter_map(overhang).collect()
}
