use spinon_core::{EnvironmentRevision, HostDocument, NodeId, StyleRevision};

use super::*;
use crate::{
    CssSize, RuntimePaint, RuntimePaintCommand, RuntimeRenderBox, RuntimeRenderKey,
    RuntimeRenderSnapshot, RuntimeScrollContainer, RuntimeSrgbColor,
};

const STYLES: [RuntimeBorderStyle; 8] = [
    RuntimeBorderStyle::Solid,
    RuntimeBorderStyle::Double,
    RuntimeBorderStyle::Dashed,
    RuntimeBorderStyle::Dotted,
    RuntimeBorderStyle::Groove,
    RuntimeBorderStyle::Ridge,
    RuntimeBorderStyle::Inset,
    RuntimeBorderStyle::Outset,
];

fn side(width: f32, style: RuntimeBorderStyle) -> RuntimeBorderSide {
    let color = RuntimeSrgbColor::new(0.2, 0.4, 0.6, 1.0).unwrap();
    let side = RuntimeBorderSide::new(width, RuntimePaint::Color(color)).unwrap();
    side.with_style(style)
}

fn outline(areas: &[[f32; 4]], side: RuntimeBorderSide, offset: f32) -> RuntimeOutline {
    let areas = areas.iter();
    let areas = areas.map(|[x, y, w, h]| CssRect::new(*x, *y, *w, *h).unwrap());
    RuntimeOutline::new(NodeId::new(1).unwrap(), areas.collect(), side, offset).unwrap()
}

/// Chrome은 아우트라인을 바깥 상자가 같은 테두리와 똑같이 그린다.
#[test]
fn an_outline_is_painted_like_a_border_around_the_box() {
    for style in STYLES {
        for (offset, width) in [(0, 6), (3, 4), (-7, 9)] {
            for [across, down] in [[8.0, 8.0], [20.0, 8.0], [0.0, 0.0]] {
                let side = side(width as f32, style);
                let radii = |by: f32| {
                    let grow = |radius: f32| if radius > 0.0 { radius + by } else { 0.0 };
                    RuntimeCornerRadii::new([[grow(across), grow(down)]; 4]).unwrap()
                };
                let out = offset + width;
                let outer = [20 - out, 30 - out, 96 + out, 70 + out];
                let border = RuntimeBorder::new(side, side, side, side);
                let expected = match across > 0.0 {
                    true => rounded_pixel_rects(None, border, radii(out as f32), outer, [1.0; 2]),
                    false => border.pixel_rects(outer, [1.0; 2]),
                };
                let outline = outline(&[[20.0, 30.0, 76.0, 40.0]], side, offset as f32);
                let actual = outline.with_corner_radii(radii(0.0)).pixel_rects([1.0; 2]);
                assert!(!actual.is_empty());
                assert_eq!(actual, expected, "{style:?} {offset} {width}");
            }
        }
    }
}

/// 여러 영역을 합친 모양의 가장자리에서 띠의 픽셀을 하나씩 센 것과 같다.
#[test]
fn a_band_follows_the_edge_of_the_joined_areas() {
    let rects = [
        [4, 2, 20, 9],
        [0, 9, 14, 16],
        [18, 14, 30, 24],
        [40, 3, 47, 8],
    ];
    let joined = |x: i32, y: i32| {
        let mut rects = rects.iter();
        rects.any(|[left, top, right, bottom]| {
            (*left..*right).contains(&x) && (*top..*bottom).contains(&y)
        })
    };
    let is_deep = |x: i32, y: i32, depth: i32| {
        let mut around =
            (y - depth..=y + depth).flat_map(|y| (x - depth..=x + depth).map(move |x| (x, y)));
        around.all(|(x, y)| joined(x, y))
    };
    for [from, to] in [[0, 1], [0, 2], [1, 3], [2, 4], [0, 8]] {
        let band = band_inside(&rects, [from, to]);
        for (x, y) in (0..26).flat_map(|y| (-2..50).map(move |x| (x, y))) {
            let covered = band.iter().filter(|[left, top, right, bottom]| {
                (*left..*right).contains(&x) && (*top..*bottom).contains(&y)
            });
            let expected = is_deep(x, y, from) && !is_deep(x, y, to);
            assert_eq!(
                covered.count(),
                usize::from(expected),
                "{from} {to} {x},{y}"
            );
        }
    }
}

#[test]
fn an_outline_needs_an_area_and_a_finite_offset() {
    let node = NodeId::new(1).unwrap();
    let side = side(1.0, RuntimeBorderStyle::Solid);
    let area = CssRect::new(0.0, 0.0, 1.0, 1.0).unwrap();
    assert!(RuntimeOutline::new(node, vec![area], side, -2.0).is_ok());
    for (areas, offset) in [(vec![], 0.0), (vec![area], f32::NAN)] {
        assert_eq!(
            RuntimeOutline::new(node, areas, side, offset),
            Err(RuntimeRenderError::InvalidOutline)
        );
    }
}

fn scene(scrolls: bool) -> RuntimeRenderSnapshot {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = NodeId::new(1).unwrap();
    let frame = CssRect::new(0.0, 0.0, 20.0, 20.0).unwrap();
    let container = RuntimeScrollContainer::new(node, frame, 40.0, 20.0, 0.0, 0.0).unwrap();
    let item = RuntimeRenderBox::new(node, frame, RuntimePaint::None, 0);
    RuntimeRenderSnapshot::new_with_scroll_containers(
        key,
        CssSize::new(40.0, 40.0).unwrap(),
        vec![item],
        scrolls.then_some(container).into_iter().collect(),
    )
    .unwrap()
}

/// 명령은 있는 아우트라인을 한 번씩만 그린다. 스크롤하는 장면이나 없는 둥근 영역을 가리키는 선은 거부한다.
#[test]
fn a_scene_draws_each_outline_once() {
    let line = outline(&[[0.0, 0.0, 9.0, 9.0]], side(1.0, STYLES[0]), 0.0);
    let clipped = line.clone().with_clip(CssClip::unconstrained(), Some(0));
    let invalid = Some(RuntimeRenderError::InvalidOutline);
    assert_eq!(scene(true).with_outlines(vec![line.clone()]).err(), invalid);
    assert_eq!(scene(false).with_outlines(vec![clipped]).err(), invalid);
    assert!(scene(true).with_outlines(Vec::new()).is_ok());

    let scene = scene(false).with_outlines(vec![line]).unwrap();
    let draw = |outlines: &[usize]| {
        let first = [RuntimePaintCommand::DrawBox { index: 0 }];
        let lines = outlines.iter();
        let lines = lines.map(|&index| RuntimePaintCommand::DrawOutline { index });
        scene.with_texts_and_paint_commands(Vec::new(), first.into_iter().chain(lines).collect())
    };
    assert_eq!(draw(&[0]).unwrap().outlines().len(), 1);
    assert!(draw(&[]).is_ok());
    for commands in [&[1][..], &[0, 0]] {
        assert_eq!(
            draw(commands).err(),
            Some(RuntimeRenderError::InvalidPaintCommands)
        );
    }
}

#[test]
fn hidden_nodes_lose_their_outline() {
    let line = outline(&[[0.0, 0.0, 9.0, 9.0]], side(1.0, STYLES[0]), 0.0);
    let scene = scene(false).with_outlines(vec![line]).unwrap();
    let clip = |is_hidden: bool| scene.with_hidden_nodes(|_| is_hidden).outlines()[0].clip_css_px();
    assert_eq!(clip(false), CssClip::unconstrained());
    assert!(!clip(true).contains(0.0, 0.0));
}
