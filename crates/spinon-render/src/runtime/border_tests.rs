use serde_json::Value;

use super::*;
use crate::OpaqueCssSrgb;

const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/border-pixels.json"
));

fn channel(hex: &str, index: usize) -> f32 {
    f32::from(u8::from_str_radix(&hex[2 * index..2 * index + 2], 16).unwrap()) / 255.
}

/// `#rrggbb`, `#rrggbbaa`, `transparent`를 색으로 바꾼다.
pub(crate) fn paint(value: &str) -> RuntimePaint {
    let Some(hex) = value.strip_prefix('#') else {
        assert_eq!(value, "transparent");
        return RuntimePaint::None;
    };
    let [red, green, blue] = [0, 1, 2].map(|index| channel(hex, index));
    let alpha = if hex.len() == 8 { channel(hex, 3) } else { 1. };
    RuntimePaint::Color(RuntimeSrgbColor::new(red, green, blue, alpha).unwrap())
}

/// 색을 정하지 않으면 글자의 색을 쓰고, 입체로 보이는 테두리는 정해진 회색을 쓴다.
fn resolved_color(side: &Value) -> &str {
    let is_shaded = ["groove", "ridge", "inset", "outset"]
        .iter()
        .any(|style| side["style"] == *style);
    match side["color"].as_str().unwrap() {
        "currentcolor" if is_shaded => "#eeeeee",
        "currentcolor" => "#c9507a",
        color => color,
    }
}

pub(crate) fn border(sides: &Value) -> RuntimeBorder {
    let side = |index: usize| {
        let side = &sides[index];
        let style = match side["style"].as_str().unwrap() {
            "none" => return RuntimeBorderSide::none(),
            "solid" => RuntimeBorderStyle::Solid,
            "double" => RuntimeBorderStyle::Double,
            "groove" => RuntimeBorderStyle::Groove,
            "ridge" => RuntimeBorderStyle::Ridge,
            "inset" => RuntimeBorderStyle::Inset,
            "outset" => RuntimeBorderStyle::Outset,
            "dashed" => RuntimeBorderStyle::Dashed,
            "dotted" => RuntimeBorderStyle::Dotted,
            other => panic!("{other}"),
        };
        let width = side["width"].as_f64().unwrap() as f32;
        let paint = paint(resolved_color(side));
        RuntimeBorderSide::new(width, paint)
            .unwrap()
            .with_style(style)
    };
    RuntimeBorder::new(side(0), side(1), side(2), side(3))
}

/// 흰 바탕에 칠한 화면입니다. 채널은 0~255이다.
pub(crate) struct Canvas {
    pub(crate) size: [usize; 2],
    pub(crate) pixels: Vec<[f64; 3]>,
}

impl Canvas {
    pub(crate) fn fill(&mut self, [left, top, right, bottom]: [i32; 4], color: RuntimeSrgbColor) {
        let alpha = f64::from(color.alpha());
        for y in top..bottom {
            for x in left..right {
                let pixel = &mut self.pixels[y as usize * self.size[0] + x as usize];
                let channels = [color.red(), color.green(), color.blue()];
                for (value, channel) in pixel.iter_mut().zip(channels) {
                    *value = *value * (1. - alpha) + f64::from(channel) * 255. * alpha;
                }
            }
        }
    }
}

/// Chrome에서 읽은 `[줄 수, [개수, 색, …]]`을 픽셀로 편다.
pub(crate) fn chrome_pixels(rows: &Value) -> Vec<[f64; 3]> {
    let mut pixels = Vec::new();
    for row in rows.as_array().unwrap() {
        let runs = row[1].as_array().unwrap();
        let line: Vec<_> = runs
            .chunks(2)
            .flat_map(|run| {
                let hex = run[1].as_str().unwrap();
                let color = [0, 1, 2].map(|index| f64::from(channel(hex, index)) * 255.);
                std::iter::repeat_n(color, run[0].as_u64().unwrap() as usize)
            })
            .collect();
        for _ in 0..row[0].as_u64().unwrap() {
            pixels.extend_from_slice(&line);
        }
    }
    pixels
}

/// 대각선이 지나는 픽셀인지 확인한다. Chrome은 대각선을 조금 옮길 때가 있어 옆 픽셀까지 센다.
fn is_on_diagonal([x, y]: [f64; 2], [width, height]: [f64; 2], widths: [f64; 4]) -> bool {
    let [top, right, bottom, left] = widths;
    [(left, top), (right, top), (left, bottom), (right, bottom)]
        .iter()
        .enumerate()
        .any(|(index, &(across, down))| {
            let x = if index % 2 == 0 { x } else { width - 1. - x };
            let y = if index < 2 { y } else { height - 1. - y };
            let distance = (x + 0.5) * down - (y + 0.5) * across;
            x < across && y < down && distance.abs() < across.hypot(down) * 1.25
        })
}

#[test]
fn borders_paint_the_same_pixels_as_chrome() {
    let reference: Value = serde_json::from_str(PIXELS).unwrap();
    let cell = [0, 1].map(|index| reference["cell"][index].as_u64().unwrap() as usize);
    let cases = reference["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 1124);
    let mut errors = Vec::new();
    // 대각선이 지나는 픽셀의 수와, Chrome과 다른 정도의 합
    let (mut blended, mut difference) = (0, 0.);
    // 실선만 있는 상자와 다른 모양이 섞인 상자에서 가장 크게 다른 정도
    let mut largest = [0_f64; 2];
    for (number, case) in cases.iter().enumerate() {
        let size = [0, 1].map(|index| case["size"][index].as_i64().unwrap() as i32);
        let mut canvas = Canvas {
            size: cell,
            pixels: vec![[255.; 3]; cell[0] * cell[1]],
        };
        if let Some(color) = paint(case["background"].as_str().unwrap()).color() {
            canvas.fill([0, 0, size[0], size[1]], color);
        }
        let border = border(&case["sides"]);
        for rect in border.pixel_rects([0, 0, size[0], size[1]], [1., 1.]) {
            canvas.fill(rect.edges, rect.color);
        }
        let widths = [border.top(), border.right(), border.bottom(), border.left()]
            .map(|side| f64::from(side.width_css_px()));
        let is_solid = [border.top(), border.right(), border.bottom(), border.left()]
            .iter()
            .all(|side| side.style() == RuntimeBorderStyle::Solid);
        let expected = chrome_pixels(&case["pixels"]);
        let mut worst = (0., [0; 2]);
        for (index, (actual, expected)) in canvas.pixels.iter().zip(&expected).enumerate() {
            let place = [index % cell[0], index / cell[0]];
            let distance = (0..3).map(|k| (actual[k] - expected[k]).abs());
            let distance = distance.fold(0., f64::max);
            if is_on_diagonal(place.map(|v| v as f64), size.map(f64::from), widths) {
                blended += 1;
                difference += distance / 255.;
                let largest = &mut largest[usize::from(!is_solid)];
                *largest = largest.max(distance / 255.);
                continue;
            }
            if distance > worst.0 {
                worst = (distance, place);
            }
        }
        // 반투명한 색을 섞을 때만 Chrome의 8비트 계산과 1까지 다르다.
        let is_opaque = |side: &Value| {
            let color = resolved_color(side);
            color == "transparent" || color.len() == 7
        };
        let sides = case["sides"].as_array().unwrap();
        let limit = if sides.iter().all(is_opaque) {
            0.01
        } else {
            1.01
        };
        if worst.0 > limit {
            errors.push(format!("{number} {:?} {}", worst, case["sides"]));
        }
    }
    assert!(
        errors.is_empty(),
        "{}건\n{}",
        errors.len(),
        errors.join("\n")
    );
    // Chrome은 픽셀마다 네 점을 찍어 섞고, 모양이 다른 두 변은 잘라 낸 가장자리를 한 번 더 섞는다.
    assert!(blended > 50_000 && difference / f64::from(blended) < 0.013);
    assert!(largest[0] < 0.29 && largest[1] < 0.51, "{largest:?}");
}

fn side(width: f32, [red, green, blue]: [u8; 3]) -> RuntimeBorderSide {
    let paint = RuntimePaint::Opaque(OpaqueCssSrgb::new(red, green, blue));
    RuntimeBorderSide::new(width, paint).unwrap()
}

#[test]
fn same_colors_are_drawn_with_four_rectangles() {
    let border = RuntimeBorder::new(
        side(1., [9, 9, 9]),
        side(2., [9, 9, 9]),
        side(3., [9, 9, 9]),
        side(4., [9, 9, 9]),
    );
    let edges: Vec<_> = border
        .pixel_rects([10, 20, 40, 50], [1., 1.])
        .iter()
        .map(|rect| rect.edges)
        .collect();
    assert_eq!(
        edges,
        [
            [10, 20, 40, 21],
            [10, 47, 40, 50],
            [10, 21, 14, 47],
            [38, 21, 40, 47],
        ]
    );
}

#[test]
fn diagonal_pixels_are_split_by_area() {
    // 점을 촘촘히 찍어 센 넓이와 비교한다.
    for size @ [width, height] in [[1, 1], [7, 3], [3, 7], [5, 5], [2, 9]] {
        for row in 0..height {
            for column in 0..width {
                let steps = 400;
                let inside = (0..steps * steps)
                    .filter(|index| {
                        let place = |origin: i32, step: i32| {
                            f64::from(origin) + (f64::from(step) + 0.5) / f64::from(steps)
                        };
                        let (x, y) = (place(column, index % steps), place(row, index / steps));
                        y * f64::from(width) < x * f64::from(height)
                    })
                    .count();
                let expected = inside as f64 / f64::from(steps * steps);
                let share = horizontal_share([column, row], size);
                assert!((share - expected).abs() < 0.003, "{size:?} {column} {row}");
            }
        }
    }
}

#[test]
fn widths_follow_the_device_scale() {
    let border = RuntimeBorder::new(
        side(1., [1, 2, 3]),
        side(0.1, [4, 5, 6]),
        side(2. / 2.625, [7, 8, 9]),
        side(0., [9, 9, 9]),
    );
    let rects = border.pixel_rects([0, 0, 100, 60], [2.625, 2.625]);
    // 1px은 2.625픽셀이므로 3픽셀, 0보다 큰 너비는 적어도 1픽셀이다.
    let color = |red: u8| f32::from(red) / 255.;
    let has = |edges: [i32; 4], red: u8| {
        rects
            .iter()
            .any(|rect| rect.edges == edges && rect.color.red() == color(red))
    };
    assert!(has([0, 0, 99, 3], 1));
    assert!(has([0, 58, 99, 60], 7));
    assert!(has([99, 3, 100, 58], 4));
}
