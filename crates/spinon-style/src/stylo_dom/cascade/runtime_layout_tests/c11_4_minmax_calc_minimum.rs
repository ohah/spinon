use super::super::{CssViewport, compute_runtime_root_html_text_paint_cascade_with_stylesheets};
use super::view_for_inline_style;
use crate::{
    ComputedCssGridTrackBreadth, ComputedCssGridTrackSize, ComputedCssMath, CssCascadeError,
};

#[test]
fn root_html_minmax_calc_minimum_preserves_only_fixed_typed_expressions() {
    for (style, property, expected_length) in [
        (
            "display:grid;width:max-content;height:10px;grid-template-columns:minmax(calc(200% + 4px),max-content);grid-template-rows:10px",
            "grid-template-columns",
            4.0,
        ),
        (
            "display:grid;width:10px;height:max-content;grid-template-columns:10px;grid-template-rows:minmax(calc(2px + 200%),max-content)",
            "grid-template-rows",
            2.0,
        ),
    ] {
        let (view, root) = view_for_inline_style(style);
        let snapshot = compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &view,
            &[],
            CssViewport::C04_FIXTURE,
            Default::default(),
        )
        .expect("exact Root HTML minmax calc minimum should remain typed");
        let grid = snapshot
            .elements
            .iter()
            .find(|element| element.node_id == root)
            .and_then(|element| element.grid_layout.as_ref())
            .expect("typed Grid should be present");
        let tracks = if property == "grid-template-columns" {
            &grid.columns
        } else {
            &grid.rows
        };
        assert!(
            matches!(
                tracks.as_slice(),
                [ComputedCssGridTrackSize::MinMax {
                    min: ComputedCssGridTrackBreadth::Calc(ComputedCssMath::Sum(terms)),
                    max: ComputedCssGridTrackBreadth::MaxContent,
                }] if terms == &[
                    ComputedCssMath::LengthPx(expected_length),
                    ComputedCssMath::Percentage(2.0),
                ] || terms == &[
                    ComputedCssMath::Percentage(2.0),
                    ComputedCssMath::LengthPx(expected_length),
                ]
            ),
            "{property} typed minimum: {tracks:?}"
        );
    }
}

#[test]
fn root_html_minmax_calc_minimum_rejects_adjacent_values_and_calc_maxima() {
    for style in [
        "display:grid;width:10px;height:10px;grid-template-columns:minmax(calc(200% + 5px),max-content);grid-template-rows:10px",
        "display:grid;width:10px;height:10px;grid-template-columns:minmax(0px,calc(200% + 4px));grid-template-rows:10px",
    ] {
        let (view, root) = view_for_inline_style(style);
        let error = compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &view,
            &[],
            CssViewport::C04_FIXTURE,
            Default::default(),
        )
        .expect_err("adjacent calc values and calc maxima must stay unsupported");
        assert!(
            matches!(
                error,
                CssCascadeError::UnsupportedComputedGridValue {
                    node,
                    property: "grid-template-columns",
                    ..
                } if node == root
            ),
            "rejected Root HTML minmax calc: {error:?}"
        );
    }
}
