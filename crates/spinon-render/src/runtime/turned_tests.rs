use super::*;
use crate::{RuntimePixelRect, RuntimeScreenMask, RuntimeSrgbColor};

const EVERYWHERE: [i32; 4] = [-200, -200, 200, 200];

fn turn(degrees: f64) -> RuntimePixelMap {
    let (sin, cos) = degrees.to_radians().sin_cos();
    RuntimePixelMap::new([cos, sin, -sin, cos], [0.0; 2])
}

fn rect(left: f64, top: f64, right: f64, bottom: f64) -> Rounded {
    Rounded::new([left, top], [right, bottom], Default::default())
}

fn share_at(pieces: &[RuntimeMaskedRect], [x, y]: [i32; 2]) -> f64 {
    let holds = |piece: &&RuntimeMaskedRect| {
        let [left, top, right, bottom] = piece.edges;
        (left..right).contains(&x) && (top..bottom).contains(&y)
    };
    pieces
        .iter()
        .filter(holds)
        .map(|piece| f64::from(piece.coverage))
        .sum()
}

fn total(pieces: &[RuntimeMaskedRect]) -> f64 {
    let areas = pieces.iter().map(|piece| {
        let [left, top, right, bottom] = piece.edges;
        f64::from((right - left) * (bottom - top)) * f64::from(piece.coverage)
    });
    areas.sum()
}

/// Chrome에서 40×40 상자를 30도로 돌려 읽은 비율이다. 원점은 상자의 가운데이다.
#[test]
fn edges_are_as_soft_as_in_chrome() {
    let pieces = Turned::new(turn(30.0)).keep(rect(-20.0, -20.0, 20.0, 20.0));
    let pieces = pieces.pieces(None, EVERYWHERE);
    for (at, expected) in [
        ([-8, -28], 0.227),
        ([-8, -27], 0.753),
        ([-7, -27], 0.8),
        ([-6, -27], 0.302),
        ([-9, -26], 0.388),
        ([-8, -26], 1.0),
        ([0, 0], 1.0),
        ([-12, -28], 0.0),
    ] {
        let share = share_at(&pieces, at);
        assert!((share - expected).abs() < 0.04, "{at:?} {share} {expected}");
    }
}

/// 90도의 배수로 돌리거나 뒤집은 상자는 정수 픽셀에 빈틈없이 놓인다.
#[test]
fn right_angles_fill_whole_pixels() {
    for matrix in [
        [0.0, 1.0, -1.0, 0.0],
        [-1.0, 0.0, 0.0, 1.0],
        [-1.0, 0.0, 0.0, -1.0],
    ] {
        let map = RuntimePixelMap::new(matrix, [30.0, 40.0]);
        let pieces = Turned::new(map).keep(rect(2.0, 3.0, 12.0, 9.0));
        let pieces = pieces.pieces(None, EVERYWHERE);
        assert_eq!(pieces.len(), 1, "{matrix:?}");
        assert_eq!(pieces[0].coverage, 1.0);
        assert_eq!(total(&pieces), 60.0);
    }
}

#[test]
fn covered_pixels_add_up_to_the_area() {
    let round = Rounded::new([0.0; 2], [40.0, 30.0], [[8.0; 2]; 4]);
    let corners = 4.0 * (64.0 - std::f64::consts::PI * 16.0);
    for degrees in [1.0, 17.0, 45.0, 80.0, 200.0] {
        let whole = Turned::new(turn(degrees))
            .keep(round)
            .pieces(None, EVERYWHERE);
        assert!(
            (total(&whole) - (1200.0 - corners)).abs() < 3.0,
            "{degrees}"
        );
        // 안쪽을 뺀 고리의 넓이
        let hole = Turned::hole(turn(degrees), rect(5.0, 5.0, 35.0, 25.0), f64::min);
        let ring = Turned::new(turn(degrees)).keep(rect(0.0, 0.0, 40.0, 30.0));
        let ring = ring.pieces(Some((&hole, |covered, hole| covered - hole)), EVERYWHERE);
        assert!(
            (total(&ring) - 600.0).abs() < 3.0,
            "{degrees} {}",
            total(&ring)
        );
    }
}

/// 같은 변환 안에서 두 번 잘라도 가장자리는 한 번만 흐려진다. 다른 변환으로 자르면 비율을 곱한다.
#[test]
fn clips_in_the_same_space_do_not_fade_twice() {
    let map = turn(30.0);
    let shape = rect(-20.0, -20.0, 20.0, 20.0);
    let mut mask = RuntimeScreenMask::default();
    let alone = mask.turned_pieces(map, shape, None);
    mask.keep_shape(shape, map);
    let same = mask.turned_pieces(map, shape, None);
    assert_eq!(total(&alone), total(&same));
    let mut other = RuntimeScreenMask::default();
    other.keep_shape(shape, turn(30.0).then_moved([1e-3, 0.0]));
    let twice = other.turned_pieces(map, shape, None);
    assert!(total(&twice) < total(&alone) - 20.0);
}

/// 맞닿은 조각을 돌려도 사이가 비치지 않고, 색은 덮은 넓이만큼 섞인다.
#[test]
fn neighbours_leave_no_seam() {
    let color = |red: f32, blue: f32| RuntimeSrgbColor::new(red, 0.0, blue, 1.0).unwrap();
    let part = |edges, color| Part::Rect(RuntimePixelRect { edges, color });
    let parts = [
        part([-20, -20, 0, 20], color(1.0, 0.0)),
        part([0, -20, 20, 20], color(0.0, 1.0)),
    ];
    let pieces = gathered(parts.into_iter(), turn(30.0), EVERYWHERE);
    let at = |x: i32, y: i32| {
        let holds = |piece: &&RuntimePixelRect| {
            (piece.edges[0]..piece.edges[2]).contains(&x) && piece.edges[1] == y
        };
        pieces.iter().find(holds).map(|piece| piece.color)
    };
    let mut mixed = 0;
    for (x, y) in (-9..9).flat_map(|y| (-9..9).map(move |x| (x, y))) {
        let color = at(x, y).unwrap();
        assert!(color.alpha() > 0.999, "{x} {y} {color:?}");
        assert!((color.red() + color.blue() - 1.0).abs() < 0.001);
        mixed += usize::from(color.red() > 0.01 && color.blue() > 0.01);
    }
    assert!(mixed > 15, "{mixed}");
}

/// 기울인 상자의 뾰족한 귀퉁이 밖으로는 색이 번지지 않는다.
#[test]
fn sharp_corners_do_not_spill() {
    let map = RuntimePixelMap::new([1.0, 0.0, 1.0, 1.0], [0.0; 2]);
    let pieces = Turned::new(map)
        .keep(rect(0.0, 0.0, 29.7, 20.2))
        .pieces(None, EVERYWHERE);
    // 오른쪽 아래 끝은 (49.9, 20.2)이고 각은 45도이다. 두 변까지의 거리로만 셈하면 끝을 지난 픽셀이 0.11만큼 덮인다.
    assert!(share_at(&pieces, [50, 20]) < 0.02);
    assert!(share_at(&pieces, [49, 19]) > 0.2);
}

#[test]
fn turned_shapes_receive_input_where_they_are_painted() {
    let round = Rounded::new([0.0; 2], [40.0; 2], [[20.0; 2]; 4]);
    let shape = Turned::new(turn(45.0)).keep(round);
    let touches = |x: f64, y: f64| shape.touches([[x, y], [x + 1.0, y + 1.0]]);
    // 가운데는 (0, 28.3)이고 반지름은 20이다.
    assert!(touches(0.0, 28.0) && touches(0.0, 10.0) && touches(-19.0, 28.0));
    assert!(!touches(0.0, 2.0) && !touches(24.0, 28.0) && !touches(-26.0, 28.0));
}
