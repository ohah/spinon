use super::{FONT, scene_with_height};
use serde_json::Value;
use sha2::{Digest, Sha256};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-png.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-png.json"
));

#[test]
fn grid_png_and_text_match_chrome_at_both_widths() {
    compare_png_rows(HTML, REFERENCE, ".scaled { width:48px;", [48, 72], 0.);
}

pub(super) fn compare_png_rows(
    html: &str,
    reference: &str,
    rule: &str,
    [narrow, wide]: [u32; 2],
    tolerance: f32,
) {
    let hash = |data: &[u8]| {
        Sha256::digest(data)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let reference: Value = serde_json::from_str(reference).unwrap();
    assert_eq!(reference["inputSha256"], hash(html.as_bytes()));
    assert_eq!(reference["fontSha256"], hash(FONT));
    for (case, width) in [("narrow", narrow), ("wide", wide), ("narrow", narrow)] {
        let updated = rule.replace(&format!("{narrow}px"), &format!("{width}px"));
        let scene = scene_with_height(&html.replace(rule, &updated), 650.);
        assert_eq!(scene.boxes().len(), 35);
        assert_eq!(scene.texts().len(), 13);
        assert_eq!(scene.images().len(), 6);
        let expected = &reference[case];
        // 숨겨진 이미지는 DOM에만 있고 보이는 상자나 그리기 목록에는 없습니다.
        for (b, i) in super::document_boxes(&scene)[2..34]
            .iter()
            .zip((0..33).filter(|&i| i != 28))
        {
            let frame = b.frame_css_px();
            let rect: [f32; 4] = serde_json::from_value(expected["frames"][i].clone()).unwrap();
            let actual = [frame.x(), frame.y(), frame.width(), frame.height()];
            assert!(
                actual
                    .into_iter()
                    .zip(rect)
                    .all(|(a, b)| (a - b).abs() <= tolerance),
                "{case} {i} {actual:?} {rect:?}"
            );
            if let Some(lines) = expected["baselines"][i].as_array() {
                let text = scene
                    .texts()
                    .iter()
                    .find(|t| t.node_id() == b.node_id())
                    .unwrap();
                assert_eq!(lines.len(), 2);
                for (glyph, line) in [
                    text.glyphs().first().unwrap(),
                    text.glyphs().last().unwrap(),
                ]
                .into_iter()
                .zip(lines)
                {
                    assert_eq!(
                        text.origin_y_css_px() + glyph.baseline_y_px() as f32,
                        line.as_f64().unwrap() as f32,
                        "{case} {i}"
                    );
                }
            }
            if let Some(j) = [2, 7, 12, 17, 23, 29].iter().position(|&index| index == i) {
                let image = scene
                    .images()
                    .iter()
                    .find(|image| image.node_id() == b.node_id())
                    .unwrap();
                assert_eq!(
                    serde_json::json!([image.width(), image.height()]),
                    reference["natural"][j]
                );
                assert!(image.source().matches(scene.key()));
                assert_eq!(
                    image.object_style_revision(),
                    Some(scene.key().style_revision())
                );
                assert_eq!(
                    scene
                        .hit_test_css_point(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5)
                        .unwrap()
                        .node_id(),
                    image.node_id()
                );
                let object = image.object_rect_css_px(frame).unwrap();
                let dimensions = [object.x(), object.y(), object.width(), object.height()];
                let [x, y, _, _] = rect;
                let target = match i {
                    23 => [x, y + 12., 72., 36.],
                    29 => [x - 36., y, 72., 48.],
                    _ => rect,
                };
                assert_eq!(dimensions, target);
            }
        }
    }
}

fn example(body: &str) -> String {
    let (start, _) = HTML.split_once("<body>").unwrap();
    let png = HTML
        .split_once("src=\"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    format!(
        r#"{start}<body>{}<main id="app">Spinon</main></body></html>"#,
        body.replace("@png", png)
    )
}

#[test]
fn grid_png_layout_and_draw_visibility_match_chrome() {
    use super::{CurrentLayoutInputs, StyleRevision, build_runtime_render_snapshot, prepared_html};
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let cases = reference["edgeCases"].as_array().unwrap();
    assert_eq!(cases.len(), 29);
    for (i, case) in cases.iter().enumerate() {
        let source = case["scene"].as_str().unwrap();
        let (snapshot, root, styles, input) = prepared_html(&example(source), 650.);
        let viewport = styles.viewport;
        let output = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &snapshot,
            root,
            styles,
            viewport,
            input.resources().unwrap(),
        )
        .unwrap();
        let expected: Vec<[f32; 4]> = serde_json::from_value(case["frames"].clone()).unwrap();
        let visible_indices: Vec<usize> =
            serde_json::from_value(case["visibleImages"].clone()).unwrap();
        let mut elements = Vec::new();
        let mut actual = Vec::new();
        // display가 유지된 모든 셀을 먼저 검사합니다. 크기가 0인 셀도 행의 정렬에 참여합니다.
        for (&id, &handle) in &input.node_handles {
            let spinon_core::HostNodeKind::Element(element) = snapshot.node(handle).unwrap().kind()
            else {
                continue;
            };
            if !matches!(element.local_name(), "div" | "img") {
                continue;
            }
            let f = output.layout.frames[&id];
            let rect = [f.x, f.y, f.width, f.height];
            elements.push(id);
            actual.push(rect);
        }
        assert_eq!(actual, expected, "{i} {source}");
        let current =
            CurrentLayoutInputs::for_host_document(&snapshot, StyleRevision::INITIAL, viewport);
        let scene = build_runtime_render_snapshot(&snapshot, root, &output, current).unwrap();
        let scene = super::super::attach(&snapshot, root, &output, &input, None, scene).unwrap();
        assert_eq!(
            scene
                .images()
                .iter()
                .map(|img| img.node_id())
                .collect::<Vec<_>>(),
            visible_indices
                .into_iter()
                .map(|index| elements[index])
                .collect::<Vec<_>>(),
            "{i} {source}"
        );
    }
}

const FIXED: &str = r#"<div class="row"><div class="grid"><img class="fit" src="@png"><div class="text">H</div></div><div class="label">H</div></div>"#;

#[test]
fn grid_png_rejects_missing_pending_or_stale_metadata_even_with_both_axes_fixed() {
    use spinon_layout::{
        LayoutError, LayoutIntrinsicSize as Size, LayoutIntrinsicSizeSnapshot, LayoutSourceRevision,
    };
    use spinon_style_to_layout::{
        StyleLayoutError::Layout, compute_root_html_layout_with_resources,
    };
    let (snapshot, root, styles, input) = super::prepared_html(&example(FIXED), 650.);
    let valid = input.resources().unwrap().intrinsic_sizes.unwrap();
    let (&id, &size) = valid.sizes().first_key_value().unwrap();
    let check = |sizes| {
        let mut resources = input.resources().unwrap();
        resources.intrinsic_sizes = sizes;
        compute_root_html_layout_with_resources(
            &snapshot,
            root,
            styles.clone(),
            styles.viewport,
            resources,
        )
        .err()
        .unwrap()
    };
    assert!(matches!(check(None), Layout(LayoutError::MissingIntrinsicSize(node)) if node == id));
    let resource = |source, size| {
        Some(LayoutIntrinsicSizeSnapshot::new(source, valid.revision(), [(id, size)]).unwrap())
    };
    for invalid in [
        Size::new(0., 0.),
        Size::no_natural_dimensions(),
        Size::new(24., 0.),
        Size::new(f32::NAN, 16.),
    ] {
        assert!(matches!(
            check(resource(valid.source(), invalid)),
            Layout(LayoutError::UnsupportedIntrinsicSizing{ node, .. }) if node == id
        ));
    }
    assert!(matches!(
        check(resource(LayoutSourceRevision::default(), size)),
        Layout(LayoutError::IntrinsicSizeSourceMismatch { .. })
    ));
}

#[test]
fn grid_png_failure_does_not_publish_a_partial_frame() {
    let good = example(FIXED);
    for (source, code, property) in [
        (
            HTML.replace("class=\"gone\"", "class=\"fit\""),
            "invalid_root_html_png",
            None,
        ),
        (
            example(&FIXED.replace("@png", "https://spinon.invalid/never.png")),
            "unsupported_root_html_image_source",
            None,
        ),
        (
            example(&FIXED.replace("<img", "<img srcset='x 2x'")),
            "unsupported_root_html_image",
            None,
        ),
        (
            good.replace("class=\"row\"", ""),
            "unsupported_computed_value",
            Some("grid-item"),
        ),
        (
            good.replace(
                "grid-template-rows:80px",
                "height:50%;grid-template-rows:1fr",
            ),
            "unsupported_computed_value",
            Some("height"),
        ),
        (
            good.replace("width:72px;", "width:max-content;"),
            "unsupported_computed_value",
            Some("width"),
        ),
    ] {
        let result = super::render(&source);
        assert_eq!(
            result.state,
            crate::RuntimeLayoutState::Failed,
            "{result:?}"
        );
        assert!(result.completed.is_none());
        let error = result.error.unwrap();
        assert!(error.node_id.is_some(), "{error:?}");
        assert_eq!(error.code, code, "{error:?}");
        if property.is_some() {
            assert_eq!(error.property.as_deref(), property);
        }
    }
}
