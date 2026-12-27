//! 돌리고 기울이고 뒤집은 상자를 비교합니다.

use super::inline_relative::{compare_pages, compare_targets};

const PAGES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/turned-pages.json"
));
const SCROLLED: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/turned-scrolled.json"
));

/// 색이 고른 픽셀과 글자의 가장자리, 섞인 픽셀의 평균에 허용하는 채널 차이입니다.
const LIMITS: [f64; 3] = [12., 130., 30.];
/// 상자의 가장자리에서 섞인 픽셀에 허용하는 채널 차이입니다. 뾰족한 귀퉁이에서는 Chrome이 조금 더 깎습니다.
const APART: f64 = 30.;

#[test]
fn turned_boxes_are_painted_like_chrome() {
    compare_pages(PAGES, LIMITS, |_| APART);
}

#[test]
fn turned_boxes_are_painted_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/turned-pages-2.625.json"
    ));
    compare_pages(pages, LIMITS, |_| APART);
}

#[test]
fn turned_boxes_receive_input_like_chrome() {
    let count = compare_targets(PAGES, |scene, x, y| scene.hit_test_element(x, y));
    assert!(count > 50_000, "{count}");
}

#[test]
fn scrolled_turned_boxes_are_painted_like_chrome() {
    super::page_scroll::compare_scrolled(SCROLLED, LIMITS);
}

#[test]
fn scrolled_turned_boxes_are_painted_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/turned-scrolled-2.625.json"
    ));
    super::page_scroll::compare_scrolled(pages, LIMITS);
}

#[test]
fn scrolled_turned_boxes_receive_input_like_chrome() {
    let count = super::page_scroll::compare_elements(SCROLLED);
    assert!(count > 5_000, "{count}");
}

/// 도장과 화살표, 말풍선의 꼬리, 뒤집은 그림, 기울인 줄무늬, 옆으로 세운 이름표가 놓인 자리와 입력을 봅니다.
#[test]
fn questions_turn_their_arrows() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c23/root-html-turned.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-turned.json"
    ));
    let mut changed = html.to_owned();
    for (from, to) in [
        (r#"class="stamp""#, r#"class="stamp other""#),
        (r#"class="open" id="first""#, r#"class="" id="first""#),
        (r#"id="second""#, r#"id="second" class="open""#),
        (r#"class="tip""#, r#"class="tip end""#),
        (r#"class="play""#, r#"class="play down""#),
        (r#"class="view flip""#, r#"class="view fall""#),
        (r#"class="bar""#, r#"class="bar back""#),
    ] {
        assert_eq!(changed.matches(from).count(), 1, "{from}");
        changed = changed.replace(from, to);
    }
    let measured = |name: &str| matches!(name, "header" | "h1" | "div" | "article" | "p");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[]);
}

/// 변환한 조상 안에서만, 자식에게 완전히 가린 배경을 생략한다.
#[test]
fn covered_backgrounds_stay_local_to_the_transformed_subtree() {
    use spinon_render::{OpaqueCssSrgb, RuntimePaint};
    let html = r#"<!doctype html><html><head><style>
        div, p { margin:0; width:40px; height:20px }
        p { background:#fff }
        section { transform:rotate(20deg) }
    </style></head><body>
    <div style="background:#102030"><p></p></div>
    <section>
        <div style="background:#112030"><p></p></div>
        <div style="background:#122030"><p style="opacity:.5"></p></div>
        <div style="background:#132030"><p style="border-radius:6px"></p></div>
    </section>
    <div style="background:#142030"><p></p></div>
    </body></html>"#;
    let scene = super::scene_with_height(html, 240.);
    let visible = |red| {
        scene
            .boxes()
            .iter()
            .any(|item| item.paint() == RuntimePaint::Opaque(OpaqueCssSrgb::new(red, 32, 48)))
    };
    assert_eq!(
        [16, 17, 18, 19, 20].map(visible),
        [true, false, true, true, true]
    );
}
