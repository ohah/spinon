use super::{CssAxisClip, Query};

fn hits(point: f32, [start, length]: [f32; 2], clip: Option<CssAxisClip>, scale: f64) -> bool {
    Query::new([point, 0.], scale).intersects(0, start, length, clip)
}

#[test]
fn empty_or_disjoint_visible_ranges_cannot_receive_input() {
    let hit = |area, clip| hits(5., area, clip, 1.);
    let axis = |a, b| Some(CssAxisClip::new(a, b).unwrap());
    assert!(!hit([5.5, 0.], None));
    assert!(!hit([5.0, 1.], axis(5.25, 5.25)));
    assert!(!hit([5.0, 0.25], axis(5.5, 6.)));
    assert!(!hit([5.0, 0.5], axis(5.5, 6.)));
    assert!(hit([5.0, 0.75], axis(5.5, 6.)));
}

#[test]
fn touching_edges_and_the_next_layout_unit_are_distinct() {
    let hit = |point| hits(point, [31., 1.], None, 1.);
    assert!(!hit(30.));
    assert!(!hit(30. + 1. / 128.));
    assert!(hit(30. + 1. / 64.));
    assert!(hit(31. + 63. / 64.));
    assert!(!hit(32.));
    assert!(hits(16_777_216., [16_777_216., 2.], None, 1.));
}

#[test]
fn query_is_one_device_pixel_wide_on_a_scaled_page() {
    // 배율이 3이면 1픽셀은 1/3 CSS px이다. 상자의 왼쪽 1/3px부터 입력을 받는다.
    let hit = |point| hits(point, [31., 1.], None, 3.);
    assert!(!hit(30.5));
    assert!(!hit(30.66));
    assert!(hit(30.68));
    assert!(hit(31.99));
    assert!(!hit(32.));
}
