use super::intrinsic_width::{compare_line_cases, compare_scene};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/text-intrinsic-height.html"
));

#[test]
fn text_intrinsic_height_moves_siblings_and_hit_targets() {
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/text-intrinsic-height.json"
    ));
    compare_scene(
        HTML,
        scene,
        "width:min-content;height:max-content",
        "width:max-content;height:max-content",
    );
}

#[test]
fn text_intrinsic_height_tracks_final_line_width() {
    let cases = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/text-intrinsic-height-cases.json"
    ));
    compare_line_cases(HTML, cases, 1632);
}

#[test]
fn text_intrinsic_height_accepts_deep_inline_nesting() {
    let prefix = HTML.split_once("<body>").unwrap().0;
    // 초기 HTML의 트리는 256단계까지 만들 수 있다.
    for depth in [3, 240] {
        let (open, close) = ("<span>".repeat(depth), "</span>".repeat(depth));
        let source = format!(
            r#"{prefix}<body><div><div class="label" style="height:max-content">H{open}H{close}</div></div><main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let snapshot = super::render(&source);
        assert!(snapshot.completed.is_some(), "{depth} {:?}", snapshot.error);
    }
}
