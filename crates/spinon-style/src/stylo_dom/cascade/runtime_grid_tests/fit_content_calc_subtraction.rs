use super::*;

#[test]
fn fit_content_calc_subtraction_normalizes_equivalent_terms() {
    for expression in ["calc(50% - 4px)", "calc(-4px + 50%)"] {
        let fixture = fixture(&format!(
            "display:grid;box-sizing:border-box;width:40px;height:20px;grid-template-columns:fit-content({expression});grid-template-rows:20px;margin:0;padding:0"
        ));
        let snapshot = compute_runtime_block_flex_grid_track_sizing_cascade_with_stylesheets(
            &fixture.view,
            &[],
            viewport(),
            Default::default(),
        )
        .unwrap_or_else(|error| panic!("typed fit-content calc {expression}: {error:?}"));
        let grid = snapshot
            .elements
            .iter()
            .find(|style| style.node_id == fixture.root)
            .unwrap()
            .grid_layout
            .as_ref()
            .unwrap();
        let ComputedCssGridTrackSize::FitContent(ComputedCssGridTrackLengthPercentage::Calc(
            ComputedCssMath::Sum(terms),
        )) = &grid.columns[0]
        else {
            panic!(
                "expected typed fit-content calc for {expression}: {:?}",
                grid.columns
            );
        };

        assert_eq!(terms.len(), 2, "{expression}: {terms:?}");
        let is_negated_four_px = |term: &ComputedCssMath| {
            matches!(term, ComputedCssMath::Negate(value)
                if matches!(value.as_ref(), ComputedCssMath::LengthPx(px) if *px == 4.0))
        };
        let has_expected_order = matches!(
            terms.as_slice(),
            [ComputedCssMath::Percentage(percentage), second]
                if *percentage == 0.5 && is_negated_four_px(second)
        );
        assert!(
            has_expected_order,
            "{expression}: unexpected computed term order {terms:?}"
        );
    }
}

#[test]
fn root_html_text_paint_profile_preserves_canonical_fit_content_subtraction() {
    for expression in ["calc(50% - 4px)", "calc(-4px + 50%)"] {
        let fixture = fixture(&format!(
            "display:grid;box-sizing:border-box;width:40px;height:20px;grid-template-columns:fit-content({expression});grid-template-rows:20px;margin:0;padding:0"
        ));
        let snapshot = super::super::compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &fixture.view,
            &[],
            viewport(),
            Default::default(),
        )
        .unwrap_or_else(|error| panic!("typed Root HTML fit-content calc {expression}: {error:?}"));
        let grid = snapshot
            .elements
            .iter()
            .find(|style| style.node_id == fixture.root)
            .unwrap()
            .grid_layout
            .as_ref()
            .unwrap();
        let ComputedCssGridTrackSize::FitContent(ComputedCssGridTrackLengthPercentage::Calc(
            ComputedCssMath::Sum(terms),
        )) = &grid.columns[0]
        else {
            panic!(
                "expected typed Root HTML fit-content calc for {expression}: {:?}",
                grid.columns
            );
        };
        assert!(matches!(
            terms.as_slice(),
            [ComputedCssMath::Percentage(percentage), ComputedCssMath::Negate(length)]
                if *percentage == 0.5
                    && matches!(length.as_ref(), ComputedCssMath::LengthPx(px) if *px == 4.0)
        ));
    }
}

#[test]
fn fit_content_calc_length_minus_percentage_normalizes_equivalent_author_order() {
    for expression in ["calc(20px - 20%)", "calc(-20% + 20px)"] {
        let fixture = fixture(&format!(
            "display:grid;box-sizing:border-box;width:40px;height:20px;grid-template-columns:fit-content({expression});grid-template-rows:20px;margin:0;padding:0"
        ));
        let snapshot = super::super::compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &fixture.view,
            &[],
            viewport(),
            Default::default(),
        )
        .unwrap_or_else(|error| panic!("typed fit-content calc {expression}: {error:?}"));
        let grid = snapshot
            .elements
            .iter()
            .find(|style| style.node_id == fixture.root)
            .unwrap()
            .grid_layout
            .as_ref()
            .unwrap();
        assert_eq!(
            grid.columns,
            [ComputedCssGridTrackSize::FitContent(
                ComputedCssGridTrackLengthPercentage::Calc(ComputedCssMath::Sum(vec![
                    ComputedCssMath::Percentage(-0.2),
                    ComputedCssMath::LengthPx(20.0),
                ]))
            )],
            "{expression} must produce the measured canonical Stylo AST"
        );
    }
}
