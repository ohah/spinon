use std::time::Duration;

use serde_json::Value;

use super::raster::Raster;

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
            let height = CELL as i32 * colors.len() as i32;
            let raster = Raster::new(&scene, [CELL as i32, height], [255.; 3]);
            for (index, color) in colors.iter().enumerate() {
                if OUT_OF_RANGE.contains(&color.as_str()) {
                    continue;
                }
                let place = [at[0], at[1] + index as i32 * CELL as i32];
                let actual = raster.at(place);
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
    compare_pages(&reference, 15, 0.6);
}

/// `html`과 `body`의 스타일마다 body의 상자와 페이지의 배경을 Chrome의 색과 비교한다.
pub(super) fn compare_pages(reference: &Value, count: usize, limit: f64) {
    let pages: Vec<[String; 2]> = serde_json::from_value(reference["pages"].clone()).unwrap();
    assert_eq!(pages.len(), count);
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
        let raster = Raster::new(scene, [20, 80], [red, green, blue]);
        // 위쪽에는 body의 상자가 있고 아래쪽에는 페이지의 배경만 있다.
        for (place, expected) in [[10, 10], [10, 60]]
            .into_iter()
            .zip(expected.as_array().unwrap())
        {
            let actual = raster.at(place);
            assert_near(
                actual,
                expected,
                limit,
                &format!("{html} | {body} {place:?}"),
            );
        }
    }
}
