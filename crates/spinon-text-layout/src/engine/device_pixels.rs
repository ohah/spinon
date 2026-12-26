//! 글꼴의 크기와 줄의 여백을 화면의 픽셀에 맞춰 조판합니다.
//!
//! 조판기는 글꼴의 ascent와 descent, 줄의 위쪽 여백을 정수로 맞춥니다. CSS px로 맞추면 배율이 2.625인
//! 화면에서 글줄이 1~2픽셀 어긋납니다. 그래서 모든 길이에 배율을 곱해 조판하고, 결과를 다시 배율로
//! 나눕니다.

use super::TextLayoutEngine;
use crate::{
    InlineEdges, ParagraphInput, TextIntrinsicInlineSizes, TextLayoutError, TextLayoutSnapshot,
    TextRect, VerticalAlign,
};

impl TextLayoutEngine {
    /// 글을 그릴 화면의 배율을 정합니다. 처음 값은 1입니다.
    pub fn set_device_scale_factor(&mut self, scale: f32) -> Result<(), TextLayoutError> {
        super::raster::check_device_scale_factor(scale)?;
        self.device_scale_factor = scale;
        Ok(())
    }

    /// 글을 그릴 화면의 배율입니다.
    pub fn device_scale_factor(&self) -> f32 {
        self.device_scale_factor
    }

    /// 실제 Parley shaping과 line breaking을 거쳐 불변 paragraph snapshot을 만듭니다.
    pub fn layout_paragraph(
        &mut self,
        input: &ParagraphInput,
        available_width: f32,
    ) -> Result<TextLayoutSnapshot, TextLayoutError> {
        let scale = self.device_scale_factor;
        if is_in_pixels(input, scale) {
            return self.layout_paragraph_with_inline_items(input, available_width, Vec::new());
        }
        let mut layout = self.layout_paragraph_with_inline_items(
            &scaled_input(input, scale),
            available_width * scale,
            Vec::new(),
        )?;
        unscale(&mut layout, scale);
        // 나눈 값의 끝자리가 달라져도 배치는 물어본 너비 그대로 결과를 찾는다.
        layout.available_width = available_width + 0.0;
        Ok(layout)
    }

    /// 같은 paragraph와 font registry에서 CSS min-content/max-content inline size를 계산합니다.
    ///
    /// 최종 definite-width snapshot을 만들거나 캐시에 넣지 않습니다. Parley가 같은 입력을
    /// 두 번 shape하고, 0px와 무제한 line-break 폭에서 각각 줄바꿈을 계산합니다.
    pub fn intrinsic_inline_sizes(
        &mut self,
        input: &ParagraphInput,
    ) -> Result<TextIntrinsicInlineSizes, TextLayoutError> {
        let scale = self.device_scale_factor;
        if is_in_pixels(input, scale) {
            let sizes = self.unscaled_intrinsic_inline_sizes(input)?;
            return Ok(with_whole_units(sizes, input));
        }
        let sizes = self.unscaled_intrinsic_inline_sizes(&scaled_input(input, scale))?;
        Ok(with_whole_units(sizes, input).divided_by(scale))
    }
}

/// Chrome처럼 픽셀의 1/64보다 작은 부분을 버립니다.
fn in_layout_units(px: f32) -> f32 {
    let units = px * 64.0;
    // 아주 큰 길이에는 버릴 부분이 없다.
    if units.is_finite() {
        units.trunc() / 64.0
    } else {
        px
    }
}

/// 글만 있는 문단의 너비를 1/64픽셀 단위로 올립니다. 글 사이의 상자는 이미 이 단위로 버림한 너비를 가집니다.
fn with_whole_units(
    sizes: TextIntrinsicInlineSizes,
    input: &ParagraphInput,
) -> TextIntrinsicInlineSizes {
    if input.boxes.is_empty() {
        sizes.with_widths(up_to_layout_units)
    } else {
        sizes
    }
}

/// 글의 너비를 Chrome처럼 픽셀의 1/64 단위로 올립니다. 글이 자신에게 맞춘 상자에서 넘치지 않습니다.
fn up_to_layout_units(px: f32) -> f32 {
    // 글자의 너비를 더하면서 생긴 오차로는 올리지 않는다.
    const SLACK: f32 = 1.0 / 64.0;
    let units = px * 64.0;
    if units.is_finite() {
        (units - SLACK).ceil() / 64.0
    } else {
        px
    }
}

/// 화면의 픽셀로 잰 글자 크기입니다. Chrome처럼 1/64픽셀 단위로 반올림합니다.
fn font_size_in_pixels(css_px: f32, scale: f32) -> f32 {
    let px = css_px * scale;
    let units = px * 64.0;
    if units.is_finite() {
        units.round() / 64.0
    } else {
        px
    }
}

/// 길이를 바꾸지 않고 그대로 조판해도 되는지 여부입니다.
fn is_in_pixels(input: &ParagraphInput, scale: f32) -> bool {
    let runs = input
        .inline_run_styles
        .values()
        .map(|style| style.font_size);
    let mut sizes = std::iter::once(input.style.font_size).chain(runs);
    scale == 1.0
        && input.inline_styles.is_empty()
        && sizes.all(|size| font_size_in_pixels(size, 1.0) == size)
}

fn scaled_input(input: &ParagraphInput, scale: f32) -> ParagraphInput {
    let mut input = input.clone();
    let style = &mut input.style;
    style.font_size = font_size_in_pixels(style.font_size, scale);
    style.line_height *= scale;
    style.letter_spacing *= scale;
    style.word_spacing *= scale;
    style.text_indent *= scale;
    // 탭의 간격은 배율이 1인 고정 장면에서만 쓴다.
    for style in input.inline_run_styles.values_mut() {
        style.font_size = font_size_in_pixels(style.font_size, scale);
        style.line_height *= scale;
        style.letter_spacing *= scale;
        style.word_spacing *= scale;
    }
    for style in input.inline_styles.values_mut() {
        for edges in [&mut style.border, &mut style.padding] {
            let InlineEdges {
                top,
                right,
                bottom,
                left,
            } = edges;
            for edge in [top, right, bottom, left] {
                *edge = in_layout_units(*edge * scale);
            }
        }
        for margin in [&mut style.margin_left, &mut style.margin_right] {
            *margin = in_layout_units(*margin * scale);
        }
    }
    for align in input.vertical_aligns.aligns.values_mut() {
        if let VerticalAlign::Length { px, .. } = align {
            *px *= scale;
        }
    }
    for size in input.boxes.values_mut() {
        size.width *= scale;
        size.ascent *= scale;
        size.descent *= scale;
        size.margin_left *= scale;
    }
    input
}

fn unscale(layout: &mut TextLayoutSnapshot, scale: f32) {
    let unscale_rect = |rect: &mut TextRect| {
        let TextRect {
            x,
            y,
            width,
            height,
        } = rect;
        for value in [x, y, width, height] {
            *value /= scale;
        }
    };
    layout.width /= scale;
    layout.height /= scale;
    for line in &mut layout.lines {
        for value in [
            &mut line.advance,
            &mut line.indent,
            &mut line.hanging_advance,
            &mut line.visible_x,
            &mut line.visible_width,
            &mut line.line_top,
            &mut line.line_height,
            &mut line.baseline,
        ] {
            *value /= scale;
        }
    }
    for run in &mut layout.runs {
        for value in [
            &mut run.font_size,
            &mut run.baseline,
            &mut run.line_height,
            &mut run.font_metrics.ascent,
            &mut run.font_metrics.descent,
            &mut run.font_metrics.leading,
        ] {
            *value /= scale;
        }
        for glyph in &mut run.glyphs {
            glyph.x /= scale;
            glyph.y /= scale;
            glyph.advance /= scale;
        }
    }
    for fragment in &mut layout.inline_fragments {
        unscale_rect(&mut fragment.rect);
    }
    for fragment in &mut layout.inline_boxes {
        fragment.baseline /= scale;
        for edge in fragment.margins.iter_mut().chain(&mut fragment.insets) {
            *edge /= scale;
        }
        unscale_rect(&mut fragment.rect);
    }
    for item in &mut layout.placed_boxes {
        item.margin_left /= scale;
        unscale_rect(&mut item.rect);
    }
    for fragment in &mut layout.text_fragments {
        fragment.x /= scale;
        fragment.width /= scale;
    }
}
