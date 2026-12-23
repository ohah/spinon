use serde_json::Value;

use super::box_baselines::{compare_cases, compare_scene};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c11/root-html-grid.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-grid.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-grid-cases.json"
));

#[test]
fn grid_item_span_moves_the_following_items_and_hit_targets() {
    // 넓힌 사진과 밀려난 사진, 이름 붙인 영역, 여러 칸을 차지하거나 가운데에 놓인 항목을 누른다.
    // 24번의 가운데는 25번과 겹친다. `order`가 더 큰 24번이 위에 있어야 한다.
    let change = (
        r#"style="grid-column:span 1""#,
        r#"style="grid-column:span 2""#,
    );
    let hits = [
        1, 2, 3, 4, 5, 7, 9, 10, 11, 14, 18, 20, 22, 24, 25, 28, 31, 35, 40, 41,
    ];
    compare_scene(HTML, SCENE, change, &hits);
}

#[test]
fn grids_match_boxes_and_baselines() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 2528, |item| {
        let text = |name: &str| item[name].as_str().unwrap();
        let table = |name: &str, key: &str| scene[name][text(key)].as_str().unwrap();
        let card = format!(
            r#"<div class="card" style="{};{};{}">{}</div>"#,
            table("columns", "columns"),
            table("rows", "rows"),
            table("grids", "grid"),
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
