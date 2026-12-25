//! 줄을 나눌 수 있는 자리를 Chrome에 맞춥니다.
//!
//! Parley는 UAX #14를 따르는 ICU4X로 자리를 찾습니다. Chrome은 ASCII 글자에 자체 표를 쓰고
//! 나머지에는 더 새로운 UAX #14를 쓰므로 `/`나 따옴표, 단위 기호 옆에서 결과가 다릅니다.
//! `word-break`도 기본 규칙에서 일부 자리를 빼거나 더하는 방식이라 여기에서 처리합니다.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};

use icu_properties::props::{EastAsianWidth, EnumeratedProperty, GeneralCategory, LineBreak};
use icu_segmenter::{LineSegmenter, options::LineBreakOptions};
use parley::{CHROMIUM_LINE_BREAK_OVERRIDE, LineBreakContext};

use crate::{
    BOX_CHARACTER, LineBreakMode, WordBreakMode, normalize::NormalizedText, wrapping::Boundary,
};

/// 줄을 나눌 자리를 쓰는 곳입니다.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum BreakPurpose {
    /// 정해진 너비에 글을 놓습니다.
    Lines,
    /// 내용의 가장 좁은 너비와 가장 넓은 너비를 잽니다.
    Widths,
}

/// 문단의 글자 가운데 규칙이 다른 것의 위치입니다.
#[derive(Default)]
pub(super) struct SpecialCharacters {
    /// 상자를 나타내는 글자
    pub(super) boxes: BTreeSet<usize>,
    /// 글이 없는 요소를 나타내는 공백
    pub(super) empties: BTreeSet<usize>,
    /// `empties` 가운데 바로 앞에서 시작한 요소의 안에 있어서 뒤의 글자와 이어진 것
    pub(super) leading: BTreeSet<usize>,
}

/// 요소마다 규칙이 다른 문단에서, 글자의 번호로 찾는 두 글자 사이의 규칙입니다.
type Boundaries = BTreeMap<(usize, usize), Boundary>;

/// `text`에서 이어진 두 글자 사이를 나눌지 정하는 함수를 만듭니다. `None`이면 Parley를 따릅니다.
/// Chrome은 이미지나 `inline-block`의 양옆에서 문장 부호나 줄바꿈 없는 공백이 있어도 줄을 나눕니다. 다만
/// 너비를 잴 때는 상자 앞의 여는 괄호나 따옴표, 줄바꿈 없는 공백을 상자와 떼지 않습니다. 글이 없는 요소는
/// 없는 것으로 보고 앞뒤의 글자로 정하며, 나눌 수 있으면 요소 뒤에서 나눕니다.
///
/// Parley는 강제 줄바꿈이 든 쌍만 빼고 앞에서부터 차례로 이 함수를 부릅니다. 뒤에 오는 글자까지
/// 보고 정하는 규칙이 있어서 지금 어느 쌍을 보는지 셉니다.
pub(super) fn chrome_line_breaks(
    normalized: &NormalizedText,
    word_break: WordBreakMode,
    line_break: LineBreakMode,
    special: &SpecialCharacters,
    purpose: BreakPurpose,
) -> impl Fn(LineBreakContext) -> Option<bool> + Send + Sync + use<> {
    let text = normalized.text.as_str();
    let starts: Vec<usize> = text.char_indices().map(|(start, _)| start).collect();
    let flags = |places: &BTreeSet<usize>| -> Vec<bool> {
        starts.iter().map(|start| places.contains(start)).collect()
    };
    let chars: Vec<char> = text.chars().collect();
    let (empties, leading) = (flags(&special.empties), flags(&special.leading));
    let gaps = empty_gaps(&chars, &empties, &leading, purpose);
    let boundaries = normalized.wrapping.is_mixed().then(|| {
        let around_empties = gaps.values().filter_map(|gap| gap.left.zip(gap.right));
        let pairs = (1..starts.len()).map(|right| (right - 1, right));
        let pairs = pairs.chain(around_empties);
        let pairs = pairs.map(|(left, right)| {
            let mut boundary = normalized.boundary(starts[left], starts[right]);
            if purpose == BreakPurpose::Widths {
                boundary.always &= !normalized.is_skipped_in_min_content(starts[left]);
            }
            ((left, right), boundary)
        });
        pairs.collect::<Boundaries>()
    });
    let rules = Rules {
        chars,
        boxes: flags(&special.boxes),
        word_break,
        line_break,
        purpose,
        boundaries,
    };
    let next = AtomicUsize::new(0);
    move |context| {
        let start = next.load(Ordering::Relaxed);
        let mut pairs = rules.chars[start..].windows(2);
        let pair = [context.before, context.after];
        let index = start + pairs.position(|candidate| candidate == pair)?;
        next.store(index + 1, Ordering::Relaxed);
        match gaps.get(&index) {
            // 상자 뒤에서는 요소가 공백으로 이어져도 요소의 앞에서 나눌 수 있다.
            Some(gap) => Some(
                index + 1 == gap.splits[0] && gap.follows_box(&rules.boxes) && rules.may_wrap(gap)
                    || gap.splits.contains(&(index + 1)) && rules.may_split(context, gap),
            ),
            None => rules.split(context, index, index + 1),
        }
    }
}

/// 글이 없는 요소가 사이에 있는 두 글자입니다.
#[derive(Clone, Copy)]
struct EmptyGap {
    left: Option<usize>,
    right: Option<usize>,
    /// 나눌 수 있으면 이 글자들의 앞에서 나눈다.
    splits: [usize; 2],
}

impl EmptyGap {
    /// 상자 바로 뒤에서 시작해 다음 글자까지 이어지는 요소가 있는지 여부입니다.
    fn follows_box(&self, boxes: &[bool]) -> bool {
        self.splits[0] < self.splits[1] && self.left.is_some_and(|left| boxes[left])
    }
}

/// 글이 없는 요소와 이어진 글자 쌍마다, 요소를 빼고 앞뒤에 있는 글자를 찾습니다.
fn empty_gaps(
    chars: &[char],
    empties: &[bool],
    leading: &[bool],
    purpose: BreakPurpose,
) -> BTreeMap<usize, EmptyGap> {
    let mut result = BTreeMap::new();
    let mut index = 0;
    while index < empties.len() {
        let start = index;
        while index < empties.len() && empties[index] {
            index += 1;
        }
        if start == index {
            index += 1;
            continue;
        }
        let end = index;
        // 너비를 잴 때는 요소가 언제나 앞의 글에 남는다.
        let mut inside = (start..end).filter(|_| purpose == BreakPurpose::Lines);
        let first = inside.find(|&index| leading[index]);
        // 공백이나 상자 뒤에서는 그것이 줄 밖으로 나갔는지에 따라 나누는 자리가 달라진다.
        let left = start.checked_sub(1).map(|left| chars[left]);
        let after_space = matches!(left, Some(' ' | '\t' | BOX_CHARACTER));
        let gap = EmptyGap {
            left: start.checked_sub(1),
            right: (end < empties.len()).then_some(end),
            splits: [
                first.unwrap_or(end),
                if after_space {
                    end
                } else {
                    first.unwrap_or(end)
                },
            ],
        };
        result.extend((start.saturating_sub(1)..end).map(|index| (index, gap)));
    }
    result
}

struct Rules {
    chars: Vec<char>,
    boxes: Vec<bool>,
    word_break: WordBreakMode,
    line_break: LineBreakMode,
    purpose: BreakPurpose,
    /// 요소마다 규칙이 다른 문단에서만 채웁니다.
    boundaries: Option<Boundaries>,
}

impl Rules {
    /// 두 글자를 감싼 요소의 규칙에 따라 그 사이를 나눌지 정합니다.
    fn split(&self, context: LineBreakContext, left: usize, right: usize) -> Option<bool> {
        let Some(boundaries) = &self.boundaries else {
            return self.between(context, left, right, self.word_break, false);
        };
        let boundary = &boundaries[&(left, right)];
        if boundary.always {
            return Some(true);
        }
        let mut result = Some(false);
        for rule in &boundary.rules {
            let word_break = rule.style.word_break;
            match self.between(context, left, right, word_break, rule.after_element) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => result = None,
            }
        }
        result
    }

    fn may_wrap(&self, gap: &EmptyGap) -> bool {
        let pair = gap.left.zip(gap.right);
        let boundary = self
            .boundaries
            .as_ref()
            .zip(pair)
            .map(|(boundaries, pair)| &boundaries[&pair]);
        boundary.is_none_or(Boundary::may_wrap)
    }

    /// `left`와 `right`번째 글자가 이어져 있을 때 그 사이를 나눌지 정합니다. `after_element`이면 상자도 글자처럼 봅니다.
    fn between(
        &self,
        context: LineBreakContext,
        left: usize,
        right: usize,
        word_break: WordBreakMode,
        after_element: bool,
    ) -> Option<bool> {
        let pair = [self.chars[left], self.chars[right]];
        let [before, after] = pair;
        if self.boxes[right] && self.purpose == BreakPurpose::Widths && joins_next(before) {
            return Some(false);
        }
        let is_box = self.boxes[left] || self.boxes[right];
        if is_box && !after_element && !after.is_ascii_whitespace() {
            return Some(true);
        }
        let allowed = CHROMIUM_LINE_BREAK_OVERRIDE(context).or_else(|| {
            let next = self.chars.get(right + 1).copied();
            unicode_rule(&self.chars[..left], pair, next, self.line_break)
        });
        match word_break {
            WordBreakMode::KeepAll if pair.iter().all(|value| value.is_alphanumeric()) => {
                Some(false)
            }
            WordBreakMode::BreakAll => break_all_rule(&self.chars[..left], pair).or(allowed),
            _ => allowed,
        }
    }

    fn may_split(&self, mut context: LineBreakContext, gap: &EmptyGap) -> bool {
        let (Some(left), Some(right)) = (gap.left, gap.right) else {
            return false;
        };
        let [before, after] = [self.chars[left], self.chars[right]];
        if before == '\n' || after.is_ascii_whitespace() || !self.may_wrap(gap) {
            return false;
        }
        if matches!(before, ' ' | '\t') {
            return true;
        }
        context.before_before = left.checked_sub(1).map(|index| self.chars[index]);
        context.before = before;
        context.after = after;
        self.split(context, left, right).unwrap_or_else(|| {
            let text = String::from_iter([before, after]);
            let segmenter = LineSegmenter::new_for_non_complex_scripts(LineBreakOptions::default());
            let mut breaks = segmenter.segment_str(&text);
            breaks.any(|index| index == before.len_utf8())
        })
    }
}

/// 뒤에 무엇이 와도 떼지 않는 글자인지 여부입니다.
fn joins_next(value: char) -> bool {
    matches!(
        class(value),
        LineBreak::Glue
            | LineBreak::WordJoiner
            | LineBreak::OpenPunctuation
            | LineBreak::Quotation
            | LineBreak::ZWJ
    )
}

/// ICU4X가 아직 따르지 않는 UAX #14의 규칙입니다.
fn unicode_rule(
    left: &[char],
    [before, after]: [char; 2],
    next: Option<char>,
    line_break: LineBreakMode,
) -> Option<bool> {
    let is_number =
        |value: Option<char>| value.is_some_and(|value| class(value) == LineBreak::Numeric);
    let previous = left.last().copied();
    let latin1 = before.max(after) < '\u{100}';
    match (class(before), class(after)) {
        // LB25: 단위 기호는 숫자와 이어질 때만 괄호나 문장 부호에 붙는다. Chrome은 두 글자가
        // 모두 Latin-1이면 이 규칙을 쓰지 않는다.
        (LineBreak::PrefixNumeric | LineBreak::PostfixNumeric, LineBreak::OpenPunctuation) => {
            Some(latin1 || !is_number(next))
        }
        (
            LineBreak::ClosePunctuation | LineBreak::CloseParenthesis,
            LineBreak::PrefixNumeric | LineBreak::PostfixNumeric,
        ) => Some(latin1 || !is_number(previous)),
        (
            LineBreak::InfixNumeric | LineBreak::BreakSymbols,
            LineBreak::PrefixNumeric | LineBreak::PostfixNumeric,
        ) if !latin1 && is_number(previous) => Some(false),
        // LB19a: 따옴표의 양쪽이 모두 동아시아 글자이면 여는 따옴표의 앞과 닫는 따옴표의
        // 뒤에서 나눈다.
        (left, LineBreak::Quotation)
            if GeneralCategory::for_char(after) == GeneralCategory::InitialPunctuation
                && left != LineBreak::OpenPunctuation
                && is_east_asian(before)
                && next.is_some_and(is_east_asian) =>
        {
            Some(true)
        }
        (LineBreak::Quotation, right)
            if GeneralCategory::for_char(before) == GeneralCategory::FinalPunctuation
                && previous.is_some_and(is_east_asian)
                && is_east_asian(after)
                && starts_line(right, line_break) =>
        {
            Some(true)
        }
        _ => None,
    }
}

/// `word-break: break-all`이 기본 규칙에 더하는 자리입니다.
fn break_all_rule(left: &[char], [before, after]: [char; 2]) -> Option<bool> {
    let allows_hyphen =
        |value: &char| added_by_break_all(break_all_class(*value), LineBreak::Hyphen);
    if added_by_break_all(break_all_class(before), break_all_class(after)) {
        return Some(true);
    }
    // 붙임표의 앞에서 나눌 수 있으면 붙임표를 뒤의 글자와 떼지 않는다 (LB20a).
    let leads = before == '-' && left.last().is_some_and(allows_hyphen);
    (leads && !after.is_ascii() && is_letter(break_all_class(after))).then_some(false)
}

fn added_by_break_all(before: LineBreak, after: LineBreak) -> bool {
    let word = is_letter(after) || matches!(after, LineBreak::Numeric | LineBreak::Hyphen);
    let prefix = after == LineBreak::PrefixNumeric;
    let postfix = after == LineBreak::PostfixNumeric;
    let open = after == LineBreak::OpenPunctuation;
    match before {
        LineBreak::Numeric | LineBreak::BreakSymbols => word || prefix || open,
        LineBreak::Exclamation | LineBreak::PostfixNumeric => word || prefix || postfix,
        LineBreak::ClosePunctuation | LineBreak::CloseParenthesis => word || prefix,
        LineBreak::InfixNumeric => word,
        LineBreak::PrefixNumeric => postfix,
        LineBreak::Hyphen => after == LineBreak::Numeric,
        before => is_letter(before) && (word || prefix || open),
    }
}

fn is_letter(class: LineBreak) -> bool {
    matches!(
        class,
        LineBreak::Alphabetic | LineBreak::Ambiguous | LineBreak::HebrewLetter
    )
}

/// Chrome은 `break-all`에서 `+`와 `|`를 글자로 봅니다.
fn break_all_class(value: char) -> LineBreak {
    match value {
        '+' | '|' => LineBreak::Alphabetic,
        value => class(value),
    }
}

/// 닫는 따옴표 뒤에서 새 줄을 시작할 수 있는 종류입니다.
fn starts_line(class: LineBreak, line_break: LineBreakMode) -> bool {
    // `strict`는 작은 가나와 장음에서 줄을 시작하지 않는다.
    let small_kana = class == LineBreak::ConditionalJapaneseStarter;
    is_letter(class)
        || small_kana && line_break != LineBreakMode::Strict
        || matches!(
            class,
            LineBreak::Ideographic
                | LineBreak::H2
                | LineBreak::H3
                | LineBreak::JL
                | LineBreak::OpenPunctuation
                | LineBreak::PrefixNumeric
                | LineBreak::PostfixNumeric
        )
}

fn class(value: char) -> LineBreak {
    LineBreak::for_char(value)
}

fn is_east_asian(value: char) -> bool {
    matches!(
        EastAsianWidth::for_char(value),
        EastAsianWidth::Fullwidth | EastAsianWidth::Wide | EastAsianWidth::Halfwidth
    )
}
