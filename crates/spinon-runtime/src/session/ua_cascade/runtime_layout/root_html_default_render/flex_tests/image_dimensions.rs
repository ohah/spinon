use super::{prepared_html, render, scene_with_height};
use serde_json::Value;
use sha2::{Digest, Sha256};
use spinon_core::HostNodeKind;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/image-dimensions.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/image-dimensions.json"
));

fn input(width: u32) -> String {
    HTML.replace(
        "id=\"first\" width=\"72\"",
        &format!("id=\"first\" width=\"{width}\""),
    )
}

#[test]
fn image_dimensions_live_root_html() {
    let result = render(HTML);
    assert_eq!(
        result.state,
        crate::RuntimeLayoutState::Ready,
        "{:?}",
        result.error
    );
    let scene = result.completed.unwrap().render_snapshot.clone().unwrap();
    assert_eq!(scene.images().len(), 18);
    assert_eq!(scene.boxes().len(), 30);
}

#[test]
fn image_dimensions_match_chrome_sizes_and_cascade() {
    let expected: Value = serde_json::from_str(REFERENCE).unwrap();
    let hash = Sha256::digest(HTML.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    assert_eq!(expected["inputSha256"], hash);
    for (w, key) in [(72, "initial"), (108, "changed"), (72, "initial")] {
        let html = input(w);
        let (doc, _, styles, prepared) = prepared_html(&html, 780.);
        let scene = scene_with_height(&html, 780.);
        let output = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &doc,
            doc.root_children().next().unwrap(),
            styles.clone(),
            styles.viewport,
            prepared.resources().unwrap(),
        )
        .unwrap();
        let nodes = styles.elements.iter().filter(|style| {
            let Some(handle) = prepared.node_handles.get(&style.node_id) else {
                return false;
            };
            let node = doc.node(*handle).unwrap();
            matches!(node.kind(), HostNodeKind::Element(el) if matches!(el.local_name(), "img" | "div"))
        }).collect::<Vec<_>>();
        let frames = expected[key].as_array().unwrap();
        assert_eq!(nodes.len(), frames.len());
        assert_eq!(frames.len(), 30);
        let mut count = 0;
        for (i, (style, frame)) in nodes.iter().zip(frames).enumerate() {
            let [x, y, width, height]: [f32; 4] = serde_json::from_value(frame.clone()).unwrap();
            let layout = output.layout.frames[&style.node_id];
            assert_eq!(
                [layout.x, layout.y, layout.width, layout.height],
                [x, y, width, height],
                "{key} 배치 {i}"
            );
            let target = scene.boxes().iter().find(|b| b.node_id() == style.node_id);
            let image = scene
                .images()
                .iter()
                .find(|im| im.node_id() == style.node_id);
            if let Some(row) = expected["images"]
                .as_array()
                .unwrap()
                .iter()
                .find(|item| item["i"] == i)
            {
                assert_eq!(
                    style.properties["aspect-ratio"], row["ratio"],
                    "{key} 이미지 {i}"
                );
                count += 1;
                if width > 0. && height > 0. && i != 16 {
                    let im = image.unwrap();
                    assert_eq!(row["natural"], serde_json::json!([im.width(), im.height()]));
                    assert!(im.source().matches(scene.key()));
                } else {
                    assert!(image.is_none());
                }
            }
            if i == 16 || width == 0. || height == 0. {
                assert!(target.is_none(), "{key} 숨김 또는 빈 상자 {i}");
                continue;
            }
            let b = target.unwrap();
            let r = b.frame_css_px();
            assert_eq!(
                [r.x(), r.y(), r.width(), r.height()],
                [x, y, width, height],
                "{key} 상자 {i}"
            );
            if image.is_some() {
                assert_eq!(
                    scene.hit_test_css_point(x + 1., y + 1.).unwrap().node_id(),
                    b.node_id()
                );
            }
        }
        assert_eq!(count, 21);
    }
}

#[test]
fn image_dimensions_do_not_override_the_author_or_replace_the_natural_ratio() {
    let png = HTML
        .split("src=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    for (rules, inline, expected) in [
        ("*{width:60px}", "height:auto", [60., 40.]),
        (
            "img{width:60px !important}",
            "width:12px;height:auto",
            [60., 40.],
        ),
        ("img{width:60px}", "width:12px;height:auto", [12., 8.]),
        ("img{width:auto}", "", [45., 30.]),
        ("img[width='72']:not([style]){width:64px}", "", [64., 30.]),
        ("img{width:auto;height:auto}", "", [24., 16.]),
        ("img{width:initial;height:initial}", "", [24., 16.]),
        ("img{height:auto;aspect-ratio:auto}", "", [72., 48.]),
    ] {
        let attr = if inline.is_empty() {
            String::new()
        } else {
            format!("style='{inline}'")
        };
        let html = format!(
            r#"<!doctype html><html><head><style>img{{display:block}}{rules}</style></head>
            <body><img width="72" height="30" {attr} src="{png}"></body></html>"#
        );
        let scene = scene_with_height(&html, 780.);
        let [image] = scene.images() else {
            panic!("이미지 개수 오류: {rules}")
        };
        let frame = scene
            .boxes()
            .iter()
            .find(|b| b.node_id() == image.node_id())
            .unwrap()
            .frame_css_px();
        assert_eq!(
            [frame.width(), frame.height()],
            expected,
            "{rules} {inline}"
        );
    }
}

#[test]
fn image_dimensions_still_require_valid_resources() {
    for (extra, code) in [
        ("src='x'", "unsupported_root_html_image_source"),
        ("src='data:image/png;base64,AAAA'", "invalid_root_html_png"),
        ("src='x' sizes='100vw'", "unsupported_root_html_image"),
        ("src='x' srcset='bad 2x'", "unsupported_root_html_image"),
        ("src='x' loading='lazy'", "unsupported_root_html_image"),
        ("", "invalid_root_html_image_request"),
    ] {
        let html = HTML.replace(
            "<div id=\"after\">",
            &format!("<img width='24' height='48' {extra}><div id=\"after\">"),
        );
        let layout = render(&html);
        assert!(layout.completed.is_none());
        assert_eq!(layout.error.unwrap().code, code, "{extra}");
    }
}
