use super::*;
use spinon_style::{
    ComputedCssDimension, ComputedCssGridAutoFlow, ComputedCssGridAutoRows,
    ComputedCssGridPlacement, ComputedCssGridTrackLengthPercentage, ComputedCssGridTrackSize,
    ComputedCssOverflow, ComputedElementStyle,
};
use std::time::Duration;

#[derive(Clone, Copy)]
enum StyleTarget {
    Grid,
    ItemA,
    EmptyControl,
    ExtraGrid,
}

#[derive(Clone, Copy)]
enum ActiveMutation {
    GridAutoRowsChanged,
    UnlistedMixedMinimumCaps,
    CalcFitContentCap,
    PercentageBasisAndRowsChanged,
    ItemMinimum(ComputedCssDimension),
    EmptyControlMinimumAuto,
    AlignContentCenter,
    DenseAutoPlacement,
    OverflowHidden,
    ExtraGridVisible,
    ItemAUnlistedSpan,
}

// RuntimeLayoutFailure는 code/node/property만 제공한다. 같은 profile owner/property를 쓰는
// 사례는 현재 활성 computed mutation을 별도로 확인하며 내부 거부 지점을 특정한다고 주장하지 않는다.
fn computed_styles(
    session: &super::super::super::RuntimeSession,
    label: &str,
) -> Vec<ComputedElementStyle> {
    let cascade = session.ua_cascade_snapshot();
    assert!(
        cascade.error.is_none(),
        "{label}: computed style cascade succeeded: {:?}",
        cascade.error
    );
    cascade
        .completed
        .expect("valid or layout-rejected session retains its completed cascade")
        .roots
        .first()
        .expect("root HTML has one cascade root")
        .styles
        .elements
        .to_vec()
}

fn only_style<'a>(
    styles: &'a [ComputedElementStyle],
    label: &str,
    predicate: impl Fn(&ComputedElementStyle) -> bool,
) -> &'a ComputedElementStyle {
    let matches = styles
        .iter()
        .filter(|style| predicate(style))
        .collect::<Vec<_>>();
    assert_eq!(
        matches.len(),
        1,
        "{label}: exactly one computed style matches the semantic owner"
    );
    matches[0]
}

fn grid_style<'a>(styles: &'a [ComputedElementStyle], label: &str) -> &'a ComputedElementStyle {
    only_style(styles, label, |style| {
        style.properties.get("display").map(String::as_str) == Some("grid")
            && style.grid_layout.as_ref().is_some_and(|grid| {
                matches!(
                    &grid.auto_rows,
                    ComputedCssGridAutoRows::TrackList(tracks)
                        if tracks.len() == 6
                            && tracks
                                .iter()
                                .filter(|track| matches!(track, ComputedCssGridTrackSize::FitContent(_)))
                                .count() == 2
                )
            })
    })
}

fn item_a_style<'a>(styles: &'a [ComputedElementStyle], label: &str) -> &'a ComputedElementStyle {
    only_style(styles, label, |style| {
        style.properties.get("display").map(String::as_str) == Some("block")
            && style.grid_item_placement.as_ref().is_some_and(|placement| {
                placement.row_start == ComputedCssGridPlacement::Line(2)
                    && placement.row_end == ComputedCssGridPlacement::Span(2)
            })
    })
}

fn empty_control_style<'a>(
    styles: &'a [ComputedElementStyle],
    label: &str,
) -> &'a ComputedElementStyle {
    only_style(styles, label, |style| {
        style.properties.get("display").map(String::as_str) == Some("block")
            && style.grid_item_placement.as_ref().is_some_and(|placement| {
                placement.row_start == ComputedCssGridPlacement::Line(1)
                    && placement.row_end == ComputedCssGridPlacement::Line(2)
            })
            && style.layout_dimensions.height == ComputedCssDimension::LengthPx(10.0)
    })
}

fn extra_grid_style<'a>(
    styles: &'a [ComputedElementStyle],
    label: &str,
) -> &'a ComputedElementStyle {
    only_style(styles, label, |style| {
        style.properties.get("min-width").map(String::as_str) == Some("17px")
    })
}

fn style_for_node<'a>(
    styles: &'a [ComputedElementStyle],
    node_id: u64,
    label: &str,
) -> &'a ComputedElementStyle {
    only_style(styles, label, |style| style.node_id.get() == node_id)
}

fn target_node_id(styles: &[ComputedElementStyle], target: StyleTarget, label: &str) -> u64 {
    let style = match target {
        StyleTarget::Grid => grid_style(styles, label),
        StyleTarget::ItemA => item_a_style(styles, label),
        StyleTarget::EmptyControl => empty_control_style(styles, label),
        StyleTarget::ExtraGrid => extra_grid_style(styles, label),
    };
    style.node_id.get()
}

fn assert_active_mutation(
    name: &str,
    mutation_target: StyleTarget,
    mutation: ActiveMutation,
    before: &[ComputedElementStyle],
    after: &[ComputedElementStyle],
) {
    let node_id = target_node_id(before, mutation_target, &format!("{name}: baseline owner"));
    let before = style_for_node(before, node_id, &format!("{name}: baseline style"));
    let after = style_for_node(after, node_id, &format!("{name}: active style"));
    match mutation {
        ActiveMutation::GridAutoRowsChanged => {
            let before_rows = &before
                .grid_layout
                .as_ref()
                .expect("baseline Grid style")
                .auto_rows;
            let after_rows = &after
                .grid_layout
                .as_ref()
                .expect("active Grid style")
                .auto_rows;
            assert_ne!(
                after_rows, before_rows,
                "{name}: media rule changes computed grid-auto-rows"
            );
        }
        ActiveMutation::UnlistedMixedMinimumCaps => {
            let rows = &after
                .grid_layout
                .as_ref()
                .expect("active Grid style")
                .auto_rows;
            let ComputedCssGridAutoRows::TrackList(tracks) = rows else {
                panic!("{name}: computed grid-auto-rows remains a track list");
            };
            assert!(tracks.contains(&ComputedCssGridTrackSize::FitContent(
                ComputedCssGridTrackLengthPercentage::LengthPx(7.0),
            )));
            assert!(tracks.contains(&ComputedCssGridTrackSize::FitContent(
                ComputedCssGridTrackLengthPercentage::Percentage(0.31),
            )));
        }
        ActiveMutation::CalcFitContentCap => {
            assert_ne!(
                after
                    .grid_layout
                    .as_ref()
                    .expect("active Grid style")
                    .auto_rows,
                before
                    .grid_layout
                    .as_ref()
                    .expect("baseline Grid style")
                    .auto_rows,
                "{name}: calc media rule changes computed grid-auto-rows"
            );
            assert!(
                after.layout_math_values.contains_key("grid-auto-rows"),
                "{name}: the computed style retains the active grid-auto-rows math marker"
            );
        }
        ActiveMutation::PercentageBasisAndRowsChanged => {
            let before_rows = &before
                .grid_layout
                .as_ref()
                .expect("baseline Grid style")
                .auto_rows;
            let after_rows = &after
                .grid_layout
                .as_ref()
                .expect("active Grid style")
                .auto_rows;
            assert_ne!(
                after_rows, before_rows,
                "{name}: media rule changes computed grid-auto-rows"
            );
            assert_eq!(
                after.layout_dimensions.height,
                ComputedCssDimension::Auto,
                "{name}: percentage cap has an active indefinite grid block size"
            );
        }
        ActiveMutation::ItemMinimum(expected) => {
            assert_eq!(
                after.layout_dimensions.min_height, expected,
                "{name}: item A minimum mutation is active"
            );
            assert_ne!(
                after.layout_dimensions.min_height,
                before.layout_dimensions.min_height
            );
        }
        ActiveMutation::EmptyControlMinimumAuto => {
            assert_eq!(
                after.layout_dimensions.min_height,
                ComputedCssDimension::Auto,
                "{name}: explicit-row control has computed min-height:auto"
            );
            assert_ne!(
                after.layout_dimensions.min_height,
                before.layout_dimensions.min_height
            );
        }
        ActiveMutation::AlignContentCenter => assert_eq!(
            after.properties.get("align-content").map(String::as_str),
            Some("center"),
            "{name}: unsupported alignment media rule is active"
        ),
        ActiveMutation::DenseAutoPlacement => assert_eq!(
            after
                .grid_layout
                .as_ref()
                .expect("active Grid style")
                .auto_flow,
            ComputedCssGridAutoFlow::RowDense,
            "{name}: dense row-flow media rule is active"
        ),
        ActiveMutation::OverflowHidden => {
            assert_eq!(after.layout_overflow_x, Some(ComputedCssOverflow::Hidden));
            assert_eq!(after.layout_overflow_y, Some(ComputedCssOverflow::Hidden));
        }
        ActiveMutation::ExtraGridVisible => {
            assert_eq!(
                before.properties.get("display").map(String::as_str),
                Some("none"),
                "{name}: extra Grid is hidden at baseline"
            );
            assert_eq!(
                after.properties.get("display").map(String::as_str),
                Some("grid"),
                "{name}: extra Grid media rule is active"
            );
            let grid = after
                .grid_layout
                .as_ref()
                .expect("visible extra Grid is typed");
            assert_eq!(grid.columns, [ComputedCssGridTrackSize::LengthPx(40.0)]);
            assert_eq!(grid.rows, [ComputedCssGridTrackSize::LengthPx(10.0)]);
            assert_eq!(grid.auto_rows, ComputedCssGridAutoRows::Auto);
        }
        ActiveMutation::ItemAUnlistedSpan => {
            let before = before
                .grid_item_placement
                .as_ref()
                .expect("baseline item placement");
            let after = after
                .grid_item_placement
                .as_ref()
                .expect("active item placement");
            assert_eq!(before.row_start, ComputedCssGridPlacement::Line(2));
            assert_eq!(before.row_end, ComputedCssGridPlacement::Span(2));
            assert_eq!(after.row_start, ComputedCssGridPlacement::Line(3));
            assert_eq!(after.row_end, ComputedCssGridPlacement::Span(3));
        }
    }
}

fn sample_record() -> Value {
    super::matrix::records()
        .iter()
        .find(|record| {
            record["scene"]["topology"] == "span2Six-forward"
                && record["scene"]["minimumMask"] == 5
                && record["scene"]["alignContent"] == "start"
        })
        .expect("oracle includes a mixed-mask valid source")
        .clone()
}

fn replace_once(source: &str, from: &str, to: &str) -> String {
    assert!(source.contains(from), "fixture fragment missing: {from:?}");
    source.replacen(from, to, 1)
}

fn append_media_rule(source: &str, body: &str) -> String {
    let marker = "</style>";
    assert!(
        source.contains(marker),
        "generated source has a style close tag"
    );
    source.replacen(
        marker,
        &format!("@media (prefers-color-scheme:dark) {{ {body} }} {marker}"),
        1,
    )
}

fn activate_second_grid_owner(source: &str) -> String {
    let source = replace_once(source, "</body>", "<div id=\"extra-grid\"></div></body>");
    let source = replace_once(
        &source,
        "</style>",
        "#extra-grid { display:none; min-width:17px; }</style>",
    );
    append_media_rule(
        &source,
        "#extra-grid { display:grid; grid-template-columns:40px; grid-template-rows:10px; }",
    )
}

fn reject_and_recover(
    record: &Value,
    invalid_source: &str,
    name: &str,
    expected_owner: StyleTarget,
    expected_property: &str,
    mutation_target: StyleTarget,
    mutation: ActiveMutation,
) {
    let (session, initial) = super::super::super::run(invalid_source);
    assert_eq!(
        initial.state,
        crate::session::RuntimeLayoutState::Ready,
        "valid baseline initializes before conditional {name}: {:?}",
        initial.error
    );
    let caller_held_completed = initial
        .completed
        .clone()
        .expect("valid baseline has a caller-held completed snapshot");
    let caller_held_completed_copy = caller_held_completed.as_ref().clone();
    let before = computed_styles(&session, &format!("{name}: initial valid scene"));
    let expected_node_id = target_node_id(
        &before,
        expected_owner,
        &format!("{name}: expected failure owner"),
    );

    let mut media = spinon_style::CssMediaEnvironment::MOBILE;
    media.color_scheme = spinon_style::CssColorScheme::Dark;
    session
        .set_root_html_environment(1280.0, 405.0, 1.0, media)
        .expect("activate bounded rejection control");
    let rejected = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_eq!(
        rejected.state,
        crate::session::RuntimeLayoutState::Failed,
        "{name} fails closed: {:?}",
        rejected.error
    );
    assert!(
        rejected.completed.is_none(),
        "{name} publishes no partial layout or render snapshot"
    );
    assert_eq!(
        caller_held_completed.as_ref(),
        &caller_held_completed_copy,
        "{name} does not mutate a completed snapshot already held by the caller"
    );
    let cascade = session.ua_cascade_snapshot();
    assert_eq!(
        cascade.requested, rejected.requested,
        "{name}: cascade and failed layout refer to the same requested revision"
    );
    assert_eq!(
        cascade.completed.as_ref().map(|completed| completed.key),
        rejected.requested,
        "{name}: rejection follows a cascade completed for the failed layout revision"
    );
    let after = computed_styles(&session, &format!("{name}: rejected scene"));
    assert_active_mutation(name, mutation_target, mutation, &before, &after);
    let error = rejected
        .error
        .as_ref()
        .expect("failed layout has a diagnostic");
    assert_eq!(
        error.code, "unsupported_computed_value",
        "{name}: rejection code"
    );
    assert_eq!(
        error.node_id,
        Some(expected_node_id),
        "{name}: rejection belongs to the expected computed-style owner"
    );
    assert_eq!(
        error.property.as_deref(),
        Some(expected_property),
        "{name}: rejection names the rejected profile property"
    );

    super::source::configure_two_fit_mixed_minimum_scene(&session, record);
    let recovered = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_eq!(
        recovered.state,
        crate::session::RuntimeLayoutState::Ready,
        "same RuntimeSession recovers after {name}: {:?}",
        recovered.error
    );
    assert!(
        recovered.completed.is_some(),
        "valid recovery republishes the complete layout and render snapshot"
    );
    assert_recovery_matches_scene(&session, &initial, &recovered, record, name);
}

fn assert_recovery_matches_scene(
    session: &super::super::super::RuntimeSession,
    initial: &crate::session::RuntimeLayoutSnapshot,
    recovered: &crate::session::RuntimeLayoutSnapshot,
    record: &Value,
    name: &str,
) {
    let initial_key = initial
        .completed
        .as_ref()
        .expect("initial valid scene has a completed revision")
        .key;
    let recovered_key = recovered
        .completed
        .as_ref()
        .expect("valid recovery publishes a completed revision")
        .key;
    assert_eq!(recovered.requested, Some(recovered_key));
    assert_ne!(
        recovered_key, initial_key,
        "{name} recovery belongs to a newer environment revision"
    );
    let runtime_record = super::matrix::with_auto_items_for_existing_observer(record);
    let result = super::super::three_fit_auto_minimum::observe_current(
        session,
        &runtime_record,
        &format!("{name}: recovered valid scene"),
    );
    assert_eq!(
        result.item_frames.len(),
        record["items"].as_array().unwrap().len(),
        "{name} recovery republishes every semantic item frame"
    );
    assert_eq!(
        result.payload_frames.len(),
        super::matrix::topology_item_ids(record["scene"]["topology"].as_str().unwrap()).len(),
        "{name} recovery republishes every text payload frame"
    );
}

#[path = "rejections/cases.rs"]
mod cases;
