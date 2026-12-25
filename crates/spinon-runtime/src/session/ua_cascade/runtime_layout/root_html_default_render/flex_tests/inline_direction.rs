//! 문단과 `direction`이 다른 인라인 요소의 여백과 테두리를 요소의 방향대로 놓습니다.

const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/inline-direction.json"
));

#[test]
fn edges_follow_the_direction_of_their_element_like_chrome() {
    super::rounded_corners::compare_pixels(PIXELS, 499, [9., 130., 30.]);
}

#[test]
fn edges_follow_the_direction_of_their_element_on_a_phone_screen() {
    let pixels = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/inline-direction-2.625.json"
    ));
    super::rounded_corners::compare_pixels(pixels, 82, [10., 130., 30.]);
}

#[test]
fn elements_with_another_direction_receive_input_like_chrome() {
    let counts = super::input_targets::compare_with(PIXELS, |_, actual, expected| {
        // 인라인 요소의 글을 누르면 문단이 입력을 받는다.
        actual == expected || matches!(expected, 'b' | 'c' | 'e') && actual == 's'
    });
    assert!(counts[0] > 100_000, "{counts:?}");
}
