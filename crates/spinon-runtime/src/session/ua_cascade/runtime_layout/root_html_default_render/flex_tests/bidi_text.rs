//! 방향이 다른 글이 섞인 문단입니다. 강제로 바꾼 줄마다 글자의 순서를 따로 정합니다.

use std::collections::BTreeSet;

use serde_json::Value;
use spinon_core::{HostNodeHandle, HostNodeKind};

const ARABIC: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/resources/c15/c15-3/NotoSansArabic-VF.ttf"
));

/// 문단의 줄마다 공백을 뺀 글자와 상자를 왼쪽부터 잇습니다. 상자는 `□`로 씁니다.
fn visual_lines(html: &str) -> Result<Vec<Vec<String>>, String> {
    let viewport = super::screen(1_000., 1.);
    let (document, root, styles, mut input) = super::prepared_html_on(html, viewport);
    input
        .engine
        .register_font("Noto Sans Arabic", ARABIC)
        .unwrap();
    for style in styles.elements.iter() {
        if let Some(paragraph) = input.paragraph_styles.get_mut(&style.node_id) {
            paragraph.font_family = style.properties["font-family"].clone();
        }
    }
    let output = spinon_style_to_layout::compute_root_html_layout_with_resources(
        &document,
        root,
        styles,
        viewport,
        input.resources().unwrap(),
    )
    .map_err(|error| error.to_string())?;
    let mut sections = Vec::new();
    let mut pending = vec![root];
    while let Some(handle) = pending.pop() {
        if matches!(document.node(handle).unwrap().kind(), HostNodeKind::Element(element) if element.local_name() == "section")
        {
            sections.push(handle);
            continue;
        }
        let children: Vec<_> = document.children(handle).into_iter().flatten().collect();
        pending.extend(children.into_iter().rev());
    }
    let paragraph = |section: HostNodeHandle| {
        let layout = &output.layout;
        let own = layout.text_layouts.get(&section.id()).into_iter();
        let parts = layout.text_flow_layouts.get(&section.id());
        let parts = parts.into_iter().flatten().map(|item| &item.snapshot);
        own.chain(parts).flat_map(lines_of).collect()
    };
    Ok(sections.into_iter().map(paragraph).collect())
}

fn lines_of(text: &spinon_layout::LayoutTextSnapshot) -> Vec<String> {
    let mut lines = vec![Vec::new(); text.layout.lines.len()];
    let mut seen = BTreeSet::new();
    let glyphs = text.layout.runs.iter();
    let glyphs = glyphs.flat_map(|run| run.glyphs.iter().map(|glyph| (run.line_index, glyph)));
    for (line, glyph) in glyphs {
        for source in &glyph.sources {
            // 점을 따로 그리는 글자는 한 번만 센다.
            if !seen.insert((source.node, source.source_utf16.start)) {
                continue;
            }
            let input = text.input.sources.iter();
            let mut input = input.filter(|input| input.node == source.node);
            let units: Vec<_> = input.next().unwrap().text.encode_utf16().collect();
            let characters = String::from_utf16(&units[source.source_utf16.clone()]).unwrap();
            let shown = characters.trim_matches([' ', '\n', '\u{200f}', '\u{fffc}']);
            lines[line].push((glyph.x, shown.to_owned()));
        }
    }
    for placed in &text.layout.placed_boxes {
        lines[placed.line_index].push((placed.rect.x, "□".to_owned()));
    }
    let in_order = |mut line: Vec<(f32, String)>| {
        line.sort_by(|a, b| a.0.total_cmp(&b.0));
        line.into_iter().map(|(_, characters)| characters).collect()
    };
    lines.into_iter().map(in_order).collect()
}

#[test]
fn mixed_directions_are_ordered_like_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/bidi-text.json"
    )))
    .unwrap();
    let style = reference["style"].as_str().unwrap();
    let cases = reference["cases"].as_array().unwrap();
    let html = |case: &Value| case["html"].as_str().unwrap().to_owned();
    let content: String = cases.iter().map(html).collect();
    let document = format!(
        "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
    );
    let lines = visual_lines(&document).unwrap();
    assert_eq!(lines.len(), cases.len());
    let mut wrong = Vec::new();
    let mut count = 0;
    for (case, actual) in cases.iter().zip(lines) {
        let expected = case["lines"].as_array().unwrap().iter();
        let mut expected: Vec<_> = expected.map(|line| line.as_str().unwrap()).collect();
        // 문단 끝의 강제 줄바꿈은 줄을 더하지 않는다.
        if expected.len() > actual.len() && expected.last() == Some(&"") {
            expected.pop();
        }
        count += expected.len();
        if expected != actual {
            wrong.push(format!("{}\n  {expected:?}\n  {actual:?}", html(case)));
        }
    }
    let list = wrong[..wrong.len().min(400)].join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
    assert!(count > 1_000, "{count}");
}

/// 안내판의 방향을 바꾸면 줄마다 앞의 막대와 글 뒤의 점이 반대쪽으로 간다.
#[test]
fn switching_the_direction_moves_the_marks() {
    let mut html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c17/root-html-bidi-text.html"
    ))
    .to_owned();
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-bidi-text.json"
    ));
    // 이 검사의 글꼴에는 아랍 글자가 없다. 그 줄에서는 글보다 앞에 있는 막대의 자리만 본다.
    for word in ["حافلة", "الميناء", "المطار"] {
        assert_eq!(html.matches(word).count(), 1);
        html = html.replace(word, "XX");
    }
    let board = r#"<article id="board">"#;
    assert_eq!(html.matches(board).count(), 1);
    let changed = html.replace(board, r#"<article id="board" dir="rtl">"#);
    let measured = |name: &str| matches!(name, "h1" | "article" | "p" | "i");
    super::box_baselines::compare_states(&html, &changed, scene, measured, &[0, 3, 4, 10]);
}
