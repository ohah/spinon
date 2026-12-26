//! 줄 안의 요소를 옮기거나 반투명하게 한 문서를 비교합니다.

use serde_json::Value;

const PAGES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/inline-relative-pages.json"
));

/// `limit`은 글자와 곡선에서 떨어진 픽셀의 기준이고, 문서의 내용에 따라 정합니다.
pub(super) fn compare_pages(reference: &str, limits: [f64; 3], limit: impl Fn(&str) -> f64) {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let scale = reference["scale"].as_f64().unwrap();
    let cell = [0, 1].map(|axis| reference["cell"][axis].as_f64().unwrap());
    let size = cell.map(|side| (side * scale) as i32);
    let viewport = spinon_style::CssViewport {
        width_css_px: cell[0] as f32,
        ..super::screen(cell[1] as f32, scale as f32)
    };
    let style = reference["style"].as_str().unwrap();
    let mut wrong = Vec::new();
    for case in reference["cases"].as_array().unwrap() {
        let content = case["html"].as_str().unwrap();
        let html = format!(
            "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
        );
        let scene = super::scene_on(&html, viewport);
        let scene = scene.with_page_scale_transform(scale as f32, 1.).unwrap();
        let raster = super::raster::Raster::new_at_scale(&scene, scale, size, [255.; 3]);
        wrong.extend(super::rounded_corners::compare_away_from_text(
            &raster,
            case,
            size,
            0,
            scale,
            limits,
            limit(content),
        ));
    }
    let list = wrong[..wrong.len().min(8)].join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
}

fn compare(reference: &str, limits: [f64; 3]) {
    compare_pages(reference, limits, |_| 20.);
}

#[test]
fn moved_and_translucent_inlines_are_painted_like_chrome() {
    compare(PAGES, [9., 130., 30.]);
}

#[test]
fn moved_and_translucent_inlines_are_painted_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/inline-relative-pages-2.625.json"
    ));
    compare(pages, [10., 130., 30.]);
}

#[test]
fn moved_and_translucent_inlines_receive_input_like_chrome() {
    let count = compare_hits(PAGES);
    assert!(count > 40_000, "{count}");
}

/// 입력을 받는 요소와 문서의 크기를 비교하고, 비교한 곳의 수를 돌려준다.
pub(super) fn compare_hits(reference: &str) -> usize {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let [width, height] = [0, 1].map(|axis| reference["cell"][axis].as_i64().unwrap() as usize);
    let step = reference["step"].as_i64().unwrap() as usize;
    let style = reference["style"].as_str().unwrap();
    let (mut count, mut wrong) = (0, Vec::new());
    for case in reference["cases"].as_array().unwrap() {
        let content = case["html"].as_str().unwrap();
        let html = format!(
            "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
        );
        let viewport = spinon_style::CssViewport {
            width_css_px: width as f32,
            ..super::screen(height as f32, 1.)
        };
        let scene = super::scene_on(&html, viewport);
        let (document, _, _, input) = super::prepared_html(&html, height as f32);
        let mut check = |at: String, actual: String, expected: String| {
            count += 1;
            if actual != expected {
                wrong.push(format!("{at} {actual} != {expected} {content}"));
            }
        };
        let extent = scene.page().unwrap().extent_css_px();
        // Chrome은 문서가 화면보다 작으면 화면의 크기를 알려 준다.
        let extent = [extent[0].max(width as f32), extent[1].max(height as f32)];
        let size = [0, 1].map(|axis| case["size"][axis].as_f64().unwrap() as f32);
        let is_same = (0..2).all(|axis| (extent[axis] - size[axis]).abs() <= 1.);
        let expected = if is_same { extent } else { size };
        check(
            "크기".to_owned(),
            format!("{extent:?}"),
            format!("{expected:?}"),
        );
        let points = (0..height / step).flat_map(|y| (0..width / step).map(move |x| [x, y]));
        for (at, expected) in points.zip(case["hits"].as_str().unwrap().chars()) {
            if expected == '?' {
                continue;
            }
            let [x, y] = at.map(|at| (at * step + step / 2) as f32);
            let hit = scene.hit_test_css_point(x, y);
            let name = hit.map(|hit| {
                let node = document.node(input.node_handles[&hit.node_id()]).unwrap();
                let spinon_core::HostNodeKind::Element(element) = node.kind() else {
                    panic!("요소가 아닌 대상");
                };
                match element.local_name() {
                    "body" => 'B',
                    "html" => 'H',
                    name => name.chars().next().unwrap(),
                }
            });
            let actual = name.unwrap_or('H');
            check(format!("{x},{y}"), actual.to_string(), expected.to_string());
        }
    }
    let list = wrong[..wrong.len().min(8)].join("\n");
    assert!(wrong.is_empty(), "{}곳이 다름\n{list}", wrong.len());
    count
}

/// 줄 안의 요소를 기준으로 놓는 절대 위치 상자는 아직 놓지 못하므로 상자를 밝혀 거부한다.
#[test]
fn absolute_boxes_inside_a_moved_inline_are_reported() {
    let failure = |body: &str| {
        let html = format!("<!doctype html><html><body>{body}</body></html>");
        super::render(&html).error.and_then(|error| error.property)
    };
    let inside = r#"<p><span style="position:relative">X<b><i style="position:absolute;top:0">X</i></b></span></p>"#;
    let value = "position: absolute (기준이 되는 요소가 display:inline)";
    assert_eq!(failure(inside).as_deref(), Some(value));
    // 기준이 되는 요소가 상자이거나, 옮긴 요소가 안쪽에 있으면 놓을 수 있다.
    for accepted in [
        r#"<p style="position:relative">X<i style="position:absolute;top:0">X</i></p>"#,
        r#"<p><span style="position:relative;display:inline-block">X<i style="position:absolute;top:0">X</i></span></p>"#,
        r#"<p><i style="position:absolute;top:0"><b style="position:relative;top:1px">X</b></i></p>"#,
        r#"<p><span style="opacity:.5">X<i style="position:absolute;top:0">X</i></span></p>"#,
        r#"<p><span style="position:relative">X<i style="position:fixed;top:0">X</i></span></p>"#,
    ] {
        assert_eq!(failure(accepted), None, "{accepted}");
    }
}

/// 옮긴 표시와 손잡이의 자리, 첨자의 기준선, 앞으로 꺼낸 꼬리표가 입력을 받는 자리를 본다.
#[test]
fn todays_coffee_moves_its_badge_and_knob() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c12/root-html-inline-relative.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-inline-relative.json"
    ));
    let mut changed = html.to_owned();
    for (from, to) in [
        (r#"id="new""#, r#"id="new" style="top:0;left:8px""#),
        (r#"class="tag top" id="first""#, r#"class="tag" id="first""#),
        (
            r#"class="tag two" id="second""#,
            r#"class="tag two top" id="second""#,
        ),
        (r#"id="knob""#, r#"id="knob" style="left:20%""#),
        (r#"id="out""#, r#"id="out" style="opacity:1""#),
    ] {
        assert_eq!(changed.matches(from).count(), 1, "{from}");
        changed = changed.replace(from, to);
    }
    let measured = |name: &str| matches!(name, "h1" | "article" | "p" | "i");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 2, 3, 4]);
    for (html, x, name) in [
        (html, 218., "i"),
        (html, 104., "p"),
        (&changed, 218., "p"),
        (&changed, 104., "i"),
    ] {
        let (document, input, scene) = super::box_baselines::render(html);
        let hit = scene.hit_test_css_point(x, 214.).unwrap();
        let node = document.node(input.node_handles[&hit.node_id()]).unwrap();
        let is_named = |node: &spinon_core::HostNodeKind| matches!(node, spinon_core::HostNodeKind::Element(element) if element.local_name() == name);
        assert!(is_named(node.kind()), "{x} {name}");
    }
}
