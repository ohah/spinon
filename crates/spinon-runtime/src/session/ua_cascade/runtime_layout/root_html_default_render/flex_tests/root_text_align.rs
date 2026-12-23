use serde_json::Value;

use super::box_baselines::{compare_cases, compare_scene, render};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c16/root-html-text-align.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-text-align.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-text-align-cases.json"
));

const CHANGE: (&str, &str) = (
    r#"style="height:24px;text-align:start""#,
    r#"style="height:24px;text-align:center""#,
);

#[test]
fn text_align_matches_boxes_and_text_positions() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 2904, |item| {
        let text = |name: &str| item[name].as_str().unwrap();
        let table = |name: &str, key: &str| scene[name][text(key)].as_str().unwrap();
        let card = format!(
            r#"<div class="card" style="{};{};{};{}">{}</div>"#,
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
fn text_align_change_moves_the_title_glyphs() {
    compare_scene(HTML, SCENE, CHANGE, &[0, 2, 3, 4, 6, 7, 8, 9, 10, 11, 18]);
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    for (state, html) in [
        ("initial", HTML.to_owned()),
        ("changed", HTML.replace(CHANGE.0, CHANGE.1)),
    ] {
        let (_, _, rendered) = render(&html);
        let title = &rendered.texts()[0];
        let left = title
            .glyphs()
            .iter()
            .map(|glyph| title.origin_x_css_px() + glyph.origin_x_px() as f32);
        let left = left.fold(f32::INFINITY, f32::min);
        let samples = scene[state].as_array().unwrap();
        let expected = samples[0]["texts"][0][0].as_f64().unwrap() as f32;
        assert!(
            (left - expected).abs() <= 1.,
            "{state} {expected} -> {left}"
        );

        // 글자의 입력 영역은 줄마다 보이는 글자의 왼쪽 끝과 너비를 따른다.
        // 한 줄에 글꼴이 섞이면 글꼴마다 높이가 다른 영역이 생기므로 합친다.
        let mut lines: Vec<[f32; 3]> = Vec::new();
        for text in rendered.texts() {
            let first = lines.len();
            for area in text.hit_areas_css_px() {
                let (left, right) = (area.x(), area.x() + area.width());
                let mut same_text = lines[first..].iter_mut();
                match same_text.find(|line| (line[0] - area.y()).abs() < 12.) {
                    Some(line) => {
                        line[1] = line[1].min(left);
                        line[2] = line[2].max(right);
                    }
                    None => lines.push([area.y(), left, right]),
                }
            }
        }
        for text in samples
            .iter()
            .flat_map(|sample| sample["texts"].as_array().unwrap())
        {
            let [x, baseline, width]: [f32; 3] = serde_json::from_value(text.clone()).unwrap();
            assert!(
                lines.iter().any(|[y, left, right]| {
                    (0. ..=24.).contains(&(baseline - y))
                        && (left - x).abs() <= 0.1
                        && (right - x - width).abs() <= 0.1
                }),
                "{state} {text} {lines:?}"
            );
        }
    }
}

#[test]
fn match_parent_uses_the_parent_side_and_unsupported_alignment_is_an_error() {
    // 왼쪽에서 오른쪽으로 쓰는 자식이 오른쪽에서 시작하는 부모의 정렬을 이어받는다.
    let html = |parent: &str, align: &str| {
        format!(
            r#"<!doctype html><html><body><div style="width:200px;{parent}">
            <div style="direction:ltr;text-align:{align}">가나</div></div></body></html>"#
        )
    };
    let left = |html: &str| {
        let (_, _, rendered) = render(html);
        let mut areas = rendered.texts()[0].hit_areas_css_px();
        areas.next().unwrap().x()
    };
    for (parent, side) in [
        ("direction:rtl", "right"),
        ("direction:rtl;text-align:end", "left"),
        ("text-align:end", "right"),
        ("text-align:center", "center"),
    ] {
        let expected = left(&html(parent, side));
        assert_eq!(left(&html(parent, "match-parent")), expected, "{parent}");
    }
    assert!(left(&html("", "left")) + 80. < left(&html("", "right")));

    for (align, code) in [
        (
            "-webkit-center",
            "unsupported_root_html_default_render_style",
        ),
        ("end;text-align-last:center", "unsupported_inline_property"),
        ("end;text-justify:none", "unsupported_inline_property"),
    ] {
        let layout = super::render(&html("", align));
        assert_eq!(layout.state, crate::RuntimeLayoutState::Failed);
        assert_eq!(layout.error.unwrap().code, code, "{align}");
    }
}
