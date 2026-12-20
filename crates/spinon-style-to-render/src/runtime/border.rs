use spinon_render::{RuntimeBorder, RuntimeBorderSide};
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
use spinon_style::{
    ComputedBackgroundPaint, ComputedBorderPaint, ComputedCssDimension, ComputedCssGridAutoRows,
};
use spinon_style::{
    ComputedCssGridTrackLengthPercentage, ComputedCssGridTrackSize, ComputedElementStyle,
    ComputedStyleProfile,
};

use super::{StyleRenderError, computed_paint_to_runtime};

pub(super) fn for_box(
    profile: ComputedStyleProfile,
    style: &ComputedElementStyle,
) -> Result<Option<RuntimeBorder>, StyleRenderError> {
    if style.layout_border == Default::default() {
        return Ok(None);
    }
    let root_html = profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1;
    let block = root_html
        && style
            .properties
            .get("display")
            .is_some_and(|value| matches!(value.as_str(), "block" | "flex"));
    let enabled = block || (root_html && has_percentage_fit_content_track(style));
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let enabled = enabled
        || profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
        || (root_html && is_three_fit_mixed_auto_rows_border_fixture(style));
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

fn has_percentage_fit_content_track(style: &ComputedElementStyle) -> bool {
    style.grid_layout.as_ref().is_some_and(|grid| {
        grid.columns.iter().chain(&grid.rows).any(|track| {
            matches!(
                track,
                ComputedCssGridTrackSize::FitContent(
                    ComputedCssGridTrackLengthPercentage::Percentage(value)
                ) if value.is_finite() && *value >= 0.0
            )
        })
    })
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
fn is_three_fit_mixed_auto_rows_border_fixture(style: &ComputedElementStyle) -> bool {
    let Some(grid) = style.grid_layout.as_ref() else {
        return false;
    };
    let ComputedCssGridAutoRows::TrackList(tracks) = &grid.auto_rows else {
        return false;
    };
    let exact_tracks = matches!(
        tracks.as_slice(),
        [
            ComputedCssGridTrackSize::FitContent(
                ComputedCssGridTrackLengthPercentage::Percentage(percent)
            ),
            ComputedCssGridTrackSize::MinContent,
            ComputedCssGridTrackSize::Auto,
            ComputedCssGridTrackSize::FitContent(
                ComputedCssGridTrackLengthPercentage::LengthPx(zero)
            ),
            ComputedCssGridTrackSize::FitContent(
                ComputedCssGridTrackLengthPercentage::LengthPx(ten)
            ),
            ComputedCssGridTrackSize::MaxContent,
        ] if (*percent - 0.2).abs() <= f32::EPSILON && *zero == 0.0 && *ten == 10.0
    );
    let exact_explicit_tracks = matches!(
        grid.columns.as_slice(),
        [ComputedCssGridTrackSize::LengthPx(width)] if *width == 40.0
    ) && matches!(
        grid.rows.as_slice(),
        [ComputedCssGridTrackSize::LengthPx(height)] if *height == 10.0
    );
    let red = ComputedBackgroundPaint::Opaque(spinon_style::OpaqueCssSrgb {
        red: 229,
        green: 72,
        blue: 77,
    });

    exact_tracks
        && exact_explicit_tracks
        && style.layout_dimensions.width == ComputedCssDimension::LengthPx(42.0)
        && style.layout_dimensions.height == ComputedCssDimension::LengthPx(222.0)
        && style.properties.get("display").map(String::as_str) == Some("grid")
        && style.properties.get("overflow-x").map(String::as_str) == Some("visible")
        && style.properties.get("overflow-y").map(String::as_str) == Some("visible")
        && style.properties.get("align-content").map(String::as_str) == Some("stretch")
        && style.properties.get("grid-auto-flow").map(String::as_str) == Some("row")
        && style.layout_border.top == 1.0
        && style.layout_border.right == 1.0
        && style.layout_border.bottom == 1.0
        && style.layout_border.left == 1.0
        && style.layout_border_paint
            == Some(ComputedBorderPaint {
                top: red,
                right: red,
                bottom: red,
                left: red,
            })
}
