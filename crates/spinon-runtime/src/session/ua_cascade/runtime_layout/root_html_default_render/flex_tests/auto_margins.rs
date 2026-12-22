use serde_json::Value;

use super::box_baselines::{compare_cases, compare_scene};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/block-auto-margin.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/block-auto-margin.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/block-auto-margin-cases.json"
));

#[test]
fn auto_margin_change_moves_the_card_and_its_hit_target() {
    // 자리를 옮기는 첫 카드와 가운데, 오른쪽, 넘친 카드, 백분율 여백을 준 상자를 누른다.
    let change = (
        r#"style="width:120px;margin:0 auto""#,
        r#"style="width:120px;margin:0 0 0 auto""#,
    );
    compare_scene(
        HTML,
        SCENE,
        change,
        &[1, 2, 5, 7, 10, 12, 15, 17, 19, 21, 24, 39, 43],
    );
}

#[test]
fn auto_margins_match_boxes_and_baselines() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 2965, |item| {
        let text = |name: &str| item[name].as_str().unwrap();
        let table = |name: &str, key: &str| scene[name][text(key)].as_str().unwrap();
        let (tag, layout) = (text("tag"), text("layout"));
        let card = format!(
            r#"<{tag} class="card" style="{};{};{}">{}</{tag}>"#,
            table("kinds", "kind"),
            table("sizes", "size"),
            table("margins", "margin"),
            table("contents", "content"),
        );
        let mark = r#"<div style="width:30px;height:20px;margin:3px auto 0"></div>"#;
        let parent = format!(
            r#"<div style="{}">{card}{mark}</div>"#,
            table("layouts", "layout")
        );
        if layout.starts_with("inner") {
            let outer = "display:flex;align-items:flex-start;width:200px";
            format!(r#"<div style="{outer}">{parent}</div>"#)
        } else {
            format!("<div>{parent}</div>")
        }
    });
}
