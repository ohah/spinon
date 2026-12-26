//! 초기화 CSS에 쓰는 규칙을 섞은 문서를 비교합니다.

use serde_json::Value;

const PAGES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/reset-rule-pages.json"
));

fn page(style: &str, css: &str, html: &str) -> String {
    format!(
        "<!doctype html><html><head><style>{style}</style><style>{css}</style></head><body>{html}</body></html>"
    )
}

fn viewport(reference: &Value) -> spinon_style::CssViewport {
    let [width, height] = [0, 1].map(|axis| reference["cell"][axis].as_f64().unwrap() as f32);
    spinon_style::CssViewport {
        width_css_px: width,
        ..super::screen(height, reference["scale"].as_f64().unwrap() as f32)
    }
}

fn compare(reference: &str, limits: [f64; 3]) {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let viewport = viewport(&reference);
    let scale = f64::from(viewport.device_scale_factor);
    let size = [viewport.width_css_px, viewport.height_css_px]
        .map(|side| (f64::from(side) * scale) as i32);
    let style = reference["style"].as_str().unwrap();
    let mut wrong = Vec::new();
    for case in reference["cases"].as_array().unwrap() {
        let [css, html] = ["css", "html"].map(|key| case[key].as_str().unwrap());
        let scene = super::scene_on(&page(style, css, html), viewport);
        let scene = scene.with_page_scale_transform(scale as f32, 1.).unwrap();
        let raster = super::raster::Raster::new_at_scale(&scene, scale, size, [255.; 3]);
        let difference = super::rounded_corners::compare_away_from_text(
            &raster, case, size, 0, scale, limits, 20.,
        );
        wrong.extend(difference.map(|text| format!("{css} {text}")));
    }
    let list = wrong[..wrong.len().min(8)].join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
}

#[test]
fn grouped_rules_are_painted_like_chrome() {
    compare(PAGES, [9., 130., 30.]);
}

#[test]
fn grouped_rules_are_painted_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/reset-rule-pages-2.625.json"
    ));
    compare(pages, [10., 130., 30.]);
}

/// 점마다 가장 안쪽 요소와 마우스 포인터의 모양을 비교한다.
#[test]
fn pointers_find_the_innermost_element_like_chrome() {
    let reference: Value = serde_json::from_str(PAGES).unwrap();
    let viewport = viewport(&reference);
    let [width, height] = [viewport.width_css_px, viewport.height_css_px].map(|side| side as usize);
    let step = reference["step"].as_i64().unwrap() as usize;
    let style = reference["style"].as_str().unwrap();
    let (mut count, mut wrong) = (0, Vec::new());
    for case in reference["cases"].as_array().unwrap() {
        let [css, html] = ["css", "html"].map(|key| case[key].as_str().unwrap());
        let html = page(style, css, html);
        let scene = super::scene_on(&html, viewport);
        let (document, _, _, input) = super::prepared_html_on(&html, viewport);
        let points = (0..height / step).flat_map(|y| (0..width / step).map(move |x| [x, y]));
        let [hits, cursors] = ["hits", "cursors"].map(|key| case[key].as_str().unwrap().chars());
        for (at, expected) in points.zip(hits.zip(cursors)) {
            if expected.0 == '?' {
                continue;
            }
            let [x, y] = at.map(|at| (at * step + step / 2) as f32);
            let element = scene.hit_test_element(x, y);
            let name = element.map(|element| {
                let node = document.node(input.node_handles[&element]).unwrap();
                let spinon_core::HostNodeKind::Element(element) = node.kind() else {
                    panic!("요소가 아닌 대상");
                };
                match element.local_name() {
                    "body" => 'B',
                    "html" => 'H',
                    name => name.chars().next().unwrap(),
                }
            });
            let cursor = scene.cursor_at(x, y).name().chars().next().unwrap();
            let actual = (name.unwrap_or('H'), cursor);
            count += 1;
            if actual != expected {
                wrong.push(format!(
                    "{x},{y} {actual:?} != {expected:?} {css} {}",
                    case["html"]
                ));
            }
        }
    }
    let list = wrong[..wrong.len().min(8)].join("\n");
    assert!(count > 30_000, "{count}");
    assert!(wrong.is_empty(), "{}곳이 다름\n{list}", wrong.len());
}

/// 기기의 움직임 줄이기 설정을 켜면 `reduce` 규칙을 쓴다.
#[test]
fn motion_rules_follow_the_device_setting() {
    let css = "p{cursor:pointer}@media (prefers-reduced-motion:reduce){p{cursor:help}}
        @media not (prefers-reduced-motion){p{height:60px}}";
    let html = page("body,p{margin:0}p{height:40px}", css, "<p></p>");
    for (reduced_motion, expected) in [(false, ["pointer"; 2]), (true, ["help", "auto"])] {
        let mut viewport = super::screen(200., 1.);
        viewport.media_environment.reduced_motion = reduced_motion;
        let scene = super::scene_on(&html, viewport);
        let cursors = [39., 41.].map(|y| scene.cursor_at(9., y).name());
        assert_eq!(cursors, expected, "{reduced_motion}");
    }
}

/// 그림으로 만든 포인터는 보여 주지 못하므로 조용히 넘기지 않는다.
#[test]
fn cursors_made_of_pictures_are_rejected() {
    for (cursor, is_accepted) in [
        ("grab", true),
        ("-webkit-grab", true),
        ("-webkit-grabbing", true),
        ("-webkit-zoom-in", true),
        ("-webkit-zoom-out", true),
        ("url(https://spinon.invalid/a.png), auto", false),
    ] {
        let layout = super::render(&page("", &format!("p{{cursor:{cursor}}}"), "<p></p>"));
        let is_failed = layout.state == crate::RuntimeLayoutState::Failed;
        assert_eq!(is_failed, !is_accepted, "{cursor}");
    }
}

/// 읽을 수 있어도 그리지 못하는 값을 물으면 틀리다고 답해 페이지가 준비한 다른 모양을 쓴다.
#[test]
fn undrawn_values_fall_back_in_supports() {
    for (declaration, is_drawn) in [
        ("display:contents", false),
        ("display:table", false),
        ("display:inline-table", false),
        ("height:stretch", false),
        ("width:stretch", false),
        ("overflow-x:clip", false),
        ("overflow-y:clip", false),
        ("overflow:clip", false),
        ("display:flow-root", true),
        ("width:-webkit-fit-content", true),
        ("width:-webkit-min-content", true),
        ("width:-webkit-max-content", true),
        ("text-align:-webkit-match-parent", true),
        ("text-align:-webkit-auto", true),
        ("width:var(--none)", true),
        ("filter:var(--none)", true),
    ] {
        let css = format!("@supports ({declaration}){{p{{{declaration};cursor:help}}}}");
        let html = page("body,p{margin:0}p{height:9px}", &css, "<p>X</p>");
        let scene = super::scene_on(&html, super::screen(200., 1.));
        let expected = if is_drawn { "help" } else { "auto" };
        assert_eq!(scene.cursor_at(0., 4.).name(), expected, "{declaration}");
    }
}
