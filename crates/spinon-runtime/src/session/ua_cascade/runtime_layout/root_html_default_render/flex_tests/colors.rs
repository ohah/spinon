use std::time::Duration;

use serde_json::Value;
use spinon_render::{RuntimePaintCommand, RuntimeRenderSnapshot, RuntimeSrgbColor};

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/painted-colors.json"
));
/// 색을 칠한 칸의 크기
const CELL: f32 = 24.;
/// sRGB로 나타낼 수 없으면서 반투명한 색. Chrome은 자르기 전의 채널에 alpha를 곱한 뒤 자르므로
/// 바탕이 어두우면 더 밝다.
const OUT_OF_RANGE: [&str; 3] = [
    "lab(30% -80 40 / 60%)",
    "oklch(80% .4 30 / .35)",
    "color(display-p3 1 .4 0 / .5)",
];

fn blend(pixel: &mut [f64; 3], color: RuntimeSrgbColor, coverage: f64) {
    let alpha = f64::from(color.alpha()) * coverage;
    let channels = [color.red(), color.green(), color.blue()];
    for (value, channel) in pixel.iter_mut().zip(channels) {
        *value = *value * (1. - alpha) + f64::from(channel) * 255. * alpha;
    }
}

/// 배율이 1인 장면을 그리는 순서대로 섞어 픽셀 하나의 색을 구한다.
fn pixel_at(scene: &RuntimeRenderSnapshot, [x, y]: [i32; 2], canvas: [f64; 3]) -> [f64; 3] {
    let mut pixel = canvas;
    let inside = |[left, top, right, bottom]: [i32; 4]| {
        (left..right).contains(&x) && (top..bottom).contains(&y)
    };
    for command in scene.paint_commands() {
        match *command {
            RuntimePaintCommand::DrawBox { index } => {
                let item = scene.boxes()[index];
                let rect = item.frame_css_px();
                let outer = [
                    rect.x(),
                    rect.y(),
                    rect.x() + rect.width(),
                    rect.y() + rect.height(),
                ]
                .map(|edge| edge.round() as i32);
                if let Some(color) = item.paint().color().filter(|_| inside(outer)) {
                    blend(&mut pixel, color, 1.);
                }
                for rect in item.border().pixel_rects(outer, [1., 1.]) {
                    if inside(rect.edges) {
                        blend(&mut pixel, rect.color, 1.);
                    }
                }
            }
            RuntimePaintCommand::DrawText { index } => {
                let text = &scene.texts()[index];
                let origin = [text.origin_x_css_px(), text.origin_y_css_px()];
                let [left, top] = origin.map(|edge| edge.round() as i32);
                let mut rects = text.rects().iter().peekable();
                for number in 0..=text.glyphs().len() {
                    while let Some(item) = rects.next_if(|item| item.before_glyph() <= number) {
                        let rect = item.rect_css_px();
                        let (x0, y0) = (left as f32 + rect.x(), top as f32 + rect.y());
                        let edges = [x0, y0, x0 + rect.width(), y0 + rect.height()];
                        if inside(edges.map(|edge| edge.round() as i32)) {
                            blend(&mut pixel, item.color(), 1.);
                        }
                    }
                    let Some(glyph) = text.glyphs().get(number) else {
                        continue;
                    };
                    let place = [
                        x - left - glyph.origin_x_px() - glyph.left_px(),
                        y - top - glyph.baseline_y_px() - glyph.top_px(),
                    ];
                    let size = [glyph.width_px() as i32, glyph.height_px() as i32];
                    if (0..size[0]).contains(&place[0]) && (0..size[1]).contains(&place[1]) {
                        let coverage = glyph.pixels()[(place[1] * size[0] + place[0]) as usize];
                        let color = text
                            .glyph_colors()
                            .map_or(text.color(), |list| list[number]);
                        blend(&mut pixel, color, f64::from(coverage) / 255.);
                    }
                }
            }
            _ => panic!("기본 HTML에 없는 그리기 명령: {command:?}"),
        }
    }
    pixel
}

/// Chrome은 섞을 때마다 8비트로 줄인다. `limit`은 그 차이다.
fn assert_near(actual: [f64; 3], expected: &Value, limit: f64, label: &str) {
    let expected: [f64; 3] = serde_json::from_value(expected.clone()).unwrap();
    let mut pairs = actual.iter().zip(expected);
    let near = pairs.all(|(a, b)| (a - b).abs() <= limit);
    assert!(near, "{label} {actual:?} -> {expected:?}");
}

#[test]
fn every_color_syntax_paints_the_same_pixels_as_chrome() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let list =
        |key: &str| -> Vec<String> { serde_json::from_value(reference[key].clone()).unwrap() };
    let (bases, colors) = (list("bases"), list("colors"));
    assert_eq!([bases.len(), colors.len()], [3, 57]);
    let text_color = reference["textColor"].as_str().unwrap();
    for (name, content, style, at) in [
        ("background", "", "background-color:{}", [12, 12]),
        ("text", "X", "color:{}", [12, 12]),
        ("border", "", "border-left:12px solid {}", [6, 12]),
        (
            "underline",
            "\u{a0}",
            "color:transparent;text-decoration:underline 6px {}",
            [12, 23],
        ),
    ] {
        for (row, base) in bases.iter().enumerate() {
            let cells: String = colors
                .iter()
                .map(|color| {
                    let style = style.replace("{}", color);
                    format!(
                        r#"<div style="width:24px;height:24px;background-color:{base}"><p style="{style}">{content}</p></div>"#
                    )
                })
                .collect();
            let html = format!(
                r#"<!doctype html><html><head><style>body {{ margin:0; color:{text_color} }} p {{ box-sizing:border-box; margin:0; width:24px; height:24px; font-family:Ahem; font-size:24px; line-height:24px }}</style></head><body>{cells}<main id="app">Spinon 루트 HTML</main></body></html>"#
            );
            let scene = super::scene_with_height(&html, CELL * 80.);
            for (index, color) in colors.iter().enumerate() {
                if OUT_OF_RANGE.contains(&color.as_str()) {
                    continue;
                }
                let place = [at[0], at[1] + index as i32 * CELL as i32];
                let actual = pixel_at(&scene, place, [255.; 3]);
                let expected = &reference["painted"][name][row][index];
                assert_near(actual, expected, 1.01, &format!("{name} {base} {color}"));
            }
        }
    }
}

#[test]
fn fading_card_keeps_every_box_in_place() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c19/root-html-colors.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-colors.json"
    ));
    let before = r#"<p id="card">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(
        before,
        r#"<p id="card" style="background-color:rgb(255 255 255 / .25)">"#,
    );
    let measured = |name: &str| matches!(name, "section" | "p" | "ul" | "li" | "aside");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 1, 5, 6]);
}

#[test]
fn page_backgrounds_fill_the_canvas_once() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let pages: Vec<[String; 2]> = serde_json::from_value(reference["pages"].clone()).unwrap();
    assert_eq!(pages.len(), 15);
    for ([html, body], expected) in pages.iter().zip(reference["canvases"].as_array().unwrap()) {
        let source = format!(
            r#"<!doctype html><html style="{html}"><head><meta name="viewport" content="width=device-width"></head><body style="margin:0;height:20px;{body}"></body></html>"#
        );
        let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(&source).unwrap();
        let canvas = session
            .resolve_root_html_canvas(
                360.,
                640.,
                1.,
                spinon_style::CssMediaEnvironment::MOBILE,
                Duration::from_secs(5),
            )
            .unwrap();
        let [red, green, blue, alpha] = canvas.color_rgba.map(f64::from);
        assert_eq!(alpha, 255.);
        let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
        let completed = layout.completed.expect("장면을 만들어야 합니다");
        let scene = completed.render_snapshot.as_ref().unwrap();
        // 위쪽에는 body의 상자가 있고 아래쪽에는 페이지의 배경만 있다.
        for (place, expected) in [[10, 10], [10, 60]]
            .into_iter()
            .zip(expected.as_array().unwrap())
        {
            let actual = pixel_at(scene, place, [red, green, blue]);
            assert_near(actual, expected, 0.6, &format!("{html} | {body} {place:?}"));
        }
    }
}
