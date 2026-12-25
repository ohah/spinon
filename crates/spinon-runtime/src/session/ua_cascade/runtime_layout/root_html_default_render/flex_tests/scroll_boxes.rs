//! 문서 안의 스크롤 상자를 움직입니다.

use serde_json::Value;
use spinon_core::HostNodeKind;
use spinon_render::RuntimeScrollTarget;

const BOXES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/scroll-boxes.json"
));

#[test]
fn scroll_boxes_reach_the_same_ends_as_chrome() {
    let reference: Value = serde_json::from_str(BOXES).unwrap();
    let style = reference["style"].as_str().unwrap();
    let [width, height] = [0, 1].map(|axis| reference["viewport"][axis].as_f64().unwrap() as f32);
    let phone = reference["scale"].as_f64().unwrap() as f32;
    let (mut count, mut wrong) = (0, Vec::new());
    for case in reference["cases"].as_array().unwrap() {
        let content = case["html"].as_str().unwrap();
        let html = format!(
            "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
        );
        for (scale, name) in [(1., "ends"), (phone, "phone")] {
            let viewport = spinon_style::CssViewport {
                width_css_px: width,
                ..super::screen(height, scale)
            };
            let scene = super::scene_on(&html, viewport);
            let scene = scene.with_page_scale_transform(scale, 1.).unwrap();
            let boxes: Vec<_> = scene.scroll_boxes().unwrap().boxes().collect();
            let expected = case[name].as_array().unwrap();
            for (index, node) in lists(&html, height).into_iter().enumerate() {
                let Some(item) = boxes.iter().find(|item| item.node_id() == node) else {
                    continue;
                };
                let state = scene.scroll_state(RuntimeScrollTarget::Box(node)).unwrap();
                // 사용자가 움직일 수 없는 축은 비교하지 않는다.
                for axis in (0..2).filter(|axis| item.is_scrollable()[*axis]) {
                    let actual = [state.start[axis], state.end[axis]];
                    let ends = &expected[index];
                    let expected = [axis, axis + 2].map(|side| ends[side].as_i64().unwrap() as i32);
                    count += 1;
                    if actual != expected {
                        wrong.push(format!(
                            "{scale} {index}번째 {axis} {actual:?} != {expected:?} {content}"
                        ));
                    }
                }
            }
        }
    }
    let list = wrong[..wrong.len().min(30)].join("\n");
    assert!(
        wrong.is_empty(),
        "{}개가 다름 / {count}\n{list}",
        wrong.len()
    );
    assert!(count > 1_000, "{count}");
}

/// 문서 순서로 놓은 `ul`이다.
pub(super) fn lists(html: &str, height: f32) -> Vec<spinon_core::NodeId> {
    let (document, root, ..) = super::prepared_html(html, height);
    let mut pending = vec![root];
    let mut lists = Vec::new();
    while let Some(handle) = pending.pop() {
        let kind = document.node(handle).unwrap().kind();
        if matches!(kind, HostNodeKind::Element(element) if element.local_name() == "ul") {
            lists.push(handle.id());
        }
        let children: Vec<_> = document.children(handle).into_iter().flatten().collect();
        pending.extend(children.into_iter().rev());
    }
    lists
}

const SCROLLED: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/scrolled-boxes.json"
));

#[test]
fn scrolled_boxes_are_painted_like_chrome() {
    super::page_scroll::compare_scrolled(SCROLLED, [9., 130., 30.]);
}

#[test]
fn scrolled_boxes_are_painted_like_chrome_on_a_phone_screen() {
    let boxes = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/scrolled-boxes-2.625.json"
    ));
    super::page_scroll::compare_scrolled(boxes, [10., 130., 30.]);
}

#[test]
fn scrolled_boxes_receive_input_like_chrome() {
    assert!(super::page_scroll::compare_hits(SCROLLED) > 60_000);
}

/// 목록을 낮추고 마지막 메뉴를 늘리면 아래의 상자가 올라오고, 목록은 새 끝까지 움직인다.
#[test]
fn a_menu_moves_inside_its_page() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c13/root-html-scroll-boxes.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-scroll-boxes.json"
    ));
    let (list, last) = ("<ul>", "<li>초코 쿠키");
    assert_eq!([list, last].map(|text| html.matches(text).count()), [1, 1]);
    let changed = html
        .replace(list, r#"<ul class="short">"#)
        .replace(last, r#"<li class="big">초코 쿠키"#);
    let measured = |name: &str| {
        matches!(
            name,
            "h1" | "nav" | "b" | "ul" | "li" | "article" | "h2" | "p"
        )
    };
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 11, 23]);

    let (document, input, mut scene) = super::box_baselines::render(html);
    let [menus, list] = ["nav", "ul"].map(|name| {
        let mut boxes = scene.scroll_boxes().unwrap().boxes();
        let own = boxes.find(|item| {
            let node = document.node(input.node_handles[&item.node_id()]).unwrap();
            matches!(node.kind(), HostNodeKind::Element(element) if element.local_name() == name)
        });
        RuntimeScrollTarget::Box(own.unwrap().node_id())
    });
    let (page, right, down, up) = (RuntimeScrollTarget::Page, [9, 0], [0, 9], [0, -9]);
    // 옆으로 넘기는 메뉴에서 위아래로 끌면 문서가 움직인다. 메뉴 사이의 틈도 메뉴와 같다.
    assert_eq!(scene.scroll_target_at(100., 80., right), menus);
    assert_eq!(scene.scroll_target_at(92., 80., right), menus);
    assert_eq!(scene.scroll_target_at(100., 80., down), page);
    assert_eq!(scene.scroll_target_at(100., 80., [-9, 0]), page);
    // 목록은 움직일 수 있는 동안 목록이 움직이고, 끝에서 새로 끌면 문서가 움직인다.
    assert_eq!(scene.scroll_target_at(100., 200., down), list);
    assert_eq!(scene.scroll_target_at(100., 200., up), page);
    let end = scene.scroll_by(list, [0, 9_999]).unwrap();
    assert_eq!([end.at, end.start, end.end], [[0, 258], [0; 2], [0, 258]]);
    assert_eq!(scene.scroll_target_at(100., 200., down), page);
    assert_eq!(scene.scroll_target_at(100., 200., up), list);
    // 목록의 밖에서는 문서가 움직인다.
    assert_eq!(scene.scroll_target_at(100., 500., down), page);
    // 문서를 움직이면 같은 점에 다른 상자가 놓인다.
    scene.scroll_by(page, [0, 60]).unwrap();
    assert_eq!(scene.scroll_target_at(100., 20., right), menus);
}

/// 다시 배치한 문서에서도 상자마다 읽던 자리를 지킨다. 짧아졌으면 새 끝에서 멈춘다.
#[test]
fn boxes_keep_their_positions_in_a_new_layout() {
    let page = |height: i32| {
        let html = format!(
            r#"<!doctype html><html><head><style>ul{{overflow:auto;width:90px;height:60px;margin:0;padding:0;list-style:none}}</style></head><body><ul><li style="height:{height}px"></li></ul><ul dir="rtl"><li style="width:200px;height:20px"></li></ul><main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let scene = super::scene_on(&html, super::screen(400., 1.));
        let boxes = lists(&html, 400.);
        (scene, boxes.into_iter().map(RuntimeScrollTarget::Box))
    };
    let at = |scene: &spinon_render::RuntimeRenderSnapshot, targets: Vec<RuntimeScrollTarget>| {
        let states = targets.into_iter();
        let states = states.map(|target| scene.scroll_state(target).unwrap().at);
        states.collect::<Vec<_>>()
    };
    let (mut first, targets) = page(300);
    for (target, delta) in targets.clone().zip([[0, 170], [-70, 0]]) {
        first.scroll_by(target, delta).unwrap();
    }
    assert_eq!(at(&first, targets.collect()), [[0, 170], [-70, 0]]);
    let (mut taller, targets) = page(500);
    taller.keep_scroll_from(&first);
    assert_eq!(at(&taller, targets.collect()), [[0, 170], [-70, 0]]);
    let (mut shorter, targets) = page(100);
    shorter.keep_scroll_from(&first);
    assert_eq!(at(&shorter, targets.collect()), [[0, 40], [-70, 0]]);
}

/// `overscroll-behavior`를 정한 상자는 끝에 닿아도 바깥 상자나 문서를 움직이지 않는다.
#[test]
fn contained_boxes_do_not_move_their_page() {
    let html = |inner: &str| {
        format!(
            r#"<!doctype html><html><head><style>ul{{overflow:auto;width:200px;margin:0;padding:0;list-style:none}}</style></head><body style="margin:0"><ul style="height:300px"><li><ul style="height:100px;{inner}"><li style="height:150px"></li></ul></li><li style="height:900px"></li></ul><p style="height:900px"></p><main id="app">Spinon 루트 HTML</main></body></html>"#
        )
    };
    for (inner, [down, side]) in [
        ("", [0, 9]),
        ("overscroll-behavior:auto", [0, 9]),
        ("overscroll-behavior:contain", [1, 1]),
        ("overscroll-behavior:none", [1, 1]),
        ("overscroll-behavior-y:contain", [1, 9]),
    ] {
        let html = html(inner);
        let mut scene = super::scene_on(&html, super::screen(400., 1.));
        let boxes = lists(&html, 400.);
        let target = |index: usize| {
            let node = boxes.get(index).copied();
            node.map_or(RuntimeScrollTarget::Page, RuntimeScrollTarget::Box)
        };
        assert_eq!(
            scene.scroll_target_at(10., 10., [0, 9]),
            target(1),
            "{inner}"
        );
        scene.scroll_by(target(1), [0, 50]).unwrap();
        assert_eq!(
            scene.scroll_target_at(10., 10., [0, 9]),
            target(down),
            "{inner}"
        );
        assert_eq!(
            scene.scroll_target_at(10., 10., [9, 0]),
            target(side),
            "{inner}"
        );
        assert_eq!(
            scene.scroll_target_at(10., 10., [0, -9]),
            target(1),
            "{inner}"
        );
    }
}

/// 손가락으로 움직일 수 없는 상자도 `overscroll-behavior`를 정하면 바깥을 막는다.
#[test]
fn hidden_boxes_with_containment_hold_the_page() {
    for (css, is_held) in [
        ("overflow:hidden", false),
        ("overflow:hidden;overscroll-behavior:contain", true),
        ("overflow:hidden;overscroll-behavior:none", true),
        ("overscroll-behavior:contain", false),
    ] {
        let html = format!(
            r#"<!doctype html><html><head><style>p{{margin:0}}</style></head><body style="margin:0"><div style="height:200px;{css}"><p style="height:400px"></p></div><p style="height:3000px"></p><main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let mut scene = super::scene_on(&html, super::screen(400., 1.));
        let target = scene.scroll_target_at(100., 100., [0, 120]);
        assert_eq!(target != RuntimeScrollTarget::Page, is_held, "{css}");
        let state = scene.scroll_by(target, [0, 120]).unwrap();
        assert_eq!(state.at, [0, if is_held { 0 } else { 120 }], "{css}");
    }
}

/// 막대를 숨기거나 스크롤하는 방법을 정하는 값 가운데, 지금 화면과 결과가 같은 것만 받는다.
#[test]
fn values_with_the_same_result_are_accepted() {
    let own = "#a{overflow:auto;height:40px}";
    for (css, expected) in [
        ("#a{scrollbar-width:none}", None),
        ("#a{overscroll-behavior:contain none}", None),
        (
            "html{scroll-behavior:smooth;overscroll-behavior:none}",
            None,
        ),
        ("#a{touch-action:manipulation}", None),
        ("#a{-webkit-overflow-scrolling:touch}", None),
        ("#a::-webkit-scrollbar{display:none}", None),
        (
            "#a::-webkit-scrollbar{width:4px}",
            Some("::-webkit-scrollbar"),
        ),
        ("#a::-webkit-scrollbar-thumb{display:none}", Some("-thumb")),
        ("#a{scrollbar-width:thin}", Some("scrollbar-width")),
        ("#a{touch-action:none}", Some("touch-action")),
        ("#a{overflow:clip}", Some("overflow-x")),
        ("#a{scroll-snap-type:x mandatory}", Some("scroll-snap-type")),
    ] {
        let html = format!(
            "<!doctype html><html><head><style>{own}{css}</style></head><body><div id=a><p>x</p></div></body></html>"
        );
        let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(&html).unwrap();
        session
            .set_root_html_environment(360., 650., 1., spinon_style::CssMediaEnvironment::MOBILE)
            .unwrap();
        let layout = session.wait_for_layout_snapshot(std::time::Duration::from_secs(20));
        match expected {
            None => assert!(layout.error.is_none(), "{css} {:?}", layout.error),
            Some(name) => {
                let error = layout.error.expect(css);
                assert!(format!("{error:?}").contains(name), "{css} {error:?}");
            }
        }
    }
}
