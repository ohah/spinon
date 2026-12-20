use spinon_style::{
    ComputedCssDimension, ComputedCssGridAutoColumns, ComputedCssGridAutoFlow,
    ComputedCssGridAutoRows, ComputedCssGridLayout, ComputedCssGridTrackLengthPercentage,
    ComputedCssGridTrackSize, ComputedCssMaxSize, ComputedElementStyle,
};

use super::super::grid_values::is_supported_root_html_explicit_track;
use super::{has_explicit_percentage_track, unsupported, validate_axis_track_range};
use crate::StyleLayoutError;

fn default_flow(grid: &ComputedCssGridLayout) -> bool {
    grid.template_areas.is_none()
        && grid.auto_flow == ComputedCssGridAutoFlow::Row
        && matches!(grid.auto_rows, ComputedCssGridAutoRows::Auto)
        && matches!(grid.auto_columns, ComputedCssGridAutoColumns::Auto)
}

pub(super) fn automatic_flex_columns(
    element: &ComputedElementStyle,
    grid: &ComputedCssGridLayout,
) -> bool {
    let dims = &element.layout_dimensions;
    dims.width == ComputedCssDimension::Auto
        && dims.min_width == ComputedCssDimension::Auto
        && dims.max_width == ComputedCssMaxSize::None
        && element.layout_aspect_ratio.is_none()
        && !element.layout_math_values.contains_key("width")
        && default_flow(grid)
}

pub(super) fn automatic_flex_rows(
    element: &ComputedElementStyle,
    grid: &ComputedCssGridLayout,
) -> bool {
    let dims = &element.layout_dimensions;
    dims.height == ComputedCssDimension::Auto
        && dims.min_height == ComputedCssDimension::Auto
        && dims.max_height == ComputedCssMaxSize::None
        && (matches!(dims.width, ComputedCssDimension::LengthPx(v) if v.is_finite() && v >= 0.)
            || automatic_flex_columns(element, grid))
        && element.layout_aspect_ratio.is_none()
        && !element.layout_math_values.contains_key("height")
        && default_flow(grid)
}

pub(in super::super) fn supports_flex_baselines(
    element: &ComputedElementStyle,
    grid: &ComputedCssGridLayout,
) -> bool {
    let auto_height = automatic_flex_rows(element, grid);
    let fixed_height = matches!(element.layout_dimensions.height, ComputedCssDimension::LengthPx(px) if px.is_finite() && px >= 0.);
    let supported = |track: &ComputedCssGridTrackSize| {
        matches!(track, ComputedCssGridTrackSize::LengthPx(value)
                | ComputedCssGridTrackSize::Percentage(value)
                | ComputedCssGridTrackSize::Fraction(value) if value.is_finite() && *value >= 0.)
    };
    let intrinsic = |track: &ComputedCssGridTrackSize| {
        matches!(
            track,
            ComputedCssGridTrackSize::Auto
                | ComputedCssGridTrackSize::MinContent
                | ComputedCssGridTrackSize::MaxContent
        )
    };
    let explicit_tracks = default_flow(grid)
        && (fixed_height || auto_height)
        && (matches!(element.layout_dimensions.width, ComputedCssDimension::LengthPx(px) if px.is_finite() && px >= 0.)
            || automatic_flex_columns(element, grid));
    let sizing_rows = has_track_function(&grid.rows);
    grid.rows_auto_repeat.is_none()
        && grid.columns_auto_repeat.is_none()
        && !grid.rows.is_empty()
        && !grid.columns.is_empty()
        && grid.rows.iter().all(|track| {
            (supported(track)
                && (fixed_height
                    || auto_height
                    || matches!(track, ComputedCssGridTrackSize::LengthPx(_))))
                || ((auto_height || (fixed_height && sizing_rows)) && intrinsic(track))
                || (explicit_tracks
                    && is_track_function(track)
                    && is_supported_root_html_explicit_track(track))
        })
        && grid.columns.iter().all(|track| {
            supported(track) || (explicit_tracks && is_supported_root_html_explicit_track(track))
        })
}

/// 트랙이 비어 있으면 자식 프레임만 검사해서는 백분율의 넘침을 발견할 수 없습니다.
pub(in crate::projection) fn validate_measured_tracks(
    element: &ComputedElementStyle,
    width: f32,
    height: f32,
) -> Result<(), StyleLayoutError> {
    let Some(grid) = &element.grid_layout else {
        return Err(unsupported(
            element,
            "display",
            "계산한 Grid 트랙이 없습니다",
        ));
    };
    if automatic_flex_columns(element, grid) {
        validate_flex_limits(element, "grid-template-columns", &grid.columns, width)?;
        validate_axis_track_range(
            element,
            "grid-template-columns",
            "column-gap",
            &grid.columns,
            ComputedCssDimension::LengthPx(width),
            element.layout_spacing.column_gap,
        )?;
    }
    if automatic_flex_rows(element, grid) {
        validate_flex_limits(element, "grid-template-rows", &grid.rows, height)?;
        validate_axis_track_range(
            element,
            "grid-template-rows",
            "row-gap",
            &grid.rows,
            ComputedCssDimension::LengthPx(height),
            element.layout_spacing.row_gap,
        )?;
    }
    Ok(())
}

pub(in super::super) fn has_track_function(tracks: &[ComputedCssGridTrackSize]) -> bool {
    tracks.iter().any(is_track_function)
}

fn is_track_function(track: &ComputedCssGridTrackSize) -> bool {
    matches!(
        track,
        ComputedCssGridTrackSize::MinMax { .. } | ComputedCssGridTrackSize::FitContent(_)
    )
}

fn has_percentage_limit(tracks: &[ComputedCssGridTrackSize]) -> bool {
    tracks.iter().any(|track| {
        matches!(
            track,
            ComputedCssGridTrackSize::FitContent(ComputedCssGridTrackLengthPercentage::Percentage(
                _
            ))
        )
    })
}

// 상한은 고정 크기 합계에 더하지 않습니다. 실제 행과 열은 내용에 따라 이보다 작을 수 있습니다.
pub(super) fn validate_flex_limits(
    element: &ComputedElementStyle,
    property: &'static str,
    tracks: &[ComputedCssGridTrackSize],
    basis: f32,
) -> Result<(), StyleLayoutError> {
    for track in tracks {
        if let ComputedCssGridTrackSize::FitContent(
            ComputedCssGridTrackLengthPercentage::Percentage(limit),
        ) = track
        {
            let resolved = f64::from(*limit) * f64::from(basis);
            if !resolved.is_finite() || resolved < 0.0 || resolved > f64::from(f32::MAX) {
                return Err(unsupported(
                    element,
                    property,
                    "fit-content()의 상한이 유한한 CSS 픽셀 범위를 벗어났습니다",
                ));
            }
        }
    }
    Ok(())
}

pub(in super::super) fn needs_measured_tracks(
    element: &ComputedElementStyle,
    grid: &ComputedCssGridLayout,
) -> bool {
    (automatic_flex_columns(element, grid)
        && (has_explicit_percentage_track(&grid.columns) || has_percentage_limit(&grid.columns)))
        || (automatic_flex_rows(element, grid)
            && (has_explicit_percentage_track(&grid.rows) || has_percentage_limit(&grid.rows)))
}
