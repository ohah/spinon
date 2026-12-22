use serde_json::Value;

use super::box_baselines::{compare_cases, compare_scene};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/flex-container-size.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-container-size.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-container-size-cases.json"
));

#[test]
fn flex_container_height_limit_changes_lines_and_hit_targets() {
    // 줄 수가 바뀌는 첫 카드와 그 안의 항목, 뒤 행의 카드와 넘친 항목을 누른다.
    let change = (r#"style="max-height:72px""#, r#"style="max-height:100px""#);
    compare_scene(
        HTML,
        SCENE,
        change,
        &[1, 2, 3, 4, 5, 7, 9, 17, 19, 29, 30, 38],
    );
}

#[test]
fn flex_container_size_matches_boxes_and_baselines() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 2260, |item| {
        let text = |name: &str| item[name].as_str().unwrap();
        let table = |name: &str, key: &str| scene[name][text(key)].as_str().unwrap();
        let (tag, layout) = (text("tag"), text("layout"));
        let card = format!(
            r#"<{tag} class="card" style="{};{}">{}</{tag}>"#,
            table("kinds", "kind"),
            table("sizes", "size"),
            table("contents", "content"),
        );
        let mark = if layout == "block" || layout == "innerBlock" {
            ""
        } else {
            r#"<div style="width:30px;height:30px;flex:none"></div>"#
        };
        let parent = format!(
            r#"<div style="{}">{card}{mark}</div>"#,
            table("layouts", "layout")
        );
        if layout.starts_with("inner") {
            let outer = "display:flex;align-items:flex-start;width:200px";
            format!(r#"<div style="{outer}">{parent}</div>"#)
        } else {
            parent
        }
    });
}
