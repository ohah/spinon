use super::*;
use crate::{LayoutCalcId, LayoutCssMath};

#[test]
fn alignment_gap_rejects_invalid_units_and_unrepresentable_total_extent() {
    use LayoutLengthPercentage::{Auto, LengthPx, Percentage};

    let node = spinon_core::NodeId::new(1).unwrap();
    let check = |tracks: &[GridTrackSize], gap| {
        validate_alignment_gap(
            node,
            LayoutCssMathProperty::RowGap,
            "grid-template-rows",
            tracks,
            gap,
            &Default::default(),
        )
    };
    let tracks = [GridTrackSize::LengthPx(30.); 3];
    for gap in [
        Auto,
        Percentage(0.1),
        LengthPx(-1.),
        LengthPx(f32::NAN),
        LengthPx(f32::INFINITY),
        LengthPx(f32::MAX),
    ] {
        assert_eq!(
            check(&tracks, gap),
            Err(LayoutError::InvalidGridTrack {
                node,
                property: "row-gap"
            })
        );
    }
    let huge = [GridTrackSize::LengthPx(f32::MAX / 2.); 2];
    assert_eq!(
        check(&huge, LengthPx(f32::MAX / 2.)),
        Err(LayoutError::InvalidGridTrack {
            node,
            property: "grid-template-rows"
        })
    );
    assert_eq!(check(&tracks[..1], LengthPx(f32::MAX)), Ok(()));
    assert_eq!(check(&tracks, LengthPx(0.)), Ok(()));
    assert_eq!(check(&tracks, LengthPx(2.5)), Ok(()));
}

#[test]
fn alignment_math_requires_the_matching_length_expression() {
    let node = spinon_core::NodeId::new(1).unwrap();
    let property = LayoutCssMathProperty::ColumnGap;
    let id = LayoutCalcId(7);
    let mut value = LayoutCssMathValue {
        id,
        node_id: node,
        property,
        expression: LayoutCssMath::LengthPx(12.0),
    };
    let check = |values: &[LayoutCssMathValue]| {
        let index = super::super::root_html_column::index_css_math(values)?;
        validate_alignment_gap(
            node,
            property,
            "grid-template-columns",
            &[GridTrackSize::LengthPx(10.); 2],
            LayoutLengthPercentage::Calc(id),
            &index,
        )
    };
    let single = |v: &LayoutCssMathValue| check(std::slice::from_ref(v));
    assert_eq!(single(&value), Ok(()));
    assert_eq!(
        check(&[value.clone(), value.clone()]),
        Err(LayoutError::DuplicateCssMathId)
    );
    assert_eq!(
        check(&[]),
        Err(LayoutError::MissingCssMath {
            node,
            property: "column-gap",
            id
        })
    );
    let mismatch = || {
        Err(LayoutError::CssMathBindingMismatch {
            node,
            property: "column-gap",
            id,
        })
    };
    value.node_id = spinon_core::NodeId::new(2).unwrap();
    assert_eq!(single(&value), mismatch());
    value.node_id = node;
    value.property = LayoutCssMathProperty::RowGap;
    assert_eq!(single(&value), mismatch());
    value.property = property;
    for percent in [0.0, 0.5] {
        value.expression = LayoutCssMath::Sum(vec![
            LayoutCssMath::LengthPx(1.0),
            LayoutCssMath::Percentage(percent),
        ]);
        assert_eq!(
            single(&value),
            Err(LayoutError::InvalidGridTrack {
                node,
                property: "column-gap"
            })
        );
    }
    value.expression = LayoutCssMath::Number(10.0);
    assert!(matches!(
        single(&value),
        Err(LayoutError::InvalidCssMath {
            property: "column-gap",
            ..
        })
    ));
}

#[test]
fn pure_length_math_gap_does_not_need_a_definite_axis_size() {
    let node = spinon_core::NodeId::new(1).unwrap();
    let math = LayoutCssMathValue {
        id: LayoutCalcId(1),
        node_id: node,
        property: LayoutCssMathProperty::RowGap,
        expression: LayoutCssMath::Sum(vec![
            LayoutCssMath::LengthPx(5.0),
            LayoutCssMath::LengthPx(7.0),
        ]),
    };

    let gap = resolve_root_html_gap_px(
        node,
        "row-gap",
        LayoutLengthPercentage::Calc(math.id),
        LayoutStyle::default(),
        &[math],
    );

    assert_eq!(gap, Ok(12.0));
}

#[test]
fn percentage_math_gap_requires_a_definite_axis_size() {
    let node = spinon_core::NodeId::new(1).unwrap();
    let math = LayoutCssMathValue {
        id: LayoutCalcId(1),
        node_id: node,
        property: LayoutCssMathProperty::RowGap,
        expression: LayoutCssMath::Sum(vec![
            LayoutCssMath::Percentage(0.05),
            LayoutCssMath::LengthPx(2.0),
        ]),
    };

    let gap = resolve_root_html_gap_px(
        node,
        "row-gap",
        LayoutLengthPercentage::Calc(math.id),
        LayoutStyle::default(),
        &[math],
    );

    assert!(matches!(
        gap,
        Err(LayoutError::InvalidGridTrack {
            node: error_node,
            property: "row-gap"
        }) if error_node == node
    ));
}

#[test]
fn math_gap_requires_a_matching_id_node_and_property() {
    let node = spinon_core::NodeId::new(1).unwrap();
    let other_node = spinon_core::NodeId::new(2).unwrap();
    let id = LayoutCalcId(1);
    let missing = resolve_root_html_gap_px(
        node,
        "row-gap",
        LayoutLengthPercentage::Calc(id),
        LayoutStyle::default(),
        &[],
    );
    assert!(matches!(
        missing,
        Err(LayoutError::MissingCssMath {
            node: error_node,
            property: "row-gap",
            id: error_id,
        }) if error_node == node && error_id == id
    ));

    for (owner, property) in [
        (other_node, LayoutCssMathProperty::RowGap),
        (node, LayoutCssMathProperty::ColumnGap),
    ] {
        let math = LayoutCssMathValue {
            id,
            node_id: owner,
            property,
            expression: LayoutCssMath::LengthPx(12.0),
        };
        let mismatch = resolve_root_html_gap_px(
            node,
            "row-gap",
            LayoutLengthPercentage::Calc(id),
            LayoutStyle::default(),
            &[math],
        );
        assert!(matches!(
            mismatch,
            Err(LayoutError::CssMathBindingMismatch {
                node: error_node,
                property: "row-gap",
                id: error_id,
            }) if error_node == node && error_id == id
        ));
    }
}
