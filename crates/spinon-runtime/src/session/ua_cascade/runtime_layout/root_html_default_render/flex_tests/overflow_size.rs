use serde_json::Value;

use super::box_baselines::{compare_cases, compare_scene};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/overflow-box-size.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/overflow-box-size.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/overflow-box-size-cases.json"
));
const PEER: &str = r#"<div style="font-family:sans-serif;font-size:32px;line-height:60px">H</div>"#;
const MARK: &str = r#"<div style="width:30px;height:30px;flex:none"></div>"#;

#[test]
fn overflow_changes_item_size_and_hit_targets() {
    // 줄어든 첫 카드와 그 아래 표식, 줄보다 낮은 상자, 기준선이 잘린 상자를 누른다.
    let change = (r#"style="overflow:visible""#, r#"style="overflow:hidden""#);
    compare_scene(HTML, SCENE, change, &[1, 2, 4, 9, 12, 14]);
}

#[test]
fn overflow_box_size_matches_boxes_and_baselines() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 2832, |item| {
        let text = |name: &str| item[name].as_str().unwrap();
        let table = |name: &str, key: &str| scene[name][text(key)].as_str().unwrap();
        let style = format!("overflow:{};{}", text("overflow"), table("sizes", "size"));
        let (tag, content) = (text("tag"), table("contents", "content"));
        let card = if tag == "img" {
            format!(r#"<img class="card" alt="" src="{content}" style="{style}">"#)
        } else {
            format!(r#"<{tag} class="card" style="{style}">{content}</{tag}>"#)
        };
        let parent = format!(
            r#"<div style="{}">{card}{}</div>"#,
            table("layouts", "layout"),
            match text("layout") {
                "block" => "",
                "baseline" | "last" => PEER,
                _ => MARK,
            },
        );
        if text("layout").starts_with("inner") {
            let outer = "display:flex;align-items:flex-start;width:200px";
            format!(r#"<div style="{outer}">{parent}</div>"#)
        } else {
            parent
        }
    });
}
