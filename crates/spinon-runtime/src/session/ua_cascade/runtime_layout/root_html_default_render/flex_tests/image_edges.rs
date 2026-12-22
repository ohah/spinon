use super::{FONT, render, scene_with_height};
use serde_json::Value;
use sha2::{Digest, Sha256};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c18/image-edges.html"
));
const GRID: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c18/image-edges-grid.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/image-edges.json"
));

#[test]
fn image_edges_match_chrome_with_asymmetric_padding_and_borders() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let hash = |data: &[u8]| {
        Sha256::digest(data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    assert_eq!(reference["inputSha256"], hash(HTML.as_bytes()));
    assert_eq!(reference["fontSha256"], hash(FONT));
    for (case, width) in [("narrow", 72), ("wide", 108), ("narrow", 72)] {
        let input = HTML.replace("width:72px;", &format!("width:{width}px;"));
        let scene = scene_with_height(&input, 780.);
        let expected = &reference[case];
        assert_eq!(scene.boxes().len(), 22);
        assert_eq!(scene.images().len(), 7);
        assert_eq!(scene.texts().len(), 6);
        for (i, b) in super::document_boxes(&scene)[2..21].iter().enumerate() {
            let frame = b.frame_css_px();
            let rect = |r: spinon_render::CssRect| [r.x(), r.y(), r.width(), r.height()];
            let coords = |name: &str| -> [f32; 4] {
                serde_json::from_value(expected[name][i].clone()).unwrap()
            };
            assert_eq!(rect(frame), coords("frames"), "{case} {i}");
            if let Some(baseline) = expected["baselines"][i].as_f64() {
                let text = scene
                    .texts()
                    .iter()
                    .find(|t| t.node_id() == b.node_id())
                    .unwrap();
                let y = text.origin_y_css_px() + text.glyphs()[0].baseline_y_px() as f32;
                assert_eq!(y, baseline as f32, "{case} {i}");
            }
            if expected["contents"][i].is_null() {
                continue;
            }
            let image = scene.images().iter().find(|im| im.node_id() == b.node_id());
            for x in [1., 7., frame.width() - 1.] {
                let hit = scene.hit_test_css_point(frame.x() + x, frame.y() + 8.);
                assert_eq!(hit.unwrap().node_id(), b.node_id(), "{case} {i}");
            }
            let [x, y, w, h] = coords("contents");
            if w == 0. {
                assert!(image.is_none());
                continue;
            }
            let image = image.unwrap();
            assert_eq!((image.width(), image.height()), (24, 16));
            assert!(image.source().matches(scene.key()));
            assert_eq!(
                image.object_style_revision(),
                Some(scene.key().style_revision())
            );
            assert_eq!(
                rect(image.content_rect_css_px(frame).unwrap()),
                [x, y, w, h]
            );
            let object = image.object_rect_css_px(frame).unwrap();
            let target = match i {
                7 => [x, y + 16., 96., 64.],
                10 => [x - 60., y, 108., 72.],
                13 => [x + 24., y, 24., 16.],
                14 => [x, y + 2., 12., 8.],
                _ => [x, y, w, h],
            };
            assert_eq!(rect(object), target, "{case} {i}");
        }
    }
}

#[test]
fn image_edges_in_live_document_keep_empty_boxes() {
    let layout = render(HTML);
    assert_eq!(
        layout.state,
        crate::RuntimeLayoutState::Ready,
        "{:?}",
        layout.error
    );
    let scene = layout.completed.unwrap().render_snapshot.clone().unwrap();
    assert_eq!(scene.images().len(), 7);
    assert_eq!(scene.boxes().len(), 22);
}

#[test]
fn image_edges_keep_the_box_when_only_the_content_disappears() {
    let png = HTML
        .split_once("src=\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    for (style, w, h, painted) in [
        ("padding:1px", 26., 18., true),
        ("border:2px solid blue", 28., 20., true),
        (
            "padding:4px;border:2px solid blue;height:0",
            12.,
            12.,
            false,
        ),
        (
            "padding:4px;border:2px solid blue;box-sizing:border-box;width:6px;height:20px",
            12.,
            20.,
            false,
        ),
        (
            "padding:4px;border:2px solid blue;box-sizing:border-box;width:48px",
            48.,
            36.,
            true,
        ),
        (
            "padding:4px;border:2px solid blue;box-sizing:border-box;height:36px",
            48.,
            36.,
            true,
        ),
        (
            "padding:4px;border:2px solid blue;box-sizing:border-box;height:36px;width:24px",
            24.,
            36.,
            true,
        ),
    ] {
        let html = format!(
            r#"<!doctype html><html><body><img style="display:block;{style}" src="{png}"><main id="app">H</main></body></html>"#
        );
        let scene = scene_with_height(&html, 400.);
        let b = scene.boxes()[2];
        let frame = b.frame_css_px();
        assert_eq!([frame.width(), frame.height()], [w, h], "{style}");
        assert_eq!(scene.images().len(), usize::from(painted), "{style}");
        assert_eq!(
            scene
                .hit_test_css_point(frame.x() + 1., frame.y() + 1.)
                .unwrap()
                .node_id(),
            b.node_id()
        );
        assert_eq!(scene.boxes()[3].frame_css_px().y(), frame.y() + h);
    }
}

#[test]
fn image_edges_reject_unsupported_borders_without_publishing_the_sibling() {
    for style in [
        "border-style:dotted",
        "border-left-color:red",
        "border-color:rgba(0,0,0,0.4)",
    ] {
        let layout = render(&HTML.replace(".scaled {", &format!(".scaled {{ {style};")));
        assert_eq!(layout.state, crate::RuntimeLayoutState::Failed, "{style}");
        assert!(layout.error.is_some());
        assert!(layout.completed.is_none());
    }
}

#[test]
fn image_edges_match_grid_empty_hidden_and_fractional_chrome_frames() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let input = GRID;
    assert_eq!(
        reference["extra"]["inputSha256"],
        Sha256::digest(input.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    let scene = scene_with_height(input, 780.);
    assert_eq!(scene.images().len(), 4);
    assert_eq!(scene.boxes().len(), 23);
    let expected = &reference["extra"];
    let rect = |r: spinon_render::CssRect| [r.x(), r.y(), r.width(), r.height()];
    // 숨긴 이미지는 뒤의 글자 위치에만 영향을 미칩니다.
    for (b, i) in super::document_boxes(&scene)[2..22]
        .iter()
        .zip((0..21).filter(|&i| i != 12))
    {
        let coords =
            |name: &str| -> [f32; 4] { serde_json::from_value(expected[name][i].clone()).unwrap() };
        let frame = b.frame_css_px();
        assert_eq!(rect(frame), coords("frames"), "상자 {i}");
        if let Some(y) = expected["baselines"][i].as_f64() {
            let text = scene
                .texts()
                .iter()
                .find(|t| t.node_id() == b.node_id())
                .unwrap();
            assert_eq!(
                text.origin_y_css_px() + text.glyphs()[0].baseline_y_px() as f32,
                y as f32,
                "글자 {i}"
            );
        }
        if !expected["contents"][i].is_null() {
            let image = scene.images().iter().find(|im| im.node_id() == b.node_id());
            if i == 9 {
                assert!(image.is_none());
                continue;
            }
            let image = image.unwrap();
            let content = coords("contents");
            assert_eq!(
                rect(image.content_rect_css_px(frame).unwrap()),
                content,
                "내용 {i}"
            );
            let expected_object = if i == 18 {
                [content[0] + 36., content[1] + 16., 24., 16.]
            } else {
                content
            };
            assert_eq!(
                rect(image.object_rect_css_px(frame).unwrap()),
                expected_object,
                "그림 {i}"
            );
        }
    }
}

#[test]
fn image_edges_do_not_relax_grid_sibling_or_container_constraints() {
    for (anchor, replacement) in [
        (
            "<div class=\"label\">",
            "<div class=\"label\" style=\"padding:6px\">",
        ),
        (
            "<div class=\"label\">",
            "<div class=\"label\" style=\"border:4px solid blue\">",
        ),
        ("display:grid;", "display:grid;padding:6px;"),
        ("<img src=", "<img style=\"margin-left:5px\" src="),
        ("<img src=", "<img style=\"padding:10%\" src="),
    ] {
        let source = GRID.replacen(anchor, replacement, 1);
        assert_ne!(source, GRID);
        let layout = render(&source);
        assert_eq!(
            layout.state,
            crate::RuntimeLayoutState::Failed,
            "{replacement}"
        );
        assert!(layout.completed.is_none());
        assert!(layout.error.is_some());
    }
}
