const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/overflow-clip.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/overflow-clip.json"
));

/// 숨기는 상자가 안쪽 상자, 이미지와 글자를 자르는 범위를 픽셀과 입력으로 확인한다.
/// `html`과 `body`의 `overflow`는 화면에 적용되므로 `body`만 지정하면 자르지 않는다.
#[test]
fn hidden_overflow_clips_descendants_and_text_like_chrome() {
    super::pixels::compare(HTML, REFERENCE);
}
