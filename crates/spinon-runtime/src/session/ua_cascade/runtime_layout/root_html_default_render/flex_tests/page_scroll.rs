//! 화면보다 큰 문서를 스크롤합니다.

use serde_json::Value;

/// 스크롤할 수 있는 끝은 기기의 픽셀에 맞춰 반올림한다. 화면보다 작은 문서도 화면만큼 넓다.
#[test]
fn pages_scroll_as_far_as_in_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/page-scroll-extents.json"
    )))
    .unwrap();
    let cases = reference["cases"].as_array().unwrap();
    assert!(cases.len() >= 300);
    let viewport = [0, 1].map(|axis| reference["viewport"][axis].as_f64().unwrap());
    let style = reference["style"].as_str().unwrap();
    let mut wrong = Vec::new();
    for case in cases {
        let [root, body, content] =
            ["html", "body", "content"].map(|key| case[key].as_str().unwrap());
        let html = format!(
            r#"<!doctype html><html style="{root}"><head><style>{style}</style></head><body style="{body}">{content}</body></html>"#
        );
        let scene = super::scene_with_height(&html, viewport[1] as f32);
        let extent = scene.page().unwrap().extent_css_px();
        let actual = [0, 1].map(|axis| (f64::from(extent[axis]) + 0.5).floor().max(viewport[axis]));
        let expected = [0, 1].map(|axis| case["extent"][axis].as_f64().unwrap());
        if actual != expected {
            wrong.push(format!("{actual:?} {expected:?} {html}"));
        }
    }
    let list = wrong[..wrong.len().min(12)].join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
}

/// 기존 hidden 조합 여덟 가지와 clip의 화면 전파를 구분한다. `html`이 `visible`이면 `body`의 값이 화면에 적용된다.
#[test]
fn hidden_axes_of_the_page_do_not_follow_the_finger() {
    for (html, body, expected) in [
        ("", "", [true, true]),
        ("", "overflow:hidden", [false, false]),
        ("overflow-x:hidden", "", [false, true]),
        ("", "overflow-x:hidden", [false, true]),
        ("overflow:hidden", "", [false, false]),
        ("overflow-x:hidden", "overflow:hidden", [false, true]),
        ("", "overflow-y:hidden", [true, false]),
        ("overflow-y:hidden", "", [true, false]),
        ("overflow:clip", "", [false, false]),
        ("", "overflow:clip", [false, false]),
        ("overflow-x:clip", "", [false, true]),
        ("", "overflow-y:clip", [true, false]),
    ] {
        let source = format!(
            r#"<!doctype html><html style="{html}"><head></head><body style="margin:0;{body}"><p style="margin:0;width:900px;height:1200px"></p></body></html>"#
        );
        let scene = super::scene_with_height(&source, 400.);
        let page = scene.page().unwrap();
        assert_eq!(page.is_scrollable(), expected, "{html} {body}");
        // 손가락으로 움직일 수 없어도 문서의 끝은 그대로다. 자기 내용을 자르는 `body`만 다르다.
        let width = if html.is_empty() || body.is_empty() {
            900.
        } else {
            360.
        };
        assert_eq!(page.extent_css_px(), [width, 1200.], "{html} {body}");
    }
}

const PAGES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/scrolled-pages.json"
));

/// 문서와, 기준에 적힌 만큼 문서와 상자를 스크롤한 장면을 차례로 넘긴다.
fn each_page(
    reference: &Value,
    mut check: impl FnMut(&Value, &str, spinon_render::RuntimeRenderSnapshot),
) {
    let scale = reference["scale"].as_f64().unwrap();
    let style = reference["style"].as_str().unwrap();
    let cell = [0, 1].map(|axis| reference["cell"][axis].as_f64().unwrap() as f32);
    let viewport = spinon_style::CssViewport {
        width_css_px: cell[0],
        ..super::screen(cell[1], scale as f32)
    };
    for case in reference["cases"].as_array().unwrap() {
        let content = case["html"].as_str().unwrap();
        let html = format!(
            "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
        );
        let scene = super::scene_on(&html, viewport);
        let scene = scene.with_page_scale_transform(scale as f32, 1.).unwrap();
        // 화면의 끝을 넘겨 요청한 자리는 끝에서 멈춘다.
        let scroll = [0, 1].map(|axis| case["scroll"][axis].as_f64().unwrap());
        let pixels = scroll.map(|css| (css * scale).round() as i32);
        let mut scrolled = scene.with_page_scroll_px(pixels);
        assert_eq!(scrolled.page_scroll_px(), pixels, "{content}");
        if let Some(boxes) = case["boxes"].as_array() {
            let lists = super::scroll_boxes::lists(&html, cell[1]);
            assert_eq!(lists.len(), boxes.len());
            for (node, at) in lists.into_iter().zip(boxes) {
                let at = [0, 1].map(|axis| (at[axis].as_f64().unwrap() * scale).round() as i32);
                let target = spinon_render::RuntimeScrollTarget::Box(node);
                scrolled.set_scroll_px(target, at);
                assert_eq!(scrolled.scroll_state(target).unwrap().at, at, "{content}");
            }
        }
        check(case, &html, scrolled);
    }
}

pub(super) fn compare_scrolled(reference: &str, limits: [f64; 3]) {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let scale = reference["scale"].as_f64().unwrap();
    let size = [0, 1].map(|axis| (reference["cell"][axis].as_f64().unwrap() * scale) as i32);
    let mut wrong = Vec::new();
    each_page(&reference, |case, _, scene| {
        let raster = super::raster::Raster::new_at_scale(&scene, scale, size, [255.; 3]);
        let difference =
            super::rounded_corners::compare_card(&raster, case, size, 0, scale, limits);
        wrong.extend(difference.map(|text| format!("{} {text}", case["scroll"])));
    });
    let list = wrong[..wrong.len().min(8)].join(
        "
",
    );
    assert!(
        wrong.is_empty(),
        "{}가지가 다름
{list}",
        wrong.len()
    );
}

#[test]
fn scrolled_pages_are_painted_like_chrome() {
    compare_scrolled(PAGES, [9., 130., 30.]);
}

#[test]
fn scrolled_pages_are_painted_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/scrolled-pages-2.625.json"
    ));
    compare_scrolled(pages, [10., 130., 30.]);
}

#[test]
fn scrolled_pages_receive_input_like_chrome() {
    assert!(compare_hits(PAGES) > 40_000);
}

/// 점마다 입력을 받는 상자를 비교하고, 비교한 점의 수를 돌려준다.
pub(super) fn compare_hits(reference: &str) -> usize {
    let target = |scene: &spinon_render::RuntimeRenderSnapshot, x: f32, y: f32| {
        scene.hit_test_css_point(x, y).map(|hit| hit.node_id())
    };
    compare_targets(reference, target, |expected, actual| match expected {
        // 인라인 요소를 누르면 글을 담은 상자가 받는다.
        'b' | 'e' if matches!(actual, 'h' | 's') => actual,
        'b' | 'e' => 'p',
        expected => expected,
    })
}

/// [`compare_hits`]와 같고 인라인 요소도 구별한다.
pub(super) fn compare_elements(reference: &str) -> usize {
    let target =
        |scene: &spinon_render::RuntimeRenderSnapshot, x: f32, y: f32| scene.hit_test_element(x, y);
    compare_targets(reference, target, |expected, _| expected)
}

fn compare_targets(
    reference: &str,
    target: impl Fn(&spinon_render::RuntimeRenderSnapshot, f32, f32) -> Option<spinon_core::NodeId>,
    adjusted: impl Fn(char, char) -> char,
) -> usize {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let [width, height] = [0, 1].map(|axis| reference["cell"][axis].as_i64().unwrap() as usize);
    let step = reference["step"].as_i64().unwrap() as usize;
    let (mut count, mut wrong) = (0, Vec::new());
    each_page(&reference, |case, html, scene| {
        let (document, _, _, input) = super::prepared_html(html, height as f32);
        let points = (0..height / step).flat_map(|y| (0..width / step).map(move |x| [x, y]));
        for (at, expected) in points.zip(case["hits"].as_str().unwrap().chars()) {
            let [x, y] = at.map(|at| (at * step + step / 2) as f32);
            let name = target(&scene, x, y).map(|hit| {
                let node = document.node(input.node_handles[&hit]).unwrap();
                match node.kind() {
                    spinon_core::HostNodeKind::Element(element) => match element.local_name() {
                        "body" => 'B',
                        "html" => 'H',
                        name => name.chars().next().unwrap(),
                    },
                    _ => panic!("요소가 아닌 대상"),
                }
            });
            // 문서가 화면보다 작은 곳은 Chrome에서 html이 입력을 받는다.
            let actual = name.unwrap_or('H');
            let expected = adjusted(expected, actual);
            if expected == '?' {
                continue;
            }
            count += 1;
            if actual != expected {
                wrong.push(format!(
                    "{x},{y} {actual} != {expected} {} {html}",
                    case["scroll"]
                ));
                break;
            }
        }
    });
    let list = wrong[..wrong.len().min(8)].join(
        "
",
    );
    assert!(
        wrong.is_empty(),
        "{}가지가 다름
{list}",
        wrong.len()
    );
    count
}

/// 첫 소식을 접고 마지막 소식을 늘리면 뒤의 상자가 함께 옮겨지고, 화면에 붙은 상자는 제자리에 있다.
#[test]
fn a_news_list_keeps_its_bars_on_the_screen() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c13/root-html-page-scroll.html"
    ));
    assert_eq!(html.matches("<section>").count(), 1);
    let changed = html
        .replacen(
            "<article>",
            r#"<article style="height:24px;overflow:hidden">"#,
            1,
        )
        .replace("<section>", r#"<section style="height:120px">"#);
    let measured = |name: &str| {
        let names = [
            "header", "h1", "article", "section", "h2", "p", "aside", "i",
        ];
        names.contains(&name)
    };
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-page-scroll.json"
    ));
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 1]);
}
