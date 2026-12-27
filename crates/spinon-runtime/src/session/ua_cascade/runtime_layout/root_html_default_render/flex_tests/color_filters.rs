//! 색상 필터의 합성 순서, 입력과 위치 기준을 확인합니다.
use super::raster::Raster;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c23/root-html-color-filters.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-color-filters.json"
));

#[test]
fn colors_and_input_match_chrome_before_and_after_change() {
    let reference: serde_json::Value = serde_json::from_str(REFERENCE).unwrap();
    let changed = HTML.replace("<body>", r#"<body class="swap">"#);
    let mut first = None;
    for (state, html) in [("initial", HTML), ("changed", changed.as_str())] {
        let (document, _, _, input) = super::prepared_html(html, 520.);
        let layout = super::render_at_height(html, 520.);
        let completed = layout.completed.unwrap();
        let scene = completed.render_snapshot.as_ref().unwrap();
        let bounds: Vec<_> = scene
            .boxes()
            .iter()
            .map(|b| (b.node_id(), b.frame_css_px()))
            .collect();
        assert_eq!(bounds.len(), 38);
        assert_eq!(first.get_or_insert_with(|| bounds.clone()), &bounds);
        let raster = Raster::new(scene, [360, 520], [237., 242., 247.]);
        type Sample = (i32, i32, String, u8, u8, u8);
        let cases: Vec<[Sample; 3]> = serde_json::from_value(reference[state].clone()).unwrap();
        assert_eq!(cases.len(), 15);
        for (x, y, tag, r, g, b) in cases.into_iter().flatten() {
            let actual = raster.at([x, y]);
            for (channel, expected) in actual.into_iter().zip([r, g, b]) {
                assert!(
                    (channel - f64::from(expected)).abs() <= 3.,
                    "{state} ({x},{y}) {actual:?} != {:?}",
                    [r, g, b]
                );
            }
            let hit = scene.hit_test_css_point(x as f32, y as f32).unwrap();
            let node = document
                .node(input.node_handles[&hit.node_id().originating_element()])
                .unwrap();
            let spinon_core::HostNodeKind::Element(element) = node.kind() else {
                panic!("입력 대상이 요소여야 합니다")
            };
            assert_eq!(element.local_name(), tag, "{state} ({x},{y})");
        }
    }
}

#[test]
fn filter_creates_a_containing_block_even_for_identity() {
    for position in ["fixed", "absolute"] {
        let html = format!(
            r#"<!doctype html><html><body style="margin:0"><div style="margin:30px 40px;filter:brightness(1)"><div style="position:{position};left:5px;top:7px;width:10px;height:10px;background:red"></div></div></body></html>"#
        );
        let scene = super::scene_for(&html);
        let raster = Raster::new(&scene, [90, 90], [255.; 3]);
        assert_eq!(raster.at([46, 38]), [255., 0., 0.], "{position}");
        assert_eq!(raster.at([6, 8]), [255.; 3], "{position}");
    }
}

#[test]
fn root_filters_the_propagated_background_and_body_does_not() {
    for (root, body, expected) in [
        ("invert(1)", "none", [0., 255., 255.]),
        ("none", "invert(1)", [255., 0., 0.]),
    ] {
        let html = format!(
            r#"<!doctype html><html style="filter:{root}"><body style="height:20px;background:red;filter:{body}"></body></html>"#
        );
        let scene = super::scene_for(&html);
        let [r, g, b, a] = scene.page_background().unwrap();
        assert_eq!(a, 255);
        let raster = Raster::new(&scene, [80, 80], [r, g, b].map(f64::from));
        assert_eq!(raster.at([15, 60]), expected);
        assert_eq!(raster.at([15, 15]), expected);
    }
}

#[test]
fn supports_only_advertises_drawable_filters() {
    let html = r#"<!doctype html><html><head><style>
        body { margin:0 } div { width:20px; height:20px; background:red }
        @supports (filter:invert(1)) { div { filter:invert(1) } }
        @supports (filter:brightness(2) blur(3px)) { div { background:blue } }
    </style></head><body><div></div></body></html>"#;
    let scene = super::scene_for(html);
    assert_eq!(
        Raster::new(&scene, [20, 20], [255.; 3]).at([4, 4]),
        [0., 255., 255.]
    );
}

#[test]
fn unsupported_functions_and_overflow_are_rejected_as_a_whole() {
    let failure = |filters: &str, depth: usize| {
        let open = format!(r#"<div style="filter:{filters};opacity:.9">"#).repeat(depth);
        let body = format!("{open}글{}", "</div>".repeat(depth));
        let layout = super::render(&format!("<!doctype html><html><body>{body}</body></html>"));
        layout
            .error
            .and_then(|error| error.property)
            .map(|s| s.split(':').next().unwrap().to_owned())
    };
    assert_eq!(failure(&"invert(1) ".repeat(16), 8), None);
    assert_eq!(
        failure(&"invert(1) ".repeat(17), 1).as_deref(),
        Some("filter")
    );
    assert_eq!(failure("invert(1)", 9).as_deref(), Some("filter"));
    for value in [
        "invert(1) blur(1px)",
        "drop-shadow(1px 1px black)",
        "var(--x,blur(1px))",
    ] {
        assert_eq!(failure(value, 1).as_deref(), Some("filter"), "{value}");
    }
}

#[test]
fn transparent_filter_does_not_hide_transformed_background() {
    let html = r#"<!doctype html><html><body style="margin:0"><div style="width:20px;height:20px;background:red;transform:translateX(5px)"><div style="width:20px;height:20px;background:blue;filter:opacity(0)"></div></div></body></html>"#;
    let scene = super::scene_for(html);
    let raster = Raster::new(&scene, [40, 40], [255.; 3]);
    assert_eq!(raster.at([12, 10]), [255., 0., 0.]);
}

#[test]
fn filtered_descendant_cannot_outpaint_a_higher_sibling() {
    let html = r#"<!doctype html><html><head><style>
        body { margin:0 } div { width:20px;height:20px }
        .front, .back { position:absolute;top:0;left:0 }
        .front { z-index:1;background:red }
        .back { z-index:2;background:blue }
    </style></head><body><div class="front"></div><div style="filter:invert(150%)"><div class="back"></div></div></body></html>"#;
    let scene = super::scene_for(html);
    let raster = Raster::new(&scene, [30, 30], [255.; 3]);
    assert_eq!(raster.at([10, 10]), [255., 0., 0.]);
}
