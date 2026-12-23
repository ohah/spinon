use super::*;
use spinon_render::RuntimePaintCommand;

const AUTO_ROW_STRETCH_SOURCE: &str = include_str!(
    "../../../../../../tests/fixtures/css/c11/root-html-grid-auto-row-stretch-precomparison.html"
);
const AUTO_ROW_STRETCH_EXPECTED: &str = include_str!(
    "../../../../../../spec/internal/evidence/c11-root-html-grid-auto-row-stretch-precomparison-2026-11-07/expected.json"
);

#[test]
fn parsed_root_html_default_auto_row_stretches_its_implicit_track() {
    let expected: Value = serde_json::from_str(AUTO_ROW_STRETCH_EXPECTED)
        .expect("auto-row stretch oracle should be valid JSON");
    let (session, layout) = run(AUTO_ROW_STRETCH_SOURCE);
    let cascade = session.ua_cascade_snapshot();
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "layout error={:?}; layout diagnostics={:?}; cascade state={:?}; cascade error={:?}",
        layout.error,
        layout.diagnostics,
        cascade.state,
        cascade.error
    );
    let completed = layout
        .completed
        .as_ref()
        .expect("the auto-row stretch scene should publish a complete layout");
    assert_eq!(
        completed.key,
        cascade
            .completed
            .as_ref()
            .expect("cascade should complete for the same source revision")
            .key,
        "style and layout revisions should match"
    );
    let scene = completed
        .render_snapshot
        .as_ref()
        .expect("the default Root HTML route should publish paint boxes");
    assert_eq!(
        scene.texts().len(),
        1,
        "the direct text source should paint once"
    );
    let tested_box_count = scene
        .boxes()
        .iter()
        .filter(|render_box| {
            matches!(render_box.paint(), RuntimePaint::Opaque(color)
                if [
                    OpaqueCssSrgb::new(233, 237, 242),
                    OpaqueCssSrgb::new(216, 221, 227),
                    OpaqueCssSrgb::new(91, 159, 245),
                ]
                .contains(&color))
        })
        .count();
    assert_eq!(
        tested_box_count, 3,
        "one Grid and two direct items should paint"
    );

    let expected_grid = &expected["independent_expectations"];
    let grid_frame = painted_frame(
        scene,
        OpaqueCssSrgb::new(233, 237, 242),
        "auto-row stretch Grid",
    );
    assert_frame_values(grid_frame, [0.0, 0.0, 40.0, 40.0], "auto-row stretch Grid");
    let fixed_box = scene
        .boxes()
        .iter()
        .find(|render_box| {
            matches!(render_box.paint(), RuntimePaint::Opaque(color)
                if color == OpaqueCssSrgb::new(216, 221, 227))
        })
        .expect("the first fixed-height direct item should paint");
    let text_box = scene
        .boxes()
        .iter()
        .find(|render_box| {
            matches!(render_box.paint(), RuntimePaint::Opaque(color)
                if color == OpaqueCssSrgb::new(91, 159, 245))
        })
        .expect("the direct-text Grid item should paint");
    let expected_text_frame = expected_grid["auto-default"]["text_item_rect_grid_css_px"]
        .as_array()
        .expect("oracle should list the text item frame")
        .iter()
        .map(|value| value.as_f64().expect("frame component should be numeric") as f32)
        .collect::<Vec<_>>();
    let expected_text_frame: [f32; 4] = expected_text_frame
        .try_into()
        .expect("text item frame should have four components");
    let text_frame = text_box.frame_css_px();
    assert_frame_values(
        [
            text_frame.x(),
            text_frame.y(),
            text_frame.width(),
            text_frame.height(),
        ],
        expected_text_frame,
        "auto-row stretch text item",
    );
    let fixed_frame = fixed_box.frame_css_px();
    assert_frame_values(
        [
            fixed_frame.x(),
            fixed_frame.y(),
            fixed_frame.width(),
            fixed_frame.height(),
        ],
        [0.0, 0.0, 40.0, 10.0],
        "auto-row stretch fixed item",
    );
    assert!(
        completed
            .frames
            .iter()
            .any(|frame| frame.node_id == text_box.node_id().get()),
        "the text item's NodeId should be retained in completed frames"
    );

    let text = &scene.texts()[0];
    assert_eq!(
        text.glyphs().len(),
        6,
        "spaces do not produce glyph bitmaps"
    );
    let baselines = text
        .glyphs()
        .iter()
        .map(spinon_render::RuntimeGlyphBitmap::baseline_y_px)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(baselines.len(), 2, "the text should paint on two lines");
    assert_eq!(text.origin_y_css_px(), 10.0);
    assert_eq!(text.source().generation().get(), completed.key.generation);
    assert_eq!(
        text.source().document_revision().get(),
        completed.key.document_revision
    );
    assert_eq!(
        text.source().render_tree_revision().get(),
        completed.key.render_tree_revision
    );
    assert_eq!(text.source().style_revision(), completed.key.style_revision);

    let fixed_position = scene
        .boxes()
        .iter()
        .position(|render_box| render_box.node_id() == fixed_box.node_id())
        .expect("fixed item should preserve its scene identity");
    let text_position = scene
        .boxes()
        .iter()
        .position(|render_box| render_box.node_id() == text_box.node_id())
        .expect("text item should preserve its scene identity");
    assert!(
        fixed_position < text_position,
        "paint boxes should preserve source order"
    );
    let fixed_draw = scene
        .paint_commands()
        .iter()
        .position(|command| {
            matches!(command, RuntimePaintCommand::DrawBox { index } if *index == fixed_position)
        })
        .expect("the fixed item box should have a draw command");
    let text_draw = scene
        .paint_commands()
        .iter()
        .position(
            |command| matches!(command, RuntimePaintCommand::DrawText { index } if *index == 0),
        )
        .expect("the text should have a draw command");
    assert!(
        fixed_draw < text_draw,
        "the fixed item should paint before direct text"
    );
}

#[test]
fn max_content_implicit_row_leaves_the_remaining_space_unstretched() {
    let source =
        AUTO_ROW_STRETCH_SOURCE.replace("grid-auto-rows: auto;", "grid-auto-rows: max-content;");
    assert_ne!(source, AUTO_ROW_STRETCH_SOURCE);
    let (session, layout) = run(&source);
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "{:?}",
        layout.error
    );
    let completed = layout.completed.unwrap();
    assert_eq!(
        completed.key,
        session.ua_cascade_snapshot().completed.unwrap().key
    );
    let scene = completed.render_snapshot.as_ref().unwrap();
    assert_eq!(scene.texts().len(), 1);
    let grid = OpaqueCssSrgb::new(233, 237, 242);
    let fixed = OpaqueCssSrgb::new(216, 221, 227);
    let text = OpaqueCssSrgb::new(91, 159, 245);
    for (name, color, frame) in [
        ("grid", grid, [0., 0., 40., 40.]),
        ("fixed", fixed, [0., 0., 40., 10.]),
        ("max-content", text, [0., 10., 40., 20.]),
    ] {
        assert_frame_values(painted_frame(scene, color, name), frame, name);
    }
    assert_eq!(
        scene.hit_test_css_point(20., 35.).unwrap().paint(),
        RuntimePaint::Opaque(grid)
    );
}
