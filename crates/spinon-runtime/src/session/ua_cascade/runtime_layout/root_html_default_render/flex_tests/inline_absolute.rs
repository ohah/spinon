//! 줄 안의 요소를 기준으로 절대 위치 상자를 놓은 문서를 비교합니다.

use super::inline_relative::{compare_pages, compare_targets};

const PAGES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/inline-absolute-pages.json"
));

#[test]
fn boxes_are_placed_against_inlines_like_chrome() {
    compare_pages(PAGES, [9., 130., 30.], |_| 20.);
}

#[test]
fn boxes_are_placed_against_inlines_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/inline-absolute-pages-2.625.json"
    ));
    compare_pages(pages, [10., 130., 30.], |_| 20.);
}

#[test]
fn boxes_placed_against_inlines_receive_input_like_chrome() {
    let count = compare_targets(PAGES, |scene, x, y| scene.hit_test_element(x, y));
    assert!(count > 50_000, "{count}");
}

/// 숫자와 밑줄, 점, 풀이의 자리와 그 상자가 입력을 받는 자리를 봅니다.
#[test]
fn received_news_moves_its_badge_and_tip() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c12/root-html-inline-absolute.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-inline-absolute.json"
    ));
    let mut changed = html.to_owned();
    for (from, to) in [
        (
            r#"id="count""#,
            r#"id="count" style="top:auto;bottom:-4px""#,
        ),
        (r#"class="tab on" id="all""#, r#"class="tab" id="all""#),
        (r#"class="tab" id="order""#, r#"class="tab on" id="order""#),
        (
            r#"id="dot""#,
            r#"id="dot" style="right:auto;left:-12px;background-color:#c9507a""#,
        ),
        (
            r#"class="mark" id="mark""#,
            r#"class="mark thin" id="mark""#,
        ),
        (r#"class="tip" id="tip""#, r#"class="tip off" id="tip""#),
        (
            r#"class="tip end off" id="late""#,
            r#"class="tip end" id="late""#,
        ),
    ] {
        assert_eq!(changed.matches(from).count(), 1, "{from}");
        changed = changed.replace(from, to);
    }
    let measured = |name: &str| matches!(name, "h1" | "article" | "p" | "b");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[]);
}
