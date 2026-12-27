//! `translate`와 `scale`로 옮기고 키운 상자를 비교합니다.

use super::inline_relative::{compare_pages, compare_targets};

const PAGES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/transform-pages.json"
));
const SCROLLED: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/transform-scrolled.json"
));

#[test]
fn transformed_boxes_are_painted_like_chrome() {
    compare_pages(PAGES, [9., 130., 30.], |_| 20.);
}

#[test]
fn transformed_boxes_are_painted_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/transform-pages-2.625.json"
    ));
    compare_pages(pages, [10., 130., 30.], |_| 20.);
}

#[test]
fn transformed_boxes_receive_input_like_chrome() {
    let count = compare_targets(PAGES, |scene, x, y| scene.hit_test_element(x, y));
    assert!(count > 50_000, "{count}");
}

#[test]
fn scrolled_transforms_are_painted_like_chrome() {
    super::page_scroll::compare_scrolled(SCROLLED, [9., 130., 30.]);
}

#[test]
fn scrolled_transforms_are_painted_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/transform-scrolled-2.625.json"
    ));
    super::page_scroll::compare_scrolled(pages, [10., 130., 30.]);
}

#[test]
fn scrolled_transforms_receive_input_like_chrome() {
    let count = super::page_scroll::compare_elements(SCROLLED);
    assert!(count > 10_000, "{count}");
}

/// 원근이 있는 값은 속성의 이름을 밝혀 거부한다.
#[test]
fn unsupported_transforms_are_reported() {
    let failure = |style: &str, inside: &str| {
        let html = format!(
            r#"<!doctype html><html><body><div style="{style}">{inside}</div></body></html>"#
        );
        let property = super::render(&html).error.and_then(|error| error.property);
        // 값은 빼고 속성의 이름만 남긴다.
        property.map(|text| text.split(':').next().unwrap().to_owned())
    };
    for value in [
        "perspective(100px)",
        "rotate(3deg) perspective(100px)",
        "matrix3d(1,0,0,.1,0,1,0,0,0,0,1,0,0,0,0,1)",
        "matrix3d(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,2)",
    ] {
        let found = failure(&format!("transform:{value}"), "글");
        assert_eq!(found.as_deref(), Some("transform"), "{value}");
    }
    for (style, name) in [
        ("perspective:100px", "perspective"),
        ("transform-style:preserve-3d", "transform-style"),
    ] {
        assert_eq!(failure(style, "글").as_deref(), Some(name), "{style}");
    }
    for style in [
        "transform:rotate(30deg) skew(5deg) scaleX(-1) translateZ(3px)",
        "rotate:y 30deg;scale:1 2;translate:none",
        "transform:scale(0)",
        "transform:rotateY(90deg)",
        "transform:matrix3d(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1)",
    ] {
        assert_eq!(failure(style, "글"), None, "{style}");
    }
    // 글 사이의 그러데이션은 변환한 상자 안에서 아직 그리지 못한다.
    let marked = r#"글<span style="background:linear-gradient(red,blue)">글</span>"#;
    assert_eq!(failure("", marked), None);
    let found = failure("transform:scale(2)", marked);
    assert_eq!(found.as_deref(), Some("transform (글 사이의 그러데이션)"));
}

/// 숫자와 확대한 그림, 누른 항목, 스위치와 막대, 가운데의 창과 아래의 판이 놓인 자리를 봅니다.
#[test]
fn cart_moves_its_dialog_and_sheet() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c23/root-html-transform.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-transform.json"
    ));
    let mut changed = html.to_owned();
    for (from, to) in [
        (
            r#"id="count""#,
            r#"id="count" style="transform:translate(calc(-50% + 6px),-40%) scale(1.25)""#,
        ),
        (r#"class="view near""#, r#"class="view""#),
        (r#"id="cold""#, r#"id="cold" class="press""#),
        (r#"id="bean" class="press""#, r#"id="bean" class="""#),
        (r#"class="switch on""#, r#"class="switch""#),
        (
            r#"id="done""#,
            r#"id="done" style="transform:translateX(-20%)""#,
        ),
        (r#"class="dialog""#, r#"class="dialog back""#),
        (r#"class="sheet""#, r#"class="sheet open""#),
    ] {
        assert_eq!(changed.matches(from).count(), 1, "{from}");
        changed = changed.replace(from, to);
    }
    let measured = |name: &str| matches!(name, "header" | "h1" | "div" | "article" | "p" | "b");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[]);
}
