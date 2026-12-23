use spinon_render::{RuntimeBorder, RuntimeBorderSide};
use spinon_style::{ComputedElementStyle, ComputedStyleProfile};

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
    let border = runtime_border(style)?;
    if block {
        validate_corners(style, border)?;
    }
    Ok(Some(border))
}

// 현재 GPU는 직사각형 네 개를 그린다. 맞닿은 두 색을 대각선으로 나눠야 하는
// 모서리를 위아래 색으로 덮으면 잘못된 화면이 되므로 그리기 전에 거부한다.
fn validate_corners(
    style: &ComputedElementStyle,
    border: RuntimeBorder,
) -> Result<(), StyleRenderError> {
    for horizontal in [border.top(), border.bottom()] {
        for vertical in [border.left(), border.right()] {
            if horizontal.width_css_px() > 0.
                && vertical.width_css_px() > 0.
                && horizontal.paint() != vertical.paint()
            {
                return Err(StyleRenderError::UnsupportedComputedValue {
                    node: style.node_id,
                    property: "border-color",
                    value: "맞닿은 두 변의 색이 다릅니다".to_owned(),
                });
            }
        }
    }
    Ok(())
}

fn runtime_border(style: &ComputedElementStyle) -> Result<RuntimeBorder, StyleRenderError> {
    match style.layout_border_paint {
        Some(paint) => Ok(RuntimeBorder::new(
            RuntimeBorderSide::new(
                style.layout_border.top,
                computed_paint_to_runtime(paint.top)?,
            )?,
            RuntimeBorderSide::new(
                style.layout_border.right,
                computed_paint_to_runtime(paint.right)?,
            )?,
            RuntimeBorderSide::new(
                style.layout_border.bottom,
                computed_paint_to_runtime(paint.bottom)?,
            )?,
            RuntimeBorderSide::new(
                style.layout_border.left,
                computed_paint_to_runtime(paint.left)?,
            )?,
        )),
        None => Err(StyleRenderError::MissingComputedProperty {
            node: style.node_id,
            property: "border-color",
        }),
    }
}
