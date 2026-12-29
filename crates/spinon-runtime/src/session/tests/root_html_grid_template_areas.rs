use super::*;

const SOURCE: &str = include_str!(
    "../../../../../tests/fixtures/css/c11/root-html-grid-template-areas-precomparison.html"
);
const FRACTION_SOURCE: &str = include_str!(
    "../../../../../tests/fixtures/css/c11/root-html-grid-fr-named-areas-runtime.html"
);
const INTRINSIC_AREA_SPAN_SOURCE: &str = include_str!(
    "../../../../../tests/fixtures/css/c11/root-html-grid-intrinsic-template-areas-runtime.html"
);
const INTRINSIC_AREA_MIN_CONTENT_SOURCE: &str = include_str!(
    "../../../../../tests/fixtures/css/c11/root-html-grid-intrinsic-area-min-content-runtime.html"
);
const INTRINSIC_AREA_MINMAX_SOURCE: &str = include_str!(
    "../../../../../tests/fixtures/css/c11/root-html-grid-intrinsic-area-minmax-runtime.html"
);
const INTRINSIC_AREA_ROWS_SOURCE: &str = include_str!(
    "../../../../../tests/fixtures/css/c11/root-html-grid-intrinsic-area-rows-runtime.html"
);
const PERCENTAGE_CASES: [(&str, &str); 4] = [
    (
        "both-axes",
        include_str!(
            "../../../../../spec/internal/evidence/c11-root-html-grid-area-percentage-precomparison-2026-11-02/both-axes.html"
        ),
    ),
    (
        "mixed-px-percent",
        include_str!(
            "../../../../../spec/internal/evidence/c11-root-html-grid-area-percentage-precomparison-2026-11-02/mixed-px-percent.html"
        ),
    ),
    (
        "overflowing-columns",
        include_str!(
            "../../../../../spec/internal/evidence/c11-root-html-grid-area-percentage-precomparison-2026-11-02/overflowing-columns.html"
        ),
    ),
    (
        "zero-track",
        include_str!(
            "../../../../../spec/internal/evidence/c11-root-html-grid-area-percentage-precomparison-2026-11-02/zero-track.html"
        ),
    ),
];

fn run(source: &str) -> (RuntimeSession, crate::session::RuntimeLayoutSnapshot) {
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(source)
        .expect("parsed root HTML should initialize the default runtime");
    let mut media = spinon_style::CssMediaEnvironment::MOBILE;
    media.color_scheme = spinon_style::CssColorScheme::Light;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .expect("root metadata should configure the CSS environment");
    let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
    (session, layout)
}

fn frame_for_paint(
    scene: &spinon_render::RuntimeRenderSnapshot,
    expected: spinon_render::OpaqueCssSrgb,
) -> [f32; 4] {
    let render_box = scene
        .boxes()
        .iter()
        .find(|render_box| {
            matches!(
                render_box.paint(),
                spinon_render::RuntimePaint::Opaque(color) if color == expected
            )
        })
        .expect("semantic area item should have its computed paint");
    let frame = render_box.frame_css_px();
    [frame.x(), frame.y(), frame.width(), frame.height()]
}

fn area_frames(scene: &spinon_render::RuntimeRenderSnapshot) -> [[f32; 4]; 3] {
    [
        frame_for_paint(scene, spinon_render::OpaqueCssSrgb::new(229, 72, 77)),
        frame_for_paint(scene, spinon_render::OpaqueCssSrgb::new(58, 143, 91)),
        frame_for_paint(scene, spinon_render::OpaqueCssSrgb::new(10, 132, 255)),
    ]
}

fn assert_frame_close(actual: [f32; 4], expected: [f32; 4], name: &str) {
    assert_frame_close_with_tolerance(actual, expected, name, 0.02);
}

fn assert_frame_close_with_tolerance(
    actual: [f32; 4],
    expected: [f32; 4],
    name: &str,
    tolerance: f32,
) {
    for (index, (actual_component, expected_component)) in actual.iter().zip(expected).enumerate() {
        assert!(
            actual_component.is_finite()
                && (*actual_component - expected_component).abs() <= tolerance,
            "{name} frame component {index}: actual={actual_component}, expected={expected_component}, tolerance={tolerance}, full actual={actual:?}"
        );
    }
}

#[test]
fn c11_1_default_root_html_runtime_places_semantic_named_areas_independent_of_source_order() {
    let (session, baseline) = run(SOURCE);
    assert_eq!(
        baseline.state,
        crate::session::RuntimeLayoutState::Ready,
        "{baseline:?}; cascade={:?}",
        session.ua_cascade_snapshot()
    );
    let completed = baseline
        .completed
        .expect("named-area Grid layout should complete");
    let scene = completed
        .render_snapshot
        .as_ref()
        .expect("default Root HTML runtime should publish the named-area scene");
    assert_eq!(
        frame_for_paint(scene, spinon_render::OpaqueCssSrgb::new(16, 24, 32)),
        [0.0, 0.0, 120.0, 70.0]
    );
    let expected = [
        [0.0, 0.0, 120.0, 20.0],
        [0.0, 20.0, 40.0, 50.0],
        [40.0, 20.0, 80.0, 50.0],
    ];
    assert_eq!(area_frames(scene), expected);

    let cascade = session.ua_cascade_snapshot();
    assert_eq!(cascade.state, RuntimeUaCascadeState::Ready);
    let cascade_completed = cascade
        .completed
        .expect("named-area typed styles should complete");
    assert_eq!(
        completed.key, cascade_completed.key,
        "layout and typed areas must use one document/style/environment revision"
    );
    let styles = &cascade_completed.roots[0].styles;
    let grid = styles
        .elements
        .iter()
        .find_map(|style| style.grid_layout.as_ref())
        .expect("the typed root Grid should reach the layout projector");
    assert_eq!(
        grid.template_areas
            .as_ref()
            .map(|areas| (areas.rows, areas.columns)),
        Some((2, 2))
    );

    let reordered = SOURCE
        .replace("#layout", "#renamed-grid")
        .replace("id=\"layout\"", "id=\"renamed-grid\"")
        .replace("data-area", "data-zone")
        .replace(
            "<div data-zone=\"content\"></div>\n      <div data-zone=\"header\"></div>\n      <div data-zone=\"side\"></div>",
            "<div data-zone=\"side\"></div>\n      <div data-zone=\"content\"></div>\n      <div data-zone=\"header\"></div>",
        );
    let (_, reordered) = run(&reordered);
    assert_eq!(
        reordered.state,
        crate::session::RuntimeLayoutState::Ready,
        "renamed selectors and reordered items should preserve named placement: {reordered:?}"
    );
    let reordered_scene = reordered
        .completed
        .and_then(|completed| completed.render_snapshot.clone())
        .expect("reordered named-area Grid should publish a scene");
    assert_eq!(area_frames(&reordered_scene), expected);
}

#[test]
fn c11_1_default_root_html_runtime_combines_named_areas_with_definite_fraction_tracks() {
    let (session, layout) = run(FRACTION_SOURCE);
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "fractional named-area Grid should be admitted: {layout:?}; cascade={:?}",
        session.ua_cascade_snapshot()
    );
    let completed = layout
        .completed
        .expect("fractional named-area Grid layout should complete");
    let scene = completed
        .render_snapshot
        .as_ref()
        .expect("fractional named-area Grid should publish the default Root HTML scene");
    assert_frame_close(
        frame_for_paint(scene, spinon_render::OpaqueCssSrgb::new(16, 24, 32)),
        [0.0, 0.0, 120.0, 70.0],
        "fractional named-area root",
    );
    let expected = [
        [0.0, 0.0, 120.0, 70.0 / 3.0],
        [0.0, 70.0 / 3.0, 40.0, 140.0 / 3.0],
        [40.0, 70.0 / 3.0, 80.0, 140.0 / 3.0],
    ];
    for (index, (actual, expected)) in area_frames(scene).into_iter().zip(expected).enumerate() {
        assert_frame_close(actual, expected, ["header", "side", "content"][index]);
    }

    let cascade = session.ua_cascade_snapshot();
    let cascade_completed = cascade
        .completed
        .expect("fractional area typed style should complete");
    assert_eq!(completed.key, cascade_completed.key);
    let root_grid = cascade_completed.roots[0]
        .styles
        .elements
        .iter()
        .find(|style| style.grid_layout.is_some())
        .and_then(|style| style.grid_layout.as_ref())
        .expect("fractional named-area root should retain typed tracks");
    assert_eq!(
        root_grid.columns,
        [
            spinon_style::ComputedCssGridTrackSize::Fraction(1.0),
            spinon_style::ComputedCssGridTrackSize::Fraction(2.0),
        ]
    );
    assert_eq!(root_grid.rows, root_grid.columns);
    assert_eq!(
        root_grid
            .template_areas
            .as_ref()
            .map(|areas| (areas.rows, areas.columns)),
        Some((2, 2))
    );

    let reordered_source = FRACTION_SOURCE
        .replace("#layout", "#renamed-grid")
        .replace("id=\"layout\"", "id=\"renamed-grid\"")
        .replace("data-area", "data-zone")
        .replace(
            "<div data-zone=\"content\"></div>\n      <div data-zone=\"header\"></div>\n      <div data-zone=\"side\"></div>",
            "<div data-zone=\"side\"></div>\n      <div data-zone=\"content\"></div>\n      <div data-zone=\"header\"></div>",
        );
    let (_, reordered) = run(&reordered_source);
    assert_eq!(
        reordered.state,
        crate::session::RuntimeLayoutState::Ready,
        "renamed selector and source order must not block fractional named areas: {reordered:?}"
    );
    let reordered_scene = reordered
        .completed
        .and_then(|completed| completed.render_snapshot.clone())
        .expect("reordered fractional named areas should publish a scene");
    for (index, (actual, expected)) in area_frames(&reordered_scene)
        .into_iter()
        .zip(expected)
        .enumerate()
    {
        assert_frame_close(
            actual,
            expected,
            ["reordered header", "reordered side", "reordered content"][index],
        );
    }
}

#[test]
fn c11_1_default_root_html_runtime_combines_intrinsic_tracks_with_a_spanning_named_area() {
    let (session, layout) = run(INTRINSIC_AREA_SPAN_SOURCE);
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "intrinsic tracks with a spanning named area should be admitted atomically: failure={:?}",
        layout.error,
    );
    let scene = layout
        .completed
        .as_ref()
        .and_then(|completed| completed.render_snapshot.as_ref())
        .expect("the intrinsic named-area Grid should publish a render scene");
    let actual = area_frames(scene);
    let expected = [
        [0.0, 0.0, 12.046875, 33.0],
        [12.046875, 0.0, 227.953_13, 33.0],
        [12.046875, 33.0, 227.953_13, 87.0],
    ];
    for (index, (actual, expected)) in actual.into_iter().zip(expected).enumerate() {
        assert_frame_close_with_tolerance(
            actual,
            expected,
            [
                "two-track wide area",
                "third-column tail area",
                "third-column foot area",
            ][index],
            0.5,
        );
    }
    assert_frame_close_with_tolerance(
        frame_for_paint(scene, spinon_render::OpaqueCssSrgb::new(245, 166, 35)),
        [0.0, 33.0, 6.015625, 87.0],
        "first exposed intrinsic column",
        0.5,
    );
    assert_frame_close_with_tolerance(
        frame_for_paint(scene, spinon_render::OpaqueCssSrgb::new(175, 82, 222)),
        [6.015625, 33.0, 6.03125, 87.0],
        "second exposed intrinsic column",
        0.5,
    );

    let cascade = session.ua_cascade_snapshot();
    assert_eq!(cascade.state, RuntimeUaCascadeState::Ready);
    let cascade_completed = cascade
        .completed
        .expect("intrinsic named-area styles should complete");
    let layout_completed = layout
        .completed
        .as_ref()
        .expect("intrinsic named-area layout should complete");
    assert_eq!(
        layout_completed.key, cascade_completed.key,
        "area placement and intrinsic tracks must use one style revision"
    );
    let grid = cascade_completed.roots[0]
        .styles
        .elements
        .iter()
        .find_map(|style| style.grid_layout.as_ref())
        .expect("the computed Root HTML Grid should retain its template");
    assert_eq!(
        grid.columns,
        [
            spinon_style::ComputedCssGridTrackSize::MinContent,
            spinon_style::ComputedCssGridTrackSize::MinContent,
            spinon_style::ComputedCssGridTrackSize::Fraction(1.0),
        ]
    );
    assert_eq!(
        grid.rows,
        [
            spinon_style::ComputedCssGridTrackSize::MaxContent,
            spinon_style::ComputedCssGridTrackSize::Fraction(1.0),
        ]
    );
    assert_eq!(
        grid.template_areas
            .as_ref()
            .map(|areas| (areas.rows, areas.columns, areas.areas.len())),
        Some((2, 3, 5))
    );
}

#[test]
fn c11_1_default_root_html_runtime_combines_min_content_tracks_with_named_areas() {
    let (_, layout) = run(INTRINSIC_AREA_MIN_CONTENT_SOURCE);
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "min-content named-area Grid should be admitted: {:?}",
        layout.error
    );
    let scene = layout
        .completed
        .as_ref()
        .and_then(|completed| completed.render_snapshot.as_ref())
        .expect("min-content named-area Grid should publish a render scene");
    let expected = [
        [0.0, 0.0, 12.046875, 22.0],
        [12.046875, 0.0, 227.953_13, 22.0],
        [0.0, 22.0, 240.0, 98.0],
    ];
    for (index, (actual, expected)) in area_frames(scene).into_iter().zip(expected).enumerate() {
        assert_frame_close_with_tolerance(
            actual,
            expected,
            ["min-content area", "flexible area", "two-column footer"][index],
            0.5,
        );
    }
}

#[test]
fn c11_1_default_root_html_runtime_combines_minmax_tracks_with_named_areas() {
    let (_, layout) = run(INTRINSIC_AREA_MINMAX_SOURCE);
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "minmax named-area Grid should be admitted: {:?}",
        layout.error
    );
    let scene = layout
        .completed
        .as_ref()
        .and_then(|completed| completed.render_snapshot.as_ref())
        .expect("minmax named-area Grid should publish a render scene");
    let expected = [
        [0.0, 0.0, 30.109375, 11.0],
        [30.109375, 0.0, 209.890_63, 11.0],
        [0.0, 11.0, 240.0, 109.0],
    ];
    for (index, (actual, expected)) in area_frames(scene).into_iter().zip(expected).enumerate() {
        assert_frame_close_with_tolerance(
            actual,
            expected,
            ["minmax area", "flexible area", "two-column footer"][index],
            0.5,
        );
    }
}

#[test]
fn c11_1_default_root_html_runtime_combines_intrinsic_rows_with_named_areas() {
    let (_, layout) = run(INTRINSIC_AREA_ROWS_SOURCE);
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "intrinsic-row named-area Grid should be admitted: {:?}",
        layout.error
    );
    let scene = layout
        .completed
        .as_ref()
        .and_then(|completed| completed.render_snapshot.as_ref())
        .expect("intrinsic-row named-area Grid should publish a render scene");
    assert_frame_close_with_tolerance(
        frame_for_paint(scene, spinon_render::OpaqueCssSrgb::new(229, 72, 77)),
        [0.0, 0.0, 32.0, 22.0],
        "min-content row",
        0.5,
    );
    assert_frame_close_with_tolerance(
        frame_for_paint(scene, spinon_render::OpaqueCssSrgb::new(58, 143, 91)),
        [0.0, 22.0, 32.0, 33.0],
        "max-content row",
        0.5,
    );
}

#[test]
fn c11_1_default_root_html_runtime_combines_named_areas_with_percentage_tracks() {
    use spinon_render::OpaqueCssSrgb;
    use spinon_style::ComputedCssGridTrackSize::{LengthPx, Percentage};

    let cases = [
        (
            "both-axes",
            [Percentage(0.25), Percentage(0.75)],
            [Percentage(0.2), Percentage(0.8)],
            [
                [0.0, 0.0, 120.0, 14.0],
                [0.0, 14.0, 30.0, 56.0],
                [30.0, 14.0, 90.0, 56.0],
            ],
        ),
        (
            "mixed-px-percent",
            [LengthPx(40.0), Percentage(0.5)],
            [Percentage(0.2), LengthPx(50.0)],
            [
                [0.0, 0.0, 100.0, 14.0],
                [0.0, 14.0, 40.0, 50.0],
                [40.0, 14.0, 60.0, 50.0],
            ],
        ),
        (
            "overflowing-columns",
            [Percentage(1.2), Percentage(0.1)],
            [Percentage(0.2), Percentage(0.8)],
            [
                [0.0, 0.0, 156.0, 14.0],
                [0.0, 14.0, 144.0, 56.0],
                [144.0, 14.0, 12.0, 56.0],
            ],
        ),
        (
            "zero-track",
            [Percentage(0.0), Percentage(1.0)],
            [Percentage(0.2), Percentage(0.8)],
            [
                [0.0, 0.0, 120.0, 14.0],
                [0.0, 14.0, 0.0, 56.0],
                [0.0, 14.0, 120.0, 56.0],
            ],
        ),
    ];
    let colors = [
        OpaqueCssSrgb::new(238, 51, 51),
        OpaqueCssSrgb::new(51, 170, 51),
        OpaqueCssSrgb::new(51, 102, 204),
    ];

    for ((name, source), (expected_name, columns, rows, expected_frames)) in
        PERCENTAGE_CASES.iter().zip(cases)
    {
        assert_eq!(
            *name, expected_name,
            "fixed source order is part of the matrix"
        );
        let (session, layout) = run(source);
        assert_eq!(
            layout.state,
            crate::session::RuntimeLayoutState::Ready,
            "{name}: percentage named-area scene should be admitted: {layout:?}; cascade={:?}",
            session.ua_cascade_snapshot()
        );
        let completed = layout
            .completed
            .expect("percentage named-area Grid layout should complete");
        let scene = completed
            .render_snapshot
            .as_ref()
            .expect("percentage named-area Grid should publish a Root HTML scene");
        let cascade = session.ua_cascade_snapshot();
        let cascade_completed = cascade
            .completed
            .expect("percentage Grid typed styles should complete");
        assert_eq!(completed.key, cascade_completed.key, "{name} revision");
        let root_style = cascade_completed.roots[0]
            .styles
            .elements
            .iter()
            .find(|style| style.grid_layout.is_some())
            .expect("percentage named-area root should retain its computed style");
        assert_eq!(
            root_style.layout_dimensions.width,
            spinon_style::ComputedCssDimension::LengthPx(120.0),
            "{name} definite width basis"
        );
        assert_eq!(
            root_style.layout_dimensions.height,
            spinon_style::ComputedCssDimension::LengthPx(70.0),
            "{name} definite height basis"
        );
        let root_grid = root_style
            .grid_layout
            .as_ref()
            .expect("percentage named-area tracks should remain typed");
        assert_eq!(root_grid.columns, columns, "{name} columns");
        assert_eq!(root_grid.rows, rows, "{name} rows");
        assert_eq!(
            root_grid
                .template_areas
                .as_ref()
                .map(|areas| (areas.rows, areas.columns)),
            Some((2, 2)),
            "{name} area map"
        );
        let root_frame = completed
            .frames
            .iter()
            .find(|frame| frame.node_id == root_style.node_id.get())
            .expect("percentage named-area root should retain its layout frame");
        assert_frame_close(
            [
                root_frame.x,
                root_frame.y,
                root_frame.width,
                root_frame.height,
            ],
            [0.0, 0.0, 120.0, 70.0],
            &format!("{name} root"),
        );

        for (index, (color, expected)) in colors.into_iter().zip(expected_frames).enumerate() {
            let frame = scene
                .boxes()
                .iter()
                .find_map(|render_box| {
                    matches!(
                        render_box.paint(),
                        spinon_render::RuntimePaint::Opaque(actual) if actual == color
                    )
                    .then(|| {
                        let frame = render_box.frame_css_px();
                        [frame.x(), frame.y(), frame.width(), frame.height()]
                    })
                })
                .or_else(|| {
                    let style =
                        cascade_completed.roots[0]
                            .styles
                            .elements
                            .iter()
                            .find(|style| {
                                style.background_color.is_some_and(|background| {
                                    background.red == color.red()
                                        && background.green == color.green()
                                        && background.blue == color.blue()
                                })
                            })?;
                    let frame = completed
                        .frames
                        .iter()
                        .find(|frame| frame.node_id == style.node_id.get())?;
                    Some([frame.x, frame.y, frame.width, frame.height])
                })
                .unwrap_or_else(|| {
                    panic!(
                        "{name} semantic item {} should retain its layout frame",
                        index
                    )
                });
            assert_frame_close(
                frame,
                expected,
                &format!("{name} {}", ["header", "side", "content"][index]),
            );
        }
        if *name == "overflowing-columns" {
            assert_eq!(expected_frames[2][0], 144.0);
            assert!(expected_frames[0][2] > 120.0);
            assert!(expected_frames[2][0] >= 120.0);
        }
    }
}

#[test]
fn c11_1_invalid_area_declaration_uses_css_cascade_fallback() {
    let invalid_without_items = SOURCE
        .replace("\"header header\" \"side content\"", "1px")
        .replace("grid-area: header;", "")
        .replace("grid-area: side;", "")
        .replace("grid-area: content;", "")
        .replace(
            "background-color: #e5484d;",
            "width: 120px; height: 20px; background-color: #e5484d;",
        )
        .replace(
            "background-color: #3a8f5b;",
            "width: 40px; height: 50px; background-color: #3a8f5b;",
        )
        .replace(
            "background-color: #0a84ff;",
            "width: 80px; height: 50px; background-color: #0a84ff;",
        );
    let (session, result) = run(&invalid_without_items);
    assert_eq!(
        result.state,
        crate::session::RuntimeLayoutState::Ready,
        "CSS-invalid grid-template-areas should drop to computed none when item placement also falls back: {result:?}; cascade={:?}",
        session.ua_cascade_snapshot()
    );
}

#[test]
fn c11_1_failed_new_environment_does_not_retain_a_stale_named_area_scene() {
    let responsive = SOURCE.replace(
        "  </style>",
        concat!(
            "  @media (max-width: 500px) { [data-area=\"header\"] { overflow: clip; } }\n",
            "  @media (max-width: 400px) { [data-area=\"header\"] { scrollbar-width: thin; } }\n",
            "  </style>",
        ),
    );
    let (session, initial) = run(&responsive);
    assert_eq!(
        initial.state,
        crate::session::RuntimeLayoutState::Ready,
        "wide environment should produce the supported named-area scene: {initial:?}"
    );
    let initial_completed = initial.completed.expect("wide scene should complete");
    let initial_key = initial_completed.key;
    assert!(initial_completed.render_snapshot.is_some());

    let mut media = spinon_style::CssMediaEnvironment::MOBILE;
    media.color_scheme = spinon_style::CssColorScheme::Light;
    let clipped_environment = session
        .set_root_html_environment(460.0, 844.0, 1.0, media)
        .expect("the clipped viewport should update the environment revision");
    let clipped = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_eq!(clipped.state, crate::session::RuntimeLayoutState::Ready);
    let current = clipped
        .completed
        .expect("the clipped scene should complete");
    assert!(current.render_snapshot.is_some());
    assert_eq!(
        current.key.environment_revision,
        clipped_environment.environment_revision.get()
    );
    assert!(current.key.environment_revision > initial_key.environment_revision);

    let narrow_environment = session
        .set_root_html_environment(390.0, 844.0, 1.0, media)
        .expect("narrow viewport should update the environment revision");
    let narrow = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_eq!(
        narrow.state,
        crate::session::RuntimeLayoutState::Failed,
        "the media-query scrollbar width is not supported: {narrow:?}"
    );
    assert!(
        narrow.requested.is_some_and(|key| {
            key.environment_revision == narrow_environment.environment_revision.get()
                && key.environment_revision > current.key.environment_revision
        }),
        "the failed result must identify the newer environment revision: {narrow:?}"
    );
    assert!(
        narrow.completed.is_none(),
        "a failed newer request must not expose the prior named-area scene: {narrow:?}"
    );
    assert!(narrow.error.is_some());
}
