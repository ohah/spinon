use super::{input, node, text_engine};
use crate::{
    LayoutAlignItems, LayoutAlignSelf, LayoutBorder, LayoutBoxSizing, LayoutDimension,
    LayoutDisplay, LayoutEdges, LayoutFrame, LayoutInput, LayoutLengthPercentage, LayoutNode,
    LayoutStyle, TaffyLayoutEngine, TextParagraphInput, WhiteSpaceMode,
};
use serde_json::Value;

const REFERENCE: &str =
    include_str!("../../../../tests/fixtures/css/references/flex-text-baseline.json");

fn inset(px: f32) -> LayoutEdges {
    let edge = LayoutLengthPercentage::length(px);
    LayoutEdges {
        top: edge,
        right: edge,
        bottom: edge,
        left: edge,
    }
}

fn fixture() -> LayoutInput {
    let mut tree = input(28., "H H", WhiteSpaceMode::Normal);
    let TextParagraphInput::Paragraph(sample) = tree.text_paragraphs.remove(&node(2)).unwrap()
    else {
        unreachable!();
    };
    tree.nodes.truncate(1);
    tree.viewport.width = 360.;
    tree.viewport.height = 400.;
    let root = &mut tree.nodes[0];
    root.children = (2..=6).map(node).collect();
    root.style.width = LayoutDimension::Fixed(360.);
    root.style.height = LayoutDimension::Fixed(400.);
    root.style.padding = inset(16.);
    for row in 2..=5 {
        let count = match row {
            4 => 4,
            5 => 2,
            _ => 3,
        };
        let mut line = LayoutNode {
            id: node(row),
            children: Vec::new(),
            style: LayoutStyle {
                width: LayoutDimension::Fixed(304.),
                flex_direction: crate::FlexDirection::Row,
                align_items: if row == 3 {
                    LayoutAlignItems::LastBaseline
                } else {
                    LayoutAlignItems::FirstBaseline
                },
                ..LayoutStyle::default()
            },
        };
        line.style.gap.column = LayoutLengthPercentage::length(8.);
        line.style.margin.bottom = LayoutLengthPercentage::length(16.);
        for i in 0..count {
            let id = node(row * 10 + i);
            let small = i % 2 == 0;
            let mut style = LayoutStyle {
                display: LayoutDisplay::Block,
                box_sizing: LayoutBoxSizing::ContentBox,
                width: LayoutDimension::Fixed(if small { 28. } else { 52. }),
                ..LayoutStyle::default()
            };
            if row == 4 && i >= 2 {
                style.align_self = LayoutAlignSelf::LastBaseline;
            }
            if row == 5 && small {
                style.padding = inset(4.);
                style.padding.top = LayoutLengthPercentage::length(6.);
                style.padding.bottom = LayoutLengthPercentage::length(2.);
                style.border = LayoutBorder {
                    top: 2.,
                    right: 2.,
                    bottom: 2.,
                    left: 2.,
                };
            } else if row == 5 {
                style.margin.top = LayoutLengthPercentage::length(4.);
            }
            if count == 3 && i == 2 {
                style.width = LayoutDimension::Fixed(24.);
                style.height = LayoutDimension::Fixed(30.);
            } else {
                let mut text = sample.clone();
                text.node = id;
                text.sources[0].node = node(100 + id.get());
                text.sources[0].text = if small { "H H" } else { "H" }.into();
                text.style.font_size = if small { 20. } else { 40. };
                text.style.line_height = if small { 24. } else { 48. };
                tree.text_paragraphs
                    .insert(id, TextParagraphInput::Paragraph(text));
            }
            line.children.push(id);
            tree.nodes.push(LayoutNode {
                id,
                children: vec![],
                style,
            });
        }
        tree.nodes.push(line);
    }
    tree.nodes.push(LayoutNode {
        id: node(6),
        children: vec![],
        style: LayoutStyle {
            display: LayoutDisplay::Block,
            width: LayoutDimension::Fixed(304.),
            height: LayoutDimension::Fixed(6.),
            ..LayoutStyle::default()
        },
    });
    tree
}

fn check_frame(label: &str, actual: LayoutFrame, expected: &Value) {
    let rect: [f32; 4] = serde_json::from_value(expected.clone()).unwrap();
    for (value, want) in [actual.x, actual.y, actual.width, actual.height]
        .into_iter()
        .zip(rect)
    {
        assert!(
            (value - want).abs() <= 1. / 64.,
            "{label} {actual:?} {rect:?}"
        );
    }
}

#[test]
fn shaped_lines_match_chrome_baselines_row_sizes_and_next_sibling() {
    let chrome: Value = serde_json::from_str(REFERENCE).unwrap();
    let mut tree = fixture();
    let engine = text_engine();
    for (width, expected) in [(28., &chrome), (72., &chrome["wide"]), (28., &chrome)] {
        for item in &mut tree.nodes {
            if [20, 30, 40, 42, 50].contains(&item.id.get()) {
                item.style.width = LayoutDimension::Fixed(width);
            }
        }
        let result = TaffyLayoutEngine
            .compute_with_text_layout_engine(&tree, &engine)
            .unwrap();
        check_scene(expected, &tree, &result);
    }
}

#[test]
fn negative_cross_margins_do_not_force_the_baseline_inside_the_line() {
    let mut tree = fixture();
    for item in &mut tree.nodes {
        match item.id.get() {
            20..=22 => item.style.margin.top = LayoutLengthPercentage::length(-40.),
            30..=32 => item.style.margin.bottom = LayoutLengthPercentage::length(-20.),
            _ => {}
        }
    }
    let chrome: Value = serde_json::from_str(REFERENCE).unwrap();
    let result = TaffyLayoutEngine
        .compute_with_text_layout_engine(&tree, &text_engine())
        .unwrap();
    check_scene(&chrome["negative"], &tree, &result);
}

fn check_scene(chrome: &Value, tree: &LayoutInput, result: &crate::LayoutOutput) {
    let rows = chrome["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    for (row, reference) in (2..=5).zip(rows) {
        let name = reference["id"].as_str().unwrap();
        check_frame(name, result.frames[&node(row)], &reference["rect"]);
        let items = reference["items"].as_array().unwrap();
        assert_eq!(
            items.len(),
            tree.nodes
                .iter()
                .find(|n| n.id == node(row))
                .unwrap()
                .children
                .len()
        );
        for (i, expected) in items.iter().enumerate() {
            let id = node(row * 10 + i as u64);
            let rect = result.frames[&id];
            check_frame(name, rect, &expected["rect"]);
            if let Some(baselines) = expected.get("baselines") {
                let text = &result.text_layouts[&id];
                assert_eq!(text.revision, tree.revision());
                let edges = result.used_box_edges[&id];
                let top = rect.y + edges.padding.top + edges.border.top;
                let lines = &text.layout.lines;
                for (idx, line) in [lines.first().unwrap(), lines.last().unwrap()]
                    .into_iter()
                    .enumerate()
                {
                    let want = baselines[idx].as_f64().unwrap() as f32;
                    assert!(
                        (top + line.baseline - want).abs() <= 1. / 64.,
                        "{name} {id:?}"
                    );
                }
            } else {
                assert!(!result.text_layouts.contains_key(&id));
            }
        }
    }
    check_frame("after", result.frames[&node(6)], &chrome["after"]);
}

#[test]
fn collapsed_whitespace_keeps_the_empty_border_and_auto_margins_opt_out() {
    let mut tree = fixture();
    let mut space = tree.text_paragraphs[&node(20)].paragraph().unwrap().clone();
    space.node = node(22);
    space.sources[0].node = node(122);
    space.sources[0].text = " \t ".into();
    tree.text_paragraphs
        .insert(node(22), TextParagraphInput::Paragraph(space));
    let large = tree.nodes.iter_mut().find(|n| n.id == node(21)).unwrap();
    large.style.margin.top = LayoutLengthPercentage::Auto;
    let result = TaffyLayoutEngine
        .compute_with_text_layout_engine(&tree, &text_engine())
        .unwrap();
    let empty = result.frames[&node(22)];
    let small = result.frames[&node(20)];
    assert!(result.text_layouts[&node(22)].layout.lines.is_empty());
    assert_eq!(empty.y + empty.height, small.y + 18.);
    assert_eq!(result.frames[&node(2)].height, 60.);
    assert_eq!(result.frames[&node(21)].y, 28.);
}

#[test]
fn text_baseline_is_separate_from_content_alignment_and_needs_shaping() {
    use crate::{LayoutAlignContent, LayoutEngine, LayoutError};
    let mut tree = fixture();
    assert!(matches!(
        TaffyLayoutEngine.compute(&tree),
        Err(LayoutError::MissingTextLayoutEngine(_))
    ));
    let line = tree.nodes.iter_mut().find(|n| n.id == node(2)).unwrap();
    line.style.align_content = Some(LayoutAlignContent::FirstBaseline);
    for item in tree
        .nodes
        .iter_mut()
        .filter(|n| [node(20), node(21)].contains(&n.id))
    {
        item.style.height = LayoutDimension::Fixed(48.);
    }
    assert!(
        matches!(TaffyLayoutEngine.compute_with_text_layout_engine(&tree,&text_engine()),
        Err(LayoutError::UnsupportedBaseline{node: owner,..}) if owner == node(2))
    );
}

#[test]
fn wrapped_last_baseline_uses_each_lines_own_stretched_space_once() {
    let mut tree = fixture();
    let row = tree.nodes.iter_mut().find(|n| n.id == node(4)).unwrap();
    row.style.width = LayoutDimension::Fixed(90.);
    row.style.height = LayoutDimension::Fixed(172.);
    row.style.flex_wrap = crate::FlexWrap::Wrap;
    row.style.gap.row = LayoutLengthPercentage::length(12.);
    row.style.align_items = LayoutAlignItems::LastBaseline;
    let result = TaffyLayoutEngine
        .compute_with_text_layout_engine(&tree, &text_engine())
        .unwrap();
    let parent = result.frames[&node(4)];
    for (i, expected) in [(40, 68.), (42, 160.)] {
        let small = result.frames[&node(i)];
        let large = result.frames[&node(i + 1)];
        assert_eq!(small.y + 42., large.y + 36.);
        assert_eq!(large.y + 36., parent.y + expected);
    }
}
