const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/overflow-clip.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/overflow-clip.json"
));

/// 숨기는 상자가 안쪽 상자, 이미지와 글자를 자르는 범위를 픽셀과 입력으로 확인한다.
/// `html`과 `body`의 `overflow`는 화면에 적용되므로 `body`만 지정하면 자르지 않는다.
#[test]
fn hidden_overflow_clips_descendants_and_text_like_chrome() {
    super::pixels::compare(HTML, REFERENCE);
}

#[test]
fn hidden_overflow_clips_grid_containers_and_items() {
    // 40px인 상자를 20px인 상자가 자른다. 자르는 상자는 Grid 자신이거나 Grid의 항목이다.
    for (outer, inner) in [
        ("display:grid;overflow:hidden", "display:block"),
        ("display:grid", "display:block;overflow:hidden"),
        ("display:grid", "display:grid;overflow:hidden"),
    ] {
        let source = format!(
            "<!doctype html><html><body style=\"margin:0\">\
             <div style=\"{outer};width:20px;height:20px\">\
             <div style=\"{inner};width:20px;height:20px\">\
             <div style=\"width:40px;height:40px;background:#ffad52\"></div>\
             </div></div></body></html>"
        );
        let scene = super::scene_for(&source);
        let card = super::document_boxes(&scene).pop().unwrap();
        let frame = card.frame_css_px();
        assert_eq!([frame.width(), frame.height()], [40., 40.]);
        let hit = |x, y| scene.hit_test_css_point(x, y).map(|item| item.node_id());
        assert_eq!(hit(10., 10.), Some(card.node_id()), "{outer} {inner}");
        for (x, y) in [(30., 10.), (10., 30.)] {
            assert_ne!(hit(x, y), Some(card.node_id()), "{outer} {inner}");
        }
    }
}
