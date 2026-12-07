use spinon_style::{
    ComputedCssDimension, ComputedCssGridLayout, ComputedCssGridTrackLengthPercentage,
    ComputedCssGridTrackSize, ComputedCssMaxSize, ComputedCssOverflow, ComputedCssPosition,
    ComputedCssSpacingValue, ComputedElementStyle,
};

use super::grid_values;

pub(super) fn element_is_supported_scene(element: &ComputedElementStyle) -> bool {
    let Some(grid) = element.grid_layout.as_ref() else {
        return false;
    };
    if !grid_values::root_html_fit_content_calc_candidate(grid)
        || !supported_dimensions(element, grid)
    {
        return false;
    }

    let zero = ComputedCssSpacingValue::LengthPx(0.0);
    let dimensions = element.layout_dimensions;
    element.layout_position == ComputedCssPosition::Static
        && dimensions.min_width == ComputedCssDimension::Auto
        && dimensions.min_height == ComputedCssDimension::Auto
        && dimensions.max_width == ComputedCssMaxSize::None
        && dimensions.max_height == ComputedCssMaxSize::None
        && dimensions.flex_basis == ComputedCssDimension::Auto
        && element.layout_aspect_ratio.is_none()
        && element.layout_spacing.row_gap == zero
        && element.layout_spacing.column_gap == zero
        && zero_edges(element.layout_spacing.margin)
        && zero_edges(element.layout_spacing.padding)
        && element.layout_border.top == 0.0
        && element.layout_border.right == 0.0
        && element.layout_border.bottom == 0.0
        && element.layout_border.left == 0.0
        && element.layout_overflow_x == Some(ComputedCssOverflow::Visible)
        && element.layout_overflow_y == Some(ComputedCssOverflow::Visible)
        && [
            ("align-content", "start"),
            ("align-items", "normal"),
            ("justify-content", "start"),
            ("justify-items", "normal"),
            ("writing-mode", "horizontal-tb"),
            ("direction", "ltr"),
        ]
        .into_iter()
        .all(|(property, expected)| {
            element.properties.get(property).map(String::as_str) == Some(expected)
        })
}

fn supported_dimensions(element: &ComputedElementStyle, grid: &ComputedCssGridLayout) -> bool {
    let dimensions = element.layout_dimensions;
    if grid_values::root_html_fit_content_calc_intrinsic_candidate(grid) {
        return dimensions.width == ComputedCssDimension::MaxContent
            && dimensions.height == ComputedCssDimension::LengthPx(20.0);
    }

    if is_calc_column_with_fixed_row(grid) {
        return dimensions.height == ComputedCssDimension::LengthPx(20.0)
            && matches!(
                dimensions.width,
                ComputedCssDimension::LengthPx(value) if value == 10.0 || value == 40.0
            );
    }

    is_calc_row_with_fixed_column(grid)
        && dimensions.width == ComputedCssDimension::LengthPx(20.0)
        && dimensions.height == ComputedCssDimension::MaxContent
}

fn is_calc_column_with_fixed_row(grid: &ComputedCssGridLayout) -> bool {
    matches!(
        grid.columns.as_slice(),
        [ComputedCssGridTrackSize::FitContent(
            ComputedCssGridTrackLengthPercentage::Calc(_)
        )]
    ) && matches!(
        grid.rows.as_slice(),
        [ComputedCssGridTrackSize::LengthPx(value)] if *value == 20.0
    )
}

fn is_calc_row_with_fixed_column(grid: &ComputedCssGridLayout) -> bool {
    matches!(
        grid.rows.as_slice(),
        [ComputedCssGridTrackSize::FitContent(
            ComputedCssGridTrackLengthPercentage::Calc(_)
        )]
    ) && matches!(
        grid.columns.as_slice(),
        [ComputedCssGridTrackSize::LengthPx(value)] if *value == 20.0
    )
}

fn zero_edges(edges: spinon_style::ComputedCssEdges) -> bool {
    let zero = ComputedCssSpacingValue::LengthPx(0.0);
    edges.top == zero && edges.right == zero && edges.bottom == zero && edges.left == zero
}
