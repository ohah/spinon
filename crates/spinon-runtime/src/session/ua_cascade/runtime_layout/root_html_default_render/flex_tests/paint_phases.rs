const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/paint-phases.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/paint-phases.json"
));

/// 겹친 상자, 글자, 이미지와 Flex·Grid 항목이 위에 보이고 입력을 받는 순서를 확인한다.
#[test]
fn overlapping_content_is_painted_and_hit_in_chrome_order() {
    super::pixels::compare(HTML, REFERENCE);
}
