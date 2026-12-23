use spinon_render::{
    CssRect, RuntimeBorder, RuntimeBorderSide, RuntimeBorderStyle, RuntimeCornerRadii, RuntimePaint,
};
use spinon_style::{
    ComputedBorderStyle, ComputedCssOverflow, ComputedElementStyle, ComputedStyleProfile,
};

use super::{StyleRenderError, computed_paint_to_runtime};

pub(super) fn for_box(
    profile: ComputedStyleProfile,
    style: &ComputedElementStyle,
) -> Result<Option<RuntimeBorder>, StyleRenderError> {
    if style.layout_border == Default::default() {
        return Ok(None);
    }
    let block = profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        && style
            .properties
            .get("display")
            .is_some_and(|value| matches!(value.as_str(), "block" | "flex" | "grid"));
    let enabled = block;
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let enabled = enabled || profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1;
    if !enabled {
        return Ok(None);
    }
    runtime_border(style).map(Some)
}

/// 테두리 상자의 크기에 맞춘 모서리의 반지름입니다.
pub(super) fn corner_radii(
    style: &ComputedElementStyle,
    frame: CssRect,
) -> Result<RuntimeCornerRadii, StyleRenderError> {
    let Some(radii) = &style.corner_radii else {
        return Ok(RuntimeCornerRadii::NONE);
    };
    let unsupported = |value: &str| StyleRenderError::UnsupportedComputedValue {
        node: style.node_id,
        property: "border-radius",
        value: value.to_owned(),
    };
    let radii = radii
        .resolve_css_px([frame.width(), frame.height()])
        .ok_or_else(|| unsupported("유한하지 않은 반지름"))?;
    let radii = RuntimeCornerRadii::new(radii)?;
    if radii.is_zero() {
        return Ok(RuntimeCornerRadii::NONE);
    }
    // 둥근 모서리로 자식이나 그림을 자르지 못한다. 넘친 내용을 보여 주지 않고 거부한다.
    let is_clipped = [style.layout_overflow_x, style.layout_overflow_y]
        .iter()
        .any(|overflow| !matches!(overflow, None | Some(ComputedCssOverflow::Visible)));
    if is_clipped {
        return Err(unsupported("overflow와 함께 쓴 둥근 모서리"));
    }
    if style.object_position.is_some() {
        return Err(unsupported("이미지의 둥근 모서리"));
    }
    Ok(radii)
}

/// 기본 HTML의 인라인 요소에 그릴 배경과 테두리입니다.
pub fn root_html_inline_paint(
    style: &ComputedElementStyle,
) -> Result<(RuntimePaint, RuntimeBorder), StyleRenderError> {
    let background = style
        .background_paint
        .ok_or(StyleRenderError::MissingBackgroundColor(style.node_id))?;
    let background = computed_paint_to_runtime(background)?;
    if style.layout_border == Default::default() {
        return Ok((background, RuntimeBorder::none()));
    }
    Ok((background, runtime_border(style)?))
}

fn runtime_border(style: &ComputedElementStyle) -> Result<RuntimeBorder, StyleRenderError> {
    let paint = style
        .layout_border_paint
        .ok_or(StyleRenderError::MissingComputedProperty {
            node: style.node_id,
            property: "border-color",
        })?;
    let widths = style.layout_border;
    let side = |width, color, style| -> Result<RuntimeBorderSide, StyleRenderError> {
        let side = RuntimeBorderSide::new(width, computed_paint_to_runtime(color)?)?;
        Ok(side.with_style(match style {
            ComputedBorderStyle::Solid => RuntimeBorderStyle::Solid,
            ComputedBorderStyle::Double => RuntimeBorderStyle::Double,
            ComputedBorderStyle::Groove => RuntimeBorderStyle::Groove,
            ComputedBorderStyle::Ridge => RuntimeBorderStyle::Ridge,
            ComputedBorderStyle::Inset => RuntimeBorderStyle::Inset,
            ComputedBorderStyle::Outset => RuntimeBorderStyle::Outset,
        }))
    };
    let [top, right, bottom, left] = paint.styles;
    Ok(RuntimeBorder::new(
        side(widths.top, paint.top, top)?,
        side(widths.right, paint.right, right)?,
        side(widths.bottom, paint.bottom, bottom)?,
        side(widths.left, paint.left, left)?,
    ))
}
