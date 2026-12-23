use serde_json::Value;

use super::raster::Raster;

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/corner-style-pixels.json"
));

/// Chrome에서 읽은 `[줄 수, [개수, 색, …]]`을 픽셀로 편다.
fn chrome_pixels(rows: &Value) -> Vec<[f64; 3]> {
    let channel = |hex: &str, index: usize| u8::from_str_radix(&hex[2 * index..][..2], 16).unwrap();
    let mut pixels = Vec::new();
    for row in rows.as_array().unwrap() {
        let mut line = Vec::new();
        for run in row[1].as_array().unwrap().chunks(2) {
            let hex = run[1].as_str().unwrap();
            let color = [0, 1, 2].map(|index| f64::from(channel(hex, index)));
            line.extend(std::iter::repeat_n(
                color,
                run[0].as_u64().unwrap() as usize,
            ));
        }
        pixels.extend(line.repeat(row[0].as_u64().unwrap() as usize));
    }
    pixels
}

fn difference(a: [f64; 3], b: [f64; 3]) -> f64 {
    let channels = a.iter().zip(b).map(|(a, b)| (a - b).abs());
    channels.fold(0., f64::max)
}

#[test]
fn every_radius_syntax_rounds_the_same_corners_as_chrome() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let [width, height] = [0, 1].map(|index| reference["cell"][index].as_i64().unwrap() as i32);
    let cases = reference["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 180);
    let cells: String = cases
        .iter()
        .map(|case| {
            let html = case["html"].as_str().unwrap();
            format!(r#"<div style="width:{width}px;height:{height}px">{html}</div>"#)
        })
        .collect();
    let style = reference["style"].as_str().unwrap();
    let html = format!(
        r#"<!doctype html><html><head><style>{style}</style></head><body>{cells}<main id="app">Spinon 루트 HTML</main></body></html>"#
    );
    let size = [width, height * cases.len() as i32];
    let scene = super::scene_with_height(&html, size[1] as f32 + 100.);
    let raster = Raster::new(&scene, size, [255.; 3]);
    for (number, case) in cases.iter().enumerate() {
        let label = case["html"].as_str().unwrap();
        let expected = chrome_pixels(&case["pixels"]);
        let top = number as i32 * height;
        let (mut count, mut sum) = (0, 0.);
        for y in 0..height {
            for x in 0..width {
                let actual = raster.at([x, top + y]);
                let expected = expected[(y * width + x) as usize];
                let off = difference(actual, expected);
                let near = |at: i32, end: i32| (at - 1).max(0)..=(at + 1).min(end - 1);
                // 둘레의 색이 모두 같은 픽셀은 섞지 않았으므로 Chrome과 같아야 한다.
                let is_flat = near(x, width).all(|x| {
                    near(y, height).all(|y| difference(raster.at([x, top + y]), actual) < 0.5)
                });
                if is_flat {
                    assert!(off < 2.01, "{label} {x},{y} {actual:?} {expected:?}");
                } else {
                    assert!(off < 115., "{label} {x},{y} {actual:?} {expected:?}");
                    count += 1;
                    sum += off;
                }
            }
        }
        assert!(
            sum < 9.5 * f64::from(count),
            "{label} {}",
            sum / f64::from(count)
        );
    }
}

#[test]
fn rounder_card_keeps_every_box_in_place() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c22/root-html-border-radius.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-border-radius.json"
    ));
    let before = r#"<section id="card">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(
        before,
        r#"<section id="card" style="border-radius:4px 40px">"#,
    );
    let measured = |name: &str| {
        let names = [
            "section", "p", "ul", "li", "aside", "footer", "div", "figure",
        ];
        names.contains(&name)
    };
    super::box_baselines::compare_states(html, &changed, scene, measured, &[1, 2, 7]);
}

#[test]
fn rounded_clips_and_images_are_rejected() {
    for (style, content) in [
        ("overflow:hidden;border-radius:8px", "X"),
        ("overflow:hidden;border-radius:50%", "X"),
    ] {
        let html = format!(
            r#"<!doctype html><html><head></head><body><section style="{style}">{content}</section></body></html>"#
        );
        let failure = format!("{:?}", super::render(&html));
        assert!(failure.contains("border-radius"), "{style} {failure}");
    }
}
