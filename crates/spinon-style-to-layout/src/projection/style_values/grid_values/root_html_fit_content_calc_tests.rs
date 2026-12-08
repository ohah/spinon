use super::{
    project_grid_layout_with_math, root_html_fit_content_calc_candidate,
    root_html_fit_content_calc_cyclic_row_candidate, root_html_fit_content_calc_fixed_candidate,
    root_html_fit_content_calc_intrinsic_candidate, root_html_fit_content_calc_property,
    root_html_has_fit_content_calc_tracks,
};
use spinon_core::NodeId;
use spinon_layout::{
    GridPlacementMode, GridTrackLengthPercentage, GridTrackSize, LayoutCalcId, LayoutCssMath,
    LayoutCssMathProperty,
};
use spinon_style::{
    ComputedCssGridAutoColumns, ComputedCssGridAutoFlow, ComputedCssGridAutoRows,
    ComputedCssGridLayout, ComputedCssGridTrackLengthPercentage, ComputedCssGridTrackSize,
    ComputedCssMath,
};

fn calc_track(length_px: f32) -> ComputedCssGridTrackSize {
    ComputedCssGridTrackSize::FitContent(ComputedCssGridTrackLengthPercentage::Calc(
        ComputedCssMath::Sum(vec![
            ComputedCssMath::Percentage(0.5),
            ComputedCssMath::LengthPx(length_px),
        ]),
    ))
}

fn subtraction_track() -> ComputedCssGridTrackSize {
    ComputedCssGridTrackSize::FitContent(ComputedCssGridTrackLengthPercentage::Calc(
        ComputedCssMath::Sum(vec![
            ComputedCssMath::Percentage(0.5),
            ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(4.0))),
        ]),
    ))
}

fn length_minus_percentage_track() -> ComputedCssGridTrackSize {
    ComputedCssGridTrackSize::FitContent(ComputedCssGridTrackLengthPercentage::Calc(
        ComputedCssMath::Sum(vec![
            ComputedCssMath::Percentage(-0.2),
            ComputedCssMath::LengthPx(20.0),
        ]),
    ))
}

fn base_grid() -> ComputedCssGridLayout {
    ComputedCssGridLayout {
        columns: Vec::new(),
        rows: Vec::new(),
        columns_fixed_repeat_group_count: 0,
        rows_fixed_repeat_group_count: 0,
        columns_auto_repeat: None,
        rows_auto_repeat: None,
        columns_line_names: Vec::new(),
        rows_line_names: Vec::new(),
        template_areas: None,
        auto_flow: ComputedCssGridAutoFlow::Row,
        auto_rows: ComputedCssGridAutoRows::Auto,
        auto_columns: ComputedCssGridAutoColumns::Auto,
    }
}

#[test]
fn admits_only_the_single_cyclic_column_calc_track_with_auto_row() {
    let mut grid = base_grid();
    grid.columns = vec![calc_track(4.0)];
    grid.rows = vec![ComputedCssGridTrackSize::Auto];
    assert!(root_html_fit_content_calc_intrinsic_candidate(&grid));
    assert!(root_html_fit_content_calc_candidate(&grid));
    assert!(root_html_has_fit_content_calc_tracks(&grid));

    grid.columns.push(ComputedCssGridTrackSize::LengthPx(8.0));
    assert!(!root_html_fit_content_calc_intrinsic_candidate(&grid));
    assert!(!root_html_fit_content_calc_candidate(&grid));
}

#[test]
fn accepts_and_projects_canonical_percentage_minus_length_calc() {
    let mut grid = base_grid();
    grid.columns = vec![subtraction_track()];
    grid.rows = vec![ComputedCssGridTrackSize::LengthPx(20.0)];
    assert!(root_html_fit_content_calc_candidate(&grid));

    let node = NodeId::new(11_404).unwrap();
    let mut math = super::CssMathProjector::default();
    let projected = project_grid_layout_with_math(
        node,
        &grid,
        spinon_style::ComputedStyleProfile::RuntimeRootHtmlTextPaintV1,
        &mut math,
    )
    .expect("bounded Root HTML fit-content subtraction must project");
    assert_eq!(
        projected.columns,
        [GridTrackSize::FitContent(GridTrackLengthPercentage::Calc(
            LayoutCalcId(0)
        ))]
    );
    assert_eq!(
        projected.placement_mode,
        GridPlacementMode::RootHtmlFitContentV1
    );
    assert_eq!(
        math.into_values(),
        [spinon_layout::LayoutCssMathValue {
            id: LayoutCalcId(0),
            node_id: node,
            property: LayoutCssMathProperty::GridTemplateColumns,
            expression: LayoutCssMath::Sum(vec![
                LayoutCssMath::Percentage(0.5),
                LayoutCssMath::Negate(Box::new(LayoutCssMath::LengthPx(4.0))),
            ]),
        }]
    );
}

#[test]
fn accepts_and_projects_canonical_length_minus_percentage_calc() {
    let mut grid = base_grid();
    grid.columns = vec![length_minus_percentage_track()];
    grid.rows = vec![ComputedCssGridTrackSize::LengthPx(20.0)];
    assert!(root_html_fit_content_calc_candidate(&grid));

    let node = NodeId::new(11_405).unwrap();
    let mut math = super::CssMathProjector::default();
    let projected = project_grid_layout_with_math(
        node,
        &grid,
        spinon_style::ComputedStyleProfile::RuntimeRootHtmlTextPaintV1,
        &mut math,
    )
    .expect("canonical Root HTML px minus percentage must project");
    assert_eq!(
        projected.columns,
        [GridTrackSize::FitContent(GridTrackLengthPercentage::Calc(
            LayoutCalcId(0)
        ))]
    );
    assert_eq!(
        math.into_values(),
        [spinon_layout::LayoutCssMathValue {
            id: LayoutCalcId(0),
            node_id: node,
            property: LayoutCssMathProperty::GridTemplateColumns,
            expression: LayoutCssMath::Sum(vec![
                LayoutCssMath::Percentage(-0.2),
                LayoutCssMath::LengthPx(20.0),
            ]),
        }]
    );
}

#[test]
fn admits_calc_track_with_one_positive_fixed_opposite_axis() {
    let mut column = base_grid();
    column.columns = vec![calc_track(4.0)];
    column.rows = vec![ComputedCssGridTrackSize::LengthPx(20.0)];
    assert!(root_html_fit_content_calc_fixed_candidate(&column));

    let mut row = base_grid();
    row.columns = vec![ComputedCssGridTrackSize::LengthPx(20.0)];
    row.rows = vec![calc_track(2.0)];
    assert!(root_html_fit_content_calc_fixed_candidate(&row));
    assert!(root_html_fit_content_calc_cyclic_row_candidate(&row));

    for value in [24.0, 37.0] {
        row.columns = vec![ComputedCssGridTrackSize::LengthPx(value)];
        assert!(!root_html_fit_content_calc_fixed_candidate(&row));
        assert!(!root_html_fit_content_calc_cyclic_row_candidate(&row));
    }

    let mut column = base_grid();
    column.columns = vec![calc_track(4.0)];
    for value in [24.0, 37.0] {
        column.rows = vec![ComputedCssGridTrackSize::LengthPx(value)];
        assert!(!root_html_fit_content_calc_fixed_candidate(&column));
    }
}

#[test]
fn rejects_negative_calc_and_grid_neighbors() {
    let mut negative = base_grid();
    negative.columns = vec![ComputedCssGridTrackSize::FitContent(
        ComputedCssGridTrackLengthPercentage::Calc(ComputedCssMath::Sum(vec![
            ComputedCssMath::Percentage(0.5),
            ComputedCssMath::LengthPx(-1.0),
        ])),
    )];
    negative.rows = vec![ComputedCssGridTrackSize::Auto];
    assert!(!root_html_fit_content_calc_candidate(&negative));
    assert!(root_html_has_fit_content_calc_tracks(&negative));

    let noncanonical_negative_percentage = ComputedCssGridTrackSize::FitContent(
        ComputedCssGridTrackLengthPercentage::Calc(ComputedCssMath::Sum(vec![
            ComputedCssMath::LengthPx(20.0),
            ComputedCssMath::Percentage(-0.2),
        ])),
    );
    negative.columns = vec![noncanonical_negative_percentage];
    assert!(!root_html_fit_content_calc_candidate(&negative));

    let mut fixed_zero = base_grid();
    fixed_zero.columns = vec![calc_track(4.0)];
    fixed_zero.rows = vec![ComputedCssGridTrackSize::LengthPx(0.0)];
    assert!(!root_html_fit_content_calc_candidate(&fixed_zero));

    let mut named_line = base_grid();
    named_line.columns = vec![calc_track(4.0)];
    named_line.rows = vec![ComputedCssGridTrackSize::Auto];
    named_line.columns_line_names = vec![vec!["named".to_owned()]];
    assert!(!root_html_fit_content_calc_candidate(&named_line));
}

#[test]
fn reports_the_axis_that_contains_fit_content_calc() {
    let mut grid = base_grid();
    assert_eq!(root_html_fit_content_calc_property(&grid), None);

    grid.columns = vec![calc_track(4.0)];
    assert_eq!(
        root_html_fit_content_calc_property(&grid),
        Some("grid-template-columns")
    );

    grid.columns.clear();
    grid.rows = vec![calc_track(2.0)];
    assert_eq!(
        root_html_fit_content_calc_property(&grid),
        Some("grid-template-rows")
    );

    grid.columns = vec![calc_track(4.0)];
    assert_eq!(
        root_html_fit_content_calc_property(&grid),
        Some("grid-template-columns"),
        "두 축 모두 calc이면 열 축을 일관된 첫 오류로 보고합니다"
    );
}
