use std::ops::Range;

use parley::{
    InlineBox, TreeBuilder,
    style::{FontWeight, LineHeight, StyleProperty},
};
use spinon_core::NodeId;

use crate::{InlineRunStyle, ParagraphInput};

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
) {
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
            let pushed = style != owner_run_style(input, &ancestors[..depth]);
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
        while cursor < end {
            while let Some(item) = boxes.next_if(|item| item.index <= cursor) {
                builder.push_inline_box(item);
            }
            let next = boxes.peek().map_or(end, |item| item.index.min(end));
            builder.push_text(&normalized.text[cursor..next]);
            cursor = next;
        }
    }
    builder.push_text(&normalized.text[cursor..]);
    for item in boxes {
        builder.push_inline_box(item);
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
