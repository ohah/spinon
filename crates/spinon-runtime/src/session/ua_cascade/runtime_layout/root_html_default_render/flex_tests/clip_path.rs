//! 모서리와 곡선에서 떨어진 점의 색과 입력 대상을 Chrome 159와 비교합니다.
use super::raster::Raster;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c23/root-html-clip-path.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-clip-path.json"
));

#[test]
fn shapes_clip_paint_and_input_without_moving_boxes() {
    let reference: serde_json::Value = serde_json::from_str(REFERENCE).unwrap();
    let changed = HTML.replace("<body>", r#"<body class="swap">"#);
    let mut first = None;
    let xs: [i32; 9] = serde_json::from_value(reference["xs"].clone()).unwrap();
    let ys: [i32; 7] = serde_json::from_value(reference["ys"].clone()).unwrap();
    for (state, html, count) in [("initial", HTML, 677), ("changed", changed.as_str(), 652)] {
        let (document, _, _, input) = super::prepared_html(html, 520.);
        let layout = super::render_at_height(html, 520.);
        assert!(layout.error.is_none(), "{:?}", layout.error);
        let completed = layout.completed.unwrap();
        let scene = completed.render_snapshot.as_ref().unwrap();
        let bounds: std::collections::BTreeMap<_, _> = scene
            .boxes()
            .iter()
            .map(|b| (b.node_id(), b.frame_css_px()))
            .collect();
        assert_eq!(bounds.len(), 43);
        assert_eq!(first.get_or_insert_with(|| bounds.clone()), &bounds);
        let raster = Raster::new(scene, [360, 520], [246., 249., 252.]);
        let cases: [[String; 7]; 12] = serde_json::from_value(reference[state].clone()).unwrap();
        let mut compared = 0;
        for (index, rows) in cases.iter().enumerate() {
            let left = 12 + (index % 3) as i32 * 116;
            let top = 56 + (index / 3) as i32 * 80;
            for (row, dy) in rows.iter().zip(ys) {
                assert_eq!(row.len(), xs.len());
                for (target, dx) in row.chars().zip(xs) {
                    let tag = match target {
                        'a' => "article",
                        'o' => "aside",
                        'd' => "div",
                        '-' => continue,
                        _ => panic!("기준에 없는 입력 대상"),
                    };
                    let [x, y] = [left + dx, top + dy];
                    let actual = raster.at([x, y]);
                    let rgb: [u8; 3] =
                        serde_json::from_value(reference["colors"][target.to_string()].clone())
                            .unwrap();
                    assert!(
                        actual
                            .into_iter()
                            .zip(rgb)
                            .all(|(a, b)| (a - f64::from(b)).abs() <= 3.),
                        "{state} {index} ({x},{y}) {actual:?} != {rgb:?}"
                    );
                    let hit = scene.hit_test_css_point(x as f32, y as f32).unwrap();
                    let node = document
                        .node(input.node_handles[&hit.node_id().originating_element()])
                        .unwrap();
                    let spinon_core::HostNodeKind::Element(element) = node.kind() else {
                        panic!("입력 대상이 요소여야 합니다")
                    };
                    assert_eq!(element.local_name(), tag, "{state} {index} ({x},{y})");
                    compared += 1;
                }
            }
        }
        assert_eq!(compared, count);
    }
}

#[test]
fn path_clips_positioned_children_without_changing_the_containing_block() {
    for positioning in ["absolute", "fixed"] {
        let html = format!(
            r#"<!doctype html><html><body style="margin:0"><div style="margin-left:20px;width:60px;height:60px;clip-path:inset(0 0 0 10px)"><div style="position:{positioning};top:0;left:0;width:40px;height:40px;background:red"></div></div></body></html>"#
        );
        let scene = super::scene_for(&html);
        let raster = Raster::new(&scene, [90, 90], [255.; 3]);
        for (x, expected) in [(22, [255.; 3]), (34, [255., 0., 0.]), (46, [255.; 3])] {
            assert_eq!(raster.at([x, 15]), expected, "{positioning} {x}");
        }
    }
}

#[test]
fn overflow_and_a_transformed_path_clip_together() {
    let html = r#"<!doctype html><html><body style="margin:0"><div style="overflow:hidden;width:50px;height:50px;border-radius:16px"><div style="width:60px;height:60px;background:red;transform:translate(10px,10px);clip-path:inset(8px)"></div></div></body></html>"#;
    let scene = super::scene_for(html);
    let raster = Raster::new(&scene, [80, 80], [255.; 3]);
    for p in [[15, 15], [47, 47], [53, 32], [32, 53]] {
        assert_eq!(raster.at(p), [255.; 3], "{p:?}")
    }
    assert_eq!(raster.at([20, 20]), [255., 0., 0.]);
}

#[test]
fn supports_checks_shapes_and_unsupported_boxes_report_the_property() {
    let html = r#"<!doctype html><html><head><style>
        body { margin:0 } div { width:20px;height:20px;background:red }
        @supports (clip-path:circle()) { div { clip-path:inset(5px) } }
        @supports (clip-path:polygon(0 0, 0 20px, 20px 20px)) { div { background:blue } }
    </style></head><body><div></div></body></html>"#;
    let scene = super::scene_for(html);
    let raster = Raster::new(&scene, [20, 20], [255.; 3]);
    assert_eq!(raster.at([3, 3]), [255.; 3]);
    assert_eq!(raster.at([8, 8]), [255., 0., 0.]);
    for (tag, path) in [
        ("div", "polygon(0 0, 0 20px, 20px 20px)"),
        ("div", "inset(10px) content-box"),
        ("span", "circle(50%)"),
    ] {
        let source = format!(
            r#"<!doctype html><html><body><{tag} style="clip-path:{path}">글</{tag}></body></html>"#
        );
        let failure = super::render(&source).error.unwrap();
        assert_eq!(
            failure.property.unwrap().split(':').next(),
            Some("clip-path")
        );
    }
}
