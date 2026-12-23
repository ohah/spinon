use super::*;

const SOURCE: &str = include_str!(
    "../../../../../../../tests/fixtures/css/c11/root-html-grid-fit-content-min-content-auto-track-list-runtime.html"
);

fn source_with_scene(track_list: &str) -> String {
    let source = replace_once(SOURCE, "fit-content(120%) min-content auto", track_list);
    let source = replace_once(
        &source,
        "#payload-1 { height: 6px;",
        "#payload-1 { height: 34px;",
    );
    replace_once(
        &source,
        "#payload-4 { height: 50px;",
        "#payload-4 { height: 6px;",
    )
}

fn assert_scene(
    source: &str,
    track_list: &str,
    tracks: Vec<spinon_style::ComputedCssGridTrackSize>,
    row_heights: [f32; 5],
    payload_heights: [f32; 4],
) {
    use spinon_render::OpaqueCssSrgb;
    use spinon_style::ComputedCssGridAutoRows;

    let (session, layout) = run(source);
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "{track_list} should publish a complete layout: layout error={:?}; cascade error={:?}",
        layout.error,
        session.ua_cascade_snapshot().error
    );
    let completed = layout
        .completed
        .as_ref()
        .expect("supported mixed intrinsic list should publish completed layout");
    let scene = completed
        .render_snapshot
        .as_ref()
        .expect("supported mixed intrinsic list should publish a render snapshot");
    let cascade = session
        .ua_cascade_snapshot()
        .completed
        .expect("the layout revision should have completed computed styles");
    assert_eq!(completed.key, cascade.key);
    let grid = cascade.roots[0]
        .styles
        .elements
        .iter()
        .find(|style| style.grid_layout.is_some())
        .expect("the fixture should have one Grid owner");
    assert_eq!(
        grid.grid_layout.as_ref().unwrap().auto_rows,
        ComputedCssGridAutoRows::TrackList(tracks),
        "computed Grid track members should keep their typed order"
    );
    assert_eq!(
        grid.properties.get("grid-auto-rows").map(String::as_str),
        Some(track_list),
        "computed serialization should keep the full author track list"
    );

    let item_colors = [
        (OpaqueCssSrgb::new(229, 72, 77), "explicit item"),
        (OpaqueCssSrgb::new(34, 197, 94), "first implicit item"),
        (OpaqueCssSrgb::new(20, 184, 166), "second implicit item"),
        (OpaqueCssSrgb::new(249, 115, 22), "third implicit item"),
        (OpaqueCssSrgb::new(168, 85, 247), "fourth implicit item"),
    ];
    let mut y = 0.0;
    for (index, (color, label)) in item_colors.into_iter().enumerate() {
        assert_frame(
            frame_for_paint(scene, color),
            [0.0, y, 40.0, row_heights[index]],
            label,
        );
        y += row_heights[index];
    }

    let payload_colors = [
        OpaqueCssSrgb::new(59, 130, 246),
        OpaqueCssSrgb::new(6, 182, 212),
        OpaqueCssSrgb::new(132, 204, 22),
        OpaqueCssSrgb::new(236, 72, 153),
    ];
    let mut y = row_heights[0];
    for (index, color) in payload_colors.into_iter().enumerate() {
        assert_frame(
            frame_for_paint(scene, color),
            [0.0, y, 40.0, payload_heights[index]],
            "nested payload",
        );
        y += row_heights[index + 1];
    }
}

#[test]
fn parsed_root_html_fit_content_min_content_auto_lists_match_both_orders_and_overflow() {
    use spinon_style::{
        ComputedCssGridTrackLengthPercentage::Percentage,
        ComputedCssGridTrackSize::{Auto, FitContent, MinContent},
    };

    assert_scene(
        &source_with_scene("fit-content(20%) min-content auto"),
        "fit-content(20%) min-content auto",
        vec![FitContent(Percentage(0.2)), MinContent, Auto],
        [10.0, 20.0, 34.0, 30.0, 6.0],
        [34.0, 34.0, 10.0, 6.0],
    );
    assert_scene(
        &source_with_scene("fit-content(20px) min-content auto"),
        "fit-content(20px) min-content auto",
        vec![
            FitContent(spinon_style::ComputedCssGridTrackLengthPercentage::LengthPx(20.0)),
            MinContent,
            Auto,
        ],
        [10.0, 20.0, 34.0, 30.0, 6.0],
        [34.0, 34.0, 10.0, 6.0],
    );
    assert_scene(
        &source_with_scene("fit-content(20%) auto min-content"),
        "fit-content(20%) auto min-content",
        vec![FitContent(Percentage(0.2)), Auto, MinContent],
        [10.0, 20.0, 54.0, 10.0, 6.0],
        [34.0, 34.0, 10.0, 6.0],
    );
    assert_scene(
        SOURCE,
        "fit-content(120%) min-content auto",
        vec![FitContent(Percentage(1.2)), MinContent, Auto],
        [10.0, 6.0, 34.0, 10.0, 40.0],
        [6.0, 34.0, 10.0, 50.0],
    );
}

#[test]
fn parsed_root_html_fit_content_min_content_auto_lists_match_remaining_orders() {
    use spinon_style::{
        ComputedCssGridTrackLengthPercentage::{LengthPx, Percentage},
        ComputedCssGridTrackSize::{Auto, FitContent, MinContent},
    };

    assert_scene(
        &source_with_scene("min-content fit-content(20%) auto"),
        "min-content fit-content(20%) auto",
        vec![MinContent, FitContent(Percentage(0.2)), Auto],
        [10.0, 34.0, 20.0, 30.0, 6.0],
        [34.0, 34.0, 10.0, 6.0],
    );
    assert_scene(
        &source_with_scene("min-content fit-content(20px) auto"),
        "min-content fit-content(20px) auto",
        vec![MinContent, FitContent(LengthPx(20.0)), Auto],
        [10.0, 34.0, 20.0, 30.0, 6.0],
        [34.0, 34.0, 10.0, 6.0],
    );
    assert_scene(
        &source_with_scene("min-content auto fit-content(20%)"),
        "min-content auto fit-content(20%)",
        vec![MinContent, Auto, FitContent(Percentage(0.2))],
        [10.0, 34.0, 40.0, 10.0, 6.0],
        [34.0, 34.0, 10.0, 6.0],
    );
    assert_scene(
        &source_with_scene("min-content auto fit-content(20px)"),
        "min-content auto fit-content(20px)",
        vec![MinContent, Auto, FitContent(LengthPx(20.0))],
        [10.0, 34.0, 40.0, 10.0, 6.0],
        [34.0, 34.0, 10.0, 6.0],
    );
    assert_scene(
        &source_with_scene("auto fit-content(20%) min-content"),
        "auto fit-content(20%) min-content",
        vec![Auto, FitContent(Percentage(0.2)), MinContent],
        [10.0, 44.0, 20.0, 10.0, 16.0],
        [34.0, 34.0, 10.0, 6.0],
    );
    assert_scene(
        &source_with_scene("auto fit-content(20px) min-content"),
        "auto fit-content(20px) min-content",
        vec![Auto, FitContent(LengthPx(20.0)), MinContent],
        [10.0, 44.0, 20.0, 10.0, 16.0],
        [34.0, 34.0, 10.0, 6.0],
    );
    assert_scene(
        &source_with_scene("auto min-content fit-content(20%)"),
        "auto min-content fit-content(20%)",
        vec![Auto, MinContent, FitContent(Percentage(0.2))],
        [10.0, 37.0, 34.0, 10.0, 9.0],
        [34.0, 34.0, 10.0, 6.0],
    );
    assert_scene(
        &source_with_scene("auto min-content fit-content(20px)"),
        "auto min-content fit-content(20px)",
        vec![Auto, MinContent, FitContent(LengthPx(20.0))],
        [10.0, 37.0, 34.0, 10.0, 9.0],
        [34.0, 34.0, 10.0, 6.0],
    );
}
