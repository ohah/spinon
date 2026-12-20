use super::{FONT, scene_with_height};
use serde_json::Value;
use sha2::{Digest, Sha256};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-inline-png.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-inline-png.json"
));

#[test]
fn inline_png_and_text_match_chrome_at_both_widths() {
    let hash = |data: &[u8]| {
        Sha256::digest(data)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    assert_eq!(reference["inputSha256"], hash(HTML.as_bytes()));
    assert_eq!(reference["fontSha256"], hash(FONT));
    for (case, width) in [("narrow", 72), ("wide", 108), ("narrow", 72)] {
        let scene = scene_with_height(
            &HTML.replace("width:72px;", &format!("width:{width}px;")),
            650.,
        );
        assert_eq!(scene.boxes().len(), 19);
        assert_eq!(scene.texts().len(), 7);
        assert_eq!(scene.images().len(), 5);
        let expected = &reference[case];
        // 첫 줄의 글자보다 이미지가 먼저 그려진다. 숨긴 img는 배치하지 않는다.
        let order = [0, 1, 2, 4, 6, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
        for (b, i) in scene.boxes()[2..18].iter().zip(order) {
            let frame = b.frame_css_px();
            let rect: [f32; 4] = serde_json::from_value(expected["frames"][i].clone()).unwrap();
            assert_eq!(
                [frame.x(), frame.y(), frame.width(), frame.height()],
                rect,
                "{case} {i}"
            );
            if let Some(lines) = expected["baselines"][i].as_array() {
                let text = scene
                    .texts()
                    .iter()
                    .find(|t| t.node_id() == b.node_id())
                    .unwrap();
                assert!(matches!(lines.len(), 1 | 2));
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
            if let Some(j) = [1, 6, 9, 13, 14].iter().position(|&index| index == i) {
                let image = scene
                    .images()
                    .iter()
                    .find(|image| image.node_id() == b.node_id())
                    .unwrap();
                assert_eq!(
                    serde_json::json!([image.width(), image.height()]),
                    reference["natural"][j]
                );
                let object = image.object_rect_css_px(frame).unwrap();
                let dimensions = [object.x(), object.y(), object.width(), object.height()];
                let [x, y, _, _] = rect;
                let target = match i {
                    13 => [x, y + 24., 96., 48.],
                    14 => [x - 60., y, 108., 72.],
                    _ => rect,
                };
                assert_eq!(dimensions, target);
            }
        }
    }
}

fn render(input: &str) -> crate::RuntimeLayoutSnapshot {
    let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(input).unwrap();
    session
        .set_root_html_environment(360., 650., 1., spinon_style::CssMediaEnvironment::MOBILE)
        .unwrap();
    session.wait_for_layout_snapshot(std::time::Duration::from_secs(5))
}

fn picture(attributes: &str, style: &str) -> String {
    format!(
        r#"<!doctype html><html><head><style>div{{display:flex;gap:10px}}img{{{style}}}</style></head><body><div><img {attributes}><main id="app">H</main></div></body></html>"#
    )
}

fn source() -> &'static str {
    HTML.split_once("<img ")
        .unwrap()
        .1
        .split_once('>')
        .unwrap()
        .0
}

#[test]
fn inline_png_errors_do_not_publish_an_incomplete_scene() {
    for (attribute, style, code) in [
        ("", "", "invalid_root_html_image_request"),
        (
            "src='https://spinon.invalid/never.png'",
            "",
            "unsupported_root_html_image_source",
        ),
        (
            "src='data:image/jpeg;base64,AAAA'",
            "",
            "unsupported_root_html_image_source",
        ),
        (
            "src='data:image/png;base64,???'",
            "",
            "invalid_root_html_png",
        ),
        (
            "src='data:image/png;base64,AAAA'",
            "",
            "invalid_root_html_png",
        ),
        (
            source(),
            "image-rendering:pixelated",
            "unsupported_root_html_default_render_style",
        ),
        (
            source(),
            "padding:1px",
            "unsupported_root_html_default_render_style",
        ),
        (
            source(),
            "border:2px solid blue",
            "unsupported_root_html_default_render_style",
        ),
        (source(), "visibility:collapse", "cascade_failed"),
        ("src='x' srcset='y 2x'", "", "unsupported_root_html_image"),
        ("src='x' sizes='10px'", "", "unsupported_root_html_image"),
        ("src='x' width='24'", "", "unsupported_root_html_image"),
        ("src='x' height='16'", "", "unsupported_root_html_image"),
        ("src='x' loading='lazy'", "", "unsupported_root_html_image"),
    ] {
        let layout = render(&picture(attribute, style));
        assert_eq!(
            layout.state,
            crate::RuntimeLayoutState::Failed,
            "{style} {layout:?}"
        );
        assert!(layout.completed.is_none());
        let error = layout.error.unwrap();
        assert_eq!(error.code, code, "{style} {error:?}");
        assert_eq!(error.node_id.is_some(), code != "cascade_failed");
    }
}

#[test]
fn inline_png_hidden_and_zero_width_preserve_flex_space_but_do_not_draw() {
    for (attr, style, x) in [
        ("src='broken'", "display:none", 8.),
        (source(), "visibility:hidden", 42.),
        (source(), "width:0;height:10px", 18.),
        (source(), "", 42.),
    ] {
        let layout = render(&picture(attr, style));
        assert_eq!(
            layout.state,
            crate::RuntimeLayoutState::Ready,
            "{style} {layout:?}"
        );
        let scene = layout.completed.unwrap().render_snapshot.clone().unwrap();
        assert_eq!(scene.images().len(), usize::from(style.is_empty()));
        assert_eq!(scene.texts().len(), 1);
        let label = scene
            .boxes()
            .iter()
            .find(|b| b.node_id() == scene.texts()[0].node_id())
            .unwrap();
        assert_eq!(label.frame_css_px().x(), x, "{style}");
        if let Some(image) = scene.images().first() {
            assert!(image.source().matches(scene.key()));
            assert_eq!(
                image.object_style_revision(),
                Some(scene.key().style_revision())
            );
            assert_eq!(
                scene.hit_test_css_point(18., 15.).unwrap().node_id(),
                image.node_id()
            );
        }
    }
}

#[test]
fn inline_png_block_skips_a_hidden_subtree_and_keeps_its_natural_size() {
    let html = format!(
        r#"<!doctype html><html><body><div style="display:none"><img src="broken"></div><img {} style="display:block"><main id="app">H</main></body></html>"#,
        source()
    );
    let layout = render(&html);
    assert_eq!(layout.state, crate::RuntimeLayoutState::Ready, "{layout:?}");
    let scene = layout.completed.unwrap().render_snapshot.clone().unwrap();
    let [image] = scene.images() else {
        panic!("보이는 이미지만 있어야 합니다");
    };
    let frame = scene
        .boxes()
        .iter()
        .find(|b| b.node_id() == image.node_id())
        .unwrap()
        .frame_css_px();
    assert_eq!([frame.width(), frame.height()], [24., 16.]);
}

#[test]
fn inline_png_decode_failure_is_atomic_with_a_valid_sibling() {
    let invalid = HTML.replace("class=\"gone\"", "class=\"scaled\"");
    let layout = render(&invalid);
    assert_eq!(layout.state, crate::RuntimeLayoutState::Failed);
    assert!(layout.completed.is_none());
    assert_eq!(layout.error.unwrap().code, "invalid_root_html_png");
}
