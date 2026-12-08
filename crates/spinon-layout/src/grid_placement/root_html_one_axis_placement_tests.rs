use std::collections::BTreeMap;

use spinon_core::{EnvironmentRevision, NodeId, Revision, StyleRevision};

use super::*;
use crate::{
    LayoutDisplay, LayoutInputRevision, LayoutLengthPercentage, LayoutSourceRevision, Viewport,
};

fn id(value: u64) -> NodeId {
    NodeId::new(value).unwrap()
}

fn fixed_content_node(id: NodeId) -> crate::LayoutNode {
    crate::LayoutNode {
        id,
        children: Vec::new(),
        style: LayoutStyle {
            display: LayoutDisplay::Block,
            width: LayoutDimension::Fixed(50.0),
            height: LayoutDimension::Fixed(20.0),
            ..LayoutStyle::default()
        },
    }
}

fn fixture(content_nodes: Vec<crate::LayoutNode>) -> (LayoutInput, BTreeMap<NodeId, usize>) {
    let item_id = id(2);
    let children = content_nodes.iter().map(|node| node.id).collect::<Vec<_>>();
    let item = crate::LayoutNode {
        id: item_id,
        children,
        style: LayoutStyle {
            display: LayoutDisplay::Block,
            width: LayoutDimension::Auto,
            height: LayoutDimension::Auto,
            min_width: LayoutDimension::Fixed(0.0),
            min_height: LayoutDimension::Fixed(0.0),
            ..LayoutStyle::default()
        },
    };
    let mut nodes = vec![item];
    nodes.extend(content_nodes);
    let index = nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id, index))
        .collect();
    let input = LayoutInput {
        root: item_id,
        revision: LayoutInputRevision::new(
            LayoutSourceRevision::Tree(Revision::default()),
            StyleRevision::default(),
            EnvironmentRevision::default(),
        ),
        viewport: Viewport {
            width: 100.0,
            height: 100.0,
        },
        root_sizing: crate::RootSizingPolicy::Match,
        nodes,
        css_math: Vec::new(),
        positioning: BTreeMap::new(),
        grid_containers: BTreeMap::new(),
        grid_items: BTreeMap::new(),
        text_paragraphs: BTreeMap::new(),
    };
    (input, index)
}

#[test]
fn intrinsic_calc_item_accepts_one_fixed_block_content_child() {
    let item_id = id(2);
    let (input, index) = fixture(vec![fixed_content_node(id(3))]);
    let item = &input.nodes[index[&item_id]];

    assert!(super::item::supported_item(
        &input,
        &index,
        item,
        id(1),
        true,
        true,
        false
    ));
    assert!(!super::item::supported_item(
        &input,
        &index,
        item,
        id(1),
        true,
        false,
        false
    ));
}

#[test]
fn intrinsic_calc_item_rejects_multiple_content_children() {
    let item_id = id(2);
    let (mut input, mut index) = fixture(vec![fixed_content_node(id(3))]);
    input.nodes[index[&item_id]].children.push(id(4));
    index.insert(id(4), input.nodes.len());
    input.nodes.push(fixed_content_node(id(4)));

    assert!(!super::item::supported_fixed_content_child(
        &input,
        &index,
        &input.nodes[index[&item_id]]
    ));
}

#[test]
fn intrinsic_calc_item_rejects_nonfixed_content_dimensions() {
    let item_id = id(2);
    let (mut input, index) = fixture(vec![fixed_content_node(id(3))]);
    input.nodes[index[&id(3)]].style.width = LayoutDimension::Auto;

    assert!(!super::item::supported_fixed_content_child(
        &input,
        &index,
        &input.nodes[index[&item_id]]
    ));
}

#[test]
fn intrinsic_calc_item_rejects_nested_or_decorated_content() {
    let item_id = id(2);
    let mut nested = fixed_content_node(id(3));
    nested.children.push(id(4));
    let (mut input, mut index) = fixture(vec![nested]);
    index.insert(id(4), input.nodes.len());
    input.nodes.push(fixed_content_node(id(4)));
    assert!(!super::item::supported_fixed_content_child(
        &input,
        &index,
        &input.nodes[index[&item_id]]
    ));

    input.nodes[index[&id(3)]].children.clear();
    input.nodes[index[&id(3)]].style.padding.left = LayoutLengthPercentage::LengthPx(1.0);
    assert!(!super::item::supported_fixed_content_child(
        &input,
        &index,
        &input.nodes[index[&item_id]]
    ));
}

#[test]
fn intrinsic_calc_item_rejects_nonblock_and_positioned_content() {
    let item_id = id(2);
    let (mut input, index) = fixture(vec![fixed_content_node(id(3))]);
    input.nodes[index[&id(3)]].style.display = LayoutDisplay::Grid;
    assert!(!super::item::supported_fixed_content_child(
        &input,
        &index,
        &input.nodes[index[&item_id]]
    ));

    input.nodes[index[&id(3)]].style.display = LayoutDisplay::Block;
    input.positioning.insert(
        id(3),
        crate::LayoutPositioning {
            position: LayoutPosition::Absolute,
            ..crate::LayoutPositioning::default()
        },
    );
    assert!(!super::item::supported_fixed_content_child(
        &input,
        &index,
        &input.nodes[index[&item_id]]
    ));
}
