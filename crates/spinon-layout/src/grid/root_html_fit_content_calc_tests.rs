use std::collections::BTreeMap;

use super::*;
use crate::LayoutCssMath;
use crate::grid::root_html_column;

fn node() -> NodeId {
    NodeId::new(31_401).unwrap()
}

fn calc_track(id: u32) -> GridTrackSize {
    GridTrackSize::FitContent(GridTrackLengthPercentage::Calc(LayoutCalcId(id)))
}

fn supported_value(id: u32, node: NodeId, property: LayoutCssMathProperty) -> LayoutCssMathValue {
    LayoutCssMathValue {
        id: LayoutCalcId(id),
        node_id: node,
        property,
        expression: LayoutCssMath::Sum(vec![
            LayoutCssMath::Percentage(0.5),
            LayoutCssMath::LengthPx(4.0),
        ]),
    }
}

fn supported_subtraction_value(
    id: u32,
    node: NodeId,
    property: LayoutCssMathProperty,
) -> LayoutCssMathValue {
    LayoutCssMathValue {
        expression: LayoutCssMath::Sum(vec![
            LayoutCssMath::Percentage(0.5),
            LayoutCssMath::Negate(Box::new(LayoutCssMath::LengthPx(4.0))),
        ]),
        ..supported_value(id, node, property)
    }
}

fn supported_length_minus_percentage_value(
    id: u32,
    node: NodeId,
    property: LayoutCssMathProperty,
) -> LayoutCssMathValue {
    LayoutCssMathValue {
        expression: LayoutCssMath::Sum(vec![
            LayoutCssMath::Percentage(-0.2),
            LayoutCssMath::LengthPx(20.0),
        ]),
        ..supported_value(id, node, property)
    }
}

#[test]
fn validates_fit_content_calc_for_each_grid_axis_and_rejects_wrong_shapes() {
    let columns = [calc_track(1)];
    let rows = [calc_track(2)];
    let values = [
        supported_value(1, node(), LayoutCssMathProperty::GridTemplateColumns),
        supported_subtraction_value(2, node(), LayoutCssMathProperty::GridTemplateRows),
    ];
    let css_math = root_html_column::index_css_math(&values).unwrap();

    validate_tracks(node(), &columns, &rows, &css_math)
        .expect("calc tracks must match their axes and use an allowed length-percentage sum");

    let invalid = LayoutCssMathValue {
        expression: LayoutCssMath::Sum(vec![
            LayoutCssMath::LengthPx(1.0),
            LayoutCssMath::LengthPx(2.0),
        ]),
        ..supported_value(1, node(), LayoutCssMathProperty::GridTemplateColumns)
    };
    let invalid_values = [invalid];
    let invalid_math = root_html_column::index_css_math(&invalid_values).unwrap();
    assert!(matches!(
        validate_tracks(node(), &columns, &[], &invalid_math),
        Err(LayoutError::InvalidGridTrack {
            node: error_node,
            property: "grid-template-columns",
        }) if error_node == node()
    ));
}

#[test]
fn validates_canonical_length_minus_percentage_for_each_grid_axis() {
    for (id, track, property) in [
        (1, calc_track(1), LayoutCssMathProperty::GridTemplateColumns),
        (2, calc_track(2), LayoutCssMathProperty::GridTemplateRows),
    ] {
        let (columns, rows) = if property == LayoutCssMathProperty::GridTemplateColumns {
            (vec![track], Vec::new())
        } else {
            (Vec::new(), vec![track])
        };
        let value = supported_length_minus_percentage_value(id, node(), property);
        let values = [value];
        let css_math = root_html_column::index_css_math(&values).unwrap();
        validate_tracks(node(), &columns, &rows, &css_math)
            .expect("canonical px minus percentage AST must be admitted on its owner axis");
    }
}

#[test]
fn rejects_missing_owner_and_axis_mismatched_fit_content_calc_bindings() {
    let columns = [calc_track(1)];
    assert!(matches!(
        validate_tracks(node(), &columns, &[], &BTreeMap::new()),
        Err(LayoutError::MissingCssMath {
            node: error_node,
            property: "grid-template-columns",
            id: LayoutCalcId(1),
        }) if error_node == node()
    ));

    let wrong_owner = supported_value(
        1,
        NodeId::new(31_402).unwrap(),
        LayoutCssMathProperty::GridTemplateColumns,
    );
    let wrong_owner_values = [wrong_owner];
    let wrong_owner_math = root_html_column::index_css_math(&wrong_owner_values).unwrap();
    assert!(matches!(
        validate_tracks(node(), &columns, &[], &wrong_owner_math),
        Err(LayoutError::CssMathBindingMismatch {
            node: error_node,
            property: "grid-template-columns",
            id: LayoutCalcId(1),
        }) if error_node == node()
    ));

    let wrong_axis = supported_value(1, node(), LayoutCssMathProperty::GridTemplateRows);
    let wrong_axis_values = [wrong_axis];
    let wrong_axis_math = root_html_column::index_css_math(&wrong_axis_values).unwrap();
    assert!(matches!(
        validate_tracks(node(), &columns, &[], &wrong_axis_math),
        Err(LayoutError::CssMathBindingMismatch {
            node: error_node,
            property: "grid-template-columns",
            id: LayoutCalcId(1),
        }) if error_node == node()
    ));
}

#[test]
fn fit_content_calc_detection_does_not_match_other_track_kinds() {
    assert!(has_calc_tracks(&[calc_track(1)], &[]));
    assert!(!has_calc_tracks(
        &[GridTrackSize::Calc(LayoutCalcId(1))],
        &[GridTrackSize::LengthPx(20.0)]
    ));
}

#[test]
fn rejects_negative_nested_nonfinite_and_extra_calc_terms() {
    let columns = [calc_track(1)];
    for expression in [
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Percentage(0.5),
            crate::LayoutCssMath::LengthPx(-1.0),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Negate(Box::new(crate::LayoutCssMath::LengthPx(1.0))),
            crate::LayoutCssMath::Percentage(0.5),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Percentage(0.5),
            crate::LayoutCssMath::Negate(Box::new(crate::LayoutCssMath::LengthPx(-1.0))),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Percentage(0.5),
            crate::LayoutCssMath::Negate(Box::new(crate::LayoutCssMath::Percentage(0.1))),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Percentage(0.5),
            crate::LayoutCssMath::Negate(Box::new(crate::LayoutCssMath::LengthPx(f32::INFINITY))),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Percentage(0.5),
            crate::LayoutCssMath::Negate(Box::new(crate::LayoutCssMath::Negate(Box::new(
                crate::LayoutCssMath::LengthPx(1.0),
            )))),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::LengthPx(1.0),
            crate::LayoutCssMath::Percentage(-0.5),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Percentage(f32::NEG_INFINITY),
            crate::LayoutCssMath::LengthPx(1.0),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Percentage(-0.5),
            crate::LayoutCssMath::LengthPx(f32::NAN),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Percentage(0.5),
            crate::LayoutCssMath::LengthPx(f32::NAN),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Percentage(0.5),
            crate::LayoutCssMath::LengthPx(f32::INFINITY),
        ]),
        crate::LayoutCssMath::Sum(vec![
            crate::LayoutCssMath::Percentage(0.5),
            crate::LayoutCssMath::LengthPx(1.0),
            crate::LayoutCssMath::Number(1.0),
        ]),
    ] {
        let values = [LayoutCssMathValue {
            expression,
            ..supported_value(1, node(), LayoutCssMathProperty::GridTemplateColumns)
        }];
        let css_math = root_html_column::index_css_math(&values).unwrap();
        assert!(matches!(
            validate_tracks(node(), &columns, &[], &css_math),
            Err(LayoutError::InvalidGridTrack { node: error_node, .. }) if error_node == node()
        ));
    }
}

#[test]
fn intrinsic_calc_admission_requires_one_fit_content_column_and_one_auto_row() {
    let mut container = GridContainerInput {
        columns: vec![calc_track(1)],
        rows: vec![GridTrackSize::Auto],
        placement_mode: crate::GridPlacementMode::RootHtmlIntrinsicTrackSizingV1,
        ..GridContainerInput::default()
    };
    assert!(is_intrinsic_column_auto_row_shape(&container));

    container.columns.push(GridTrackSize::LengthPx(10.0));
    assert!(!is_intrinsic_column_auto_row_shape(&container));
    container.columns = vec![calc_track(1)];
    container.rows = vec![GridTrackSize::LengthPx(20.0)];
    assert!(!is_intrinsic_column_auto_row_shape(&container));
    container.rows = vec![GridTrackSize::Auto];
    container.auto_flow = crate::GridAutoFlow::RowDense;
    assert!(!is_intrinsic_column_auto_row_shape(&container));
    container.auto_flow = crate::GridAutoFlow::Row;
    container.rows_line_names = vec![vec!["named".to_owned()]];
    assert!(!is_intrinsic_column_auto_row_shape(&container));
}

#[test]
fn fixed_opposite_axis_admission_requires_one_calc_track_and_one_fixed_track() {
    let mut container = GridContainerInput {
        columns: vec![calc_track(1)],
        rows: vec![GridTrackSize::LengthPx(20.0)],
        placement_mode: crate::GridPlacementMode::RootHtmlFitContentV1,
        ..GridContainerInput::default()
    };
    assert!(is_fixed_opposite_axis_shape(&container));

    for value in [24.0, 37.0] {
        container.rows = vec![GridTrackSize::LengthPx(value)];
        assert!(
            !is_fixed_opposite_axis_shape(&container),
            "unmeasured fixed opposite-axis track {value}px must be rejected"
        );
    }

    container.columns = vec![GridTrackSize::LengthPx(20.0)];
    container.rows = vec![calc_track(2)];
    assert!(is_fixed_opposite_axis_shape(&container));

    for value in [24.0, 37.0] {
        container.columns = vec![GridTrackSize::LengthPx(value)];
        assert!(
            !is_fixed_opposite_axis_shape(&container),
            "unmeasured fixed opposite-axis track {value}px must be rejected"
        );
    }

    container.columns = vec![GridTrackSize::LengthPx(20.0)];
    container.rows.push(GridTrackSize::LengthPx(10.0));
    assert!(!is_fixed_opposite_axis_shape(&container));
    container.rows = vec![calc_track(2)];
    container.columns_auto_repeat = Some(crate::GridAutoRepeat {
        mode: crate::GridAutoRepeatMode::AutoFill,
        start: 0,
        end: 1,
        line_names: Vec::new(),
    });
    assert!(!is_fixed_opposite_axis_shape(&container));
}

fn supported_root_style() -> crate::LayoutStyle {
    crate::LayoutStyle {
        display: crate::LayoutDisplay::Grid,
        box_sizing: crate::LayoutBoxSizing::ContentBox,
        width: crate::LayoutDimension::MaxContent,
        height: crate::LayoutDimension::Fixed(20.0),
        align_content: Some(crate::LayoutAlignContent::Position {
            position: crate::ContentAlignmentPosition::Start,
            safety: None,
        }),
        justify_content: crate::LayoutJustifyContent::Position {
            position: crate::JustifyContentPosition::Start,
            safety: None,
        },
        ..crate::LayoutStyle::default()
    }
}

#[test]
fn root_html_calc_profile_accepts_only_unqualified_start_container_alignment() {
    let container = GridContainerInput::default();
    let style = supported_root_style();
    assert!(root_style_is_supported(style, &container, true));

    for align_content in [
        crate::LayoutAlignContent::Normal,
        crate::LayoutAlignContent::FlexStart,
        crate::LayoutAlignContent::Stretch,
        crate::LayoutAlignContent::Position {
            position: crate::ContentAlignmentPosition::Start,
            safety: Some(crate::AlignmentSafety::Safe),
        },
    ] {
        let invalid = crate::LayoutStyle {
            align_content: Some(align_content),
            ..style
        };
        assert!(
            !root_style_is_supported(invalid, &container, true),
            "unexpectedly admitted align-content {align_content:?}"
        );
    }

    for justify_content in [
        crate::LayoutJustifyContent::Normal,
        crate::LayoutJustifyContent::FlexStart,
        crate::LayoutJustifyContent::SpaceBetween,
        crate::LayoutJustifyContent::Position {
            position: crate::JustifyContentPosition::Start,
            safety: Some(crate::AlignmentSafety::Safe),
        },
    ] {
        let invalid = crate::LayoutStyle {
            justify_content,
            ..style
        };
        assert!(
            !root_style_is_supported(invalid, &container, true),
            "unexpectedly admitted justify-content {justify_content:?}"
        );
    }
}

#[test]
fn root_html_calc_profile_rejects_grid_item_self_alignment_and_order() {
    let supported = crate::LayoutStyle {
        display: crate::LayoutDisplay::Block,
        min_width: crate::LayoutDimension::Fixed(0.0),
        min_height: crate::LayoutDimension::Fixed(0.0),
        ..crate::LayoutStyle::default()
    };
    assert!(item_style_is_supported(supported));

    for invalid in [
        crate::LayoutStyle {
            align_self: crate::LayoutAlignSelf::Normal,
            ..supported
        },
        crate::LayoutStyle {
            align_self: crate::LayoutAlignSelf::Position {
                position: crate::ItemAlignmentPosition::Start,
                safety: None,
            },
            ..supported
        },
        crate::LayoutStyle {
            justify_self: crate::LayoutAlignSelf::Normal,
            ..supported
        },
        crate::LayoutStyle {
            justify_self: crate::LayoutAlignSelf::Position {
                position: crate::ItemAlignmentPosition::Start,
                safety: None,
            },
            ..supported
        },
        crate::LayoutStyle {
            order: 1,
            ..supported
        },
        crate::LayoutStyle {
            order: -1,
            ..supported
        },
    ] {
        assert!(!item_style_is_supported(invalid));
    }
}

#[test]
fn root_html_calc_profile_rejects_content_constraints_and_nonstatic_positioning() {
    let supported_content = crate::LayoutStyle {
        display: crate::LayoutDisplay::Block,
        width: crate::LayoutDimension::Fixed(50.0),
        height: crate::LayoutDimension::Fixed(20.0),
        ..crate::LayoutStyle::default()
    };
    assert!(content_style_is_supported(supported_content, 50.0, 20.0));

    for invalid in [
        crate::LayoutStyle {
            min_width: crate::LayoutDimension::Fixed(60.0),
            ..supported_content
        },
        crate::LayoutStyle {
            max_width: crate::LayoutDimension::Fixed(40.0),
            ..supported_content
        },
        crate::LayoutStyle {
            min_height: crate::LayoutDimension::Fixed(30.0),
            ..supported_content
        },
        crate::LayoutStyle {
            max_height: crate::LayoutDimension::Fixed(10.0),
            ..supported_content
        },
        crate::LayoutStyle {
            aspect_ratio: Some(1.0),
            ..supported_content
        },
    ] {
        assert!(!content_style_is_supported(invalid, 50.0, 20.0));
    }

    assert!(positioning_is_supported(None));
    assert!(positioning_is_supported(Some(
        &crate::LayoutPositioning::default()
    )));
    assert!(!positioning_is_supported(Some(&crate::LayoutPositioning {
        position: crate::LayoutPosition::Relative,
        ..crate::LayoutPositioning::default()
    })));
    assert!(!positioning_is_supported(Some(&crate::LayoutPositioning {
        position: crate::LayoutPosition::Static,
        inset: crate::LayoutEdges {
            top: crate::LayoutLengthPercentage::LengthPx(1.0),
            ..crate::LayoutEdges::default()
        },
    })));
}
