//! 글자로 오려 낸 배경과 글자를 칠하는 색을 비교합니다.

use super::inline_relative::{compare_pages, compare_targets};

const PAGES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/clip-text-pages.json"
));
const SCROLLED: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/clip-text-scrolled.json"
));

#[test]
fn text_reveals_backgrounds_like_chrome() {
    compare_pages(PAGES, [9., 130., 30.], |_| 20.);
}

#[test]
fn text_reveals_backgrounds_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/clip-text-pages-2.625.json"
    ));
    compare_pages(pages, [10., 130., 30.], |_| 20.);
}

#[test]
fn clipped_backgrounds_receive_input_like_chrome() {
    let count = compare_targets(PAGES, |scene, x, y| scene.hit_test_element(x, y));
    assert!(count > 30_000, "{count}");
}

#[test]
fn scrolled_text_reveals_backgrounds_like_chrome() {
    super::page_scroll::compare_scrolled(SCROLLED, [9., 130., 30.]);
}

#[test]
fn scrolled_text_reveals_backgrounds_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/clip-text-scrolled-2.625.json"
    ));
    super::page_scroll::compare_scrolled(pages, [10., 130., 30.]);
}

/// 읽지 못하는 색과, 변환한 자손의 글은 요소를 밝혀 거부한다. 그리지 않는 요소는 확인하지 않는다.
#[test]
fn unsupported_text_clips_are_reported() {
    let failure = |body: &str| {
        let html = format!("<!doctype html><html><body>{body}</body></html>");
        super::render(&html)
            .error
            .map(|error| (error.code, error.property))
    };
    let moved = |style: &str| {
        failure(&format!(
            r#"<div style="background:red;background-clip:text"><p>글</p><div style="{style}">글</div></div>"#
        ))
    };
    let reason = |text: &str| Some(text.to_owned());
    assert_eq!(moved(""), None);
    assert_eq!(moved("display:none;transform:scale(2)"), None);
    assert_eq!(
        moved("transform:scale(2)"),
        Some((
            "unsupported_root_html_default_render_style",
            reason("background-clip: text (변환한 자손)")
        ))
    );
    // 흐름을 벗어난 상자의 글은 배경을 드러내지 않으므로 변환해도 된다.
    assert_eq!(moved("position:absolute;transform:scale(2)"), None);
    for value in [
        "red",
        "transparent",
        "currentcolor",
        "inherit",
        "rgb(1 2 3/.5)",
    ] {
        let body = format!(r#"<p style="-webkit-text-fill-color:{value}">글</p>"#);
        assert_eq!(failure(&body), None, "{value}");
    }
    let (code, property) =
        failure(r#"<p style="-webkit-text-fill-color:nonsense">글</p>"#).unwrap();
    assert_eq!(code, "unsupported_computed_value");
    assert!(property.unwrap().starts_with("-webkit-text-fill-color"));
}

/// 제목과 할인율, 남은 수량, 순서의 글이 놓인 자리를 봅니다.
#[test]
fn festival_recolors_its_words() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c22/root-html-background-clip-text.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-background-clip-text.json"
    ));
    let mut changed = html.to_owned();
    for (from, to) in [
        (r#"class="shine""#, r#"class="shine cool""#),
        (r#"class="sale""#, r#"class="sale big""#),
        (r#"class="meter""#, r#"class="meter low""#),
        (r#"class="now""#, r#"class="now done""#),
        (r#"id="second""#, r#"id="second" class="picked""#),
    ] {
        assert_eq!(changed.matches(from).count(), 1, "{from}");
        changed = changed.replace(from, to);
    }
    let measured = |name: &str| matches!(name, "h1" | "article" | "p" | "ol" | "li");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[]);
}
