use std::collections::BTreeMap;

use spinon_core::{EnvironmentRevision, HostDocument, NodeId, StyleRevision};

use super::{CssAxisClip, Query};
use crate::CssSize;
use crate::runtime::{
    CssClip, CssRect, RuntimeCornerRadii, RuntimeMover, RuntimePage, RuntimePaint,
    RuntimePaintCommand, RuntimeRenderBox, RuntimeRenderKey, RuntimeRenderSnapshot,
    RuntimeRenderText, RuntimeRoundedClip, RuntimeScrollBoxes, RuntimeSrgbColor, RuntimeStickyBox,
};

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

/// 둥근 상자와 잘린 상자, 글을 `by`만큼 옮긴 자리에 놓은 장면입니다.
fn scene(by: [f32; 2], boxes: RuntimeScrollBoxes) -> RuntimeRenderSnapshot {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = |id| NodeId::new(id).unwrap();
    let size = |x, y, width, height| CssRect::new(x, y, width, height).unwrap();
    let rect = |x: f32, y: f32, width, height| size(x + by[0], y + by[1], width, height);
    let radii = |radius: f32| RuntimeCornerRadii::new([[radius; 2]; 4]).unwrap();
    let item = |id, area, order| RuntimeRenderBox::new(node(id), area, RuntimePaint::None, order);
    let clip = CssAxisClip::new(21.3 + by[1], 25.9 + by[1]).unwrap();
    let inside = (boxes != RuntimeScrollBoxes::default()).then_some(0);
    let round = RuntimeRoundedClip::new(rect(40.0, 4.0, 18.0, 12.4), radii(6.0), [0.0; 4], None);
    let text = RuntimeRenderText::new(
        node(3),
        key,
        5.0 + by[0],
        30.0 + by[1],
        2.5,
        RuntimeSrgbColor::new(0.0, 0.0, 0.0, 1.0).unwrap(),
        CssClip::unconstrained(),
        Vec::new(),
    );
    let page = RuntimePage::new([80.0, 60.0], [true; 2], [].into()).unwrap();
    RuntimeRenderSnapshot::new(
        key,
        CssSize::new(80.0, 60.0).unwrap(),
        vec![
            item(1, rect(4.2, 3.1, 30.0, 14.3), 0).with_corner_radii(radii(5.0)),
            item(2, rect(4.2, 19.0, 30.0, 9.6), 1).with_clip(CssClip::unconstrained().with_y(clip)),
            item(3, rect(5.0, 30.0, 0.0, 0.0), 2),
            item(4, rect(38.0, 2.0, 25.0, 20.0), 3).with_rounded_clip(Some(0)),
        ],
    )
    .unwrap()
    .with_rounded_clips(vec![round.unwrap().with_scroll_box(inside)])
    .unwrap()
    .with_page(page.with_scroll_boxes(boxes))
    .with_page_scale_transform(2.5, 1.0)
    .unwrap()
    .with_texts_and_paint_commands(
        vec![
            text.unwrap()
                .with_hit_areas(vec![(size(1.1, 0.7, 24.0, 8.2), node(3))]),
        ],
        vec![
            RuntimePaintCommand::DrawBox { index: 0 },
            RuntimePaintCommand::DrawBox { index: 1 },
            RuntimePaintCommand::DrawBox { index: 2 },
            RuntimePaintCommand::DrawText { index: 0 },
            RuntimePaintCommand::DrawBox { index: 3 },
        ],
    )
    .unwrap()
}

/// 소수 자리에 붙은 상자도 처음부터 그 자리에 놓은 상자와 같은 곳에서 입력을 받는다.
#[test]
fn sticky_boxes_receive_input_where_they_stick() {
    let targets = |scene: &RuntimeRenderSnapshot| {
        let points = (0..240).flat_map(|y| (0..320).map(move |x| [x, y]));
        let points = points.map(|at| at.map(|at| at as f32 / 4.0));
        let hits = points.map(|[x, y]| Some(scene.hit_test_css_point(x, y)?.node_id().get()));
        hits.collect::<Vec<_>>()
    };
    let far = 9_999.0;
    let first = targets(&scene([0.0; 2], RuntimeScrollBoxes::default()));
    for by in [[0.0, 4.0], [3.3, 5.5], [0.3, 0.7]] {
        let sticky = RuntimeStickyBox::new(
            None,
            CssClip::unconstrained(),
            [0.0, 0.0, 1.0, 1.0],
            [-far, -far, far, far],
            [Some(by[0]), Some(by[1]), None, None],
        );
        let inside: BTreeMap<_, _> = (1..5).map(|id| (NodeId::new(id).unwrap(), 0)).collect();
        let movers = vec![RuntimeMover::Sticky(sticky.unwrap())];
        let boxes = RuntimeScrollBoxes::new(movers, inside.clone(), inside).unwrap();
        let shown = targets(&scene([0.0; 2], boxes));
        let expected = targets(&scene(by, RuntimeScrollBoxes::default()));
        let wrong = shown.iter().zip(&expected).filter(|(a, b)| a != b).count();
        assert_eq!(wrong, 0, "{by:?}");
        assert_ne!(shown, first, "{by:?}");
        for id in 1..5 {
            assert!(shown.contains(&Some(id)), "{id}");
        }
    }
}
