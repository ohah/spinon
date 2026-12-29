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

#[test]
fn document_clip_hits_and_outer_scroll_follow_chrome() {
    use spinon_render::RuntimeScrollTarget;
    let reference: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/document-clip.json"
    )))
    .unwrap();
    let points: [[f32; 2]; 6] = serde_json::from_value(reference["points"].clone()).unwrap();
    let rows = reference["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 21);
    for row in rows {
        let display = row["display"].as_str().unwrap();
        let overflow = row["overflow"].as_str().unwrap();
        let html = format!(
            "<!doctype html><html><head><style>body{{margin:0}}\
             #page{{width:60px;height:50px;overflow:auto;scrollbar-width:none}}\
             #box{{width:40px;height:32px;border:4px solid black;display:{display};overflow:{overflow};scrollbar-width:none}}\
             #item{{background:red;width:100px;height:80px;flex:none}}</style></head>\
             <body><div id=page><div id=box><div id=item></div></div></div></body></html>"
        );
        let scene = super::scene_for(&html);
        let cards = super::document_boxes(&scene);
        let item = cards.last().unwrap().node_id();
        let hits = points.map(|[x, y]| {
            scene
                .hit_test_css_point(x, y)
                .is_some_and(|hit| hit.node_id() == item)
        });
        assert_eq!(serde_json::json!(hits), row["hits"], "{display} {overflow}");
        let boxes: Vec<_> = scene.scroll_boxes().unwrap().boxes().collect();
        let page = boxes[0].node_id();
        let state = scene.scroll_state(RuntimeScrollTarget::Box(page)).unwrap();
        assert_eq!(
            serde_json::json!(state.end),
            row["outer"],
            "{display} {overflow}"
        );
        let scrolls = matches!(overflow, "clip auto" | "scroll clip");
        assert_eq!(
            boxes.len(),
            if scrolls { 2 } else { 1 },
            "{display} {overflow}"
        );
        if scrolls {
            let axes = boxes[1].is_scrollable();
            assert_eq!(axes, [overflow == "scroll clip", overflow == "clip auto"]);
            let state = scene
                .scroll_state(RuntimeScrollTarget::Box(boxes[1].node_id()))
                .unwrap();
            let end = [0, 1].map(|i| if axes[i] { state.end[i] } else { 0 });
            assert_eq!(
                serde_json::json!(end),
                row["offset"],
                "{display} {overflow}"
            );
        }
    }
}

#[test]
fn document_clip_keeps_paint_and_hit_bounds_on_fixed_tiles() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c14/document-clip-tiles.html"
    ));
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/document-clip-tiles.json"
    ));
    super::pixels::compare(html, reference);
}

#[test]
fn document_clip_does_not_trap_sticky_or_contain_scroll() {
    use spinon_render::RuntimeScrollTarget;
    let source = r#"<!doctype html><html><body style="margin:0">
      <div style="height:700px;overflow:clip;overscroll-behavior:none">
      <div style="position:sticky;top:0;height:40px;background:red"></div>
      <div style="height:900px"></div></div></body></html>"#;
    let mut scene = super::scene_with_height(source, 300.);
    let page = RuntimeScrollTarget::Page;
    let hit = scene.hit_test_css_point(8., 10.).unwrap().node_id();
    assert_eq!(scene.scroll_boxes().unwrap().boxes().count(), 0);
    assert_eq!(scene.scroll_target_at(8., 60., [0, 15]), page);
    let state = scene.scroll_by(page, [0, 200]).unwrap();
    assert_eq!([state.at, state.end], [[0, 200], [0, 400]]);
    assert_eq!(scene.hit_test_css_point(8., 10.).unwrap().node_id(), hit);
}

#[test]
fn document_clip_respects_the_absolute_containing_block() {
    for (position, inside) in [("relative", false), ("static", true)] {
        let html = format!(
            r#"<!doctype html><html><body style="margin:0">
          <div style="position:{position};overflow:clip;width:24px;height:24px">
          <div style="position:absolute;top:0;left:0;width:65px;height:36px;background:red"></div>
          </div></body></html>"#
        );
        let scene = super::scene_for(&html);
        let item = super::document_boxes(&scene).last().unwrap().node_id();
        let hit = |x| {
            scene
                .hit_test_css_point(x, 10.)
                .is_some_and(|v| v.node_id() == item)
        };
        assert!(hit(20.));
        assert_eq!(hit(40.), inside, "{position}");
    }
}
