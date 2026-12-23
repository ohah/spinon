use serde_json::Value;

use super::box_baselines::{compare_cases, compare_scene, render};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c16/root-html-text-spacing.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-text-spacing.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-text-spacing-cases.json"
));

const CHANGE: (&str, &str) = (
    r#"style="height:24px;letter-spacing:0""#,
    r#"style="height:24px;letter-spacing:4px""#,
);

#[test]
fn text_spacing_matches_boxes_and_text_positions() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 2760, |item| {
        let text = |name: &str| item[name].as_str().unwrap();
        let table = |name: &str, key: &str| scene[name][text(key)].as_str().unwrap();
        let card = format!(
            r#"<div class="card" style="{};{};{};{};{};{}">{}</div>"#,
            table("spacings", "spacing"),
            table("indents", "indent"),
            table("aligns", "align"),
            table("flows", "flow"),
            table("directions", "direction"),
            table("sizes", "size"),
            table("contents", "content"),
        );
        let mark = r#"<div style="width:20px;height:20px"></div>"#;
        let layout = table("layouts", "layout");
        let parent = format!(r#"<div style="{layout}">{card}{mark}</div>"#);
        if text("layout") == "inner" {
            let outer = "display:flex;align-items:flex-start;width:200px";
            format!(r#"<div style="{outer}">{parent}</div>"#)
        } else {
            format!("<div>{parent}</div>")
        }
    });
}

#[test]
fn letter_spacing_change_spreads_the_title_glyphs() {
    compare_scene(
        HTML,
        SCENE,
        CHANGE,
        &[0, 2, 3, 4, 6, 7, 8, 9, 12, 14, 15, 16, 17],
    );
    let glyphs = |html: &str| -> Vec<i32> {
        let (_, _, rendered) = render(html);
        let glyphs = rendered.texts()[0].glyphs();
        glyphs.iter().map(|glyph| glyph.origin_x_px()).collect()
    };
    let (before, after) = (glyphs(HTML), glyphs(&HTML.replace(CHANGE.0, CHANGE.1)));
    // ‘오늘의 추천’에서 띄어쓰기는 그리지 않지만 그 뒤에도 4px을 더한다.
    let moved: Vec<_> = before.iter().zip(&after).map(|(a, b)| b - a).collect();
    assert_eq!(moved, [0, 4, 8, 16, 20]);
}

#[test]
fn text_spacing_rejects_values_outside_the_supported_range() {
    for (style, supported) in [
        ("letter-spacing:calc(10% + 1px)", true),
        ("word-spacing:-3px", true),
        ("text-indent:calc(5px - 10%)", true),
        ("letter-spacing:min(10%, 1px)", false),
        ("text-indent:max(10%, 1px)", false),
    ] {
        let html = HTML.replace("letter-spacing:0", style);
        let layout = super::render(&html);
        assert_eq!(
            layout.state == crate::RuntimeLayoutState::Failed,
            !supported,
            "{style}"
        );
        if !supported {
            let code = layout.error.unwrap().code;
            assert_eq!(code, "unsupported_root_html_default_render_style");
        }
    }
}
