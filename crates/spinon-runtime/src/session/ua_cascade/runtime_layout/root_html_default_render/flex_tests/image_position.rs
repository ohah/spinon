use super::{render, scene_with_height};
use serde_json::Value;
use sha2::{Digest, Sha256};
use spinon_render::{CssRect, RuntimeRenderSnapshot};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c18/image-position.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/image-position.json"
));

fn check_rect(rect: CssRect, expected: [f32; 4], case: usize) {
    let actual = [rect.x(), rect.y(), rect.width(), rect.height()];
    for (x, y) in actual.into_iter().zip(expected) {
        assert!(
            (x - y).abs() <= 1. / 64.,
            "그림 {case} {actual:?} {expected:?}"
        );
    }
}

fn compare(scene: &RuntimeRenderSnapshot, changed: bool) {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    assert_eq!(
        reference["inputSha256"],
        Sha256::digest(HTML)
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect::<String>()
    );
    let cases = reference["images"].as_array().unwrap();
    assert_eq!(cases.len(), 21);
    assert_eq!(scene.images().len(), cases.len());
    let rect = |v: &Value| serde_json::from_value::<[f32; 4]>(v.clone()).unwrap();
    for (i, (image, case)) in scene.images().iter().zip(cases).enumerate() {
        let frame = scene
            .boxes()
            .iter()
            .find(|b| b.node_id() == image.node_id())
            .unwrap()
            .frame_css_px();
        check_rect(frame, rect(&case["box"]), i);
        let content = image.content_rect_css_px(frame).unwrap();
        check_rect(content, rect(&case["content"]), i);
        let [dx, dy, w, h] = rect(if changed && i == 0 {
            &reference["changedObjectOffsetAndSize"]
        } else {
            &case["expectedObjectOffsetAndSize"]
        });
        check_rect(
            image.object_rect_css_px(frame).unwrap(),
            [content.x() + dx, content.y() + dy, w, h],
            i,
        );
        assert!(image.source().matches(scene.key()));
        assert_eq!(
            image.object_style_revision(),
            Some(scene.key().style_revision())
        );
        let hit = scene
            .hit_test_css_point(frame.x() + 2., frame.y() + 2.)
            .unwrap();
        assert_eq!(hit.node_id(), image.node_id());
    }
    let bar = scene
        .boxes()
        .iter()
        .find(|b| b.frame_css_px().height() == 6.)
        .unwrap();
    check_rect(bar.frame_css_px(), rect(&reference["bar"]), cases.len());
}

#[test]
fn image_position_matches_chrome_for_all_fit_modes() {
    let result = render(HTML);
    assert!(result.error.is_none(), "{:?}", result.error);
    compare(
        result.completed.unwrap().render_snapshot.as_ref().unwrap(),
        false,
    );
}

#[test]
fn image_position_inline_overrides_author_without_moving_the_boxes() {
    let changed = HTML.replace(
        "id=\"start\"",
        "id=\"start\" style=\"object-position:calc(25% - 6px) top\"",
    );
    compare(&scene_with_height(&changed, 780.), true);
}

#[test]
fn image_position_recalculates_after_style_and_box_changes_with_the_same_pixels() {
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
    compare(&initial, false);
    let id = initial.images()[0].node_id();
    let node = (1..=doc.node_count() as i32)
        .find(|&i| doc.handle(i).unwrap().id() == id)
        .unwrap();
    let mut revision = initial.key().document_revision();
    for (css, offset) in [
        ("object-position:calc(25% - 6px) top", [8., 0.]),
        ("width:64px;object-position:calc(25% - 6px) top", [4., 0.]),
        (
            "width:64px;object-position:max(8px, 25%) bottom",
            [10., 40.],
        ),
        ("width:48px;object-position:max(8px, 25%) bottom", [8., 40.]),
        ("object-position:50% 25%", [28., 10.]),
        ("object-position:initial", [28., 20.]),
        ("object-position:top right", [56., 0.]),
    ] {
        doc.commit(&[DocumentBatchOperation::SetAttribute {
            node,
            name: "style".into(),
            value: css.encode_utf16().collect(),
        }])
        .unwrap();
        handle
            .register_document_snapshot(Arc::new(doc.snapshot()))
            .unwrap();
        let updated = read();
        assert_ne!(updated.key().document_revision(), revision);
        revision = updated.key().document_revision();
        let image = &updated.images()[0];
        assert_eq!(image.node_id(), id);
        assert!(std::ptr::eq(image.rgba8(), initial.images()[0].rgba8()));
        let frame = updated
            .boxes()
            .iter()
            .find(|b| b.node_id() == id)
            .unwrap()
            .frame_css_px();
        check_rect(
            image.object_rect_css_px(frame).unwrap(),
            [24. + offset[0], 24. + offset[1], 24., 16.],
            0,
        );
        if css.starts_with("object-position:calc") {
            compare(&updated, true);
        }
    }
    compare(&initial, false);
}

#[test]
fn image_position_uses_the_content_size_for_fractional_negative_free_space() {
    let input = HTML.replace(
        "right 12px bottom 8px",
        "calc(75% - 2.5px) calc(5.25px + 10%);object-fit:cover;width:72px;height:81px",
    );
    let scene = scene_with_height(&input, 780.);
    let image = &scene.images()[0];
    let frame = scene
        .boxes()
        .iter()
        .find(|b| b.node_id() == image.node_id())
        .unwrap()
        .frame_css_px();
    // 72 - 81 × 1.5 = -49.5. 가로 이동량은 -39.625px이다.
    check_rect(
        image.object_rect_css_px(frame).unwrap(),
        [-15.625, 29.25, 121.5, 81.],
        0,
    );
}

#[test]
fn image_position_ignores_invalid_declarations_without_losing_the_stylesheet() {
    for value in [
        "left right",
        "right 12px bottom",
        "top 3px right",
        "left 3px 2px",
        "center bottom 4px",
    ] {
        let html = HTML.replace(
            "id=\"start\"",
            &format!("id=\"start\" style=\"object-position:{value}\""),
        );
        let scene = scene_with_height(&html, 780.);
        compare(&scene, false);
        let sheet = HTML.replace(
            "bottom 8px; }",
            &format!("bottom 8px; object-position:{value}; }}"),
        );
        assert_ne!(sheet, HTML);
        compare(&scene_with_height(&sheet, 780.), false);
    }
}

#[test]
fn image_position_uses_offsets_for_zero_free_space_and_preserves_empty_boxes() {
    let input = HTML.replace("right 12px bottom 8px", "5px -3px;object-fit:fill");
    let scene = scene_with_height(&input, 780.);
    let image = &scene.images()[0];
    let frame = scene
        .boxes()
        .iter()
        .find(|b| b.node_id() == image.node_id())
        .unwrap()
        .frame_css_px();
    check_rect(
        image.object_rect_css_px(frame).unwrap(),
        [29., 21., 80., 56.],
        0,
    );
    let input = input.replace("5px -3px", "5px -3px;width:0px");
    let empty = scene_with_height(&input, 780.);
    assert_eq!(empty.boxes().len(), scene.boxes().len());
    assert_eq!(empty.images().len(), 20);
}

#[test]
fn image_position_invalid_value_keeps_other_failures_visible() {
    for input in [
        HTML.replace(
            "id=\"start\"",
            "id=\"start\" style=\"object-position:left right;object-fit:bad\"",
        ),
        HTML.replace(
            "bottom 8px; }",
            "bottom 8px;object-position:left right;object-fit:bad; }",
        ),
    ] {
        let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(&input).unwrap();
        session
            .set_root_html_environment(360., 780., 1., spinon_style::CssMediaEnvironment::MOBILE)
            .unwrap();
        let result = session.wait_for_layout_snapshot(std::time::Duration::from_secs(5));
        assert!(result.completed.is_none());
        let error = result.error.unwrap();
        let cascade = session.ua_cascade_snapshot().error;
        let reason = format!("{error:?} {cascade:?} {:?}", result.diagnostics);
        assert!(reason.contains("object-fit:bad"), "{reason}");
        assert!(!reason.contains("object-position:left right"), "{reason}");
    }
}
