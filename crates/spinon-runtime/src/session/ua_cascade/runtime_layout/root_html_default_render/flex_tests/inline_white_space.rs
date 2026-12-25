//! 문단 안의 요소마다 `white-space`와 `word-break`, `overflow-wrap`을 따로 정합니다.

const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/inline-white-space.json"
));

#[test]
fn inline_white_space_is_painted_like_chrome() {
    super::rounded_corners::compare_pixels(PIXELS, 778, [9., 130., 30.]);
}

#[test]
fn inline_white_space_is_painted_like_chrome_on_a_phone_screen() {
    let pixels = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/inline-white-space-2.625.json"
    ));
    super::rounded_corners::compare_pixels(pixels, 80, [10., 130., 30.]);
}

#[test]
fn inline_white_space_receives_input_like_chrome() {
    let counts = super::input_targets::compare_with(PIXELS, |_, actual, expected| {
        // 인라인 요소의 글을 누르면 문단이 입력을 받는다. Flex 상자의 글은 요소가 문단이 된다.
        let is_inline = matches!(expected, 'b' | 'c' | 'e');
        actual == expected || is_inline && matches!(actual, 's' | 'b' | 'c' | 'e')
    });
    assert!(counts[0] > 100_000, "{counts:?}");
}

/// 날짜를 나눌 수 있게 하면 글이 앞줄부터 차고, 잘리던 번호를 나누면 상자가 높아진다.
#[test]
fn looser_wrapping_refills_the_lines() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c15/root-html-inline-white-space.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-inline-white-space.json"
    ));
    let (day, link) = (r#"class="day""#, r#"class="link""#);
    assert_eq!([day, link].map(|text| html.matches(text).count()), [1, 1]);
    let changed = html
        .replace(day, r#"class="day loose""#)
        .replace(link, r#"class="link open""#);
    let measured = |name: &str| matches!(name, "h1" | "article" | "p");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 2, 6, 10]);
}

/// 요소에 쓴 값도 문단에 쓴 값처럼 확인한다.
#[test]
fn unsupported_values_name_their_element() {
    for (rule, property) in [
        ("line-break:strict", "line-break"),
        ("word-break:auto-phrase", "word-break"),
    ] {
        let html = format!(
            "<!doctype html><html><head><style>#a{{{rule}}}</style></head><body><p>x <span id=a>x</span></p></body></html>"
        );
        let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(&html).unwrap();
        session
            .set_root_html_environment(360., 650., 1., spinon_style::CssMediaEnvironment::MOBILE)
            .unwrap();
        let layout = session.wait_for_layout_snapshot(std::time::Duration::from_secs(20));
        let error = layout.error.expect(rule);
        assert!(format!("{error:?}").contains(property), "{rule} {error:?}");
    }
}
