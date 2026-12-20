use super::{CssAxisClip, hit_origin, intersects};

#[test]
fn empty_or_disjoint_visible_ranges_cannot_receive_input() {
    let q = hit_origin(5.0);
    let axis = |a, b| Some(CssAxisClip::new(a, b).unwrap());
    assert!(!intersects(q, 5.5, 0., None));
    assert!(!intersects(q, 5.0, 1., axis(5.25, 5.25)));
    assert!(!intersects(q, 5.0, 0.25, axis(5.5, 6.)));
    assert!(!intersects(q, 5.0, 0.5, axis(5.5, 6.)));
    assert!(intersects(q, 5.0, 0.75, axis(5.5, 6.)));
}

#[test]
fn touching_edges_and_the_next_layout_unit_are_distinct() {
    let hit = |q| intersects(hit_origin(q), 31., 1., None);
    assert!(!hit(30.));
    assert!(!hit(30. + 1. / 128.));
    assert!(hit(30. + 1. / 64.));
    assert!(hit(31. + 63. / 64.));
    assert!(!hit(32.));
    assert!(intersects(hit_origin(16_777_216.), 16_777_216., 2., None));
}
