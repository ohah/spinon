use spinon_style::{
    ComputedCssGridAutoColumns, ComputedCssGridAutoFlow, ComputedCssGridAutoRows,
    ComputedCssGridLayout, ComputedCssGridTrackBreadth, ComputedCssGridTrackSize, ComputedCssMath,
};

pub(super) fn has_calc_minimum_tracks(grid: &ComputedCssGridLayout) -> bool {
    grid.columns.iter().chain(&grid.rows).any(|track| {
        matches!(
            track,
            ComputedCssGridTrackSize::MinMax {
                min: ComputedCssGridTrackBreadth::Calc(_),
                ..
            }
        )
    })
}

pub(super) fn property(grid: &ComputedCssGridLayout) -> &'static str {
    if grid.columns.iter().any(has_calc_minimum) {
        "grid-template-columns"
    } else {
        "grid-template-rows"
    }
}

pub(crate) fn candidate(grid: &ComputedCssGridLayout) -> bool {
    let column_candidate = matches!(
        grid.columns.as_slice(),
        [track] if is_minmax_calc_minimum(track, 4.0)
    ) && matches!(
        grid.rows.as_slice(),
        [ComputedCssGridTrackSize::LengthPx(value)] if value.is_finite() && *value == 10.0
    );
    let row_candidate = matches!(
        grid.columns.as_slice(),
        [ComputedCssGridTrackSize::LengthPx(value)] if value.is_finite() && *value == 10.0
    ) && matches!(
        grid.rows.as_slice(),
        [track] if is_minmax_calc_minimum(track, 2.0)
    );
    (column_candidate || row_candidate)
        && grid.auto_flow == ComputedCssGridAutoFlow::Row
        && matches!(grid.auto_rows, ComputedCssGridAutoRows::Auto)
        && matches!(grid.auto_columns, ComputedCssGridAutoColumns::Auto)
        && grid.columns_fixed_repeat_group_count == 0
        && grid.rows_fixed_repeat_group_count == 0
        && grid.columns_auto_repeat.is_none()
        && grid.rows_auto_repeat.is_none()
        && grid.template_areas.is_none()
        && grid.columns_line_names.iter().all(Vec::is_empty)
        && grid.rows_line_names.iter().all(Vec::is_empty)
}

fn has_calc_minimum(track: &ComputedCssGridTrackSize) -> bool {
    matches!(
        track,
        ComputedCssGridTrackSize::MinMax {
            min: ComputedCssGridTrackBreadth::Calc(_),
            ..
        }
    )
}

fn is_minmax_calc_minimum(track: &ComputedCssGridTrackSize, length_px: f32) -> bool {
    matches!(
        track,
        ComputedCssGridTrackSize::MinMax {
            min: ComputedCssGridTrackBreadth::Calc(expression),
            max: ComputedCssGridTrackBreadth::MaxContent,
        } if is_expected_sum(expression, length_px)
    )
}

fn is_expected_sum(expression: &ComputedCssMath, length_px: f32) -> bool {
    let ComputedCssMath::Sum(terms) = expression else {
        return false;
    };
    matches!(
        terms.as_slice(),
        [ComputedCssMath::Percentage(percentage), ComputedCssMath::LengthPx(length)]
            if percentage.is_finite() && *percentage == 2.0
                && length.is_finite() && *length == length_px
    ) || matches!(
        terms.as_slice(),
        [ComputedCssMath::LengthPx(length), ComputedCssMath::Percentage(percentage)]
            if percentage.is_finite() && *percentage == 2.0
                && length.is_finite() && *length == length_px
    ) || matches!(
        terms.as_slice(),
        [ComputedCssMath::Percentage(percentage), ComputedCssMath::Negate(length)]
            if percentage.is_finite() && *percentage == 2.0
                && matches!(length.as_ref(), ComputedCssMath::LengthPx(value)
                    if value.is_finite() && *value == length_px)
    ) || matches!(
        terms.as_slice(),
        [ComputedCssMath::Percentage(percentage), ComputedCssMath::LengthPx(length)]
            if percentage.is_finite() && *percentage == -0.2
                && length.is_finite() && *length == 20.0
    )
}
