//! 글자가 없는 줄의 빈 곳에서 입력을 받습니다.

/// 줄의 빈 곳은 줄에 맞춘 모서리와, 줄이 시작하는 자리로 옮긴 상자의 모서리 안에서만 입력을 받는다. 상자와
/// 내용이 차지하는 범위를 벗어난 줄에서는 받지 않는다.
#[test]
fn blank_parts_of_lines_receive_input_like_chrome() {
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/line-hits.json"
    ));
    // 인라인 요소를 누르면 문단이 입력을 받는다.
    let owner = |_: &str, name| if name == 'b' { 'p' } else { name };
    let [hits, outside] = super::input_targets::compare(reference, owner);
    assert!(hits > 5_000 && outside > 10_000, "{hits} {outside}");
}
