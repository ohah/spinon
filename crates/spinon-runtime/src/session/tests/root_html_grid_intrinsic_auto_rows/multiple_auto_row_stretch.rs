use super::*;
use serde_json::Value;
use spinon_render::RuntimePaintCommand;

const SOURCE: &str = include_str!(
    "../../../../../../tests/fixtures/css/c11/root-html-multiple-auto-row-stretch-runtime.html"
);
const EXPLICIT_STRETCH_SOURCE: &str = include_str!(
    "../../../../../../tests/fixtures/css/c11/root-html-multiple-auto-row-align-content-stretch-precomparison.html"
);
const EXPECTED: &str = include_str!(
    "../../../../../../spec/internal/evidence/c11-root-html-multiple-auto-row-stretch-precomparison-2026-11-07/expected.json"
);
const EXPLICIT_STRETCH_EXPECTED: &str = include_str!(
    "../../../../../../spec/internal/evidence/c11-root-html-explicit-align-content-stretch-precomparison-2026-11-07/expected.json"
);
const ROW_GAP_EXPECTED: &str = include_str!(
    "../../../../../../spec/internal/evidence/c11-root-html-auto-row-content-alignment-gap-precomparison-2026-11-07/expected-values.json"
);

#[test]
fn parsed_root_html_stretches_two_implicit_auto_rows_equally() {
    let expected: Value = serde_json::from_str(EXPECTED)
        .expect("multiple auto-row stretch oracle should be valid JSON");
    let (session, layout) = run(SOURCE);
    let cascade = session.ua_cascade_snapshot();
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "layout error={:?}; diagnostics={:?}; cascade={:?}",
        layout.error,
        layout.diagnostics,
        cascade.error
    );
    let completed = layout
        .completed
        .as_ref()
        .expect("two implicit auto rows should publish a complete layout");
    assert_eq!(
        completed.key,
        cascade
            .completed
            .as_ref()
            .expect("the style snapshot should complete")
            .key,
        "style and layout revisions should match"
    );
    let scene = completed
        .render_snapshot
        .as_ref()
        .expect("the Root HTML route should publish paint boxes");
    assert_eq!(scene.texts().len(), 2, "both direct texts should paint");

    let color_box = |color| {
        scene
            .boxes()
            .iter()
            .filter(|render_box| {
                matches!(render_box.paint(), RuntimePaint::Opaque(observed) if observed == color)
            })
            .collect::<Vec<_>>()
    };
    let grid = color_box(OpaqueCssSrgb::new(233, 237, 242));
    let fixed = color_box(OpaqueCssSrgb::new(216, 221, 227));
    let mut text_boxes = color_box(OpaqueCssSrgb::new(91, 159, 245));
    assert_eq!(grid.len(), 1);
    assert_eq!(fixed.len(), 1);
    assert_eq!(text_boxes.len(), 2);
    text_boxes.sort_by(|left, right| left.frame_css_px().y().total_cmp(&right.frame_css_px().y()));

    let expected_grid = &expected["independent_expectations"]["auto-normal-two-implicit"];
    assert_frame_values(
        [
            grid[0].frame_css_px().x(),
            grid[0].frame_css_px().y(),
            grid[0].frame_css_px().width(),
            grid[0].frame_css_px().height(),
        ],
        [0.0, 0.0, 40.0, 40.0],
        "two-row stretch Grid",
    );
    let expected_frames = expected_grid["item_rects_grid_css_px"]
        .as_array()
        .expect("oracle should list all direct item frames")
        .iter()
        .map(|frame| {
            frame
                .as_array()
                .expect("item frame should be an array")
                .iter()
                .map(|value| value.as_f64().expect("frame component should be numeric") as f32)
                .collect::<Vec<_>>()
                .try_into()
                .expect("item frame should have four components")
        })
        .collect::<Vec<[f32; 4]>>();
    assert_eq!(expected_frames.len(), 3);
    let fixed_frame = fixed[0].frame_css_px();
    assert_frame_values(
        [
            fixed_frame.x(),
            fixed_frame.y(),
            fixed_frame.width(),
            fixed_frame.height(),
        ],
        expected_frames[0],
        "fixed direct item",
    );
    for (index, render_box) in text_boxes.iter().enumerate() {
        let frame = render_box.frame_css_px();
        assert_frame_values(
            [frame.x(), frame.y(), frame.width(), frame.height()],
            expected_frames[index + 1],
            &format!("text item {index}"),
        );
        assert!(
            completed
                .frames
                .iter()
                .any(|entry| entry.node_id == render_box.node_id().get()),
            "text item {index} should retain its NodeId in completed frames"
        );
    }

    for (index, text) in scene.texts().iter().enumerate() {
        assert_eq!(text.glyphs().len(), 1, "each direct text is one glyph");
        assert_eq!(text.origin_y_css_px(), [10.0, 25.0][index]);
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
    }
    assert!(
        text_boxes[0].frame_css_px().y() < text_boxes[1].frame_css_px().y(),
        "text item frames should preserve source order"
    );

    let fixed_box_index = scene
        .boxes()
        .iter()
        .position(|render_box| render_box.node_id() == fixed[0].node_id())
        .expect("fixed item should retain its render box");
    let first_text_draw = scene
        .paint_commands()
        .iter()
        .position(|command| matches!(command, RuntimePaintCommand::DrawText { index: 0 }))
        .expect("first direct text should have a draw command");
    let second_text_draw = scene
        .paint_commands()
        .iter()
        .position(|command| matches!(command, RuntimePaintCommand::DrawText { index: 1 }))
        .expect("second direct text should have a draw command");
    let fixed_draw = scene
        .paint_commands()
        .iter()
        .position(|command| {
            matches!(command, RuntimePaintCommand::DrawBox { index } if *index == fixed_box_index)
        })
        .expect("fixed item should have a draw command");
    assert!(fixed_draw < first_text_draw && first_text_draw < second_text_draw);
}

#[test]
fn parsed_root_html_explicit_align_content_stretch_matches_normal() {
    let expected: Value = serde_json::from_str(EXPLICIT_STRETCH_EXPECTED)
        .expect("explicit align-content stretch oracle should be valid JSON");
    let (normal_session, normal_layout) = run(SOURCE);
    let (stretch_session, stretch_layout) = run(EXPLICIT_STRETCH_SOURCE);

    for (label, session, layout) in [
        ("normal", &normal_session, &normal_layout),
        ("stretch", &stretch_session, &stretch_layout),
    ] {
        let cascade = session.ua_cascade_snapshot();
        assert_eq!(
            layout.state,
            crate::session::RuntimeLayoutState::Ready,
            "{label}: layout error={:?}; cascade error={:?}",
            layout.error,
            cascade.error
        );
        let completed = layout
            .completed
            .as_ref()
            .unwrap_or_else(|| panic!("{label}: layout should publish a completed snapshot"));
        assert_eq!(
            completed.key,
            cascade
                .completed
                .as_ref()
                .unwrap_or_else(|| panic!("{label}: cascade should complete"))
                .key,
            "{label}: style and layout revisions should match"
        );
        assert_eq!(
            completed
                .render_snapshot
                .as_ref()
                .unwrap_or_else(|| panic!("{label}: Root HTML should publish paint boxes"))
                .texts()
                .len(),
            2,
            "{label}: both direct text items should paint"
        );
    }

    let normal_scene = normal_layout
        .completed
        .as_ref()
        .and_then(|completed| completed.render_snapshot.as_ref())
        .expect("normal control should publish a render snapshot");
    let stretch_completed = stretch_layout
        .completed
        .as_ref()
        .expect("explicit stretch should publish a completed layout");
    let stretch_scene = stretch_completed
        .render_snapshot
        .as_ref()
        .expect("explicit stretch should publish a render snapshot");
    let painted_geometry = |scene: &spinon_render::RuntimeRenderSnapshot| {
        scene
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
            .map(|render_box| {
                let frame = render_box.frame_css_px();
                (
                    render_box.node_id().get(),
                    [frame.x(), frame.y(), frame.width(), frame.height()],
                )
            })
            .collect::<Vec<_>>()
    };
    let normal_geometry = painted_geometry(normal_scene);
    let stretch_geometry = painted_geometry(stretch_scene);
    assert_eq!(
        normal_geometry, stretch_geometry,
        "normal and computed stretch should preserve item identity, source order, and frames"
    );

    let expected_frames = |key: &str| {
        expected["independent_expectations"][key]["item_rects_grid_css_px"]
            .as_array()
            .expect("oracle should list item frames")
            .iter()
            .map(|frame| {
                frame
                    .as_array()
                    .expect("item frame should be an array")
                    .iter()
                    .map(|value| value.as_f64().expect("frame component should be numeric") as f32)
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("item frame should have four components")
            })
            .collect::<Vec<[f32; 4]>>()
    };
    let expected_normal = expected_frames("normal-control");
    let expected_stretch = expected_frames("explicit-stretch-two-implicit");
    assert_eq!(expected_normal, expected_stretch);
    assert_eq!(
        stretch_geometry.len(),
        4,
        "one Grid and three items should paint"
    );
    assert_eq!(
        stretch_geometry[0].1,
        [0.0, 0.0, 40.0, 40.0],
        "Grid frame should retain the fixed 40x40 content size"
    );
    assert_eq!(
        stretch_geometry
            .iter()
            .skip(1)
            .map(|(_, frame)| *frame)
            .collect::<Vec<_>>(),
        expected_stretch,
        "explicit stretch must match the independent CSS Grid frames"
    );
}

#[test]
fn parsed_root_html_positional_and_distributed_align_content_match_geometry() {
    let expected: Value = serde_json::from_str(ROW_GAP_EXPECTED)
        .expect("row-gap alignment oracle should be valid JSON");
    let alignments = [
        "normal",
        "stretch",
        "start",
        "flex-start",
        "end",
        "flex-end",
        "center",
        "space-between",
        "space-around",
        "space-evenly",
    ];
    for row_gap in [0.0, 2.5, 5.0, 7.5] {
        for value in alignments {
            let source = EXPLICIT_STRETCH_SOURCE
                .replace(
                    "align-content: stretch;",
                    &format!("align-content: {value};"),
                )
                .replace("gap: 0;", &format!("row-gap: {row_gap}px; column-gap: 0;"));
            assert!(source.contains(&format!("align-content: {value};")));
            assert!(source.contains(&format!("row-gap: {row_gap}px; column-gap: 0;")));
            let case = &expected["cases_by_row_gap_css_px"][row_gap.to_string()][value];
            let read_triplet = |field: &str| {
                case[field]
                    .as_array()
                    .unwrap_or_else(|| panic!("{field} should contain three oracle values"))
                    .iter()
                    .map(|value| value.as_f64().expect("oracle value should be numeric") as f32)
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("oracle triplet should contain three values")
            };
            let expected_y: [f32; 3] = read_triplet("item_y");
            let expected_heights: [f32; 3] = read_triplet("used_rows");
            let (session, layout) = run(&source);
            let cascade = session.ua_cascade_snapshot();
            assert_eq!(
                layout.state,
                crate::session::RuntimeLayoutState::Ready,
                "align-content:{value}, row-gap:{row_gap}px: error={:?}; cascade error={:?}",
                layout.error,
                cascade.error
            );
            let completed = layout.completed.as_ref().unwrap_or_else(|| {
                panic!("align-content:{value}, gap {row_gap}: layout should complete")
            });
            assert_eq!(
                completed.key,
                cascade
                    .completed
                    .as_ref()
                    .unwrap_or_else(|| panic!(
                        "align-content:{value}, gap {row_gap}: cascade should complete"
                    ))
                    .key,
                "align-content:{value}, gap {row_gap}: style and layout revisions must match"
            );
            let scene = completed.render_snapshot.as_ref().unwrap_or_else(|| {
                panic!("align-content:{value}, gap {row_gap}: render scene should publish")
            });
            assert_eq!(
                scene.texts().len(),
                2,
                "align-content:{value}, gap {row_gap}: both texts paint"
            );

            let grid = painted_frame(
                scene,
                OpaqueCssSrgb::new(233, 237, 242),
                "auto-row alignment Grid",
            );
            let fixed = painted_frame(
                scene,
                OpaqueCssSrgb::new(216, 221, 227),
                "auto-row alignment fixed item",
            );
            let mut text_boxes = scene
                .boxes()
                .iter()
                .filter(|render_box| {
                    matches!(render_box.paint(), RuntimePaint::Opaque(color)
                        if color == OpaqueCssSrgb::new(91, 159, 245))
                })
                .collect::<Vec<_>>();
            text_boxes.sort_by(|left, right| {
                left.frame_css_px().y().total_cmp(&right.frame_css_px().y())
            });
            assert_eq!(
                text_boxes.len(),
                2,
                "align-content:{value}, gap {row_gap}: both text boxes paint"
            );
            assert_frame_values(grid, [0.0, 0.0, 40.0, 40.0], "auto-row alignment Grid");

            let expected_frames = [
                [0.0, expected_y[0], 40.0, 10.0],
                [0.0, expected_y[1], 40.0, expected_heights[1]],
                [0.0, expected_y[2], 40.0, expected_heights[2]],
            ];
            let actual_frames = [
                fixed,
                {
                    let frame = text_boxes[0].frame_css_px();
                    [frame.x(), frame.y(), frame.width(), frame.height()]
                },
                {
                    let frame = text_boxes[1].frame_css_px();
                    [frame.x(), frame.y(), frame.width(), frame.height()]
                },
            ];
            for (index, (actual, expected)) in actual_frames.iter().zip(expected_frames).enumerate()
            {
                for (actual, expected) in actual.iter().zip(expected) {
                    assert!(
                        (*actual - expected).abs() <= 1.0 / 32.0,
                        "align-content:{value}, row-gap:{row_gap}px, frame {index}: expected {expected:?}, got {actual:?}"
                    );
                }
            }
            for (index, text) in scene.texts().iter().enumerate() {
                let expected = f64::from(expected_y[index + 1]);
                assert_eq!(
                    f64::from(text.origin_y_css_px()),
                    spinon_render::snap_text_origin(expected, 1.0),
                    "align-content:{value}, row-gap:{row_gap}px: text glyph origin should follow its item"
                );
                assert_eq!(text.source().style_revision(), completed.key.style_revision);
            }
        }
    }
}
