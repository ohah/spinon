use serde_json::Value;

use super::square_dots;
use crate::rounded_pixel_rects;
use crate::runtime::border::tests::{Canvas, border, chrome_pixels, paint};
use crate::runtime::rounded::tests::radii;

#[test]
fn dashed_boxes_paint_nearly_the_same_pixels_as_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/dash-pixels.json"
    )))
    .unwrap();
    let cell = [0, 1].map(|index| reference["cell"][index].as_u64().unwrap() as usize);
    let cases = reference["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 540);
    let mut total = 0.;
    for (number, case) in cases.iter().enumerate() {
        let size = [0, 1].map(|index| case["size"][index].as_i64().unwrap() as i32);
        let border = border(&case["sides"]);
        let background = paint(case["background"].as_str().unwrap()).color();
        let radii = radii(
            case["radius"].as_str().unwrap(),
            size.map(|side| side as f32),
        );
        let mut canvas = Canvas {
            size: cell,
            pixels: vec![[255.; 3]; cell[0] * cell[1]],
        };
        let outer = [0, 0, size[0], size[1]];
        if radii.is_zero() {
            if let Some(color) = background {
                canvas.fill(outer, color);
            }
            for rect in border.pixel_rects(outer, [1., 1.]) {
                canvas.fill(rect.edges, rect.color);
            }
        } else {
            for rect in rounded_pixel_rects(background, border, radii, outer, [1., 1.]) {
                canvas.fill(rect.edges, rect.color);
            }
        }
        let expected = chrome_pixels(&case["pixels"]);
        let (mut sum, mut count) = (0., 0);
        let widest = case["sides"]
            .as_array()
            .unwrap()
            .iter()
            .map(|side| side["width"].as_i64().unwrap() as usize)
            .max()
            .unwrap();
        for (index, (actual, expected)) in canvas.pixels.iter().zip(&expected).enumerate() {
            let [x, y] = [index % cell[0], index / cell[0]];
            if x >= size[0] as usize || y >= size[1] as usize {
                continue;
            }
            let depth = x
                .min(y)
                .min(size[0] as usize - 1 - x)
                .min(size[1] as usize - 1 - y);
            if depth >= widest {
                continue;
            }
            let channels = actual.iter().zip(expected).map(|(a, b)| (a - b).abs());
            sum += channels.fold(0., f64::max);
            count += 1;
        }
        let mean = sum / f64::from(count);
        assert!(mean < 15., "{number} {mean} {case}");
        total += mean;
    }
    assert!(total < 3.3 * cases.len() as f64, "{total}");
}

/// 한 변만 있는 상자를 Chrome에서 읽었다. `#`은 칠한 픽셀이다.
#[test]
fn thin_dots_sit_on_the_same_pixels_as_chrome() {
    let lines = [
        (1, "#"),
        (1, "##"),
        (1, "#.#.#.#"),
        (1, "##.#.#.#.#"),
        (2, "##."),
        (2, "##...##"),
        (2, "##.##..##..##..##.##"),
        (2, "##.##..##..##..##..##"),
        (2, "##..##..##..##..##..##"),
        (2, "##...##..##..##..##..##"),
        (3, "###...###"),
        (3, "###..###..###"),
        (3, "###....###...###"),
        (3, "###....###....###"),
        (3, "####...###...###....####"),
        (3, "###..###...###...###..###"),
        (3, "###..###...###...###...###"),
        (3, "###...###...###...###...###"),
        (3, "###....###...###...###...###"),
        (3, "###....###...###...###....###"),
        (3, "####...###...###...###....####"),
    ];
    for (width, expected) in lines {
        let marks = square_dots(expected.len() as i32, width);
        let actual: String = (0..expected.len())
            .map(|at| {
                let center = at as f64 + 0.5;
                let is_on = marks
                    .iter()
                    .any(|[from, to]| *from < center && center < *to);
                if is_on { '#' } else { '.' }
            })
            .collect();
        assert_eq!(actual, expected);
    }
}
