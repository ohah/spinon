use super::*;

#[test]
fn parsed_root_html_two_fit_all_auto_keeps_unlisted_direct_cap_pair() {
    let record = sample_record();
    let original_track_list = record["scene"]["trackList"].as_str().unwrap();
    let source =
        super::super::source::source_for_two_fit_mixed_minimum_track_list(original_track_list);
    let source = replace_once(
        &source,
        original_track_list,
        "fit-content(7px) fit-content(31%) min-content min-content max-content auto",
    );
    let source = append_media_rule(
        &source,
        "#grid .item[data-variant=\"0\"] { min-height:auto !important; } #grid .empty { min-height:auto !important; }",
    );
    let (session, initial) = super::super::super::super::run(&source);
    assert_eq!(initial.state, crate::session::RuntimeLayoutState::Ready);

    let mut media = spinon_style::CssMediaEnvironment::MOBILE;
    media.color_scheme = spinon_style::CssColorScheme::Dark;
    session
        .set_root_html_environment(1280.0, 405.0, 1.0, media)
        .expect("activate the all-auto positive control");
    let active = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_eq!(
        active.state,
        crate::session::RuntimeLayoutState::Ready,
        "all-auto two-fit row-span remains valid with an unlisted direct cap pair: {:?}",
        active.error
    );
    assert!(active.completed.is_some());

    let styles = computed_styles(&session, "all-auto unlisted-cap control");
    let grid = grid_style(&styles, "all-auto unlisted-cap control")
        .grid_layout
        .as_ref()
        .expect("all-auto control has a computed Grid");
    let ComputedCssGridAutoRows::TrackList(tracks) = &grid.auto_rows else {
        panic!("all-auto cap control retains a track list");
    };
    assert!(tracks.contains(&ComputedCssGridTrackSize::FitContent(
        ComputedCssGridTrackLengthPercentage::LengthPx(7.0),
    )));
    assert!(tracks.contains(&ComputedCssGridTrackSize::FitContent(
        ComputedCssGridTrackLengthPercentage::Percentage(0.31),
    )));
    assert_eq!(
        item_a_style(&styles, "all-auto unlisted-cap control")
            .layout_dimensions
            .min_height,
        ComputedCssDimension::Auto
    );
    assert_eq!(
        empty_control_style(&styles, "all-auto unlisted-cap control")
            .layout_dimensions
            .min_height,
        ComputedCssDimension::Auto
    );
}

#[test]
fn parsed_root_html_two_fit_mixed_minimum_rejects_out_of_profile_inputs_and_recovers() {
    let record = sample_record();
    let track_list = record["scene"]["trackList"].as_str().unwrap();
    let source = super::source::source_for_two_fit_mixed_minimum_track_list(track_list);
    let invalid_inputs = [
        (
            "unsupported tail order",
            append_media_rule(
                &source,
                "#grid { grid-auto-rows:fit-content(0px) fit-content(0%) max-content min-content min-content auto; }",
            ),
            StyleTarget::Grid,
            "grid-auto-rows",
            StyleTarget::Grid,
            ActiveMutation::GridAutoRowsChanged,
        ),
        (
            "min-height outside 0px|auto",
            append_media_rule(
                &source,
                "#grid .item[data-variant=\"0\"][data-item=\"A\"] { min-height:1px; }",
            ),
            StyleTarget::ItemA,
            "grid-auto-rows",
            StyleTarget::ItemA,
            ActiveMutation::ItemMinimum(ComputedCssDimension::LengthPx(1.0)),
        ),
        (
            "min-height:min-content",
            append_media_rule(
                &source,
                "#grid .item[data-variant=\"0\"][data-item=\"A\"] { min-height:min-content; }",
            ),
            StyleTarget::ItemA,
            "grid-auto-rows",
            StyleTarget::ItemA,
            ActiveMutation::ItemMinimum(ComputedCssDimension::MinContent),
        ),
        (
            "unsupported calc fit-content cap",
            append_media_rule(
                &source,
                "#grid { grid-auto-rows:fit-content(calc(10px + 1px)) fit-content(0%) min-content min-content max-content auto; }",
            ),
            StyleTarget::Grid,
            "grid-auto-rows",
            StyleTarget::Grid,
            ActiveMutation::CalcFitContentCap,
        ),
        (
            "unlisted direct mixed-minimum cap pair",
            append_media_rule(
                &source,
                "#grid { grid-auto-rows:fit-content(7px) fit-content(31%) min-content min-content max-content auto; }",
            ),
            StyleTarget::Grid,
            "grid-auto-rows",
            StyleTarget::Grid,
            ActiveMutation::UnlistedMixedMinimumCaps,
        ),
        (
            "percentage fit-content cap without a definite grid block size",
            append_media_rule(
                &source,
                "#grid { height:auto; grid-auto-rows:fit-content(10px) fit-content(20%) min-content min-content max-content auto; }",
            ),
            StyleTarget::Grid,
            "grid-auto-rows",
            StyleTarget::Grid,
            ActiveMutation::PercentageBasisAndRowsChanged,
        ),
        (
            "unsupported align-content value",
            append_media_rule(&source, "#grid { align-content:center; }"),
            StyleTarget::Grid,
            "align-content",
            StyleTarget::Grid,
            ActiveMutation::AlignContentCenter,
        ),
        (
            "explicit control min-height:auto",
            append_media_rule(&source, "#grid .empty { min-height:auto; }"),
            StyleTarget::Grid,
            "grid-auto-rows",
            StyleTarget::EmptyControl,
            ActiveMutation::EmptyControlMinimumAuto,
        ),
        (
            "dense auto-placement",
            append_media_rule(&source, "#grid { grid-auto-flow:row dense; }"),
            StyleTarget::Grid,
            "grid-auto-rows",
            StyleTarget::Grid,
            ActiveMutation::DenseAutoPlacement,
        ),
        (
            "non-visible overflow",
            append_media_rule(&source, "#grid { overflow:hidden; }"),
            StyleTarget::Grid,
            "grid-auto-rows",
            StyleTarget::Grid,
            ActiveMutation::OverflowHidden,
        ),
        (
            "additional visible Grid owner",
            activate_second_grid_owner(&source),
            StyleTarget::ExtraGrid,
            "grid-auto-rows",
            StyleTarget::ExtraGrid,
            ActiveMutation::ExtraGridVisible,
        ),
    ];

    for (name, invalid_source, owner, property, mutation_target, mutation) in invalid_inputs {
        reject_and_recover(
            &record,
            &invalid_source,
            name,
            owner,
            property,
            mutation_target,
            mutation,
        );
    }
}

#[test]
fn parsed_root_html_two_fit_mixed_minimum_rejects_unlisted_span_placement_and_recovers() {
    let record = sample_record();
    let track_list = record["scene"]["trackList"].as_str().unwrap();
    let source = super::source::source_for_two_fit_mixed_minimum_track_list(track_list);
    let invalid_source = append_media_rule(
        &source,
        "#grid .item[data-variant=\"0\"][data-item=\"A\"] { grid-row:3 / span 3 !important; }",
    );
    reject_and_recover(
        &record,
        &invalid_source,
        "unlisted span placement",
        StyleTarget::Grid,
        "grid-auto-rows",
        StyleTarget::ItemA,
        ActiveMutation::ItemAUnlistedSpan,
    );
}
