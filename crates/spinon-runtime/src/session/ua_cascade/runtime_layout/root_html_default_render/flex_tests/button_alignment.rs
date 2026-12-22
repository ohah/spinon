use serde_json::Value;

use super::box_baselines::{compare_cases, compare_scene};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/button-content-alignment.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/button-content-alignment.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/button-content-alignment-cases.json"
));
const PEER: &str = r#"<div style="font-family:sans-serif;font-size:32px;line-height:60px">H</div>"#;

#[test]
fn button_content_moves_with_height_and_keeps_hit_targets() {
    // 첫 버튼의 아래쪽 여백, 옆 표식, 가운데로 옮긴 블록과 마지막 막대를 누른다.
    let change = (
        r#"id="first" style="height:60px""#,
        r#"id="first" style="height:84px""#,
    );
    compare_scene(HTML, SCENE, change, &[1, 2, 9, 25]);
}

#[test]
fn button_content_alignment_matches_boxes_and_baselines() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 1150, |item| {
        let text = |name: &str| item[name].as_str().unwrap();
        let table = |name: &str, key: &str| scene[name][text(key)].as_str().unwrap();
        let peer = matches!(text("layout"), "baseline" | "last");
        format!(
            r#"<div style="{};width:240px"><{tag} class="card" style="display:{};{}">{}</{tag}>{}</div>"#,
            table("layouts", "layout"),
            text("display"),
            table("sizes", "size"),
            table("contents", "content"),
            if peer { PEER } else { "" },
            tag = text("tag"),
        )
    });
}
