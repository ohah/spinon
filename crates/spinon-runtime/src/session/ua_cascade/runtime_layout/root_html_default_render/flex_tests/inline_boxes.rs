use serde_json::Value;

use spinon_render::{RuntimeRenderText, RuntimeSrgbColor};

use super::box_baselines::{compare_cases, compare_states, render};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c15/root-html-inline-boxes.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-inline-boxes.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-inline-boxes-cases.json"
));

#[test]
fn inline_boxes_match_text_positions_and_border_boxes() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 2232, |item| {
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

const CHANGE: (&str, &str) = (
    r#"<span id="note">"#,
    r#"<span id="note" style="padding:0 24px">"#,
);

/// 문단에서 그리는 사각형의 화면 좌표와 색, 그 앞에 그린 글자 수를 모은다.
fn painted(text: &RuntimeRenderText) -> Vec<([f32; 4], RuntimeSrgbColor, usize)> {
    let origin = [text.origin_x_css_px(), text.origin_y_css_px()];
    let rects = text.rects().iter().map(|item| {
        let rect = item.rect_css_px();
        let (x, y) = (origin[0] + rect.x(), origin[1] + rect.y());
        let rect = [x, y, rect.width(), rect.height()];
        (rect, item.color(), item.before_glyph())
    });
    rects.collect()
}

#[test]
fn padding_change_moves_the_background_and_the_line_break() {
    assert_eq!(HTML.matches(CHANGE.0).count(), 1);
    let changed = HTML.replace(CHANGE.0, CHANGE.1);
    let measured = |name: &str| matches!(name, "p" | "footer");
    compare_states(HTML, &changed, SCENE, measured, &[0, 1, 2]);

    let hex = |value: u32| {
        let channel = |shift: u32| (value >> shift & 255) as f32 / 255.;
        RuntimeSrgbColor::new(channel(16), channel(8), channel(0), 1.).unwrap()
    };
    let (yellow, mint, orange, navy) = (0xffff00, 0x90dbc7, 0xffad52, 0x244878);
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    for (state, html) in [("initial", HTML), ("changed", &changed)] {
        let (_, _, rendered) = render(html);
        // Chrome의 테두리 상자에서 배경과, 요소의 양 끝에만 있는 세로 테두리의 자리를 구한다.
        let mut expected = Vec::new();
        for (paragraph, (background, border)) in [
            (yellow, [0.; 4]),
            (mint, [2.; 4]),
            (orange, [0., 0., 0., 4.]),
        ]
        .into_iter()
        .enumerate()
        {
            let inlines = &scene[state][paragraph]["inlines"];
            let inlines: Vec<Vec<[f32; 4]>> = serde_json::from_value(inlines.clone()).unwrap();
            let mut rects = Vec::new();
            for fragments in &inlines {
                for (line, &[x, y, w, h]) in fragments.iter().enumerate() {
                    // 상자는 픽셀에 맞춰 그린다.
                    let [x, y, right, bottom] =
                        [x, y, x + w, y + h].map(|edge| (edge + 0.5).floor());
                    let (w, h) = (right - x, bottom - y);
                    let [top, right, bottom, left] = border;
                    let inner = h - top - bottom;
                    let left = if line == 0 { left } else { 0. };
                    rects.push(([x, y, w, h], background));
                    rects.push(([x, y, w, top], navy));
                    rects.push(([x, y + h - bottom, w, bottom], navy));
                    rects.push(([x, y + top, left, inner], navy));
                    rects.push(([x + w - right, y + top, right, inner], navy));
                }
            }
            rects.retain(|([_, _, width, height], _)| *width > 0. && *height > 0.);
            expected.push(rects);
        }
        // 앞에 있는 글자를 먼저 그리고, 요소의 배경은 자기 글자보다 먼저 그린다.
        let tag = [0, 2, 4].into_iter().flat_map(|glyphs| [glyphs; 5]);
        let note = if state == "initial" {
            [5, 5, 16]
        } else {
            [5, 5, 14]
        };
        let order = [vec![0], tag.collect(), note.to_vec()];
        for ((text, expected), order) in rendered.texts().iter().zip(&expected).zip(&order) {
            let actual = painted(text);
            assert_eq!(actual.len(), expected.len(), "{state}");
            for (((rect, color, before), (box_, paint)), first) in
                actual.iter().zip(expected).zip(order)
            {
                let same = rect.iter().zip(box_).all(|(a, b)| (a - b).abs() <= 0.1);
                assert!(same, "{state} {box_:?} -> {rect:?}");
                assert_eq!((*color, before), (hex(*paint), first), "{state} {rect:?}");
            }
        }
    }
}

#[test]
fn padding_outside_the_paragraph_still_receives_input() {
    let body = r#"<body style="margin:0"><p style="margin:40px 0;height:20px;line-height:20px">H<span style="padding:12px 30px;background-color:#ffad52">H</span></p>"#;
    let html = format!(
        "<!doctype html><html>{body}<main id=\"app\">Spinon 루트 HTML</main></body></html>"
    );
    let (doc, input, rendered) = render(&html);
    let name_at = |x, y| {
        let node = rendered.hit_test_css_point(x, y).unwrap().node_id();
        super::box_baselines::local_name(&doc, input.node_handles[&node])
            .unwrap()
            .to_owned()
    };
    // 글자는 60px에서 시작하고 요소의 상자는 문단보다 위아래로 10px 넓다.
    for (x, y, name) in [
        (30., 35., "p"),
        (30., 69., "p"),
        (30., 29., "html"),
        (30., 71., "body"),
        (100., 35., "html"),
    ] {
        assert_eq!(name_at(x, y), name, "{x} {y}");
    }
}
