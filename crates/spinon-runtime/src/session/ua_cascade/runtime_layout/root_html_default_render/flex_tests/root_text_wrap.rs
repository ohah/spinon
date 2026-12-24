use serde_json::Value;

use super::box_baselines::{compare_cases, compare_scene, render};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c16/root-html-text-wrap.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-text-wrap.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-text-wrap-cases.json"
));

const CHANGE: (&str, &str) = ("overflow-wrap:normal", "overflow-wrap:anywhere");

#[test]
fn text_wrap_matches_boxes_and_text_positions() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 3840, |item| {
        let text = |name: &str| item[name].as_str().unwrap();
        let table = |name: &str, key: &str| scene[name][text(key)].as_str().unwrap();
        let card = format!(
            r#"<div class="card" style="{};{};{};{};{};{}">{}</div>"#,
            table("wraps", "wrap"),
            table("breaks", "word"),
            table("flows", "flow"),
            table("aligns", "align"),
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
fn overflow_wrap_change_breaks_the_address_inside_its_box() {
    compare_scene(HTML, SCENE, CHANGE, &[0, 1, 3, 4, 5, 6, 8, 9, 10]);
    // 상자는 왼쪽 16px에서 시작하고 너비가 144px이다.
    let right_edge = |html: &str| {
        let (_, _, rendered) = render(html);
        let text = &rendered.texts()[0];
        let right = text.glyphs().iter().map(|glyph| {
            text.origin_x_css_px()
                + (glyph.origin_x_px() + glyph.left_px()) as f32
                + glyph.width_px() as f32
        });
        right.fold(0.0, f32::max)
    };
    assert!(right_edge(HTML) > 600.0);
    assert!(right_edge(&HTML.replace(CHANGE.0, CHANGE.1)) <= 160.0);
}

#[test]
fn text_wrap_accepts_the_legacy_name_and_rejects_line_break() {
    let render = |from: &str, to: &str| super::render(&HTML.replace(from, to));
    let layout = render(CHANGE.0, "word-wrap:break-word");
    assert_eq!(layout.state, crate::RuntimeLayoutState::Ready);
    // 스타일 속성과 스타일시트에서 모두 거부한다.
    for value in ["strict", "loose", "anywhere"] {
        let style = format!("line-break:{value}");
        let rule = format!(".text {{ {style}; ");
        for (from, to) in [(CHANGE.0, &style), (".text { ", &rule)] {
            let layout = render(from, to);
            assert_eq!(layout.state, crate::RuntimeLayoutState::Failed, "{to}");
            let error = layout.error.unwrap();
            assert_eq!(error.code, "unsupported_computed_value", "{to}");
            assert!(error.node_id.is_some(), "{to}");
            assert_eq!(error.property, Some(format!("line-break: {value}")));
        }
    }
}
