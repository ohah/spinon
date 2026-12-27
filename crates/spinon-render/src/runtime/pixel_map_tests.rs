use super::*;

fn near(actual: [f64; 2], expected: [f64; 2]) {
    let is_near = actual
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(is_near, "{actual:?} {expected:?}");
}

fn turned(degrees: f64, shift: [f64; 2]) -> RuntimePixelMap {
    let (sin, cos) = degrees.to_radians().sin_cos();
    RuntimePixelMap::new([cos, sin, -sin, cos], shift)
}

#[test]
fn maps_are_applied_from_the_inside_out() {
    let skewed = RuntimePixelMap::new([1.0, 0.2, 0.5, 2.0], [3.0, -1.0]);
    let map = turned(30.0, [7.0, 2.0]).after(skewed);
    let point = [4.0, 5.0];
    near(
        map.point(point),
        turned(30.0, [7.0, 2.0]).point(skewed.point(point)),
    );
    near(map.inverse_point(map.point(point)).unwrap(), point);
}

/// 돌렸다가 되돌리거나 두 번 뒤집은 변환은 오차 없이 옮기기만 하는 변환이 된다.
#[test]
fn undone_turns_only_move() {
    let map = turned(40.0, [3.0, 0.0]).after(turned(-40.0, [0.0; 2]));
    assert!(map.only_moves() && map.is_upright());
    assert_eq!(map.whole_shift(), Some([3, 0]));
    let flipped = RuntimePixelMap::new([-1.0, 0.0, 0.0, 1.0], [0.0; 2]);
    assert!(!flipped.is_upright() && flipped.keeps_axes());
    assert!(flipped.after(flipped).only_moves());
}

#[test]
fn only_right_angles_keep_the_axes() {
    let quarter = RuntimePixelMap::new([0.0, 1.0, -1.0, 0.0], [0.0; 2]);
    assert!(quarter.keeps_axes() && !quarter.is_upright());
    assert!(!turned(30.0, [0.0; 2]).keeps_axes());
    // 세로로 놓인 글줄에서는 글줄을 따라 간 자리가 화면의 가로 픽셀이 아니라 세로 픽셀에 맞는다.
    let map = quarter.then_moved([0.0, 0.3]);
    assert!((map.snapped_column([10.4, 3.0]) - 10.7).abs() < 1e-9);
}

#[test]
fn edges_hold_every_corner() {
    let edges = turned(90.0, [10.0, 0.0]).edges([0.0, 0.0, 4.0, 2.0]);
    let expected = [8.0, 0.0, 10.0, 4.0];
    let is_near = edges
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(is_near, "{edges:?}");
}

/// 크기는 글꼴의 크기에 넣고, 윤곽선에는 넓이를 바꾸지 않는 행렬만 곱한다.
#[test]
fn glyphs_are_turned_after_they_are_sized() {
    let map = RuntimePixelMap::new([0.0, 2.0, -2.0, 0.0], [0.0; 2]);
    assert_eq!(map.scale(), 2.0);
    assert_eq!(map.glyph_turn(), Some([0.0, 1.0, -1.0, 0.0]));
    assert_eq!(
        RuntimePixelMap::scaled_at([0.0; 2], 2.0, [0.0; 2]).glyph_turn(),
        None
    );
    let flat = RuntimePixelMap::new([1.0, 0.0, 0.0, 0.0], [0.0; 2]);
    assert!(flat.back().is_none() && flat.glyph_turn().is_none());
}
