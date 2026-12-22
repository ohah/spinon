use serde_json::Value;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-columns.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-columns.json"
));

#[test]
fn grid_columns_match_chrome_when_a_label_rewraps() {
    super::grid_png::compare_png_rows(
        HTML,
        REFERENCE,
        ".grid { display:grid; width:128px;",
        [128, 224],
        1. / 64.,
    );
}

#[test]
fn grid_columns_respect_content_minima_and_gaps() {
    compare_track_cases(HTML, REFERENCE, 52, 650.);
}

pub(super) fn compare_track_cases(
    html: &str,
    reference: &str,
    expected_count: usize,
    viewport_height: f32,
) {
    let (start, _) = html.split_once("<body>").unwrap();
    let png = html
        .split_once("src=\"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    let reference: Value = serde_json::from_str(reference).unwrap();
    let cases = reference["edgeCases"].as_array().unwrap();
    assert_eq!(cases.len(), expected_count);
    for (i, v) in cases.iter().enumerate() {
        let markup = v["scene"].as_str().unwrap().replace("@png", png);
        let html = format!(r#"{start}<body>{markup}<main id="app">Spinon</main></body></html>"#);
        let (snapshot, root, styles, input) = super::prepared_html(&html, viewport_height);
        let viewport = styles.viewport;
        let output = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &snapshot,
            root,
            styles,
            viewport,
            input.resources().unwrap(),
        )
        .unwrap();
        let expected: Vec<[f32; 4]> = serde_json::from_value(v["frames"].clone()).unwrap();
        let current = super::CurrentLayoutInputs::for_host_document(
            &snapshot,
            super::StyleRevision::INITIAL,
            viewport,
        );
        let scene =
            super::build_runtime_render_snapshot(&snapshot, root, &output, current).unwrap();
        let scene = super::super::attach(&snapshot, root, &output, &input, None, scene).unwrap();
        let mut count = 0;
        for (&id, &handle) in &input.node_handles {
            let spinon_core::HostNodeKind::Element(element) = snapshot.node(handle).unwrap().kind()
            else {
                continue;
            };
            if !matches!(element.local_name(), "div" | "img") {
                continue;
            }
            let Some(f) = output.layout.frames.get(&id) else {
                assert!(markup.contains("display:none") && count == 2);
                assert!(!scene.boxes().iter().any(|b| b.node_id() == id));
                assert_eq!(expected[count], [0.; 4]);
                count += 1;
                continue;
            };
            let actual = [f.x, f.y, f.width, f.height];
            let rect = expected[count];
            assert!(
                actual
                    .into_iter()
                    .zip(rect)
                    .all(|(a, b)| (a - b).abs() <= 1. / 64.),
                "case {i} {count} {actual:?} vs {rect:?}"
            );
            if let Some(lines) = v["baselines"][count].as_array() {
                assert_eq!(lines.len(), 2);
                let text = scene.texts().iter().find(|t| t.node_id() == id).unwrap();
                for (glyph, value) in [
                    text.glyphs().first().unwrap(),
                    text.glyphs().last().unwrap(),
                ]
                .into_iter()
                .zip(lines)
                {
                    let y = text.origin_y_css_px() + glyph.baseline_y_px() as f32;
                    assert!(
                        (y - value.as_f64().unwrap() as f32).abs() <= 1. / 64.,
                        "case {i} {count} {y} {value}"
                    );
                }
            }
            count += 1;
        }
        assert_eq!(count, expected.len());
    }
}

#[test]
fn grid_columns_zero_width_preserves_text_and_clip() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for overflow in ["hidden", "visible"] {
        let html = format!(
            r#"{start}<body><div class="row"><div class="grid first" style="grid-template-columns:0% 1fr"><div class="text" style="overflow:{overflow}">H</div><div class="text">H</div></div><div class="label">H</div></div><main id="app">Spinon</main></body></html>"#
        );
        // Grid 항목의 overflow:hidden은 아직 레이아웃 계약에 포함되지 않는다.
        if overflow == "hidden" {
            let layout = super::render(&html);
            assert!(layout.completed.is_none());
            let error = layout.error.unwrap();
            assert_eq!(error.code, "unsupported_computed_value");
            assert_eq!(error.property.as_deref(), Some("overflow-x"));
            continue;
        }
        let scene = super::scene_with_height(&html, 650.);
        let owner = &super::document_boxes(&scene)[4];
        let frame = owner.frame_css_px();
        assert_eq!(frame.width(), 0.);
        let text = scene
            .texts()
            .iter()
            .find(|t| t.node_id() == owner.node_id())
            .unwrap();
        assert!(!text.glyphs().is_empty());
        assert!(text.clip_css_px().contains(frame.x() + 1., frame.y() + 2.));
        // 너비가 0이어도 옆 칸과의 간격으로 넘친 글자는 Chrome처럼 입력을 받는다.
        assert_eq!(
            scene
                .hit_test_css_point(frame.x() + 1., frame.y() + 2.)
                .unwrap()
                .node_id(),
            owner.node_id()
        );
    }
}

#[test]
fn grid_columns_fixed_block_width_keeps_its_own_clip() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for overflow in ["hidden", "visible"] {
        let html = format!(
            r#"{start}<body><div style="width:0;overflow:{overflow}">H</div><main id="app">Spinon</main></body></html>"#
        );
        let scene = super::scene_with_height(&html, 650.);
        let frame = scene.boxes()[2].frame_css_px();
        assert_eq!(frame.width(), 0.);
        let text = &scene.texts()[0];
        assert_eq!(text.node_id(), scene.boxes()[2].node_id());
        assert_eq!(
            text.clip_css_px().contains(frame.x() + 1., frame.y() + 2.),
            overflow == "visible"
        );
    }
}
