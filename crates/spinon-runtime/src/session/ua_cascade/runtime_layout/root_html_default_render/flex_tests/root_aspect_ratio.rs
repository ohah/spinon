use serde_json::Value;

use super::box_baselines::{compare_cases, compare_scene};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c07/root-html-aspect-ratio.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-aspect-ratio.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-aspect-ratio-cases.json"
));

#[test]
fn aspect_ratio_change_moves_the_following_boxes_and_hit_targets() {
    // 높이가 달라지는 첫 상자와 아래로 밀리는 상자, 내용보다 낮은 상자, 이미지 옆의 상자를 누른다.
    let change = (
        r#"style="width:144px;aspect-ratio:16 / 9""#,
        r#"style="width:144px;aspect-ratio:4 / 3""#,
    );
    let hits = [
        1, 2, 3, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 18, 22, 25, 27, 28, 31, 32,
    ];
    compare_scene(HTML, SCENE, change, &hits);
}

#[test]
fn aspect_ratios_match_boxes_and_baselines() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 2600, |item| {
        let text = |name: &str| item[name].as_str().unwrap();
        let table = |name: &str, key: &str| scene[name][text(key)].as_str().unwrap();
        let card = format!(
            r#"<div class="card" style="{};{}">{}</div>"#,
            table("ratios", "ratio"),
            table("sizes", "size"),
            table("contents", "content"),
        );
        let mark = r#"<div style="width:30px;height:20px"></div>"#;
        let layout = table("layouts", "layout");
        let parent = format!(r#"<div style="{layout}">{card}{mark}</div>"#);
        if text("layout").starts_with("inner") {
            let outer = "display:flex;align-items:flex-start;width:200px";
            format!(r#"<div style="{outer}">{parent}</div>"#)
        } else {
            format!("<div>{parent}</div>")
        }
    });
}
