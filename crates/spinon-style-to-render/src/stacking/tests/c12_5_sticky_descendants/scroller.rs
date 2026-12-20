use super::*;

const SCROLLER: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-scroller.json");

fn scrolling_child(overflow: &str) -> (RuntimeInputs, Vec<NodeId>) {
    input(&[
        (0, "background-color:#000"),
        (9, "width:130px;height:80px;overflow:clip"),
        (
            10,
            &format!(
                "width:144px;height:50px;overflow:{overflow};border:2px solid #773399;padding:4px"
            ),
        ),
        (11, "left:18px;top:14px;width:176px;height:86px"),
        (12, "width:120px;height:14px"),
    ])
}

#[test]
fn scrolling_child_moves_only_its_content_and_preserves_both_clips() {
    for overflow in ["auto", "scroll"] {
        let (tree, nodes) = scrolling_child(overflow);
        let scene = render(&tree).unwrap();
        let child = scene
            .scroll_containers()
            .iter()
            .find(|s| s.owner() == nodes[10])
            .unwrap();
        let port = child.scrollport_css_px();
        assert_eq!(
            [port.x(), port.y(), port.width(), port.height()],
            [36., 120., 140., 46.]
        );
        assert_eq!(
            [child.max_offset_x_css_px(), child.max_offset_y_css_px()],
            [58., 58.]
        );
        let moved = scene
            .with_scroll_offsets(
                scene.key().scroll_state_revision(),
                &[(nodes[5], 0., 96.), (nodes[10], 82., 60.)],
            )
            .unwrap();
        let grandchild = moved
            .boxes()
            .iter()
            .find(|b| b.node_id() == nodes[11])
            .unwrap();
        let rect = grandchild.frame_css_px();
        assert_eq!([rect.x(), rect.y()], [0., 52.]);
        for (x, y, visible) in [
            (35., 120., false),
            (36., 92., true),
            (163., 137., true),
            (164., 120., false),
            (52., 91., false),
            (52., 138., false),
        ] {
            assert_eq!(grandchild.clip_css_px().contains(x, y), visible);
            assert_eq!(
                moved.hit_test_css_point(x, y).unwrap().node_id() == nodes[11],
                visible
            );
        }
        compare_scene(SCROLLER, (tree, nodes), &NAMES, (23, 24, 7), 138.);
    }
}

#[test]
fn static_content_cannot_claim_the_moving_scrollport_border() {
    let (tree, nodes) = input(&[
        (9, "width:130px;height:80px;overflow:clip"),
        (
            10,
            "width:144px;height:50px;overflow:auto;border:2px solid #773399;padding:4px",
        ),
        (11, "position:static;width:176px;height:86px"),
    ]);
    let scene = render(&tree).unwrap();
    let moved = scene
        .with_scroll_offsets(
            scene.key().scroll_state_revision(),
            &[(nodes[5], 0., 96.), (nodes[10], 36., 10.)],
        )
        .unwrap();
    for (x, y, target) in [
        (35., 101., 10),
        (36., 101., 11),
        (52., 91., 10),
        (52., 92., 11),
        (52., 137., 11),
        (52., 138., 10),
    ] {
        assert_eq!(
            moved.hit_test_css_point(x, y).unwrap().node_id(),
            nodes[target]
        );
    }
}

#[test]
fn sticky_inside_a_moving_scrollport_is_not_a_same_owner_constraint() {
    let (tree, nodes) = input(&[
        (9, "height:80px"),
        (10, "height:50px;overflow:auto"),
        (11, "position:sticky;left:auto;top:4px;height:18px"),
    ]);
    assert!(
        matches!(render(&tree), Err(StyleRenderError::UnsupportedComputedValue { node,property:"nearest scroll owner",.. }) if node==nodes[11])
    );
}
