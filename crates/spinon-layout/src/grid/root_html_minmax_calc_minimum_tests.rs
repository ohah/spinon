use super::*;

fn node() -> NodeId {
    NodeId::new(31_420).unwrap()
}

fn column_container(id: u32) -> GridContainerInput {
    GridContainerInput {
        columns: vec![GridTrackSize::MinMax {
            min: GridTrackMinSizingFunction::Calc(LayoutCalcId(id)),
            max: GridTrackMaxSizingFunction::MaxContent,
        }],
        rows: vec![GridTrackSize::LengthPx(10.0)],
        placement_mode: crate::GridPlacementMode::RootHtmlIntrinsicTrackSizingV1,
        ..GridContainerInput::default()
    }
}

fn row_container(id: u32) -> GridContainerInput {
    GridContainerInput {
        columns: vec![GridTrackSize::LengthPx(10.0)],
        rows: vec![GridTrackSize::MinMax {
            min: GridTrackMinSizingFunction::Calc(LayoutCalcId(id)),
            max: GridTrackMaxSizingFunction::MaxContent,
        }],
        placement_mode: crate::GridPlacementMode::RootHtmlIntrinsicTrackSizingV1,
        ..GridContainerInput::default()
    }
}

fn value(
    id: u32,
    node: NodeId,
    property: LayoutCssMathProperty,
    length: f32,
) -> LayoutCssMathValue {
    LayoutCssMathValue {
        id: LayoutCalcId(id),
        node_id: node,
        property,
        expression: LayoutCssMath::Sum(vec![
            LayoutCssMath::Percentage(2.0),
            LayoutCssMath::LengthPx(length),
        ]),
    }
}

fn value_with_expression(
    id: u32,
    node: NodeId,
    property: LayoutCssMathProperty,
    expression: LayoutCssMath,
) -> LayoutCssMathValue {
    LayoutCssMathValue {
        id: LayoutCalcId(id),
        node_id: node,
        property,
        expression,
    }
}

#[test]
fn admits_only_the_exact_single_calc_minimum_shape_per_axis() {
    let column = column_container(1);
    let row = row_container(2);
    assert!(is_supported_shape(&column));
    assert!(is_supported_shape(&row));
    assert!(has_calc_minimum_tracks(&column.columns, &column.rows));
    assert!(has_calc_minimum_tracks(&row.columns, &row.rows));
    assert!(is_calc_minimum_track(&column.columns[0]));

    let mut extra_track = column.clone();
    extra_track.columns.push(GridTrackSize::LengthPx(1.0));
    assert!(!is_supported_shape(&extra_track));

    let mut wrong_max = column.clone();
    wrong_max.columns[0] = GridTrackSize::MinMax {
        min: GridTrackMinSizingFunction::Calc(LayoutCalcId(1)),
        max: GridTrackMaxSizingFunction::Calc(LayoutCalcId(2)),
    };
    assert!(!is_supported_shape(&wrong_max));

    let mut implicit = column.clone();
    implicit.auto_rows = GridAutoRows::LengthPx(10.0);
    assert!(!is_supported_shape(&implicit));

    let mut named_line = column.clone();
    named_line.columns_line_names = vec![vec!["start".to_owned()], Vec::new()];
    assert!(!is_supported_shape(&named_line));
}

#[test]
fn validates_calc_owner_axis_and_exact_expression() {
    let column = column_container(1);
    let row = row_container(2);
    let values = [
        value(1, node(), LayoutCssMathProperty::GridTemplateColumns, 4.0),
        value(2, node(), LayoutCssMathProperty::GridTemplateRows, 2.0),
    ];
    let css_math = crate::grid::root_html_column::index_css_math(&values).unwrap();
    validate_tracks(node(), &column.columns, &column.rows, &css_math).unwrap();
    validate_tracks(node(), &row.columns, &row.rows, &css_math).unwrap();

    assert!(matches!(
        validate_tracks(node(), &column.columns, &column.rows, &BTreeMap::new()),
        Err(LayoutError::MissingCssMath {
            property: "grid-template-columns",
            id: LayoutCalcId(1),
            ..
        })
    ));

    let wrong_owner = [value(
        1,
        NodeId::new(31_421).unwrap(),
        LayoutCssMathProperty::GridTemplateColumns,
        4.0,
    )];
    let wrong_owner = crate::grid::root_html_column::index_css_math(&wrong_owner).unwrap();
    assert!(matches!(
        validate_tracks(node(), &column.columns, &column.rows, &wrong_owner),
        Err(LayoutError::CssMathBindingMismatch { .. })
    ));

    let wrong_axis = [value(
        1,
        node(),
        LayoutCssMathProperty::GridTemplateRows,
        4.0,
    )];
    let wrong_axis = crate::grid::root_html_column::index_css_math(&wrong_axis).unwrap();
    assert!(matches!(
        validate_tracks(node(), &column.columns, &column.rows, &wrong_axis),
        Err(LayoutError::CssMathBindingMismatch { .. })
    ));

    let wrong_value = [value(
        1,
        node(),
        LayoutCssMathProperty::GridTemplateColumns,
        5.0,
    )];
    let wrong_value = crate::grid::root_html_column::index_css_math(&wrong_value).unwrap();
    assert!(matches!(
        validate_tracks(node(), &column.columns, &column.rows, &wrong_value),
        Err(LayoutError::InvalidGridTrack { .. })
    ));
}

#[test]
fn validates_subtraction_owners_and_resolves_each_expression_at_ten_px() {
    let column = column_container(3);
    let row = row_container(4);
    let column_percent_minus_length = LayoutCssMath::Sum(vec![
        LayoutCssMath::Percentage(2.0),
        LayoutCssMath::Negate(Box::new(LayoutCssMath::LengthPx(4.0))),
    ]);
    let row_percent_minus_length = LayoutCssMath::Sum(vec![
        LayoutCssMath::Percentage(2.0),
        LayoutCssMath::Negate(Box::new(LayoutCssMath::LengthPx(2.0))),
    ]);
    let length_minus_percentage = LayoutCssMath::Sum(vec![
        LayoutCssMath::Percentage(-0.2),
        LayoutCssMath::LengthPx(20.0),
    ]);
    assert_eq!(
        column_percent_minus_length.resolve(10.0, LayoutCssMathProperty::GridTemplateColumns),
        Ok(16.0)
    );
    assert_eq!(
        row_percent_minus_length.resolve(10.0, LayoutCssMathProperty::GridTemplateRows),
        Ok(18.0)
    );
    assert_eq!(
        length_minus_percentage.resolve(10.0, LayoutCssMathProperty::GridTemplateColumns),
        Ok(18.0)
    );
    assert_eq!(
        length_minus_percentage.resolve(10.0, LayoutCssMathProperty::GridTemplateRows),
        Ok(18.0)
    );

    let values = [
        value_with_expression(
            3,
            node(),
            LayoutCssMathProperty::GridTemplateColumns,
            column_percent_minus_length,
        ),
        value_with_expression(
            4,
            node(),
            LayoutCssMathProperty::GridTemplateRows,
            row_percent_minus_length,
        ),
    ];
    let css_math = crate::grid::root_html_column::index_css_math(&values).unwrap();
    validate_tracks(node(), &column.columns, &column.rows, &css_math).unwrap();
    validate_tracks(node(), &row.columns, &row.rows, &css_math).unwrap();

    for (is_column, expression) in [
        (
            true,
            LayoutCssMath::Sum(vec![
                LayoutCssMath::Percentage(2.0),
                LayoutCssMath::Negate(Box::new(LayoutCssMath::LengthPx(2.0))),
            ]),
        ),
        (
            false,
            LayoutCssMath::Sum(vec![
                LayoutCssMath::Percentage(-0.21),
                LayoutCssMath::LengthPx(20.0),
            ]),
        ),
    ] {
        let (container, id, property) = if is_column {
            (&column, 3, LayoutCssMathProperty::GridTemplateColumns)
        } else {
            (&row, 4, LayoutCssMathProperty::GridTemplateRows)
        };
        let wrong = [value_with_expression(id, node(), property, expression)];
        let wrong = crate::grid::root_html_column::index_css_math(&wrong).unwrap();
        assert!(matches!(
            validate_tracks(node(), &container.columns, &container.rows, &wrong),
            Err(LayoutError::InvalidGridTrack { .. })
        ));
    }
}

#[test]
fn only_calc_axis_may_use_max_content_dimension_and_fixture_margin() {
    let column = column_container(1);
    let row = row_container(2);
    let column_style = crate::LayoutStyle {
        width: crate::LayoutDimension::MaxContent,
        ..crate::LayoutStyle::default()
    };
    let row_style = crate::LayoutStyle {
        height: crate::LayoutDimension::MaxContent,
        ..crate::LayoutStyle::default()
    };
    assert!(allows_max_content_width(column_style, &column));
    assert!(!allows_max_content_height(column_style, &column));
    assert!(allows_max_content_height(row_style, &row));
    assert!(!allows_max_content_width(row_style, &row));

    assert!(has_supported_margin(crate::LayoutEdges {
        top: crate::LayoutLengthPercentage::ZERO,
        right: crate::LayoutLengthPercentage::ZERO,
        bottom: crate::LayoutLengthPercentage::LengthPx(8.0),
        left: crate::LayoutLengthPercentage::ZERO,
    }));
    assert!(!has_supported_margin(crate::LayoutEdges::default()));
}
