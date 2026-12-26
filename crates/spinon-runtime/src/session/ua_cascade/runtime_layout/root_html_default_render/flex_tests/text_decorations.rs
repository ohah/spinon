use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use spinon_core::StyleRevision;
use spinon_render::{RuntimeRenderSnapshot, RuntimeRenderText};
use spinon_style_to_render::{CurrentLayoutInputs, build_runtime_render_snapshot};

use super::prepared_html;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c15/root-html-text-decoration.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-text-decoration.json"
));
const LINES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/text-decoration-lines.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/text-decoration-lines-cases.json"
));
const ROBOTO: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/resources/c15/Roboto-Variable.ttf"
));
const CHANGE: (&str, &str) = (
    r#"<u id="note">"#,
    r#"<u id="note" style="text-decoration:underline 5px #c9507a">"#,
);
/// 겹친 깊이마다 선의 색이 다르다.
const COLORS: [&str; 3] = ["#ff0000", "#00ff00", "#0000ff"];
const LINE_COLORS: [[f32; 3]; 3] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
const CELL: f32 = 620.;
const TOP: f32 = 40.;

/// 스타일에 쓴 글꼴로 화면에 그릴 장면을 만든다.
fn render(html: &str, height: f32) -> RuntimeRenderSnapshot {
    let (doc, root, styles, mut input) = prepared_html(html, height);
    input.engine.register_font("Roboto", ROBOTO).unwrap();
    for style in styles.elements.iter() {
        if let Some(paragraph) = input.paragraph_styles.get_mut(&style.node_id) {
            paragraph.font_family = style.properties["font-family"].clone();
        }
    }
    let viewport = styles.viewport;
    let out = spinon_style_to_layout::compute_root_html_layout_with_resources(
        &doc,
        root,
        styles,
        viewport,
        input.resources().unwrap(),
    )
    .unwrap();
    let current = CurrentLayoutInputs::for_host_document(&doc, StyleRevision::INITIAL, viewport);
    let scene = build_runtime_render_snapshot(&doc, root, &out, current).unwrap();
    super::super::attach(&doc, root, &out, &input, None, scene).unwrap()
}

/// 선이 덮는 픽셀 줄마다 `[왼쪽, 오른쪽]` 구간을 모은다. 맞닿은 구간은 하나로 본다.
type Rows = BTreeMap<i64, Vec<[f64; 2]>>;

fn add_row(rows: &mut Rows, top: f64, height: f64, span: [f64; 2]) {
    assert_eq!(
        [top.fract(), height.fract()],
        [0., 0.],
        "픽셀에 맞지 않은 선"
    );
    for y in top as i64..(top + height) as i64 {
        rows.entry(y).or_default().push(span);
    }
}

fn merged(rows: Rows) -> Rows {
    let merge = |mut spans: Vec<[f64; 2]>| {
        spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut merged = Vec::<[f64; 2]>::new();
        for [left, right] in spans {
            match merged.last_mut() {
                Some(last) if left - last[1] < 0.03 => last[1] = last[1].max(right),
                _ => merged.push([left, right]),
            }
        }
        merged
    };
    rows.into_iter()
        .map(|(y, spans)| (y, merge(spans)))
        .collect()
}

/// 두 줄 가운데 한쪽만 덮는 구간을 모은다.
fn differences(a: &[[f64; 2]], b: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut edges: Vec<f64> = a.iter().chain(b).flatten().copied().collect();
    edges.sort_by(f64::total_cmp);
    let covers = |spans: &[[f64; 2]], x: f64| spans.iter().any(|span| span[0] < x && x < span[1]);
    let mut found = Vec::<[f64; 2]>::new();
    for pair in edges.windows(2) {
        let middle = (pair[0] + pair[1]) / 2.;
        if pair[0] == pair[1] || covers(a, middle) == covers(b, middle) {
            continue;
        }
        match found.last_mut() {
            Some(last) if last[1] == pair[0] => last[1] = pair[1],
            _ => found.push([pair[0], pair[1]]),
        }
    }
    found
}

/// 글자를 그리는 원점에서부터 잰 선을 화면 좌표로 옮긴다. 양 끝에서 픽셀의 일부만 덮은 조각은 덮은 만큼만 센다.
fn lines(text: &RuntimeRenderText) -> impl Iterator<Item = ([f64; 4], usize)> + '_ {
    let origin = [text.origin_x_css_px(), text.origin_y_css_px()].map(f64::from);
    // 한 선의 조각은 왼쪽부터 놓여 있다. 바로 다음 조각이 오른쪽에 이어지면 왼쪽 끝이다.
    let goes_on = |index: usize| {
        let piece = text.rects()[index].rect_css_px();
        text.rects().get(index + 1).is_some_and(|next| {
            let next = next.rect_css_px();
            (next.x() - piece.x() - 1.).abs() < 0.01 && next.y() == piece.y()
        })
    };
    text.rects()
        .iter()
        .enumerate()
        .filter_map(move |(index, item)| {
            let covered = f64::from(item.color().alpha());
            let hidden = if covered < 1. && goes_on(index) {
                1. - covered
            } else {
                0.
            };
            let color = item.color();
            // 요소의 배경은 선의 색과 다르다.
            let color = [color.red(), color.green(), color.blue()];
            let depth = LINE_COLORS.iter().position(|line| *line == color)?;
            let rect = item.rect_css_px();
            let place = [
                origin[0] + f64::from(rect.x()) + hidden,
                origin[1] + f64::from(rect.y()),
                f64::from(rect.width()) * covered,
                f64::from(rect.height()),
            ];
            Some((place, depth))
        })
}

/// Chrome에서 읽은 `[y, 높이, 왼쪽, 오른쪽, …]`을 픽셀 줄로 편다.
fn chrome_rows(lines: &Value) -> Rows {
    let lines: Vec<Vec<f64>> = serde_json::from_value(lines.clone()).unwrap();
    let mut rows = Rows::new();
    for line in &lines {
        for span in line[2..].chunks(2) {
            add_row(&mut rows, line[0], line[1], [span[0], span[1]]);
        }
    }
    merged(rows)
}

/// 선이 덮는 영역을 비교한 결과입니다.
#[derive(Default)]
struct Comparison {
    /// 비교한 가장자리의 수
    edges: usize,
    /// 반올림 때문에 한 픽셀까지 다른 가장자리의 수
    rounded: usize,
    /// 한 픽셀보다 넓게 다른 곳의 수
    wrong: usize,
}

impl Comparison {
    /// 화면에서 읽은 가장자리는 픽셀의 15%까지 다를 수 있다.
    fn add(&mut self, actual: &Rows, expected: &Rows) {
        let rows: BTreeSet<_> = actual.keys().chain(expected.keys()).collect();
        for y in rows {
            let [a, b] = [actual, expected].map(|rows| rows.get(y).map_or(&[][..], Vec::as_slice));
            self.edges += 2 * b.len();
            for found in differences(a, b) {
                let width = found[1] - found[0];
                // 두 틈 사이에 남은 1~2픽셀은 양 끝이 한 픽셀씩 움직이면 사라지거나 옮겨 간다.
                let mut spans = a.iter().chain(b);
                let is_sliver = spans.any(|span| found[0] <= span[0] && span[1] <= found[1]);
                let limit = if is_sliver { 2.02 } else { 1.02 };
                if width > limit {
                    self.wrong += 1;
                } else if width > 0.15 {
                    self.rounded += 1;
                }
            }
        }
    }
}

#[test]
fn lines_cover_the_same_pixels_as_chrome() {
    let scene: Value = serde_json::from_str(LINES).unwrap();
    let cases: Vec<Value> = serde_json::from_str(CASES).unwrap();
    assert_eq!(cases.len(), 1615);
    let table = |name: &str, item: &Value, key: &str| {
        scene[name][item[key].as_str().unwrap()]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let rules: String = COLORS
        .iter()
        .enumerate()
        .map(|(depth, color)| format!(".d{depth}{{text-decoration-color:{color} !important}}"))
        .collect();
    let mut errors = Vec::new();
    let mut total = Comparison::default();
    for items in cases.chunks(20) {
        let cards: String = items
            .iter()
            .map(|item| {
                let style = [("fonts", "font"), ("flows", "flow"), ("aligns", "align"), ("directions", "direction"), ("sizes", "size")]
                    .map(|(name, key)| table(name, item, key))
                    .join(";");
                let content = table("contents", item, "content");
                format!(r#"<div style="box-sizing:border-box;height:{CELL}px;padding-top:{TOP}px"><div style="{style}">{content}</div></div>"#)
            })
            .collect();
        let html = format!(
            "<!doctype html><html><head><style>{rules}</style></head><body style=\"margin:0\">{cards}<main id=\"app\">Spinon 루트 HTML</main></body></html>"
        );
        let rendered = render(&html, CELL * items.len() as f32 + 100.);
        let mut actual = vec![[Rows::new(), Rows::new(), Rows::new()]; items.len()];
        for text in rendered.texts() {
            for ([x, y, width, height], depth) in lines(text) {
                let card = (y / f64::from(CELL)).floor();
                let top = y - card * f64::from(CELL) - f64::from(TOP);
                add_row(
                    &mut actual[card as usize][depth],
                    top,
                    height,
                    [x, x + width],
                );
            }
        }
        for (item, actual) in items.iter().zip(actual) {
            for (depth, actual) in actual.into_iter().enumerate() {
                let (actual, expected) = (merged(actual), chrome_rows(&item["lines"][depth]));
                let mut compared = Comparison::default();
                compared.add(&actual, &expected);
                total.edges += compared.edges;
                total.rounded += compared.rounded;
                if compared.wrong > 0 {
                    errors.push(format!(
                        "{item}\n  깊이 {depth}\n  Chrome {expected:?}\n  Spinon {actual:?}"
                    ));
                }
            }
        }
    }
    assert!(
        errors.is_empty(),
        "{}건\n{}",
        errors.len(),
        errors.join("\n")
    );
    // 틈의 끝이 반 픽셀 근처에 있으면 어느 픽셀로 갈지 계산 오차로 달라진다.
    let Comparison { edges, rounded, .. } = total;
    assert!(
        edges > 80_000 && rounded * 40 < edges,
        "{rounded} / {edges}"
    );
}

#[test]
fn thicker_underline_keeps_boxes_and_glyphs_in_place() {
    let changed = HTML.replace(CHANGE.0, CHANGE.1);
    assert_eq!(HTML.matches(CHANGE.0).count(), 1);
    let measured = |name: &str| matches!(name, "p" | "footer");
    super::box_baselines::compare_states(HTML, &changed, SCENE, measured, &[0, 1, 2]);
}

/// 글자에 긋는 선을 색과 그 앞에 그린 글자 수로 나타낸다. 양 끝에서 픽셀의 일부만 덮은 조각은 뺀다.
fn painted(scene: &RuntimeRenderSnapshot) -> Vec<([u8; 4], usize)> {
    let rects = scene.texts()[0].rects().iter().map(|item| {
        let color = item.color();
        let channels = [color.red(), color.green(), color.blue(), color.alpha()];
        let color = channels.map(|channel| (channel * 255.).round() as u8);
        (color, item.before_glyph())
    });
    rects
        .filter(|(color, _)| [0x80, 255].contains(&color[3]))
        .collect()
}

fn paragraph(content: &str) -> String {
    format!(
        r##"<!doctype html><html><body><p style="font-family:Roboto;font-size:20px;color:#142a46">{content}</p><main id="app">Spinon 루트 HTML</main></body></html>"##
    )
}

#[test]
fn lines_are_painted_around_their_own_text() {
    let html = paragraph(
        r##"ab<span style="background-color:#ffad52;text-decoration:underline line-through #c9507a80">cd<u>ef</u></span><s>hi</s>"##,
    );
    let (navy, orange) = ([0x14, 0x2a, 0x46, 255], [0xff, 0xad, 0x52, 255]);
    let pink = [0xc9, 0x50, 0x7a, 0x80];
    // 배경, 밑줄, 글자, 취소선의 순서로 그린다. 안쪽 요소의 선은 바깥 요소의 선 위에 놓인다.
    let expected = [
        (orange, 2),
        (pink, 2),
        (pink, 4),
        (pink, 4),
        (navy, 4),
        (pink, 6),
        (navy, 8),
    ];
    assert_eq!(painted(&render(&html, 200.)), expected);
}

#[test]
fn elements_have_their_default_lines() {
    for (tag, before) in [("u", 0), ("ins", 0), ("s", 2), ("strike", 2), ("del", 2)] {
        let scene = render(&paragraph(&format!("<{tag}>ab</{tag}>")), 200.);
        assert_eq!(
            painted(&scene),
            [([0x14, 0x2a, 0x46, 255], before)],
            "{tag}"
        );
    }
    for content in [
        "ab",
        r#"<u style="text-decoration:none">ab</u>"#,
        r#"<span style="text-decoration-style:wavy">ab</span>"#,
    ] {
        assert_eq!(painted(&render(&paragraph(content), 200.)), [], "{content}");
    }
}

#[test]
fn unsupported_line_styles_do_not_publish_a_scene() {
    for (style, supported) in [
        ("text-decoration:underline double 12%", true),
        ("text-decoration:underline calc(1px + 5%)", true),
        ("text-decoration:underline wavy", false),
        ("text-decoration:underline dotted", false),
        ("text-decoration:underline dashed", false),
        ("text-decoration:underline min(1px, 5%)", false),
        ("text-underline-offset:4px", false),
        ("text-decoration-skip-ink:none", true),
        ("text-decoration-skip-ink:all", false),
    ] {
        // 실제 실행 경로에는 고정 글꼴이 없으므로 시스템 글꼴로 그린다.
        let html = paragraph(&format!(r#"<span style="{style}">ab</span>"#));
        let html = html.replace("font-family:Roboto;", "");
        let layout = super::render(&html);
        assert_eq!(
            layout.state == crate::RuntimeLayoutState::Failed,
            !supported,
            "{style}"
        );
    }
}
