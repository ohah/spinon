/// 논리 속성과 물리 속성을 섞은 상자의 자리와 테두리를 배율이 다른 두 화면에서 비교한다.
#[test]
fn logical_sizes_margins_and_borders_paint_the_same_pixels_as_chrome() {
    // 배율이 1이면 글자의 가장자리까지 비교하므로 섞인 픽셀의 차이를 더 넉넉히 둔다.
    for (reference, limits) in [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../tests/fixtures/css/references/logical-properties-1.json"
            )),
            [6., 130., 30.],
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../tests/fixtures/css/references/logical-properties-2.625.json"
            )),
            // 테두리가 만나는 대각선의 픽셀은 조금 다르게 섞인다. 배경색끼리의 차이는 61이 넘는다.
            [10., 60., 10.],
        ),
    ] {
        super::rounded_corners::compare_pixels(reference, 180, limits);
    }
}

#[test]
fn turned_conversation_mirrors_every_logical_side() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c07/root-html-logical-properties.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-logical-properties.json"
    ));
    let before = r#"<section id="talk" dir="ltr">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(before, r#"<section id="talk" dir="rtl">"#);
    let measured = |name: &str| matches!(name, "h1" | "section" | "article" | "p" | "aside");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 3, 5]);
}
