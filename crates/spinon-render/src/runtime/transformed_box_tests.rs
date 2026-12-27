use super::*;

const NEAR: f64 = 0.012;

/// 픽셀 하나가 덮인 비율
fn at(pieces: &[RuntimeMaskedRect], [x, y]: [i32; 2]) -> f64 {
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

fn near(actual: f64, expected: f64, name: &str) {
    assert!(
        (actual - expected).abs() < NEAR,
        "{name} {actual} {expected}"
    );
}

/// Chrome 159에서 1px 테두리를 `width`배로 줄여 `from`에 놓고 읽은, 위쪽 변의 두 픽셀이 덮인 비율
#[test]
fn thin_lines_keep_their_middle() {
    let cases = [
        (0.25, 20.0, [0.09, 0.16, 0.0]),
        (0.25, 20.3, [0.02, 0.23, 0.0]),
        (0.25, 20.5, [0.0, 0.22, 0.03]),
        (0.4, 20.3, [0.0, 0.40, 0.0]),
        (0.5, 20.0, [0.13, 0.38, 0.0]),
        (0.7, 20.5, [0.0, 0.45, 0.24]),
        (0.95, 20.3, [0.0, 0.69, 0.26]),
        (1.0, 20.0, [0.0, 1.0, 0.0]),
        (2.5, 20.0, [0.0, 1.0, 1.0]),
    ];
    for (width, from, expected) in cases {
        let outer = [from, from, from + 40.0 * width, from + 40.0 * width];
        let pieces = RuntimeScreenMask::default().stroke(outer, width);
        for (row, expected) in (19..22).zip(expected) {
            near(
                at(&pieces, [24, row]),
                expected,
                &format!("{width} {from} {row}"),
            );
        }
    }
}

/// Chrome 159에서 두께가 3px인 테두리를 소수 자리에 놓고 읽은 바깥 귀퉁이와 안쪽 귀퉁이
#[test]
fn line_corners_take_the_nearer_edge() {
    let cases = [
        ([0.1, 0.4], [0.60, 0.06, 0.40, 0.90]),
        ([0.25, 0.25], [0.75, 0.15, 0.25, 0.75]),
        ([0.4, 0.6], [0.40, 0.40, 0.60, 0.60]),
        ([0.75, 0.6], [0.21, 0.60, 0.75, 0.40]),
        ([0.9, 0.9], [0.0, 0.90, 0.90, 0.10]),
    ];
    for ([x, y], expected) in cases {
        let outer = [20.0 + x, 20.0 + y, 46.0 + x, 46.0 + y];
        let pieces = RuntimeScreenMask::default().stroke(outer, 3.0);
        let points = [[20, 20], [46, 46], [23, 23], [43, 43]];
        for (point, expected) in points.into_iter().zip(expected) {
            near(at(&pieces, point), expected, &format!("{x} {y} {point:?}"));
        }
    }
    // 변마다 두께가 다르면 안쪽 귀퉁이가 넓이를 따른다.
    let uneven =
        RuntimeScreenMask::default().ring([20.4, 20.4, 47.4, 46.4], [24.4, 23.4, 44.4, 43.4]);
    near(at(&uneven, [24, 23]), 0.64, "두께가 다른 테두리");
}

/// Chrome 159에서 높이가 1픽셀보다 작은 사각형을 읽은 비율
#[test]
fn slivers_multiply_both_edges() {
    let cases = [
        (20.0, 20.25, 0.25),
        (20.3, 20.55, 0.385),
        (20.5, 20.9, 0.45),
        (20.3, 21.0, 0.70),
    ];
    for (from, to, expected) in cases {
        let pieces = covered_pieces([10.0, from, 30.0, to]);
        near(at(&pieces, [15, 20]), expected, &format!("{from} {to}"));
    }
}

/// 두 줄 테두리는 줄마다 이음매 없이 칠한다.
#[test]
fn double_lines_are_two_rings() {
    let color = RuntimeSrgbColor::new(0.0, 0.0, 0.0, 1.0).unwrap();
    let side = crate::RuntimeBorderSide::new(9.0, crate::RuntimePaint::Color(color)).unwrap();
    let side = side.with_style(RuntimeBorderStyle::Double);
    let border = RuntimeBorder::new(side, side, side, side);
    let map = RuntimePixelMap::moved([0.4, 0.4]);
    let mask = RuntimeScreenMask::default();
    let [_, line] = map.box_pieces(
        None,
        border,
        RuntimeCornerRadii::default(),
        [20, 20, 58, 58],
        [1.0; 2],
        &mask,
    );
    let covered = |[x, y]: [i32; 2]| -> f64 {
        let holds = |piece: &&RuntimePixelRect| {
            let [left, top, right, bottom] = piece.edges;
            (left..right).contains(&x) && (top..bottom).contains(&y)
        };
        let found = line.iter().filter(holds);
        found.map(|piece| f64::from(piece.color.alpha())).sum()
    };
    // 바깥 줄, 사이, 안쪽 줄, 안쪽
    for (point, expected) in [
        ([20, 20], 0.60),
        ([24, 24], 0.0),
        ([26, 26], 0.60),
        ([29, 29], 0.40),
    ] {
        near(covered(point), expected, &format!("{point:?}"));
    }
}

/// 크기를 바꾸는 상자는 원점의 소수를 버리고, 옮기기만 하는 상자는 자손에게 잇는다.
#[test]
fn only_translated_boxes_hand_down_their_fraction() {
    let place = |scale: f64, is_own: bool| {
        let moved = RuntimeTransformedBox::new(
            None,
            CssClip::unconstrained(),
            [10.3, 0.0],
            [scale, 0.0, 0.0, scale],
            [4.0, 0.0],
        );
        let moved = moved.unwrap();
        let moved = if is_own {
            moved.with_own_layer()
        } else {
            moved
        };
        let (map, rest) = moved.pixel_map([0.0; 2], 1.0);
        // 상자의 왼쪽 변에서 3.3px 떨어진 자손
        let child = f64::from(snap_to_pixel(10.3 + f64::from(3.3_f32) + rest[0]));
        map.point([child, 0.0])[0]
    };
    assert_eq!(place(1.0, false), 18.0);
    assert_eq!(place(1.0, true), 17.0);
    assert!((place(2.0, false) - 20.0).abs() < 1e-9);
    let endless = [f64::INFINITY, 0.0, 0.0, 1.0];
    assert!(
        RuntimeTransformedBox::new(None, CssClip::unconstrained(), [0.0; 2], endless, [0.0; 2])
            .is_err()
    );
}

#[test]
fn points_go_back_to_where_they_came_from() {
    let map = RuntimePixelMap::moved([3.25, -4.5])
        .after(RuntimePixelMap::new([1.5, 0.0, 0.0, 1.5], [2.0, 1.0]));
    let back = map.inverse_point(map.point([7.0, 9.0])).unwrap();
    assert!((back[0] - 7.0).abs() < 1e-9 && (back[1] - 9.0).abs() < 1e-9);
    assert_eq!(map.whole_shift(), None);
    assert_eq!(
        RuntimePixelMap::moved([3.0, -4.0]).whole_shift(),
        Some([3, -4])
    );
    let snapped = map.snapped_at([1.0, 1.0]).point([1.0, 1.0]);
    assert_eq!(snapped, [7.0, -2.0]);
    let flat = RuntimePixelMap::new([0.0; 4], [5.0; 2]);
    assert_eq!(flat.inverse_point([5.0; 2]), None);
}

/// 불투명한 테두리가 두른 둥근 상자의 배경은 테두리의 가운데까지만 칠한다. 덜 덮은 바깥쪽 픽셀에 배경이 비치지 않는다.
#[test]
fn rounded_backgrounds_stay_under_their_border() {
    let color = |alpha: f32| RuntimeSrgbColor::new(0.0, 0.0, 0.0, alpha).unwrap();
    let reach = |alpha: f32| {
        let side = crate::RuntimeBorderSide::new(4.0, crate::RuntimePaint::Color(color(alpha)));
        let side = side.unwrap();
        let map = RuntimePixelMap::moved([0.5, 0.0]);
        let [background, _] = map.box_pieces(
            Some(color(1.0)),
            RuntimeBorder::new(side, side, side, side),
            RuntimeCornerRadii::new([[8.0; 2]; 4]).unwrap(),
            [20, 20, 60, 60],
            [1.0; 2],
            &RuntimeScreenMask::default(),
        );
        let row = background
            .iter()
            .filter(|piece| (piece.edges[1]..piece.edges[3]).contains(&40));
        row.map(|piece| piece.edges[0]).min()
    };
    assert_eq!(reach(1.0), Some(22));
    assert_eq!(reach(0.5), Some(20));
}
