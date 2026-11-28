#[path = "three_fit_sibling/layout_case.rs"]
mod layout_case;

use crate::{
    GridAutoRows, GridPlacementInput, GridTrackLengthPercentage, GridTrackSize, LayoutDimension,
    LayoutDisplay, TextLayoutEngine,
};
use layout_case::{
    CHROME_ORACLE_SAMPLE_INDEX, EXPECTED_ROW_UNITS, HiddenChildPosition, MinimumProfile,
    assert_seven_row_trace, assert_spanning_auto_minimum_trace,
    generic_counterfactual_distribution, id, layout_case,
};

#[test]
fn three_fit_mixed_minimum_replay_matches_chrome_sample_76_and_ignores_hidden_controls() {
    let text_engine = TextLayoutEngine::new_for_runtime();
    let mixed = layout_case(
        MinimumProfile::ChromeMaskTwelve,
        HiddenChildPosition::None,
        &text_engine,
    );
    let (index, raw_rows, content) = assert_seven_row_trace(&mixed);
    assert_spanning_auto_minimum_trace(&mixed);

    let control = id(2);
    let control_node = mixed
        .input
        .nodes()
        .iter()
        .find(|node| node.id == control)
        .expect("first visible empty control exists");
    assert!(control_node.children.is_empty());
    assert_eq!(control_node.style.min_height, LayoutDimension::Fixed(0.0));
    assert_eq!(
        mixed.input.grid_items[&control].row_start,
        GridPlacementInput::Line(1)
    );
    assert_eq!(
        mixed.input.grid_items[&control].row_end,
        GridPlacementInput::Line(2)
    );
    assert_eq!(
        super::visible_span_minimum_mode(&mixed.input, mixed.grid, &index),
        Some(super::VisibleSpanMinimumMode::Mixed),
        "Chrome sample 76 has zero-minimum and auto-minimum span items"
    );
    assert!(super::has_mixed_span_minimum_modes(
        &mixed.input,
        mixed.grid,
        &index
    ));
    let GridAutoRows::TrackList(tracks) = &mixed.container.auto_rows else {
        panic!("the oracle scene uses an authored auto-row track list");
    };
    assert_eq!(
        tracks
            .iter()
            .filter(|track| matches!(track, GridTrackSize::FitContent(_)))
            .count(),
        3,
        "sampleIndex 76 is a three-fit sibling profile"
    );
    assert_eq!(
        tracks.as_slice(),
        [
            GridTrackSize::FitContent(GridTrackLengthPercentage::LengthPx(0.0)),
            GridTrackSize::FitContent(GridTrackLengthPercentage::LengthPx(10.0)),
            GridTrackSize::FitContent(GridTrackLengthPercentage::Percentage(0.2)),
            GridTrackSize::MinContent,
            GridTrackSize::MaxContent,
            GridTrackSize::Auto,
        ],
        "sampleIndex 76 retains its exact ordered auto-row track list"
    );
    for (name, expected_min_height) in [
        ("A", LayoutDimension::Fixed(0.0)),
        ("B", LayoutDimension::Fixed(0.0)),
        ("C", LayoutDimension::Auto),
        ("D", LayoutDimension::Auto),
    ] {
        let item = mixed
            .input
            .nodes()
            .iter()
            .find(|node| node.id == layout_case::item_node_id(name))
            .expect("sample item exists");
        assert_eq!(
            item.style.min_height, expected_min_height,
            "sampleIndex 76 mask12 minimum belongs to item {name}"
        );
    }

    let actual = super::blink_layout_unit_distribute_rows(
        &mixed.input,
        &index,
        &mixed.container,
        &mixed.output,
        mixed.grid,
        content,
        &raw_rows,
    )
    .expect("the three-fit mixed-minimum trace is rounded");
    assert_eq!(
        actual, EXPECTED_ROW_UNITS,
        "Chrome 157 runtime-matrix-6912.ndjson.gz sampleIndex {CHROME_ORACLE_SAMPLE_INDEX}: [10, 0, 10, 30, 13.3281, 13.3438, 13.3438] CSS px; serialized fractional rows are [853, 854, 854]/64"
    );
    let generic_counterfactual = generic_counterfactual_distribution(&mixed, content)
        .expect("generic mixed-minimum distribution is available for counterfactual comparison");
    assert_eq!(
        generic_counterfactual.len(),
        actual.len(),
        "same-trace generic counterfactual has the same seven used rows"
    );
    assert_eq!(
        actual.iter().sum::<i64>(),
        generic_counterfactual.iter().sum::<i64>() + 1,
        "sampleIndex 76 mixed replay uses one more LayoutUnit than generic residual distribution"
    );
    assert_ne!(
        actual, generic_counterfactual,
        "sampleIndex 76 distinguishes the mixed-minimum replay from generic residual distribution"
    );

    for hidden_position in [
        HiddenChildPosition::None,
        HiddenChildPosition::BeforeControl,
        HiddenChildPosition::AfterControl,
    ] {
        let all_auto = layout_case(MinimumProfile::AllAuto, hidden_position, &text_engine);
        let (index, raw_rows, content) = assert_seven_row_trace(&all_auto);
        assert_spanning_auto_minimum_trace(&all_auto);
        let grid_children = all_auto
            .input
            .nodes()
            .iter()
            .find(|node| node.id == all_auto.grid)
            .expect("Grid input node exists")
            .children
            .as_slice();
        match hidden_position {
            HiddenChildPosition::None => assert_eq!(grid_children[0], control),
            HiddenChildPosition::BeforeControl => {
                assert_eq!(&grid_children[..2], &[id(3), control]);
            }
            HiddenChildPosition::AfterControl => {
                assert_eq!(&grid_children[..2], &[control, id(3)]);
            }
        }
        assert_eq!(
            super::visible_span_minimum_mode(&all_auto.input, all_auto.grid, &index),
            Some(super::VisibleSpanMinimumMode::Auto),
            "only later visible spans are auto; the explicit control is excluded"
        );
        assert!(
            !super::has_mixed_span_minimum_modes(&all_auto.input, all_auto.grid, &index),
            "all-auto later spans must not be misclassified as mixed"
        );
        if !matches!(hidden_position, HiddenChildPosition::None) {
            let hidden = all_auto
                .input
                .nodes()
                .iter()
                .find(|node| node.id == id(3))
                .expect("hidden child is present in the requested position");
            assert_eq!(hidden.style.display, LayoutDisplay::None);
            assert_eq!(hidden.style.min_height, LayoutDimension::Fixed(0.0));
        }
        let actual = super::blink_layout_unit_distribute_rows(
            &all_auto.input,
            &index,
            &all_auto.container,
            &all_auto.output,
            all_auto.grid,
            content,
            &raw_rows,
        )
        .expect("all-auto three-fit generic distribution trace is rounded");
        assert_eq!(
            Some(actual),
            generic_counterfactual_distribution(&all_auto, content),
            "the mixed replay stays disabled for all-auto spans and hidden zero-minimum children"
        );
    }
}
