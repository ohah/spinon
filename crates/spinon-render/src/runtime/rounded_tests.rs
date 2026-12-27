use serde_json::Value;
use spinon_core::{EnvironmentRevision, HostDocument, NodeId, StyleRevision};

use super::*;
use crate::runtime::border::tests::{Canvas, border, chrome_pixels, paint};
use crate::{CssSize, RuntimePaint, RuntimeRenderBox, RuntimeRenderKey, RuntimeRenderSnapshot};

const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/corner-pixels.json"
));

fn scene(item: RuntimeRenderBox) -> RuntimeRenderSnapshot {
    let document = HostDocument::new().unwrap();
    let source = document.snapshot();
    let key = RuntimeRenderKey::new(
        source.generation(),
        source.document_revision(),
        source.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    RuntimeRenderSnapshot::new(key, CssSize::new(80., 80.).unwrap(), vec![item]).unwrap()
}

/// `border-radius`의 값을 상자의 크기에 맞춰 px로 바꾼다.
pub(crate) fn radii(value: &str, size: [f32; 2]) -> RuntimeCornerRadii {
    let axis = |list: &str, length: f32| {
        let values: Vec<f32> = list
            .split_whitespace()
            .map(|value| match value.strip_suffix('%') {
                Some(percent) => percent.parse::<f32>().unwrap() * length / 100.,
                None => value.trim_end_matches("px").parse().unwrap(),
            })
            .collect();
        let at = |index: usize| values.get(index).copied();
        let first = values[0];
        let second = at(1).unwrap_or(first);
        [
            first,
            second,
            at(2).unwrap_or(first),
            at(3).unwrap_or(second),
        ]
    };
    let (across, down) = value.split_once('/').unwrap_or((value, value));
    let (across, down) = (axis(across, size[0]), axis(down, size[1]));
    RuntimeCornerRadii::new([0, 1, 2, 3].map(|corner| [across[corner], down[corner]])).unwrap()
}

#[test]
fn rounded_boxes_receive_the_same_points_as_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/corner-hits.json"
    )))
    .unwrap();
    let cases = reference["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 60);
    let mut counts = [0; 2];
    for (number, case) in cases.iter().enumerate() {
        let [x, y, width, height] = [0, 1, 2, 3].map(|index| case["box"][index].as_f64().unwrap());
        let rect = CssRect::new(x as f32, y as f32, width as f32, height as f32).unwrap();
        let radii = radii(
            case["radius"].as_str().unwrap(),
            [width as f32, height as f32],
        );
        let scene = scene(
            RuntimeRenderBox::new(NodeId::new(1).unwrap(), rect, RuntimePaint::None, 0)
                .with_corner_radii(radii),
        );
        let hits = case["hits"].as_str().unwrap().bytes();
        for (point, expected) in case["points"].as_array().unwrap().iter().zip(hits) {
            let [x, y] = [0, 1].map(|index| point[index].as_f64().unwrap() as f32);
            let is_hit = scene.hit_test_css_point(x, y).is_some();
            assert_eq!(
                is_hit,
                expected == b'1',
                "{number} {point} {}",
                case["radius"]
            );
            counts[usize::from(is_hit)] += 1;
        }
    }
    assert!(counts.iter().all(|count| *count > 800), "{counts:?}");
}

/// 줄어든 안쪽 상자보다 반지름이 길면 Chrome은 변마다 다른 방법으로 자른다. 그런 상자는 따로 센다.
fn is_curve_inside(border: RuntimeBorder, radii: RuntimeCornerRadii, size: [i32; 2]) -> bool {
    let inner = Shape::new(None, border, radii, size, [1., 1.]).levels[Depth::Inner as usize];
    let [top_left, top_right, bottom_right, bottom_left] = inner.radii;
    let [width, height] = [0, 1].map(|axis| inner.to[axis] - inner.from[axis] + 1e-6);
    top_left[0] + top_right[0] <= width
        && bottom_left[0] + bottom_right[0] <= width
        && top_left[1] + bottom_left[1] <= height
        && top_right[1] + bottom_right[1] <= height
}

/// 반투명한 홈 모양이 한 변에만 있으면 Chrome은 안쪽 색을 바깥쪽 색 위에 겹쳐 두 번 칠한다.
fn has_lone_groove(sides: &Value) -> bool {
    let sides = sides.as_array().unwrap();
    let color = |side: &Value| side["color"].as_str().unwrap().to_owned();
    sides.iter().any(|side| {
        let is_groove = ["groove", "ridge"]
            .iter()
            .any(|style| side["style"] == *style);
        let same = sides
            .iter()
            .filter(|other| color(other)[7..] == color(side)[7..]);
        is_groove && color(side).len() == 9 && same.count() == 1
    })
}

#[test]
fn rounded_boxes_paint_nearly_the_same_pixels_as_chrome() {
    let reference: Value = serde_json::from_str(PIXELS).unwrap();
    let cell = [0, 1].map(|index| reference["cell"][index].as_u64().unwrap() as usize);
    let cases = reference["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 640);
    let difference = |a: [f64; 3], b: [f64; 3]| {
        let channels = a.iter().zip(b).map(|(a, b)| (a - b).abs());
        channels.fold(0., f64::max)
    };
    // 곡선이나 색의 경계가 지나는 픽셀의 수와, 그중 40보다 크게 다른 픽셀의 수
    let (mut edges, mut far) = (0, 0);
    let mut unusual = 0;
    for (number, case) in cases.iter().enumerate() {
        let size = [0, 1].map(|index| case["size"][index].as_i64().unwrap() as i32);
        let sides = &case["sides"];
        let border = match sides.as_array().unwrap().is_empty() {
            true => RuntimeBorder::none(),
            false => border(sides),
        };
        let background = paint(case["background"].as_str().unwrap()).color();
        let radii = radii(
            case["radius"].as_str().unwrap(),
            size.map(|side| side as f32),
        );
        if !is_curve_inside(border, radii, size) || has_lone_groove(sides) {
            unusual += 1;
            continue;
        }
        let mut canvas = Canvas {
            size: cell,
            pixels: vec![[255.; 3]; cell[0] * cell[1]],
        };
        let outer = [0, 0, size[0], size[1]];
        for rect in rounded_pixel_rects(background, border, radii, outer, [1., 1.]) {
            canvas.fill(rect.edges, rect.color);
        }
        let expected = chrome_pixels(&case["pixels"]);
        let near = |at: usize, end: usize| at.max(1) - 1..=(at + 1).min(end - 1);
        let (mut count, mut sum) = (0, 0.);
        for (index, (actual, expected)) in canvas.pixels.iter().zip(&expected).enumerate() {
            let [x, y] = [index % cell[0], index / cell[0]];
            let off = difference(*actual, *expected);
            // 둘레의 색이 모두 같은 픽셀은 섞지 않았으므로 Chrome과 같아야 한다.
            let is_flat = near(x, cell[0]).all(|x| {
                near(y, cell[1]).all(|y| difference(canvas.pixels[y * cell[0] + x], *actual) < 0.5)
            });
            if is_flat {
                assert!(off < 2.01, "{number} {x},{y} {actual:?} {expected:?}");
                continue;
            }
            assert!(off < 125., "{number} {x},{y} {actual:?} {expected:?}");
            count += 1;
            sum += off;
            far += i32::from(off > 40.);
        }
        assert!(
            sum < 9.5 * f64::from(count),
            "{number} {}",
            sum / f64::from(count)
        );
        edges += count;
    }
    assert_eq!(unusual, 65);
    assert!(edges > 100_000 && far * 250 < edges, "{far} / {edges}");
}

#[test]
fn radii_shrink_together_and_keep_their_shape() {
    let shape = |radii: [[f32; 2]; 4]| {
        let radii = RuntimeCornerRadii::new(radii).unwrap();
        Rounded::new([0.; 2], [40., 20.], radii.scaled([1., 1.])).radii
    };
    // 위쪽 두 반지름의 합이 너비의 두 배이므로 모두 절반이 된다.
    assert_eq!(
        shape([[60., 8.], [20., 4.], [10., 4.], [0., 6.]]),
        [[30., 4.], [10., 2.], [5., 2.], [0., 0.]]
    );
    assert_eq!(shape([[8., 8.]; 4]), [[8., 8.]; 4]);
    assert!(RuntimeCornerRadii::new([[-1., 0.]; 4]).is_err());
    assert!(RuntimeCornerRadii::new([[f32::NAN, 0.]; 4]).is_err());
    assert!(
        RuntimeCornerRadii::new([[5., 0.], [0., 5.], [0., 0.], [0., 0.]])
            .unwrap()
            .is_zero()
    );
}

#[test]
fn broken_lines_keep_square_corners_on_the_cut_side() {
    let radii = RuntimeCornerRadii::new([[1., 1.], [2., 2.], [3., 3.], [4., 4.]]).unwrap();
    let cut = |left, right| radii.with_edges(left, right).0.map(|radius| radius[0]);
    assert_eq!(cut(true, true), [1., 2., 3., 4.]);
    assert_eq!(cut(true, false), [1., 0., 0., 4.]);
    assert_eq!(cut(false, true), [0., 2., 3., 0.]);
    assert_eq!(cut(false, false), [0.; 4]);
}

/// 배율이 2.625인 Chrome에서 안쪽 여백이 있는 원 모양 이미지의 왼쪽 끝 픽셀을 읽었다. 이미지의 색이
/// 섞인 비율은 차례로 0.09, 0.41, 0.85이다.
#[test]
fn clips_can_end_between_pixels() {
    let frame = CssRect::new(92., 0., 64., 64.).unwrap();
    let radii = RuntimeCornerRadii::new([[32.; 2]; 4]).unwrap();
    for (border, padding, left, coverage) in [
        (7., 3., 256, 0.125),
        (2., 2.5, 250, 0.4375),
        (5., 5., 260, 0.875),
    ] {
        let inset = border / 2.625 + padding;
        let clip = RuntimeRoundedClip::new(frame, radii, [inset; 4], None).unwrap();
        let mut mask = RuntimeRoundedMask::default();
        mask.push(clip, [2.625; 2], [0; 2]);
        let pieces = mask.split([242, 84, 300, 85]);
        assert_eq!(pieces[0].edges, [left, 84, left + 1, 85]);
        assert!((pieces[0].coverage - coverage).abs() < 0.01, "{pieces:?}");
        assert_eq!(pieces[1].edges, [left + 1, 84, 300, 85]);
        assert_eq!(pieces[1].coverage, 1.);
    }
}

#[test]
fn masks_keep_rectangles_whole_away_from_curves() {
    let frame = CssRect::new(10., 10., 40., 40.).unwrap();
    let radii = RuntimeCornerRadii::new([[8.; 2], [0.; 2], [0.; 2], [0.; 2]]).unwrap();
    let clip = RuntimeRoundedClip::new(frame, radii, [2.; 4], None).unwrap();
    let mut mask = RuntimeRoundedMask::default();
    mask.push(clip, [1.; 2], [0; 2]);
    let whole = |edges| {
        vec![RuntimeMaskedRect {
            edges,
            coverage: 1.,
        }]
    };
    // 왼쪽 위 모서리에서 6픽셀 떨어진 곳은 나누지 않는다.
    assert_eq!(mask.split([18, 12, 60, 60]), whole([18, 12, 48, 48]));
    assert_eq!(mask.split([0, 18, 60, 60]), whole([12, 18, 48, 48]));
    assert!(mask.split([0, 0, 12, 60]).is_empty());
    assert!(mask.split([12, 12, 18, 18]).len() > 6);
    assert!(RuntimeRoundedClip::new(frame, radii, [-1.; 4], None).is_err());
}

/// 글의 배경은 문단의 왼쪽이나 위로 나갈 수 있다. 원점을 지나도 모양은 같다.
#[test]
fn curves_keep_their_shape_left_of_and_above_the_origin() {
    let radii = RuntimeCornerRadii::new([[4.; 2]; 4]).unwrap();
    let pieces = |shift: i32| {
        let frame = CssRect::new(20. - shift as f32, 20. - shift as f32, 24., 16.).unwrap();
        let clip = RuntimeRoundedClip::new(frame, radii, [0.; 4], None).unwrap();
        let mut mask = RuntimeRoundedMask::default();
        mask.push(clip, [1.; 2], [0; 2]);
        let pieces = mask.split([-60, -60, 60, 60]).into_iter();
        let pieces = pieces.map(|piece| (piece.edges.map(|edge| edge + shift), piece.coverage));
        pieces.collect::<Vec<_>>()
    };
    assert!(pieces(0).iter().any(|(_, coverage)| *coverage < 1.));
    assert_eq!(pieces(50), pieces(0));
}

#[test]
fn empty_clip_never_catches_a_pixel_straddling_its_edge() {
    let pixel = [[19.5, 19.5], [20.5, 20.5]];
    for end in [[20., 60.], [60., 20.], [20., 20.]] {
        assert!(!Rounded::new([20., 20.], end, [[0.; 2]; 4]).touches(pixel));
    }
    assert!(Rounded::new([20., 20.], [21., 21.], [[0.; 2]; 4]).touches(pixel));
}
