//! 줄을 나눌 수 있는 자리를 Chrome에 맞춥니다.
//!
//! Parley는 UAX #14를 따르는 ICU4X로 자리를 찾습니다. Chrome은 ASCII 글자에 자체 표를 쓰고
//! 나머지에는 더 새로운 UAX #14를 쓰므로 `/`나 따옴표, 단위 기호 옆에서 결과가 다릅니다.
//! `word-break`도 기본 규칙에서 일부 자리를 빼거나 더하는 방식이라 여기에서 처리합니다.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use icu_properties::props::{EastAsianWidth, EnumeratedProperty, GeneralCategory, LineBreak};
use parley::{CHROMIUM_LINE_BREAK_OVERRIDE, LineBreakContext};

use crate::{LineBreakMode, WordBreakMode};

/// 줄을 나눌 자리를 쓰는 곳입니다.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum BreakPurpose {
    /// 정해진 너비에 글을 놓습니다.
    Lines,
    /// 내용의 가장 좁은 너비와 가장 넓은 너비를 잽니다.
    Widths,
}

/// `text`에서 이어진 두 글자 사이를 나눌지 정하는 함수를 만듭니다. `None`이면 Parley를 따릅니다.
/// `boxes`는 상자를 나타내는 글자가 시작하는 위치입니다. Chrome은 이미지나 `inline-block`의 양옆에서
/// 문장 부호나 줄바꿈 없는 공백이 있어도 줄을 나눕니다. 다만 너비를 잴 때는 상자 앞의 여는 괄호나
/// 따옴표, 줄바꿈 없는 공백을 상자와 떼지 않습니다.
///
/// Parley는 강제 줄바꿈이 든 쌍만 빼고 앞에서부터 차례로 이 함수를 부릅니다. 뒤에 오는 글자까지
/// 보고 정하는 규칙이 있어서 지금 어느 쌍을 보는지 셉니다.
pub(super) fn chrome_line_breaks(
    text: &str,
    word_break: WordBreakMode,
    line_break: LineBreakMode,
    boxes: &BTreeSet<usize>,
    purpose: BreakPurpose,
) -> impl Fn(LineBreakContext) -> Option<bool> + Send + Sync + use<> {
    let chars: Vec<char> = text.chars().collect();
    let boxes: Vec<bool> = if boxes.is_empty() {
        Vec::new()
    } else {
        let starts = text.char_indices().map(|(start, _)| start);
        starts.map(|start| boxes.contains(&start)).collect()
    };
    let next = AtomicUsize::new(0);
    move |context| {
        let start = next.load(Ordering::Relaxed);
        let mut pairs = chars[start..].windows(2);
        let pair = [context.before, context.after];
        let index = start + pairs.position(|candidate| candidate == pair)?;
        next.store(index + 1, Ordering::Relaxed);
        let is_box = |index: usize| boxes.get(index) == Some(&true);
        if is_box(index + 1) && purpose == BreakPurpose::Widths && joins_next(context.before) {
            return Some(false);
        }
        if (is_box(index) || is_box(index + 1)) && !context.after.is_ascii_whitespace() {
            return Some(true);
        }
        let allowed = CHROMIUM_LINE_BREAK_OVERRIDE(context).or_else(|| {
            let next = chars.get(index + 2).copied();
            unicode_rule(&chars[..index], pair, next, line_break)
        });
        match word_break {
            WordBreakMode::KeepAll if pair.iter().all(|value| value.is_alphanumeric()) => {
                Some(false)
            }
            WordBreakMode::BreakAll => break_all_rule(&chars[..index], pair).or(allowed),
            _ => allowed,
        }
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
