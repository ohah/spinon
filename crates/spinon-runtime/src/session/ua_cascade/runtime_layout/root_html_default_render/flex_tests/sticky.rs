//! 스크롤해도 창의 가장자리에 붙어 있는 상자를 비교합니다.

use spinon_core::HostNodeKind;
use spinon_render::{RuntimeRenderSnapshot, RuntimeScrollTarget};

const PAGES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/sticky-pages.json"
));

#[test]
fn sticky_boxes_are_painted_like_chrome() {
    super::page_scroll::compare_scrolled(PAGES, [9., 130., 30.]);
}

#[test]
fn sticky_boxes_are_painted_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/sticky-pages-2.625.json"
    ));
    super::page_scroll::compare_scrolled(pages, [10., 130., 30.]);
}

#[test]
fn sticky_boxes_receive_input_like_chrome() {
    assert!(super::page_scroll::compare_hits(PAGES) > 90_000);
}

/// 날짜는 머리글 바로 아래에 붙고, 다음 날짜가 오면 밀려난다. 목록의 갈래는 목록의 위쪽에, 합계는 화면의 아래쪽에 붙는다.
#[test]
fn dates_stay_below_the_header() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c12/root-html-sticky.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-sticky.json"
    ));
    let last = "<article><p>자몽차";
    assert_eq!(
        ["<body>", last].map(|text| html.matches(text).count()),
        [1; 2]
    );
    let changed = html
        .replace("<body>", r#"<body class="compact">"#)
        .replace(last, r#"<article class="big"><p>자몽차"#);
    let measured = |name: &str| !matches!(name, "html" | "body" | "main");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 4]);

    let (document, input, mut scene) = super::box_baselines::render(html);
    // 같은 이름의 요소 가운데 몇 번째인지 함께 센다.
    let at = |scene: &RuntimeRenderSnapshot, x: f32, y: f32| {
        let hit = scene.hit_test_css_point(x, y).unwrap().node_id();
        let mut count = 0;
        for item in super::document_boxes(scene) {
            let name = |id| {
                let node = document.node(input.node_handles[&id]).unwrap();
                match node.kind() {
                    HostNodeKind::Element(element) => element.local_name().to_owned(),
                    _ => String::new(),
                }
            };
            if item.node_id() == hit {
                return (name(hit), count);
            }
            count += usize::from(name(item.node_id()) == name(hit));
        }
        unreachable!()
    };
    let is_at = |scene: &_, y: f32, name: &str, index: usize| {
        assert_eq!(at(scene, 4., y), (name.to_owned(), index), "{y}");
    };
    let page = RuntimeScrollTarget::Page;
    is_at(&scene, 777., "footer", 0);
    for (scroll, date) in [(0, 0), (200, 0), (250, 0), (300, 1), (520, 1), (700, 2)] {
        scene.set_scroll_px(page, [0, scroll]);
        is_at(&scene, 20., "header", 0);
        is_at(&scene, 70., "h2", date);
        is_at(&scene, 40., "header", 0);
    }
    // 첫 구역이 끝나면 날짜가 머리글 밑으로 밀려 올라간다.
    scene.set_scroll_px(page, [0, 250]);
    is_at(&scene, 81., "h2", 0);
    is_at(&scene, 83., "section", 0);
    // 문서의 끝에서는 합계가 제자리로 돌아간다.
    scene.set_scroll_px(page, [0, 9_999]);
    is_at(&scene, 777., "main", 0);
    scene.set_scroll_px(page, [0, 0]);

    let list = scene.scroll_boxes().unwrap().boxes().next().unwrap();
    let list = RuntimeScrollTarget::Box(list.node_id());
    // 목록은 문서의 392px에서 시작한다. 뒤의 갈래가 앞의 갈래를 덮는다.
    for (scroll, [top, below]) in [(0, [0, 0]), (100, [0, 0]), (160, [0, 4]), (200, [4, 4])] {
        scene.set_scroll_px(list, [0, scroll]);
        for (y, item) in [(397., top), (420., below)] {
            let hit = at(&scene, 100., y);
            assert_eq!(hit, ("li".to_owned(), item), "{scroll} {y}");
        }
    }
}

/// 어느 쪽에 붙을지 정하지 않으면 흐름에 그대로 있다. 인라인 요소는 아직 붙이지 못하므로 요소를 밝혀 거부한다.
#[test]
fn inline_sticky_boxes_are_reported() {
    let failure = |body: &str| {
        let html = format!("<!doctype html><html><body>{body}</body></html>");
        super::render(&html).error.and_then(|error| error.property)
    };
    for accepted in [
        r#"<p style="position:sticky">글</p>"#,
        r#"<p style="position:sticky;top:calc(10% + 1em);left:min(4px, 2%)">글</p>"#,
        r#"<p>글 <span style="display:inline-block;position:sticky;top:0">위</span></p>"#,
    ] {
        assert_eq!(failure(accepted), None, "{accepted}");
    }
    let inline = r#"<p>글 <span style="position:sticky;top:0">위</span></p>"#;
    assert_eq!(failure(inline).as_deref(), Some("position: sticky"));
}
