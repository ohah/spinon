use super::render;
use serde_json::Value;
use sha2::{Digest, Sha256};
use spinon_render::{RuntimeImageSampling, RuntimeRenderSnapshot};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c18/image-sampling.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/image-sampling.json"
));

fn check(scene: &RuntimeRenderSnapshot, changed: bool) {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    assert_eq!(
        reference["inputSha256"],
        Sha256::digest(HTML)
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect::<String>()
    );
    let cases = reference["images"].as_array().unwrap();
    assert_eq!(cases.len(), 18);
    assert_eq!(scene.images().len(), cases.len());
    let rect = |v: &Value| serde_json::from_value::<[f32; 4]>(v.clone()).unwrap();
    for (i, (image, case)) in scene.images().iter().zip(cases).enumerate() {
        let mode = if i == 0 && changed {
            &reference["changedFirstMode"]
        } else {
            &case["mode"]
        };
        let sampling = match mode.as_str().unwrap() {
            "auto" => RuntimeImageSampling::LinearEncoded,
            "pixelated" | "crisp-edges" => RuntimeImageSampling::Nearest,
            other => panic!("예상하지 않은 Chrome 계산값 {other}"),
        };
        assert_eq!(image.sampling(), sampling, "그림 {i}");
        assert_eq!(
            [image.width(), image.height()],
            serde_json::from_value::<[u32; 2]>(case["natural"].clone()).unwrap()
        );
        assert!(image.source().matches(scene.key()));
        assert_eq!(
            image.object_style_revision(),
            Some(scene.key().style_revision())
        );
        let frame = scene
            .boxes()
            .iter()
            .find(|b| b.node_id() == image.node_id())
            .unwrap()
            .frame_css_px();
        let expected = rect(&case["box"]);
        assert_eq!(
            [frame.x(), frame.y(), frame.width(), frame.height()],
            expected
        );
        let [x, y, w, h] = expected;
        let object = image.object_rect_css_px(frame).unwrap();
        let draw = if case["fit"] == "cover" {
            [x, y - 24., 80., 80.]
        } else {
            [x + 8., y + 8., w - 16., h - 16.]
        };
        assert_eq!(
            [object.x(), object.y(), object.width(), object.height()],
            draw
        );
    }
    let bar = scene
        .boxes()
        .iter()
        .find(|b| b.frame_css_px().height() == 6.)
        .unwrap()
        .frame_css_px();
    assert_eq!(
        [bar.x(), bar.y(), bar.width(), bar.height()],
        rect(&reference["bar"])
    );
}

#[test]
fn image_sampling_css_matches_chrome_for_shared_png_and_clipped_cover() {
    let result = render(HTML);
    assert!(result.error.is_none(), "{:?}", result.error);
    check(
        result.completed.unwrap().render_snapshot.as_ref().unwrap(),
        false,
    );
}

#[test]
fn image_sampling_recomputes_inherited_values_and_reuses_decoded_pixels() {
    use crate::host::{DocumentBatchOperation, HostDocumentBridge};
    use crate::session::ua_cascade::RuntimeUaCascadeCoordinator;
    use std::{sync::Arc, time::Duration};

    let mut doc = HostDocumentBridge::new_with_root_html(HTML).unwrap();
    let worker = RuntimeUaCascadeCoordinator::new_runtime_gpu_root_html_default_render().unwrap();
    let handle = worker.handle();
    let read = || {
        let result = handle.wait_for_layout_snapshot(Duration::from_secs(5));
        assert!(result.error.is_none(), "{:?}", result.error);
        result.completed.unwrap().render_snapshot.clone().unwrap()
    };
    handle
        .register_document_snapshot(Arc::new(doc.snapshot()))
        .unwrap();
    handle
        .set_environment(360., 780., 1., spinon_style::CssMediaEnvironment::MOBILE)
        .unwrap();
    let initial = read();
    check(&initial, false);
    let first = initial.images()[0].node_id();
    let snapshot = doc.snapshot();
    let node = (1..=doc.node_count() as i32)
        .find(|&n| {
            let id = doc.handle(n).unwrap();
            snapshot.node(id).unwrap().children().contains(&first)
        })
        .unwrap();
    let mut revision = initial.key().document_revision();
    for (mode, nearest) in [
        ("pixelated", true),
        ("initial", false),
        ("crisp-edges", true),
        ("auto", false),
    ] {
        doc.commit(&[DocumentBatchOperation::SetAttribute {
            node,
            name: "style".into(),
            value: format!("image-rendering:{mode}").encode_utf16().collect(),
        }])
        .unwrap();
        handle
            .register_document_snapshot(Arc::new(doc.snapshot()))
            .unwrap();
        let current = read();
        assert_ne!(current.key().document_revision(), revision);
        revision = current.key().document_revision();
        check(&current, nearest);
        for (before, after) in initial.images().iter().zip(current.images()) {
            assert_eq!(before.node_id(), after.node_id());
            assert!(std::ptr::eq(before.rgba8(), after.rgba8()));
        }
    }
    check(&initial, false);
}

#[test]
fn image_sampling_invalid_declarations_keep_the_previous_value() {
    for value in ["bogus", "auto pixelated", "pixelated auto", "8px"] {
        for sheet in [false, true] {
            let html = if sheet {
                HTML.replace(
                    "img { display:block;",
                    &format!("img {{ image-rendering:{value};display:block;"),
                )
            } else {
                HTML.replace(
                    "height:80px\"",
                    &format!("height:80px;image-rendering:{value}\""),
                )
            };
            assert_ne!(html, HTML);
            let result = render(&html);
            assert!(result.error.is_none(), "{value} {:?}", result.error);
            check(
                result.completed.unwrap().render_snapshot.as_ref().unwrap(),
                false,
            );
        }
    }
    for html in [
        HTML.replace(
            "image-rendering:auto\"",
            "image-rendering:bogus;object-fit:bad\"",
        ),
        HTML.replace(
            "img { display:block;",
            "img { image-rendering:bogus;object-fit:bad;display:block;",
        ),
    ] {
        let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(&html).unwrap();
        session
            .set_root_html_environment(360., 780., 1., spinon_style::CssMediaEnvironment::MOBILE)
            .unwrap();
        let result = session.wait_for_layout_snapshot(std::time::Duration::from_secs(5));
        assert!(result.completed.is_none());
        let error = result.error.unwrap();
        let cascade = session.ua_cascade_snapshot().error;
        let reason = format!("{error:?} {cascade:?} {:?}", result.diagnostics);
        assert!(reason.contains("object-fit:bad"), "{reason}");
        assert!(!reason.contains("image-rendering:bogus"), "{reason}");
    }
}

#[test]
fn image_sampling_keeps_explicit_and_important_values_over_inheritance() {
    let css = HTML.replace(
        "img { display:block;",
        "img { image-rendering:pixelated !important; display:block;",
    );
    let scene = render(&css)
        .completed
        .unwrap()
        .render_snapshot
        .clone()
        .unwrap();
    assert_eq!(scene.images().len(), 18);
    assert!(
        scene
            .images()
            .iter()
            .all(|img| img.sampling() == RuntimeImageSampling::Nearest)
    );

    let html = HTML
        .replace(
            "image-rendering:crisp-edges",
            "image-rendering:crisp-edges;image-rendering:bad",
        )
        .replace(
            "image-rendering:pixelated",
            "image-rendering:pixelated;image-rendering:bad",
        );
    assert_ne!(html, HTML);
    let scene = render(&html)
        .completed
        .unwrap()
        .render_snapshot
        .clone()
        .unwrap();
    check(&scene, false);
}
