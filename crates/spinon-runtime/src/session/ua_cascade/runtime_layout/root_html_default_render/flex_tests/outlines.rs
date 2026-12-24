//! 요소의 바깥을 `outline`으로 두릅니다.

macro_rules! reference {
    ($name:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/",
            $name,
            ".json"
        ))
    };
}

use super::rounded_corners::compare_pixels;

#[test]
fn outlines_are_painted_like_chrome() {
    compare_pixels(reference!("outline-shapes"), 260, [9., 145., 30.]);
}

#[test]
fn outlines_are_painted_like_chrome_on_a_phone_screen() {
    compare_pixels(reference!("outline-shapes-2.625"), 120, [10., 145., 30.]);
}

#[test]
fn outlines_are_painted_above_the_content_like_chrome() {
    compare_pixels(reference!("outline-orders"), 200, [9., 130., 30.]);
}

#[test]
fn outlines_go_around_every_line_like_chrome() {
    compare_pixels(reference!("outline-lines"), 200, [9., 130., 30.]);
}

#[test]
fn outlines_go_around_every_line_like_chrome_on_a_phone_screen() {
    compare_pixels(reference!("outline-lines-2.625"), 80, [10., 130., 30.]);
}

#[test]
fn every_way_to_write_an_outline_is_painted_like_chrome() {
    compare_pixels(reference!("outline-uses"), 37, [9., 130., 30.]);
    compare_pixels(reference!("outline-uses-2.625"), 37, [10., 130., 30.]);
}

fn page(content: &str) -> String {
    let style = "body,p,b{margin:0;font:10px/16px Ahem}";
    format!(
        r#"<!doctype html><html><head><style>{style}</style></head><body>{content}<main id="app">Spinon 루트 HTML</main></body></html>"#
    )
}

/// 선은 자리를 차지하지 않고 입력도 받지 않는다.
#[test]
fn outlines_do_not_take_space_or_receive_input() {
    let targets = |outline: &str| {
        let html = page(&format!(
            r#"<section style="padding:20px"><article style="width:40px;height:20px;{outline}"></article><p>XX<b style="{outline}">XX</b></p></section>"#
        ));
        let scene = super::scene_with_height(&html, 400.);
        let points = (0..120).flat_map(|y| (0..100).map(move |x| (x as f32, y as f32)));
        let hits = points.map(|(x, y)| scene.hit_test_css_point(x, y).map(|hit| hit.node_id()));
        let boxes = scene.boxes().iter().map(|item| item.frame_css_px());
        (
            hits.collect::<Vec<_>>(),
            boxes.collect::<Vec<_>>(),
            scene.outlines().len(),
        )
    };
    let (hits, boxes, count) = targets("");
    let outlined = targets("outline:6px solid #000;outline-offset:3px");
    assert_eq!((outlined.0, outlined.1), (hits, boxes));
    assert_eq!([count, outlined.2], [0, 2]);
}

/// 운영체제마다 다른 `auto`와, 여러 줄을 두르는 둥근 선이나 점선은 이유를 알린다.
#[test]
fn unsupported_outlines_are_reported() {
    let failure = |content: &str| {
        let html = page(content).replace("font:10px/16px Ahem", "");
        super::render(&html).error.map(|error| error.code)
    };
    let lines = |outline: &str| {
        failure(&format!(
            r#"<p style="width:60px">XX <b style="{outline}">XXX XXX</b></p>"#
        ))
    };
    let unsupported = Some("unsupported_root_html_default_render_outline");
    assert_eq!(lines("outline:1px solid"), None);
    assert_eq!(lines("outline:3px double;outline-offset:-2px"), None);
    for style in ["dashed", "dotted", "groove", "ridge", "inset", "outset"] {
        assert_eq!(
            lines(&format!("outline:2px {style}")),
            unsupported,
            "{style}"
        );
    }
    assert_eq!(lines("outline:1px solid;border-radius:3px"), unsupported);
    assert_eq!(lines("outline:1px dashed transparent"), None);
    let auto = |own: &str| failure(&format!(r#"<p style="outline:2px auto #000;{own}">XX</p>"#));
    assert_eq!(auto(""), Some("unsupported_computed_value"));
    assert_eq!(auto("display:none"), None);
}

/// 모든 요소를 두르는 문서와, 줄이 많은 요소 하나를 두르는 문서를 제때 그린다.
#[test]
fn many_outlines_are_painted_in_time() {
    let started = std::time::Instant::now();
    let words = "XX XXX ".repeat(1_000);
    let cells = "<p>X<b>X</b><b>X</b></p>".repeat(1_500);
    let html = page(&format!(
        r#"<style>p,p b{{outline:1px solid #c9507a}}</style>{cells}<section style="width:80px"><b style="outline:2px solid #244878">{words}</b></section>"#
    ));
    let scene = super::scene_with_height(&html, 400.);
    assert_eq!(scene.outlines().len(), 4_501);
    let lines = scene
        .outlines()
        .iter()
        .map(|outline| outline.areas_css_px().len());
    assert!(lines.max() > Some(200));
    let rects = scene.outlines().iter();
    let rects: usize = rects
        .map(|outline| outline.pixel_rects([2.625; 2]).len())
        .sum();
    assert!(rects > 4_000);
    let elapsed = started.elapsed();
    assert!(elapsed < std::time::Duration::from_secs(20), "{elapsed:?}");
}

/// 고른 요금제를 바꿔 다른 상자를 두르게 해도 상자와 글은 제자리에 있다.
#[test]
fn a_chosen_plan_keeps_every_box_in_place() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c22/root-html-outline.html"
    ));
    let chosen = r#"style="outline:3px solid #244878; outline-offset:3px""#;
    assert_eq!(html.matches(chosen).count(), 1);
    assert_eq!(html.matches("<section>").count(), 1);
    let changed = html
        .replace(chosen, r#"style="outline:1px solid #b8c4d2""#)
        .replace(
            "<section>",
            r#"<section style="outline:3px solid #244878;outline-offset:3px">"#,
        );
    let measured = |name: &str| {
        let names = ["h1", "article", "section", "p", "div", "aside"];
        names.contains(&name)
    };
    let scene = reference!("root-html-outline");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 3, 8]);
}
