use serde_json::Value;

use super::box_baselines::{compare_cases, compare_states};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c15/root-html-line-break.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-line-break.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-line-break-cases.json"
));

const CHANGE: (&str, &str) = (
    r#"<span id="floor">2층</span>"#,
    r#"<span id="floor">2층<br></span>"#,
);

#[test]
fn line_break_elements_match_boxes_and_text_positions() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 1492, |item| {
        let table = |name: &str, key: &str| {
            let text = scene[name][item[key].as_str().unwrap()].as_str();
            text.unwrap()
        };
        let card = format!(
            r#"<div class="card" style="{};{};{};{}">{}</div>"#,
            table("flows", "flow"),
            table("aligns", "align"),
            table("directions", "direction"),
            table("sizes", "size"),
            table("contents", "content"),
        );
        let mark = r#"<div style="width:20px;height:20px"></div>"#;
        let layout = table("layouts", "layout");
        format!(r#"<div><div style="{layout}">{card}{mark}</div></div>"#)
    });
}

#[test]
fn inserted_line_break_moves_the_following_boxes() {
    assert_eq!(HTML.matches(CHANGE.0).count(), 1);
    let changed = HTML.replace(CHANGE.0, CHANGE.1);
    let measured = |name: &str| matches!(name, "address" | "p" | "footer");
    compare_states(HTML, &changed, SCENE, measured, &[0, 1, 2]);
}

/// 문서 번호를 빼고 글자와 선, 배경만 남긴다.
fn painted(
    scene: &spinon_render::RuntimeRenderSnapshot,
) -> Vec<(
    &[spinon_render::RuntimeGlyphBitmap],
    &[spinon_render::RuntimeTextRect],
    [f32; 2],
)> {
    let texts = scene.texts().iter();
    texts
        .map(|text| {
            let origin = [text.origin_x_css_px(), text.origin_y_css_px()];
            (text.glyphs(), text.rects(), origin)
        })
        .collect()
}

#[test]
fn line_break_ignores_its_own_box_styles() {
    let block = r#"<div style="height:9px;background-color:#90dbc7"></div>"#;
    let contents = [
        "HH<br>H".to_owned(),
        "<br>".to_owned(),
        "<br>HH<br>".to_owned(),
        format!("{block}<br>HH"),
        format!("{block}<br>{block}HH<br>"),
        r#"<span style="padding:3px;background-color:#ffad52"><br></span>"#.to_owned(),
        format!(r#"{block}<span style="padding:3px;background-color:#ffad52"><br></span>{block}"#),
    ];
    for container in ["block", "flex", "grid"] {
        for content in &contents {
            let page = |line_break: &str| {
                let content = content.replace("<br>", line_break);
                format!(
                    r#"<!doctype html><html><body><div style="display:{container};font-family:Ahem">{content}</div><main id="app">Spinon 루트 HTML</main></body></html>"#
                )
            };
            // 실제 실행 경로에는 고정 글꼴이 없으므로 시스템 글꼴로 그린다.
            let without_font = |html: &str| html.replace(";font-family:Ahem", "");
            let plain = page("<br>");
            let expected = super::scene_for(&plain);
            assert_ne!(
                super::render(&without_font(&plain)).state,
                crate::RuntimeLayoutState::Failed
            );
            for display in ["block", "flex", "grid", "inline"] {
                let styled = page(&format!(
                    r#"<br style="display:{display};order:-1;width:50px;margin:7px;border:3px solid #c9507a;padding:4px;background-color:#c9507a;font-size:40px;color:#c9507a">"#
                ));
                let label = format!("{container} {display} {content}");
                assert_ne!(
                    super::render(&without_font(&styled)).state,
                    crate::RuntimeLayoutState::Failed,
                    "{label}"
                );
                let scene = super::scene_for(&styled);
                assert_eq!(scene.boxes(), expected.boxes(), "{label}");
                assert_eq!(painted(&scene), painted(&expected), "{label}");
                assert_eq!(scene.paint_commands(), expected.paint_commands(), "{label}");
            }
        }
    }
}
