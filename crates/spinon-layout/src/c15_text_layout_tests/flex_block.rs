use super::{input, node, text_engine};
use crate::{
    FlexDirection, LayoutAlignContent, LayoutAlignItems, LayoutAlignSelf, LayoutBorder,
    LayoutBoxSizing, LayoutDimension, LayoutDisplay, LayoutEdges, LayoutInput,
    LayoutLengthPercentage, LayoutNode, LayoutOverflow, LayoutPosition, LayoutPositioning,
    LayoutStyle, TaffyLayoutEngine, TextParagraphInput, WhiteSpaceMode,
};
use serde_json::Value;

const REFERENCE: &str =
    include_str!("../../../../tests/fixtures/css/references/flex-block-baseline.json");

fn edges(y: f32, x: f32) -> LayoutEdges {
    let px = LayoutLengthPercentage::length;
    LayoutEdges {
        top: px(y),
        bottom: px(y),
        left: px(x),
        right: px(x),
    }
}

fn fixture() -> LayoutInput {
    let mut tree = input(28., "H H", WhiteSpaceMode::Normal);
    let TextParagraphInput::Paragraph(sample) = tree.text_paragraphs.remove(&node(2)).unwrap()
    else {
        unreachable!()
    };
    tree.nodes.truncate(1);
    tree.viewport.width = 360.;
    tree.viewport.height = 400.;
    let root = &mut tree.nodes[0];
    root.children = [0, 5, 10, 25, 30].map(id).into();
    root.style.width = LayoutDimension::Fixed(360.);
    root.style.height = LayoutDimension::Fixed(400.);
    root.style.padding = edges(16., 16.);
    let px = LayoutDimension::Fixed;
    for i in 0..31 {
        let children: &[u64] = match i {
            0 => &[1, 4],
            1 => &[2],
            2 => &[3],
            5 => &[6, 9],
            6 => &[7],
            7 => &[8],
            10 => &[11, 17, 18, 24],
            11 => &[12, 13, 14, 15, 16],
            18 => &[19, 20, 21, 22, 23],
            25 => &[26, 29],
            26 => &[27, 28],
            _ => &[],
        };
        let mut style = LayoutStyle {
            display: LayoutDisplay::Block,
            box_sizing: LayoutBoxSizing::ContentBox,
            flex_shrink: 1.,
            ..LayoutStyle::default()
        };
        match i {
            0 | 5 | 10 | 25 => {
                style.display = LayoutDisplay::Flex;
                style.flex_direction = FlexDirection::Row;
                style.align_items = if i == 5 || i == 25 {
                    LayoutAlignItems::LastBaseline
                } else {
                    LayoutAlignItems::FirstBaseline
                };
                style.width = px(304.);
                style.gap.column = LayoutLengthPercentage::length(12.);
                style.margin.bottom = LayoutLengthPercentage::length(16.);
            }
            1 | 6 | 11 | 18 | 26 => {
                style.width = px(40.);
                style.padding = edges(4., 4.);
                style.border = LayoutBorder {
                    top: 2.,
                    bottom: 2.,
                    left: 2.,
                    right: 2.,
                };
            }
            2 | 7 => style.padding = edges(2., 6.),
            12 | 14 | 21 | 23 | 27 | 28 => style.height = px(6.),
            16 | 19 => {
                style.display = LayoutDisplay::None;
                style.height = px(80.);
            }
            30 => {
                style.height = px(6.);
                style.width = px(304.);
            }
            _ => {
                let large = matches!(i, 4 | 9 | 17 | 24 | 29);
                if large {
                    style.width = px(52.);
                }
                let mut p = sample.clone();
                p.node = id(i);
                p.sources[0].node = node(100 + i);
                p.sources[0].text = if matches!(i, 3 | 8) { "H H" } else { "H" }.into();
                p.style.font_size = if large { 40. } else { 20. };
                p.style.line_height = if large { 48. } else { 24. };
                tree.text_paragraphs
                    .insert(id(i), TextParagraphInput::Paragraph(p));
            }
        }
        if matches!(i, 18 | 24) {
            style.align_self = LayoutAlignSelf::LastBaseline;
        }
        tree.nodes.push(LayoutNode {
            id: id(i),
            children: children.iter().map(|&i| id(i)).collect(),
            style,
        });
    }
    tree
}

fn id(index: u64) -> spinon_core::NodeId {
    node(index + 2)
}

fn check_rect(frame: crate::LayoutFrame, expected: &Value, i: u64) {
    let values: [f32; 4] = serde_json::from_value(expected.clone()).unwrap();
    for (got, want) in [frame.x, frame.y, frame.width, frame.height]
        .into_iter()
        .zip(values)
    {
        assert!(
            (got - want).abs() <= 1. / 64.,
            "{i}: {frame:?} vs {values:?}"
        );
    }
}

#[test]
fn nested_blocks_propagate_the_first_and_last_real_lines_at_each_width() {
    let chrome: Value = serde_json::from_str(REFERENCE).unwrap();
    let mut tree = fixture();
    let engine = text_engine();
    for (width, key) in [(40., "narrow"), (84., "wide"), (40., "narrow")] {
        for i in [1, 6, 11, 18, 26] {
            tree.nodes[i + 1].style.width = LayoutDimension::Fixed(width);
        }
        let result = TaffyLayoutEngine
            .compute_with_text_layout_engine(&tree, &engine)
            .unwrap();
        for i in 0..31 {
            let frame = result.frames[&id(i)];
            let expected = &chrome[key];
            if matches!(i, 16 | 19) {
                assert_eq!((frame.width, frame.height), (0., 0.));
                continue;
            }
            check_rect(frame, &expected["frames"][i as usize], i);
            if let Some(pair) = expected["baselines"][i as usize].as_array() {
                let lines = &result.text_layouts[&id(i)].layout.lines;
                for (line, target) in [lines.first().unwrap(), lines.last().unwrap()]
                    .into_iter()
                    .zip(pair)
                {
                    assert!(
                        (frame.y + line.baseline - target.as_f64().unwrap() as f32).abs()
                            <= 1. / 64.
                    );
                }
            }
        }
    }
}

#[test]
fn descendant_offsets_scroll_clipping_and_group_alignment_match_chrome() {
    let chrome: Value = serde_json::from_str(REFERENCE).unwrap();
    for key in ["relative", "clip", "center"] {
        let mut tree = fixture();
        for i in [2, 7] {
            let layer = &mut tree.nodes[i + 1].style;
            match key {
                "relative" => {
                    let mut position = LayoutPositioning {
                        position: LayoutPosition::Relative,
                        ..LayoutPositioning::default()
                    };
                    position.inset.top = LayoutLengthPercentage::length(7.);
                    tree.positioning.insert(id(i as u64 + 1), position);
                }
                "clip" => {
                    layer.height = LayoutDimension::Fixed(24.);
                    layer.overflow_y = LayoutOverflow::Hidden;
                    layer.overflow_x = LayoutOverflow::Hidden;
                }
                _ => {
                    layer.height = LayoutDimension::Fixed(84.);
                    layer.align_content = Some(LayoutAlignContent::Center);
                }
            }
        }
        let result = TaffyLayoutEngine
            .compute_with_text_layout_engine(&tree, &text_engine())
            .unwrap();
        for i in 0..10 {
            check_rect(result.frames[&id(i)], &chrome[key][i as usize], i);
            if key == "relative" {
                check_rect(
                    result.flow_frames[&id(i)],
                    &chrome["narrow"]["frames"][i as usize],
                    i,
                );
            }
        }
    }
}

#[test]
fn anonymous_paragraphs_around_an_empty_block_keep_both_lines() {
    use crate::{TextFlowInput, TextFlowItem};
    let mut tree = fixture();
    let mut paragraph = tree.text_paragraphs[&id(13)].paragraph().unwrap().clone();
    let owner = id(26);
    tree.nodes[28].style.display = LayoutDisplay::Flex;
    paragraph.node = owner;
    paragraph.sources[0].node = node(900);
    let mut last = paragraph.clone();
    last.sources[0].node = node(901);
    tree.text_paragraphs.insert(
        owner,
        TextParagraphInput::Flow(TextFlowInput {
            owner,
            items: vec![
                TextFlowItem::Paragraph(paragraph),
                TextFlowItem::Block(id(27)),
                TextFlowItem::Paragraph(last),
                TextFlowItem::Block(id(28)),
            ],
        }),
    );
    for (kind, index) in [
        (LayoutAlignItems::FirstBaseline, 0),
        (LayoutAlignItems::LastBaseline, 1),
    ] {
        tree.nodes[26].style.align_items = kind;
        let output = TaffyLayoutEngine
            .compute_with_text_layout_engine(&tree, &text_engine())
            .unwrap();
        let segments = &output.text_flow_layouts[&owner];
        assert_eq!(segments.len(), 2);
        let pair = [0, 1].map(|i: usize| {
            let segment = &segments[i];
            output.frames[&owner].y + segment.frame.y + segment.snapshot.layout.lines[0].baseline
        });
        let large = output.frames[&id(29)].y + 36.;
        assert_eq!(pair[index], large);
        assert_eq!(pair[1] - pair[0], 30.);
    }
}

#[test]
fn nested_flex_uses_real_lines_and_respects_the_scroll_boundary() {
    let mut tree = fixture();
    let engine = text_engine();
    for i in [2, 7] {
        tree.nodes[i + 1].style.display = LayoutDisplay::Flex;
        tree.nodes[i + 1].style.flex_direction = FlexDirection::Row;
        // 부모가 작아져도 문단의 두 줄 높이를 유지합니다.
        tree.nodes[i + 1].style.align_items = LayoutAlignItems::FlexStart;
    }
    for clipped in [false, true] {
        if clipped {
            let layer = &mut tree.nodes[8].style;
            layer.height = LayoutDimension::Fixed(24.);
            layer.overflow_y = LayoutOverflow::Hidden;
            layer.overflow_x = LayoutOverflow::Hidden;
        }
        let result = TaffyLayoutEngine
            .compute_with_text_layout_engine(&tree, &engine)
            .unwrap();
        let baseline = |i, last| {
            let lines = &result.text_layouts[&id(i)].layout.lines;
            let line = if last { lines.last() } else { lines.first() }.unwrap();
            result.frames[&id(i)].y + line.baseline
        };
        assert_eq!(baseline(3, false), baseline(4, false));
        let inner = result.frames[&id(7)];
        let expected = if clipped {
            assert!(baseline(8, true) > inner.y + inner.height);
            inner.y + inner.height
        } else {
            assert!(baseline(8, true) > baseline(8, false));
            baseline(8, true)
        };
        assert_eq!(expected, baseline(9, true));
    }
}

#[test]
fn rtl_inner_flex_is_rejected_only_when_its_baseline_is_needed() {
    let mut tree = fixture();
    tree.nodes[3].style.display = LayoutDisplay::Flex;
    tree.nodes[3].style.direction = crate::TextDirection::Rtl;
    let engine = text_engine();
    assert!(
        matches!(TaffyLayoutEngine.compute_with_text_layout_engine(&tree,&engine),
        Err(crate::LayoutError::UnsupportedBaseline{node,..}) if node==id(2))
    );
    tree.nodes[1].style.align_items = LayoutAlignItems::FlexStart;
    TaffyLayoutEngine
        .compute_with_text_layout_engine(&tree, &engine)
        .unwrap();
}

#[test]
fn positioned_children_do_not_supply_a_flex_baseline() {
    let mut tree = fixture();
    tree.nodes[12].style.display = LayoutDisplay::Flex;
    tree.nodes[12].style.flex_direction = FlexDirection::Row;
    tree.nodes[12].style.align_items = LayoutAlignItems::FlexStart;
    tree.nodes[12].style.height = LayoutDimension::Fixed(36.);
    for index in [12, 14, 15] {
        tree.nodes[index + 1].style.width = LayoutDimension::Fixed(5.);
        tree.nodes[index + 1].style.height = LayoutDimension::Fixed(6.);
        let index = index as u64;
        tree.positioning.insert(
            id(index),
            LayoutPositioning {
                position: LayoutPosition::Absolute,
                ..LayoutPositioning::default()
            },
        );
    }
    let result = TaffyLayoutEngine
        .compute_with_text_layout_engine(&tree, &text_engine())
        .unwrap();
    let baseline =
        |i| result.frames[&id(i)].y + result.text_layouts[&id(i)].layout.lines[0].baseline;
    assert_eq!(baseline(13), baseline(17));
    assert_ne!(result.flow_frames[&id(13)].x, result.frames[&id(13)].x);
}

fn grid_descendant() -> LayoutInput {
    use crate::{
        GridContainerInput, GridItemInput, GridPlacementInput::Line, GridPlacementMode,
        GridTrackSize,
    };
    let mut tree = fixture();
    tree.nodes[3].style.display = LayoutDisplay::Grid;
    tree.nodes[3].style.width = LayoutDimension::Fixed(28.);
    tree.nodes[3].style.height = LayoutDimension::Fixed(48.);
    tree.grid_containers.insert(
        id(2),
        GridContainerInput {
            columns: vec![GridTrackSize::LengthPx(28.)],
            rows: vec![GridTrackSize::LengthPx(48.)],
            placement_mode: GridPlacementMode::TemplateGrid,
            ..GridContainerInput::default()
        },
    );
    tree.grid_items.insert(
        id(3),
        GridItemInput {
            row_start: Line(1),
            row_end: Line(2),
            column_start: Line(1),
            column_end: Line(2),
        },
    );
    tree
}

#[test]
fn grid_below_a_padded_block_uses_the_text_line_and_not_the_border() {
    let mut tree = grid_descendant();
    let engine = text_engine();
    for (align, index) in [
        (LayoutAlignItems::FirstBaseline, 0),
        (LayoutAlignItems::LastBaseline, 1),
    ] {
        tree.nodes[1].style.align_items = align;
        let output = TaffyLayoutEngine
            .compute_with_text_layout_engine(&tree, &engine)
            .unwrap();
        let baseline = |i, n: usize| {
            output.frames[&id(i)].y + output.text_layouts[&id(i)].layout.lines[n].baseline
        };
        assert_eq!(baseline(3, index), baseline(4, 0));
        assert_ne!(baseline(3, 1 - index), baseline(4, 0));
    }
}

#[test]
fn grid_below_a_block_can_align_its_own_cells_without_an_outer_group() {
    let mut tree = grid_descendant();
    let engine = text_engine();
    for align in [
        LayoutAlignItems::FirstBaseline,
        LayoutAlignItems::LastBaseline,
    ] {
        tree.nodes[3].style.align_items = align;
        for outer in [
            LayoutAlignItems::FirstBaseline,
            LayoutAlignItems::LastBaseline,
            LayoutAlignItems::FlexStart,
        ] {
            tree.nodes[1].style.align_items = outer;
            let result = TaffyLayoutEngine
                .compute_with_text_layout_engine(&tree, &engine)
                .unwrap();
            if outer != LayoutAlignItems::FlexStart {
                let line = usize::from(align == LayoutAlignItems::LastBaseline);
                let y = |i, n: usize| {
                    result.frames[&id(i)].y + result.text_layouts[&id(i)].layout.lines[n].baseline
                };
                assert_eq!(y(3, line), y(4, 0));
            }
        }
    }
    tree.nodes[3].style.direction = crate::TextDirection::Rtl;
    let error = TaffyLayoutEngine
        .compute_with_text_layout_engine(&tree, &engine)
        .unwrap_err();
    assert!(
        matches!(error, crate::LayoutError::UnsupportedBaseline {node,..} if node==id(2)),
        "{error:?}"
    );
}
