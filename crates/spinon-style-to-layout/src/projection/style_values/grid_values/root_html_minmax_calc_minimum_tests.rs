use super::project_grid_layout_with_math;
use super::root_html_minmax_calc_minimum::{candidate, has_calc_minimum_tracks, property};
use spinon_core::NodeId;
use spinon_layout::{
    GridPlacementMode, GridTrackMaxSizingFunction, GridTrackMinSizingFunction, GridTrackSize,
    LayoutCalcId, LayoutCssMath, LayoutCssMathProperty, LayoutCssMathValue,
};
use spinon_style::{
    ComputedCssGridAutoColumns, ComputedCssGridAutoFlow, ComputedCssGridAutoRows,
    ComputedCssGridLayout, ComputedCssGridTrackBreadth, ComputedCssGridTrackSize, ComputedCssMath,
    ComputedStyleProfile,
};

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

fn calc_minimum(length_px: f32, reversed_terms: bool) -> ComputedCssGridTrackSize {
    let terms = if reversed_terms {
        vec![
            ComputedCssMath::LengthPx(length_px),
            ComputedCssMath::Percentage(2.0),
        ]
    } else {
        vec![
            ComputedCssMath::Percentage(2.0),
            ComputedCssMath::LengthPx(length_px),
        ]
    };
    ComputedCssGridTrackSize::MinMax {
        min: ComputedCssGridTrackBreadth::Calc(ComputedCssMath::Sum(terms)),
        max: ComputedCssGridTrackBreadth::MaxContent,
    }
}

fn calc_minimum_expression(expression: ComputedCssMath) -> ComputedCssGridTrackSize {
    ComputedCssGridTrackSize::MinMax {
        min: ComputedCssGridTrackBreadth::Calc(expression),
        max: ComputedCssGridTrackBreadth::MaxContent,
    }
}

#[test]
fn admits_and_projects_only_the_exact_single_axis_minmax_calc_scenes() {
    for (grid, property, length_px, is_column) in [
        (
            {
                let mut grid = base_grid();
                grid.columns = vec![calc_minimum(4.0, false)];
                grid.rows = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
                grid
            },
            LayoutCssMathProperty::GridTemplateColumns,
            4.0,
            true,
        ),
        (
            {
                let mut grid = base_grid();
                grid.columns = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
                grid.rows = vec![calc_minimum(2.0, true)];
                grid
            },
            LayoutCssMathProperty::GridTemplateRows,
            2.0,
            false,
        ),
    ] {
        assert!(candidate(&grid));
        assert!(has_calc_minimum_tracks(&grid));

        let node = NodeId::new(11_420).unwrap();
        let mut math = super::CssMathProjector::default();
        let projected = project_grid_layout_with_math(
            node,
            &grid,
            ComputedStyleProfile::RuntimeRootHtmlTextPaintV1,
            &mut math,
        )
        .expect("네 고정 Root HTML 장면의 typed track은 투영되어야 한다");
        assert_eq!(
            projected.placement_mode,
            GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
        );
        let expected_calc = GridTrackSize::MinMax {
            min: GridTrackMinSizingFunction::Calc(LayoutCalcId(0)),
            max: GridTrackMaxSizingFunction::MaxContent,
        };
        assert_eq!(
            if is_column {
                projected.columns.as_slice()
            } else {
                projected.rows.as_slice()
            },
            [expected_calc]
        );
        assert_eq!(
            math.into_values(),
            [LayoutCssMathValue {
                id: LayoutCalcId(0),
                node_id: node,
                property,
                expression: LayoutCssMath::Sum(vec![
                    if is_column {
                        LayoutCssMath::Percentage(2.0)
                    } else {
                        LayoutCssMath::LengthPx(length_px)
                    },
                    if is_column {
                        LayoutCssMath::LengthPx(length_px)
                    } else {
                        LayoutCssMath::Percentage(2.0)
                    },
                ]),
            }]
        );
    }
}

#[test]
fn rejects_nearby_calc_values_maxima_and_topology_changes() {
    let mut grid = base_grid();
    grid.columns = vec![calc_minimum(4.0, false)];
    grid.rows = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
    assert!(candidate(&grid));

    let mut cases = Vec::new();
    let mut wrong_length = grid.clone();
    wrong_length.columns[0] = calc_minimum(5.0, false);
    cases.push(wrong_length);

    let mut wrong_axis_constant = grid.clone();
    wrong_axis_constant.columns[0] = calc_minimum(2.0, false);
    cases.push(wrong_axis_constant);

    let mut extra_term = grid.clone();
    extra_term.columns[0] = ComputedCssGridTrackSize::MinMax {
        min: ComputedCssGridTrackBreadth::Calc(ComputedCssMath::Sum(vec![
            ComputedCssMath::Percentage(2.0),
            ComputedCssMath::LengthPx(4.0),
            ComputedCssMath::LengthPx(0.0),
        ])),
        max: ComputedCssGridTrackBreadth::MaxContent,
    };
    cases.push(extra_term);

    let mut wrong_maximum = grid.clone();
    wrong_maximum.columns[0] = ComputedCssGridTrackSize::MinMax {
        min: ComputedCssGridTrackBreadth::Calc(ComputedCssMath::Sum(vec![
            ComputedCssMath::Percentage(2.0),
            ComputedCssMath::LengthPx(4.0),
        ])),
        max: ComputedCssGridTrackBreadth::Calc(ComputedCssMath::Sum(vec![
            ComputedCssMath::Percentage(2.0),
            ComputedCssMath::LengthPx(4.0),
        ])),
    };
    cases.push(wrong_maximum);

    let mut extra_track = grid.clone();
    extra_track
        .columns
        .push(ComputedCssGridTrackSize::LengthPx(1.0));
    cases.push(extra_track);

    let mut wrong_opposite_track = grid.clone();
    wrong_opposite_track.rows[0] = ComputedCssGridTrackSize::LengthPx(9.0);
    cases.push(wrong_opposite_track);

    let mut implicit_rows = grid.clone();
    implicit_rows.auto_rows = ComputedCssGridAutoRows::LengthPx(10.0);
    cases.push(implicit_rows);

    let mut auto_flow = grid.clone();
    auto_flow.auto_flow = ComputedCssGridAutoFlow::Column;
    cases.push(auto_flow);

    let mut line_names = grid.clone();
    line_names.columns_line_names = vec![vec!["start".to_owned()], Vec::new()];
    cases.push(line_names);

    for rejected in cases {
        assert!(has_calc_minimum_tracks(&rejected));
        assert!(!candidate(&rejected), "{rejected:?}");
        assert!(
            project_grid_layout_with_math(
                NodeId::new(11_421).unwrap(),
                &rejected,
                ComputedStyleProfile::RuntimeRootHtmlTextPaintV1,
                &mut super::CssMathProjector::default(),
            )
            .is_err()
        );
    }
    assert_eq!(property(&grid), "grid-template-columns");

    let mut row = base_grid();
    row.columns = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
    row.rows = vec![calc_minimum(2.0, false)];
    assert_eq!(property(&row), "grid-template-rows");
}

#[test]
fn rejects_non_finite_and_signed_calc_terms() {
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 1.0] {
        let mut grid = base_grid();
        grid.columns = vec![ComputedCssGridTrackSize::MinMax {
            min: ComputedCssGridTrackBreadth::Calc(ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(value),
                ComputedCssMath::LengthPx(4.0),
            ])),
            max: ComputedCssGridTrackBreadth::MaxContent,
        }];
        grid.rows = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
        assert!(!candidate(&grid), "percentage={value:?}");
    }
    let mut negative_length = base_grid();
    negative_length.columns = vec![ComputedCssGridTrackSize::MinMax {
        min: ComputedCssGridTrackBreadth::Calc(ComputedCssMath::Sum(vec![
            ComputedCssMath::Percentage(2.0),
            ComputedCssMath::LengthPx(-4.0),
        ])),
        max: ComputedCssGridTrackBreadth::MaxContent,
    }];
    negative_length.rows = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
    assert!(!candidate(&negative_length));
}

#[test]
fn admits_and_projects_only_the_exact_subtraction_ast_per_axis() {
    let cases = [
        (
            {
                let mut grid = base_grid();
                grid.columns = vec![calc_minimum_expression(ComputedCssMath::Sum(vec![
                    ComputedCssMath::Percentage(2.0),
                    ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(4.0))),
                ]))];
                grid.rows = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
                grid
            },
            LayoutCssMathProperty::GridTemplateColumns,
            LayoutCssMath::Sum(vec![
                LayoutCssMath::Percentage(2.0),
                LayoutCssMath::Negate(Box::new(LayoutCssMath::LengthPx(4.0))),
            ]),
            true,
        ),
        (
            {
                let mut grid = base_grid();
                grid.columns = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
                grid.rows = vec![calc_minimum_expression(ComputedCssMath::Sum(vec![
                    ComputedCssMath::Percentage(2.0),
                    ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(2.0))),
                ]))];
                grid
            },
            LayoutCssMathProperty::GridTemplateRows,
            LayoutCssMath::Sum(vec![
                LayoutCssMath::Percentage(2.0),
                LayoutCssMath::Negate(Box::new(LayoutCssMath::LengthPx(2.0))),
            ]),
            false,
        ),
        (
            {
                let mut grid = base_grid();
                grid.columns = vec![calc_minimum_expression(ComputedCssMath::Sum(vec![
                    ComputedCssMath::Percentage(-0.2),
                    ComputedCssMath::LengthPx(20.0),
                ]))];
                grid.rows = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
                grid
            },
            LayoutCssMathProperty::GridTemplateColumns,
            LayoutCssMath::Sum(vec![
                LayoutCssMath::Percentage(-0.2),
                LayoutCssMath::LengthPx(20.0),
            ]),
            true,
        ),
        (
            {
                let mut grid = base_grid();
                grid.columns = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
                grid.rows = vec![calc_minimum_expression(ComputedCssMath::Sum(vec![
                    ComputedCssMath::Percentage(-0.2),
                    ComputedCssMath::LengthPx(20.0),
                ]))];
                grid
            },
            LayoutCssMathProperty::GridTemplateRows,
            LayoutCssMath::Sum(vec![
                LayoutCssMath::Percentage(-0.2),
                LayoutCssMath::LengthPx(20.0),
            ]),
            false,
        ),
    ];

    for (grid, property, expression, is_column) in cases {
        assert!(candidate(&grid), "subtraction candidate: {grid:?}");
        let node = NodeId::new(11_422).unwrap();
        let mut math = super::CssMathProjector::default();
        let projected = project_grid_layout_with_math(
            node,
            &grid,
            ComputedStyleProfile::RuntimeRootHtmlTextPaintV1,
            &mut math,
        )
        .expect("exact minmax subtraction should project");
        let expected_track = GridTrackSize::MinMax {
            min: GridTrackMinSizingFunction::Calc(LayoutCalcId(0)),
            max: GridTrackMaxSizingFunction::MaxContent,
        };
        assert_eq!(
            if is_column {
                projected.columns.as_slice()
            } else {
                projected.rows.as_slice()
            },
            [expected_track]
        );
        assert_eq!(
            math.into_values(),
            [LayoutCssMathValue {
                id: LayoutCalcId(0),
                node_id: node,
                property,
                expression,
            }]
        );
    }
}

#[test]
fn rejects_subtraction_constants_outside_the_axis_profile() {
    for (is_column, expression) in [
        (
            true,
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(2.0),
                ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(2.0))),
            ]),
        ),
        (
            false,
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(2.0),
                ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(4.0))),
            ]),
        ),
        (
            true,
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(-0.2),
                ComputedCssMath::LengthPx(21.0),
            ]),
        ),
        (
            false,
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(-0.21),
                ComputedCssMath::LengthPx(20.0),
            ]),
        ),
    ] {
        let mut grid = base_grid();
        if is_column {
            grid.columns = vec![calc_minimum_expression(expression)];
            grid.rows = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
        } else {
            grid.columns = vec![ComputedCssGridTrackSize::LengthPx(10.0)];
            grid.rows = vec![calc_minimum_expression(expression)];
        }
        assert!(has_calc_minimum_tracks(&grid));
        assert!(
            !candidate(&grid),
            "neighboring subtraction accepted: {grid:?}"
        );
        assert!(
            project_grid_layout_with_math(
                NodeId::new(11_423).unwrap(),
                &grid,
                ComputedStyleProfile::RuntimeRootHtmlTextPaintV1,
                &mut super::CssMathProjector::default(),
            )
            .is_err()
        );
    }
}
