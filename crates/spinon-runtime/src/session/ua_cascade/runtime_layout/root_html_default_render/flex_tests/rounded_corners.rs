use serde_json::Value;

use super::raster::Raster;

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/corner-style-pixels.json"
));

/// Chrome에서 읽은 `[줄 수, [개수, 색, …]]`을 픽셀로 편다.
pub(super) fn chrome_pixels(rows: &Value) -> Vec<[f64; 3]> {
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

pub(super) fn difference(a: [f64; 3], b: [f64; 3]) -> f64 {
    let channels = a.iter().zip(b).map(|(a, b)| (a - b).abs());
    channels.fold(0., f64::max)
}

#[test]
fn every_radius_syntax_rounds_the_same_corners_as_chrome() {
    compare_pixels(REFERENCE, 180, [2.01, 115., 9.5]);
}

#[test]
fn rounded_boxes_clip_children_text_and_images_like_chrome() {
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/rounded-clip-pixels.json"
    ));
    compare_pixels(reference, 210, [2.01, 115., 9.5]);
}

/// macOS의 Chrome이 글자 옆의 한 픽셀에 번지게 칠하는 양. 글자만 다른 상자에 가려지면 이것만 남는다.
/// 같은 자리의 글자가 겹치면 두 번 번진다.
const SMEAR: f64 = 2. * 0.06 * 255.;

/// 칸마다 요소 하나를 놓은 문서의 장면을 칠해 Chrome의 픽셀과 비교한다. 허용하는 차이는 차례로 색이
/// 섞이지 않은 픽셀, 섞인 픽셀, 섞인 픽셀의 평균이다. 기준에 `scale`이 있으면 그 배율의 화면에서 비교한다.
pub(super) fn compare_pixels(reference: &str, count: usize, [flat, largest, average]: [f64; 3]) {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let [width, height] = [0, 1].map(|index| reference["cell"][index].as_i64().unwrap() as i32);
    let cases = reference["cases"].as_array().unwrap();
    assert_eq!(cases.len(), count);
    let style = reference["style"].as_str().unwrap();
    let scale = reference["scale"].as_f64().unwrap_or(1.);
    // 문서가 길면 f32 좌표의 오차가 반 픽셀에 놓인 변을 옮길 수 있다.
    for cases in cases.chunks(if scale == 1. { cases.len() } else { 20 }) {
        compare_page(
            cases,
            style,
            [width, height],
            scale,
            [flat, largest, average],
        );
    }
}

/// 칸마다 요소 하나를 놓은 문서를 위에서부터 이어 칠하고, 칸의 크기를 픽셀로 돌려줍니다.
pub(super) fn raster_of_cards(
    cases: &[Value],
    style: &str,
    [width, height]: [i32; 2],
    scale: f64,
) -> (Raster, [i32; 2]) {
    let cells: String = cases
        .iter()
        .map(|case| {
            let html = case["html"].as_str().unwrap();
            format!(
                r#"<div style="width:{width}px;height:{height}px;overflow:hidden">{html}</div>"#
            )
        })
        .collect();
    let html = format!(
        r#"<!doctype html><html><head><style>{style}</style></head><body>{cells}<main id="app">Spinon 루트 HTML</main></body></html>"#
    );
    let page = (height * cases.len() as i32 + 100) as f32;
    let scene = super::scene_on(&html, super::screen(page, scale as f32));
    let [width, height] = [width, height].map(|side| {
        let pixels = f64::from(side) * scale;
        assert_eq!(pixels.fract(), 0., "칸은 정수 개의 픽셀이어야 한다");
        pixels as i32
    });
    let size = [width, height * cases.len() as i32];
    (
        Raster::new_at_scale(&scene, scale, size, [255.; 3]),
        [width, height],
    )
}

fn compare_page(
    cases: &[Value],
    style: &str,
    cell: [i32; 2],
    scale: f64,
    [flat, largest, average]: [f64; 3],
) {
    let (raster, [width, height]) = raster_of_cards(cases, style, cell, scale);
    let limits = [flat, largest, average];
    let wrong = cases.iter().enumerate().filter_map(|(number, case)| {
        let top = number as i32 * height;
        compare_card(&raster, case, [width, height], top, scale, limits)
    });
    let wrong: Vec<_> = wrong.collect();
    let list = wrong[..wrong.len().min(8)].join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
}

/// 위에서 `top`픽셀 내려온 자리에 칠한 문서를 Chrome의 픽셀과 비교하고, 다르면 처음 다른 픽셀을 돌려줍니다.
pub(super) fn compare_card(
    raster: &Raster,
    case: &Value,
    size: [i32; 2],
    top: i32,
    scale: f64,
    limits: [f64; 3],
) -> Option<String> {
    compare_away_from_text(raster, case, size, top, scale, limits, f64::INFINITY)
}

/// `compare_card`와 같지만 글자의 가장자리가 아닌 픽셀은 `apart`보다 적게 달라야 합니다. 옅은 배경이 한 픽셀 어긋난
/// 것도 찾습니다.
pub(super) fn compare_away_from_text(
    raster: &Raster,
    case: &Value,
    [width, height]: [i32; 2],
    top: i32,
    scale: f64,
    [flat, largest, average]: [f64; 3],
    apart: f64,
) -> Option<String> {
    let label = case["html"].as_str().unwrap();
    let expected = chrome_pixels(&case["pixels"]);
    {
        let (mut count, mut sum) = (0, 0.);
        for y in 0..height {
            // 옆 칸의 곡선이 한 픽셀 번질 수 있어서 마지막 열은 비교하지 않는다.
            for x in 0..width - 1 {
                let actual = raster.at([x, top + y]);
                let expected = expected[(y * width + x) as usize];
                // 배율이 크면 macOS의 Chrome은 글자의 가장자리를 한 픽셀 가까이 번지게 칠한다.
                let is_blank = actual == [255.; 3] && expected == actual;
                if scale != 1. && (is_blank || raster.is_glyph_edge([x, top + y])) {
                    continue;
                }
                let off = difference(actual, expected);
                let near = |at: i32, end: i32| (at - 1).max(0)..=(at + 1).min(end - 1);
                // 둘레의 색이 모두 같은 픽셀은 섞지 않았으므로 Chrome과 같아야 한다.
                let is_flat = near(x, width).all(|x| {
                    near(y, height).all(|y| difference(raster.at([x, top + y]), actual) < 0.5)
                });
                let limit = match is_flat {
                    true if raster.is_glyph_edge([x, top + y]) => flat.max(SMEAR),
                    true => flat,
                    false if raster.is_glyph_edge([x, top + y]) => largest,
                    false => largest.min(apart),
                };
                if off >= limit {
                    return Some(format!("{label} {x},{y} {actual:?} {expected:?}"));
                }
                if !is_flat {
                    count += 1;
                    sum += off;
                }
            }
        }
        let mean = sum / f64::from(count.max(1));
        (mean >= average).then(|| format!("{label} 평균 {mean}"))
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
fn clipped_children_receive_the_same_points_as_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/rounded-clip-hits.json"
    )))
    .unwrap();
    let cases = reference["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 48);
    let cells: String = cases
        .iter()
        .map(|case| case["html"].as_str().unwrap())
        .collect();
    let html = format!(
        r#"<!doctype html><html><head></head><body style="margin:0">{cells}<main id="app">Spinon 루트 HTML</main></body></html>"#
    );
    let (document, _, _, input) = super::prepared_html(&html, 4000.);
    let scene = super::scene_with_height(&html, 4000.);
    let mut counts = [0; 3];
    for (number, case) in cases.iter().enumerate() {
        let hits = case["hits"].as_str().unwrap().bytes();
        for (point, expected) in case["points"].as_array().unwrap().iter().zip(hits) {
            let [x, y] = [0, 1].map(|index| point[index].as_f64().unwrap());
            let y = y + 80. * number as f64;
            let hit = scene.hit_test_css_point(x as f32, y as f32).unwrap();
            let node = document.node(input.node_handles[&hit.node_id()]).unwrap();
            let actual = match node.kind() {
                spinon_core::HostNodeKind::Element(element) => match element.local_name() {
                    "section" => b'1',
                    "article" => b'2',
                    _ => b'0',
                },
                _ => panic!("요소가 아닌 대상"),
            };
            assert_eq!(actual, expected, "{number} {point} {}", case["html"]);
            counts[usize::from(actual - b'0')] += 1;
        }
    }
    assert!(counts.iter().all(|count| *count > 150), "{counts:?}");
}

#[test]
fn rounder_photo_card_keeps_every_box_in_place() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c22/root-html-rounded-clip.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-rounded-clip.json"
    ));
    let before = r#"<article id="card">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(
        before,
        r#"<article id="card" style="border-radius:64px 64px 8px 8px">"#,
    );
    let measured = |name: &str| matches!(name, "article" | "img" | "p" | "ul" | "li" | "aside");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[3]);
}
