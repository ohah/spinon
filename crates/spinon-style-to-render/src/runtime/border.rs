use spinon_render::{
    CssRect, RuntimeBorder, RuntimeBorderSide, RuntimeBorderStyle, RuntimeBoxShadow,
    RuntimeCornerRadii, RuntimePaint,
};
use spinon_style::{ComputedBorderStyle, ComputedElementStyle, ComputedStyleProfile};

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
    let radii = radii
        .resolve_css_px([frame.width(), frame.height()])
        .ok_or_else(|| StyleRenderError::UnsupportedComputedValue {
            node: style.node_id,
            property: "border-radius",
            value: "유한하지 않은 반지름".to_owned(),
        })?;
    Ok(RuntimeCornerRadii::new(radii)?)
}

/// 상자의 그림자입니다. 색이 투명한 그림자는 뺍니다.
pub(super) fn box_shadows(
    style: &ComputedElementStyle,
) -> Result<Vec<RuntimeBoxShadow>, StyleRenderError> {
    let mut shadows = Vec::with_capacity(style.box_shadows.len());
    for shadow in &style.box_shadows {
        if let Some(color) = computed_paint_to_runtime(shadow.color)?.color() {
            let runtime = RuntimeBoxShadow::new(shadow.offset, shadow.blur, shadow.spread, color)?;
            shadows.push(runtime.with_inset(shadow.is_inset));
        }
    }
    Ok(shadows)
}

/// 기본 HTML의 인라인 요소에 그릴 배경과 테두리입니다.
pub fn root_html_inline_paint(
    style: &ComputedElementStyle,
) -> Result<(RuntimePaint, RuntimeBorder), StyleRenderError> {
    if !style.box_shadows.is_empty() {
        return Err(StyleRenderError::UnsupportedComputedValue {
            node: style.node_id,
            property: "box-shadow",
            value: "줄 안에 놓인 요소의 그림자".to_owned(),
        });
    }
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
            ComputedBorderStyle::Dashed => RuntimeBorderStyle::Dashed,
            ComputedBorderStyle::Dotted => RuntimeBorderStyle::Dotted,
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
