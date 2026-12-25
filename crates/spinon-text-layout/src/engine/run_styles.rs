use std::ops::Range;

use parley::{
    InlineBox, OverflowWrap, TextWrapMode, TreeBuilder,
    style::{FontWeight, LineHeight, StyleProperty, WhiteSpaceCollapse},
};
use spinon_core::NodeId;

use super::line_breaks::BreakPurpose;
use crate::{
    InlineRunStyle, OverflowWrapMode, ParagraphInput, VerticalAlign, WhiteSpaceMode,
    normalize::NormalizedText,
};

/// Parley는 줄의 처음에서 너비가 0인 글자 뒤를 줄을 나눌 자리로 보지 않습니다. Chrome은 빈 상자 뒤에서도
/// 나누므로 아주 좁은 너비를 주고, 줄을 놓을 때 다시 뺍니다.
pub(super) const EMPTY_BOX_ADVANCE: f32 = 1.0 / 2048.0;

/// 글 사이의 상자가 Parley에서 차지하는 너비입니다.
fn box_advance(size: &crate::ParagraphBoxSize) -> f32 {
    if size.width == 0.0 {
        EMPTY_BOX_ADVANCE
    } else {
        size.width
    }
}

fn base_run_style(input: &ParagraphInput) -> InlineRunStyle {
    InlineRunStyle {
        font_family: input.style.font_family.clone(),
        font_size: input.style.font_size,
        line_height: input.style.line_height,
        line_height_is_normal: input.style.line_height_is_normal,
        font_weight: input.style.font_weight,
        font_style: input.style.font_style,
        letter_spacing: input.style.letter_spacing,
        word_spacing: input.style.word_spacing,
        text_transform: input.style.text_transform,
        white_space: input.style.white_space,
        word_break: input.style.word_break,
        overflow_wrap: input.style.overflow_wrap,
    }
}

/// 바깥 요소부터 놓은 `owners`의 가장 안쪽 요소에 적용되는 글꼴입니다.
pub(super) fn owner_run_style(input: &ParagraphInput, owners: &[NodeId]) -> InlineRunStyle {
    let mut style = base_run_style(input);
    for owner in owners {
        if let Some(override_style) = input.inline_run_styles.get(owner) {
            style.clone_from(override_style);
        }
    }
    style
}

pub(super) fn effective_run_style(
    input: &ParagraphInput,
    normalized: &crate::normalize::NormalizedText,
    range: &Range<usize>,
) -> InlineRunStyle {
    normalized
        .sources
        .iter()
        .find(|source| {
            source.paragraph_utf8.start < range.end && range.start < source.paragraph_utf8.end
        })
        .map_or_else(
            || base_run_style(input),
            |source| owner_run_style(input, &source.inline_ancestors),
        )
}

pub(super) fn parley_line_height(style: &InlineRunStyle) -> LineHeight {
    if style.line_height_is_normal {
        LineHeight::MetricsRelative(1.0)
    } else {
        LineHeight::Absolute(style.line_height)
    }
}

/// 문단의 글자와 상자를 겹친 요소의 순서대로 넣습니다.
///
/// 글자가 없고 다른 요소만 감싼 요소도 줄 높이에 영향을 주므로 요소마다 스타일을 겹칩니다.
pub(super) fn push_content(
    builder: &mut TreeBuilder<'_, [u8; 4]>,
    input: &ParagraphInput,
    normalized: &crate::normalize::NormalizedText,
    mut boxes: Vec<InlineBox>,
    purpose: BreakPurpose,
) {
    let splits = (purpose == BreakPurpose::Lines).then(|| normalized.splitting_empties());
    let splits = splits.unwrap_or_default();
    boxes.sort_by_key(|item| item.index);
    let mut boxes = boxes.into_iter().peekable();
    let mut cursor = 0;
    // 지금 열려 있는 요소와, 스타일을 새로 겹쳤는지 여부
    let mut open = Vec::<(NodeId, bool)>::new();
    for source in &normalized.sources {
        let end = source.paragraph_utf8.end;
        if end <= cursor {
            // 앞의 공백과 합쳐졌거나 사라진 글자다.
            continue;
        }
        let ancestors = &source.inline_ancestors;
        let common = open.iter().zip(ancestors);
        let common = common.take_while(|((node, _), next)| node == *next).count();
        for (_, pushed) in open.drain(common..).rev() {
            if pushed {
                builder.pop_style_span();
            }
        }
        for depth in common..ancestors.len() {
            let style = owner_run_style(input, &ancestors[..=depth]);
            // 높이가 다른 글자는 글꼴이 같아도 나누어 놓는다.
            let align = input.vertical_aligns.aligns.get(&ancestors[depth]);
            let pushed = align.is_some_and(|align| *align != VerticalAlign::Baseline)
                || style != owner_run_style(input, &ancestors[..depth]);
            if pushed {
                builder.push_style_modification_span(&[
                    StyleProperty::FontFamily(style.font_family.as_str().into()),
                    StyleProperty::FontSize(style.font_size),
                    StyleProperty::FontWeight(FontWeight::new(style.font_weight)),
                    StyleProperty::FontStyle(super::parley_font_style(style.font_style)),
                    StyleProperty::LetterSpacing(style.letter_spacing),
                    StyleProperty::WordSpacing(style.word_spacing),
                    StyleProperty::LineHeight(parley_line_height(&style)),
                ]);
            }
            open.push((ancestors[depth], pushed));
        }
        let is_empty = normalized.empties.contains(&source.paragraph_utf8.start);
        let size = input.boxes.get(&source.node).map(box_advance);
        let size = size.or(is_empty.then_some(0.0));
        if let Some(size) = size {
            // 글 사이의 상자는 글자 사이의 간격으로 너비만 차지한다. 높이는 줄을 나눌 때 더한다. 글이 없는 요소는
            // 너비도 없다.
            builder.push_style_modification_span(&[
                StyleProperty::FontSize(0.0),
                StyleProperty::LetterSpacing(size),
                StyleProperty::WordSpacing(0.0),
                StyleProperty::LineHeight(LineHeight::Absolute(0.0)),
                // 앞뒤의 공백과 합치지 않는다. 앞에서 줄을 나눌 수 있는 것은 줄 밖에 매달리지도 않는다.
                StyleProperty::WhiteSpaceCollapse(
                    if splits.contains(&source.paragraph_utf8.start) {
                        WhiteSpaceCollapse::BreakSpaces
                    } else {
                        WhiteSpaceCollapse::Preserve
                    },
                ),
            ]);
        }
        while cursor < end {
            while let Some(item) = boxes.next_if(|item| item.index <= cursor) {
                builder.push_inline_box(item);
            }
            let next = boxes.peek().map_or(end, |item| item.index.min(end));
            if normalized.wrapping.is_mixed() {
                push_wrapped_text(builder, normalized, cursor..next, size.is_some(), purpose);
            } else {
                builder.push_text(&normalized.text[cursor..next]);
            }
            cursor = next;
        }
        if size.is_some() {
            builder.pop_style_span();
        }
    }
    builder.push_text(&normalized.text[cursor..]);
    for item in boxes {
        builder.push_inline_box(item);
    }
}

pub(super) fn parley_overflow_wrap(mode: OverflowWrapMode) -> OverflowWrap {
    match mode {
        OverflowWrapMode::Normal => OverflowWrap::Normal,
        OverflowWrapMode::Anywhere => OverflowWrap::Anywhere,
        OverflowWrapMode::BreakWord => OverflowWrap::BreakWord,
    }
}

/// 요소마다 규칙이 다른 문단의 글을 넣습니다. Parley는 앞 글자의 `TextWrapMode`와 뒤 글자의
/// `OverflowWrap`으로 두 글자 사이를 나눌지 정하므로 글자마다 구해서 넘깁니다.
fn push_wrapped_text(
    builder: &mut TreeBuilder<'_, [u8; 4]>,
    normalized: &NormalizedText,
    range: Range<usize>,
    is_placeholder: bool,
    purpose: BreakPurpose,
) {
    let style_at = |start: usize| {
        let wrap = if normalized.wraps_after(start) {
            TextWrapMode::Wrap
        } else {
            TextWrapMode::NoWrap
        };
        let emergency = match normalized.emergency_before(start) {
            // 내용의 너비를 잴 때는 `break-word`로 나누지 않는다.
            OverflowWrapMode::BreakWord if purpose == BreakPurpose::Widths => {
                OverflowWrapMode::Normal
            }
            mode => mode,
        };
        // 공백은 미리 접어 두었으므로 줄바꿈 문자만 지키면 된다. Parley는 보존한 줄바꿈 앞의 접히는 공백을 지운다.
        let before_break = normalized.text[start..].starts_with(" \n")
            && normalized.wrapping.at(start).collapses_spaces();
        let collapse = match normalized.wrapping.at(start).white_space {
            _ if before_break => WhiteSpaceCollapse::Preserve,
            WhiteSpaceMode::Normal | WhiteSpaceMode::NoWrap | WhiteSpaceMode::PreLine => {
                WhiteSpaceCollapse::PreserveBreaks
            }
            WhiteSpaceMode::BreakSpaces => WhiteSpaceCollapse::BreakSpaces,
            WhiteSpaceMode::Pre | WhiteSpaceMode::PreWithTabSize(_) | WhiteSpaceMode::PreWrap => {
                WhiteSpaceCollapse::Preserve
            }
        };
        // 상자와 글이 없는 요소의 공백 규칙은 부르는 쪽에서 정했다.
        let collapse = (!is_placeholder).then_some(collapse);
        (wrap, parley_overflow_wrap(emergency), collapse)
    };
    let text = &normalized.text[range.clone()];
    let mut starts = text.char_indices().map(|(index, _)| range.start + index);
    let mut first = range.start;
    while first < range.end {
        let style = style_at(first);
        let next = starts.find(|&start| start > first && style_at(start) != style);
        let next = next.unwrap_or(range.end);
        let (wrap, overflow, collapse) = style;
        let mut properties = vec![
            StyleProperty::TextWrapMode(wrap),
            StyleProperty::OverflowWrap(overflow),
        ];
        properties.extend(collapse.map(StyleProperty::WhiteSpaceCollapse));
        builder.push_style_modification_span(&properties);
        builder.push_text(&normalized.text[first..next]);
        builder.pop_style_span();
        first = next;
    }
}

pub(super) fn run_box_ascent(style: &InlineRunStyle, ascent: f32, descent: f32) -> f32 {
    let ascent = ascent.round();
    let descent = descent.round();
    let line_height = if style.line_height_is_normal {
        ascent + descent
    } else {
        style.line_height
    };
    ascent + ((line_height - ascent - descent) / 2.0).floor()
}
