use super::{
    CssRect, NodeId, RuntimeRenderBox, RuntimeRenderError, RuntimeScrollContainer,
    RuntimeScrollRenderMetadata,
};
use crate::runtime::scroll::apply_scroll_state;
use crate::{CssClip, RuntimePaint, RuntimeScrollClipLayer, RuntimeStickyConstraint};

fn id(value: u64) -> NodeId {
    NodeId::new(value).unwrap()
}

fn metadata(owners: Vec<NodeId>) -> RuntimeScrollRenderMetadata {
    RuntimeScrollRenderMetadata::new(CssRect::new(0., 40., 12., 10.).unwrap(), owners, Vec::new())
}

fn root() -> RuntimeScrollRenderMetadata {
    metadata(vec![id(1)]).with_sticky_constraint(
        RuntimeStickyConstraint::new(
            id(1),
            CssRect::new(0., 40., 60., 160.).unwrap(),
            vec![id(1)],
            0.,
            0.,
            0.,
            5.,
        )
        .unwrap(),
    )
}

fn project(
    items: &[RuntimeScrollRenderMetadata],
) -> Result<Vec<RuntimeRenderBox>, RuntimeRenderError> {
    let boxes: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(i, m)| {
            RuntimeRenderBox::new(
                id(2 + i as u64),
                m.base_frame_css_px(),
                RuntimePaint::None,
                i as u32,
            )
        })
        .collect();
    let owner = RuntimeScrollContainer::new(
        id(1),
        CssRect::new(0., 0., 60., 60.).unwrap(),
        60.,
        200.,
        0.,
        50.,
    )
    .unwrap();
    apply_scroll_state(&boxes, &[owner], items)
}

#[test]
fn a_descendant_painted_first_and_an_unrelated_sibling_move_independently() {
    let boxes = project(&[
        metadata(vec![id(1)]).with_sticky_ancestor(id(3)),
        root(),
        metadata(vec![id(1)]),
    ])
    .unwrap();
    assert_eq!(
        boxes
            .iter()
            .map(|b| b.frame_css_px().y())
            .collect::<Vec<_>>(),
        [5., 5., -10.]
    );
}

#[test]
fn rejects_missing_duplicate_self_referential_or_cross_owner_motion() {
    let child = metadata(vec![id(1)]).with_sticky_ancestor(id(2));
    for entries in [
        vec![child.clone()],
        vec![
            root().with_sticky_ancestor(id(3)),
            root().with_sticky_ancestor(id(2)),
        ],
        vec![root().with_sticky_ancestor(id(3))],
        vec![root().with_sticky_ancestor(id(2))],
        vec![root(), metadata(vec![id(1)]).with_sticky_ancestor(id(4))],
        vec![root(), metadata(vec![]).with_sticky_ancestor(id(2))],
    ] {
        assert_eq!(
            project(&entries).unwrap_err(),
            RuntimeRenderError::InvalidScrollState
        );
    }
}

#[test]
fn moving_clip_needs_a_descendant_with_identical_scroll_ancestry() {
    for owners in [vec![], vec![id(1)]] {
        let layer = RuntimeScrollClipLayer::new(
            CssClip::unconstrained(),
            CssClip::unconstrained(),
            owners.clone(),
        )
        .with_sticky_motion(id(2));
        let item = RuntimeScrollRenderMetadata::new(
            CssRect::new(0., 40., 12., 10.).unwrap(),
            vec![id(1)],
            vec![layer],
        );
        assert_eq!(
            project(&[root(), item.clone()]).unwrap_err(),
            RuntimeRenderError::InvalidScrollState
        );
        let result = project(&[root(), item.with_sticky_ancestor(id(2))]);
        assert_eq!(result.is_ok(), !owners.is_empty());
    }
}

#[test]
fn independent_scrollports_support_interleaved_paint_and_reject_ambiguous_roots() {
    let owner = |node, offset| {
        RuntimeScrollContainer::new(
            id(node),
            CssRect::new(0., 0., 60., 60.).unwrap(),
            60.,
            200.,
            0.,
            offset,
        )
        .unwrap()
    };
    let containers = [owner(1, 50.), owner(7, 20.)];
    let second = metadata(vec![id(7)]).with_sticky_constraint(
        RuntimeStickyConstraint::new(
            id(7),
            CssRect::new(0., 40., 60., 160.).unwrap(),
            vec![id(7)],
            0.,
            0.,
            0.,
            9.,
        )
        .unwrap(),
    );
    let mut items = [
        metadata(vec![id(7)]).with_sticky_ancestor(id(5)),
        root(),
        metadata(vec![id(1)]).with_sticky_ancestor(id(3)),
        second,
    ];
    let mut boxes: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(i, m)| {
            RuntimeRenderBox::new(
                id(2 + i as u64),
                m.base_frame_css_px(),
                RuntimePaint::None,
                i as u32,
            )
        })
        .collect();
    let frames = apply_scroll_state(&boxes, &containers, &items).unwrap();
    assert_eq!(
        frames
            .iter()
            .map(|b| b.frame_css_px().y())
            .collect::<Vec<_>>(),
        [20., 5., 5., 20.]
    );
    let invalid = |b: &[RuntimeRenderBox], m: &[RuntimeScrollRenderMetadata]| {
        assert_eq!(
            apply_scroll_state(b, &containers, m).unwrap_err(),
            RuntimeRenderError::InvalidScrollState
        );
    };
    invalid(&boxes, &items[..3]);
    let saved = items[3].clone();
    items[3] = saved.clone().with_sticky_ancestor(id(3));
    invalid(&boxes, &items);
    items[3] = saved;
    items[0] = metadata(vec![id(7)]).with_sticky_ancestor(id(3));
    invalid(&boxes, &items);
    items[0] = metadata(vec![id(7)]).with_sticky_ancestor(id(5));
    boxes[3] = boxes[1];
    invalid(&boxes, &items);
}

#[test]
fn left_constraint_uses_width_and_rejects_corrupt_edges_and_vertical_only_scroll() {
    let make = |w, h, insets, padding, distance| {
        RuntimeStickyConstraint::for_edge(
            id(1),
            CssRect::new(0., 0., w, h).unwrap(),
            vec![id(1)],
            crate::RuntimeStickyEdge::Left,
            insets,
            padding,
            distance,
        )
    };
    let negative = make(60., 10., [12., 14.], 6., -8.).unwrap();
    assert_eq!(
        negative.edge_css_px(crate::RuntimeStickyEdge::Left),
        Some((6., -8.))
    );
    let valid = make(60., 10., [12., 14.], 6., 8.).unwrap();
    let item = metadata(vec![id(1)]).with_sticky_constraint(valid);
    assert_eq!(
        project(&[item]).unwrap_err(),
        RuntimeRenderError::InvalidScrollState
    );
    for (insets, padding, distance) in [
        ([12., 14.], 6., 8.),
        ([0., -1.], 6., 8.),
        ([f32::NAN, 0.], 6., 8.),
        ([0., 0.], f32::INFINITY, 0.),
        ([0., 0.], -1., 0.),
        ([0., 0.], 0., f32::NEG_INFINITY),
        ([0., 0.], 0., f32::INFINITY),
        ([0., 0.], 0., f32::NAN),
        ([f32::MAX, f32::MAX], 0., 0.),
    ] {
        assert_eq!(
            make(26., 100., insets, padding, distance).unwrap_err(),
            RuntimeRenderError::InvalidScrollState
        );
    }
}

#[test]
fn deep_reverse_paint_order_does_not_reapply_ancestor_deltas() {
    let mut items = Vec::new();
    for i in 2..1026 {
        items.push(root().with_sticky_ancestor(id(i + 1)));
    }
    items.push(root());
    let boxes = project(&items).unwrap();
    assert!(boxes.iter().all(|item| item.frame_css_px().y() == 5.));
}

#[test]
fn nested_clip_rejects_unrelated_or_reversed_owners() {
    let layer = |owner| {
        RuntimeScrollClipLayer::new(
            CssClip::unconstrained(),
            CssClip::unconstrained(),
            vec![id(1)],
        )
        .with_sticky_motion(id(owner))
    };
    for (owners, valid) in [
        ([3, 2], true),
        ([3, 3], true),
        ([2, 3], false),
        ([3, 4], false),
        ([3, 7], false),
    ] {
        let child = RuntimeScrollRenderMetadata::new(
            CssRect::new(0., 40., 12., 10.).unwrap(),
            vec![id(1)],
            owners.map(layer).to_vec(),
        )
        .with_sticky_ancestor(id(3));
        let result = project(&[root(), root().with_sticky_ancestor(id(2)), root(), child]);
        if valid {
            assert!(result.is_ok());
        } else {
            assert_eq!(result.unwrap_err(), RuntimeRenderError::InvalidScrollState);
        }
    }
}

#[test]
fn scrollport_motion_requires_the_right_box_branch_and_clip_chain() {
    let container = |node, y| {
        RuntimeScrollContainer::new(
            id(node),
            CssRect::new(0., 0., 60., 60.).unwrap(),
            60.,
            200.,
            0.,
            y,
        )
        .unwrap()
    };
    let containers = [container(1, 50.), container(3, 4.), container(4, 6.)];
    let layer = |node, ancestors| {
        RuntimeScrollClipLayer::new(
            CssClip::unconstrained(),
            CssClip::unconstrained(),
            ancestors,
        )
        .with_sticky_motion(id(2))
        .with_sticky_scrollport(id(node))
    };
    let outer = layer(3, vec![id(1)]);
    let inner = layer(4, vec![id(3), id(1)]);
    let content = |owners, clips| {
        RuntimeScrollRenderMetadata::new(CssRect::new(0., 40., 12., 10.).unwrap(), owners, clips)
            .with_sticky_ancestor(id(2))
    };
    let valid = content(
        vec![id(4), id(3), id(1)],
        vec![inner.clone(), outer.clone()],
    );
    let run = |first, second, child, scrollports: &[RuntimeScrollContainer]| {
        let items = [root(), first, second, child, root()];
        let boxes = items
            .iter()
            .enumerate()
            .map(|(i, m)| {
                RuntimeRenderBox::new(
                    id(i as u64 + 2),
                    m.base_frame_css_px(),
                    RuntimePaint::None,
                    i as u32,
                )
            })
            .collect::<Vec<_>>();
        apply_scroll_state(&boxes, scrollports, &items)
    };
    let first = metadata(vec![id(1)]).with_sticky_ancestor(id(2));
    let second = content(vec![id(3), id(1)], vec![outer.clone()]);
    let boxes = run(first.clone(), second.clone(), valid.clone(), &containers).unwrap();
    assert_eq!(
        boxes
            .iter()
            .map(|b| b.frame_css_px().y())
            .collect::<Vec<_>>(),
        [5., 5., 1., -5., 5.]
    );
    let wrong_branch = first.clone().with_sticky_ancestor(id(6));
    let owners = vec![id(4), id(3), id(1)];
    for (a, b, c, ports) in [
        (wrong_branch, second.clone(), valid.clone(), &containers[..]),
        (
            first.clone(),
            second.clone(),
            valid.clone(),
            &containers[..2],
        ),
        (
            first.clone(),
            second.clone(),
            content(owners.clone(), vec![inner.clone()]),
            &containers,
        ),
        (
            first.clone(),
            second.clone(),
            content(owners.clone(), vec![outer.clone(), inner.clone()]),
            &containers,
        ),
        (
            first.clone(),
            second.clone(),
            content(
                owners.clone(),
                vec![inner.clone().with_sticky_motion(id(6)), outer.clone()],
            ),
            &containers,
        ),
        (
            first.clone(),
            second.clone(),
            content(owners, vec![layer(4, vec![id(1)]), outer.clone()]),
            &containers,
        ),
        (
            first,
            second,
            content(vec![id(4), id(1)], vec![inner, outer]),
            &containers,
        ),
    ] {
        assert_eq!(
            run(a, b, c, ports).unwrap_err(),
            RuntimeRenderError::InvalidScrollState
        );
    }
}

// 2번 고정 블록 안의 3번 영역에 4번과 5번을 고정합니다. 6번은 외부 형제입니다.
#[test]
fn moving_port_keeps_its_own_origin_even_when_both_descendants_are_pinned() {
    let port = CssRect::new(0., 40., 60., 40.).unwrap();
    let containers = [
        RuntimeScrollContainer::new(
            id(1),
            CssRect::new(0., 0., 60., 60.).unwrap(),
            60.,
            200.,
            0.,
            50.,
        )
        .unwrap(),
        RuntimeScrollContainer::new(id(3), port, 60., 140., 0., 40.).unwrap(),
    ];
    let layer = RuntimeScrollClipLayer::new(
        CssClip::unconstrained(),
        CssClip::unconstrained(),
        vec![id(1)],
    )
    .with_sticky_motion(id(2))
    .with_sticky_scrollport(id(3));
    let make = |frame: CssRect, ancestor, parent, owners, inset| {
        RuntimeScrollRenderMetadata::new(frame, vec![id(3), id(1)], vec![layer.clone()])
            .with_sticky_ancestor(id(ancestor))
            .with_sticky_constraint(
                RuntimeStickyConstraint::new(id(3), parent, owners, 0., 0., 0., inset).unwrap(),
            )
    };
    let first = CssRect::new(0., 40., 40., 24.).unwrap();
    let second = CssRect::new(0., 40., 12., 8.).unwrap();
    let items = [
        root(),
        RuntimeScrollRenderMetadata::new(port, vec![id(1)], vec![]).with_sticky_ancestor(id(2)),
        make(first, 2, port, vec![id(1)], 4.),
        make(second, 4, first, vec![id(3), id(1)], 12.),
        root(),
    ];
    let boxes = items
        .iter()
        .enumerate()
        .map(|(i, m)| {
            RuntimeRenderBox::new(
                id(i as u64 + 2),
                m.base_frame_css_px(),
                RuntimePaint::None,
                i as u32,
            )
        })
        .collect::<Vec<_>>();
    let run =
        |metas: &[RuntimeScrollRenderMetadata]| apply_scroll_state(&boxes, &containers, metas);
    let result = run(&items).unwrap();
    assert_eq!(
        result
            .iter()
            .map(|b| b.frame_css_px().y())
            .collect::<Vec<_>>(),
        [5., 5., 9., 17., 5.]
    );
    for (idx, bad) in [
        (1, items[1].clone().with_sticky_ancestor(id(6))),
        (2, make(first, 2, first, vec![id(1)], 4.)),
        (2, make(first, 6, port, vec![id(1)], 4.)),
        // 중간 고정 블록이 있으므로 영역의 직접 자식이라고 주장할 수 없습니다.
        (3, make(second, 4, port, vec![id(1)], 12.)),
        (
            3,
            RuntimeScrollRenderMetadata::new(second, vec![id(3), id(1)], vec![])
                .with_sticky_ancestor(id(4)),
        ),
    ] {
        let mut changed = items.clone();
        changed[idx] = bad;
        assert_eq!(
            run(&changed),
            Err(RuntimeRenderError::InvalidScrollState),
            "상자 {idx}"
        );
    }
}

#[test]
fn opposite_edges_share_parent_geometry_and_validate_all_axes() {
    use crate::RuntimeStickyEdge::{Bottom, Left, Right, Top};
    let top = root().sticky_constraint().unwrap().clone();
    assert_eq!(top.edge_css_px(Top), Some((0., 5.)));
    assert_eq!(top.edge_css_px(Bottom), None);
    let both = top.clone().with_edge(Bottom, [0., 0.], 3., 0.).unwrap();
    assert_eq!(both.edge_css_px(Bottom), Some((3., 0.)));
    for invalid in [
        top.clone().with_edge(Top, [0., 0.], 0., 0.),
        top.with_edge(Bottom, [2., 0.], 0., 0.),
        both.clone().with_edge(Right, [0., 0.], 0., f32::NAN),
        both.clone().with_edge(Left, [0., 0.], f32::INFINITY, 0.),
    ] {
        assert_eq!(invalid.unwrap_err(), RuntimeRenderError::InvalidScrollState);
    }
    let both_axes = both.clone().with_edge(Left, [1., 2.], 0., 0.).unwrap();
    let plain = metadata(vec![id(1)]);
    let valid = plain.clone().with_sticky_constraint(both);
    let scene = project(std::slice::from_ref(&valid)).unwrap();
    // 세로만 스크롤할 수 있으면 가로 제약을 무시하지 않고 장면을 거부합니다.
    assert_eq!(
        project(&[plain.with_sticky_constraint(both_axes)]).unwrap_err(),
        RuntimeRenderError::InvalidScrollState
    );
    assert_eq!(project(&[valid]).unwrap(), scene);
}
