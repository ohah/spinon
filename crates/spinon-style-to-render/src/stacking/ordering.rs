use std::collections::{BTreeMap, BTreeSet};

use spinon_core::NodeId;
use spinon_style::{ComputedCssPosition, ComputedCssZIndex, ComputedElementStyle};
use spinon_style_to_layout::StyleLayoutOutput;

use super::reserve::FallibleReserve;
use crate::StyleRenderError;

use super::{
    tree::validate_runtime_frame,
    types::{OrderedContext, OrderedNode, OrderedPaintItem, PaintAction, StackingContext},
};

pub(super) fn add_context(
    parent: &mut StackingContext,
    context: usize,
    stack_level: i32,
    flex_flow: bool,
    tree_order: u64,
    reserve: &mut impl FallibleReserve,
) -> Result<(), StyleRenderError> {
    let ordered = OrderedContext {
        context,
        stack_level,
        tree_order,
    };
    if flex_flow {
        reserve.reserve(&mut parent.flex_items, 1, "flex item boxes")?;
        parent.flex_items.push(OrderedPaintItem::Context(ordered));
    } else if stack_level < 0 {
        reserve.reserve(&mut parent.negative, 1, "negative contexts")?;
        parent.negative.push(ordered);
    } else if stack_level == 0 {
        reserve.reserve(&mut parent.zero, 1, "zero contexts")?;
        parent.zero.push(OrderedPaintItem::Context(ordered));
    } else {
        reserve.reserve(&mut parent.positive, 1, "positive contexts")?;
        parent.positive.push(ordered);
    }
    Ok(())
}

pub(super) fn add_node(
    parent: &mut StackingContext,
    node: NodeId,
    tree_order: u64,
    position: ComputedCssPosition,
    is_flex_item: bool,
    reserve: &mut impl FallibleReserve,
) -> Result<(), StyleRenderError> {
    let ordered = OrderedNode { node, tree_order };
    if position != ComputedCssPosition::Static {
        reserve.reserve(&mut parent.zero, 1, "positioned auto boxes")?;
        parent.zero.push(OrderedPaintItem::Node(ordered));
    } else if is_flex_item {
        reserve.reserve(&mut parent.flex_items, 1, "flex item boxes")?;
        parent.flex_items.push(OrderedPaintItem::Node(ordered));
    } else {
        reserve.reserve(&mut parent.blocks, 1, "block flow boxes")?;
        parent.blocks.push(ordered);
    }
    Ok(())
}

pub(super) fn flatten_contexts(
    document_node_count: usize,
    visible_node_count: usize,
    contexts: &mut [StackingContext],
    output: &StyleLayoutOutput,
    reserve: &mut impl FallibleReserve,
) -> Result<Vec<NodeId>, StyleRenderError> {
    for context in contexts.iter_mut() {
        context
            .negative
            .sort_unstable_by_key(|item| (item.stack_level, item.tree_order));
        context.blocks.sort_unstable_by_key(|item| item.tree_order);
        context
            .flex_items
            .sort_unstable_by_key(paint_item_tree_order);
        context.zero.sort_unstable_by_key(paint_item_tree_order);
        context
            .positive
            .sort_unstable_by_key(|item| (item.stack_level, item.tree_order));
    }
    let mut actions = Vec::new();
    reserve.reserve(&mut actions, document_node_count, "paint traversal")?;
    actions.push(PaintAction::EnterContext(0));
    let mut nodes = Vec::new();
    reserve.reserve(&mut nodes, visible_node_count, "paint nodes")?;
    while let Some(action) = actions.pop() {
        match action {
            PaintAction::EmitNode(node) => nodes.push(node),
            PaintAction::EnterContext(index) => {
                let context = contexts.get(index).ok_or(StyleRenderError::InvalidRoot)?;
                for item in context.positive.iter().rev() {
                    actions.push(PaintAction::EnterContext(item.context));
                }
                // 스택에서 꺼낼 때 Flex 항목을 먼저, 그 다음에 수준 0을 방문한다.
                for item in context
                    .zero
                    .iter()
                    .rev()
                    .chain(context.flex_items.iter().rev())
                {
                    actions.push(match item {
                        OrderedPaintItem::Node(node) => PaintAction::EmitNode(node.node),
                        OrderedPaintItem::Context(context) => {
                            PaintAction::EnterContext(context.context)
                        }
                    });
                }
                for item in context.blocks.iter().rev() {
                    actions.push(PaintAction::EmitNode(item.node));
                }
                for item in context.negative.iter().rev() {
                    actions.push(PaintAction::EnterContext(item.context));
                }
                if let Some(root) = context.root {
                    let frame = output
                        .layout
                        .frames
                        .get(&root)
                        .copied()
                        .ok_or(StyleRenderError::MissingLayoutFrame(root))?;
                    validate_runtime_frame(root, frame)?;
                    if frame.width != 0.0 && frame.height != 0.0 {
                        actions.push(PaintAction::EmitNode(root));
                    }
                }
            }
        }
    }
    Ok(nodes)
}

/// Auto positioned 상자의 static in-flow descendant를 부모 배경 뒤에 배치합니다.
/// Positioned descendant와 별도 stacking context는 각자의 paint phase에 남깁니다.
/// Clip 영역은 별도의 clip 경계에서 계속 적용하며, 이 순서는 overflow 값과 독립적입니다.
pub(super) fn paint_auto_positioned_subtrees(
    document_nodes: &[NodeId],
    parent_by_node: &BTreeMap<NodeId, NodeId>,
    paint_nodes: &mut Vec<NodeId>,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    reserve: &mut impl FallibleReserve,
) -> Result<(), StyleRenderError> {
    let mut children_by_parent = BTreeMap::<NodeId, Vec<NodeId>>::new();
    for child in document_nodes.iter().copied().skip(1) {
        let parent = parent_by_node
            .get(&child)
            .copied()
            .ok_or(StyleRenderError::InvalidRoot)?;
        let children = children_by_parent.entry(parent).or_default();
        reserve.reserve(children, 1, "paint child map")?;
        children.push(child);
    }

    for candidate in document_nodes {
        let style = styles
            .get(candidate)
            .copied()
            .ok_or(StyleRenderError::MissingComputedStyle(*candidate))?;
        if !matches!(
            style.layout_position,
            ComputedCssPosition::Relative
                | ComputedCssPosition::Absolute
                | ComputedCssPosition::Fixed
        ) || style.stacking_z_index != Some(ComputedCssZIndex::Auto)
        {
            continue;
        }

        let mut descendants = Vec::new();
        let mut pending = Vec::new();
        if let Some(children) = children_by_parent.get(candidate) {
            reserve.reserve(
                &mut pending,
                children.len(),
                "positioned subtree paint traversal",
            )?;
            pending.extend(children.iter().rev().copied());
        }
        while let Some(node) = pending.pop() {
            let descendant_style = styles
                .get(&node)
                .copied()
                .ok_or(StyleRenderError::MissingComputedStyle(node))?;
            if descendant_style
                .properties
                .get("display")
                .map(String::as_str)
                == Some("none")
            {
                continue;
            }
            if descendant_style.layout_position != ComputedCssPosition::Static
                || descendant_style.stacking_z_index != Some(ComputedCssZIndex::Auto)
                || descendant_style
                    .stacking_opacity
                    .is_some_and(|opacity| opacity.value() < 1.0)
            {
                // Positioned descendants and stacking contexts keep their own paint phase.
                continue;
            }
            reserve.reserve(&mut descendants, 1, "positioned subtree descendants")?;
            descendants.push(node);
            if let Some(children) = children_by_parent.get(&node) {
                reserve.reserve(
                    &mut pending,
                    children.len(),
                    "positioned subtree paint traversal",
                )?;
                pending.extend(children.iter().rev().copied());
            }
        }
        if descendants.is_empty() {
            continue;
        }
        descendants.sort_unstable();
        if !paint_nodes.iter().any(|node| node == candidate) {
            continue;
        }

        let mut moved = Vec::new();
        reserve.reserve(
            &mut moved,
            descendants.len(),
            "positioned subtree paint order",
        )?;
        moved.extend(
            paint_nodes
                .iter()
                .copied()
                .filter(|node| descendants.binary_search(node).is_ok()),
        );
        paint_nodes.retain(|node| descendants.binary_search(node).is_err());
        let parent_rank = paint_nodes
            .iter()
            .position(|node| node == candidate)
            .ok_or(StyleRenderError::InvalidRoot)?;
        paint_nodes.splice(parent_rank + 1..parent_rank + 1, moved);
    }
    Ok(())
}

/// 고정 Chromium 154는 reverse 주축에서 겹친 일반 흐름 항목만 역순으로 그린다.
/// 음수·0·양수 단계의 상자는 `order`를 반영한 문서 순서를 그대로 따른다.
///
/// `document_nodes`가 전위 순회이므로 하위 트리 크기만으로 뒤집힌 순위를 계산한다.
pub(super) fn reverse_flow_paint_order(
    document_nodes: &[NodeId],
    parent_by_node: &BTreeMap<NodeId, NodeId>,
    reverse_flex_nodes: &BTreeSet<NodeId>,
    contexts: &mut [StackingContext],
    reserve: &mut impl FallibleReserve,
) -> Result<(), StyleRenderError> {
    struct FlowSlot {
        parent: usize,
        subtree_size: usize,
        rank: usize,
        next_child: usize,
    }

    let mut index_by_node = BTreeMap::new();
    let mut slots = Vec::new();
    reserve.reserve(&mut slots, document_nodes.len(), "flow paint traversal")?;
    for (index, node) in document_nodes.iter().enumerate() {
        let parent = match parent_by_node.get(node) {
            Some(parent) => *index_by_node
                .get(parent)
                .ok_or(StyleRenderError::InvalidRoot)?,
            None => index,
        };
        index_by_node.insert(*node, index);
        slots.push(FlowSlot {
            parent,
            subtree_size: 1,
            rank: 0,
            next_child: 0,
        });
    }
    for index in (1..slots.len()).rev() {
        let FlowSlot {
            parent,
            subtree_size,
            ..
        } = slots[index];
        slots[parent].subtree_size += subtree_size;
    }
    for (index, node) in document_nodes.iter().enumerate() {
        let FlowSlot {
            parent,
            subtree_size,
            ..
        } = slots[index];
        let rank = if index == 0 {
            0
        } else if reverse_flex_nodes.contains(&document_nodes[parent]) {
            slots[parent].next_child -= subtree_size;
            slots[parent].next_child
        } else {
            let rank = slots[parent].next_child;
            slots[parent].next_child += subtree_size;
            rank
        };
        slots[index].rank = rank;
        slots[index].next_child = if reverse_flex_nodes.contains(node) {
            rank + subtree_size
        } else {
            rank + 1
        };
    }

    let flow_rank = |tree_order: u64| {
        usize::try_from(tree_order)
            .ok()
            .and_then(|index| slots.get(index))
            .and_then(|slot| u64::try_from(slot.rank).ok())
            .ok_or(StyleRenderError::PaintOrderOverflow)
    };
    for context in contexts {
        for node in &mut context.blocks {
            node.tree_order = flow_rank(node.tree_order)?;
        }
        for item in &mut context.flex_items {
            let tree_order = match item {
                OrderedPaintItem::Node(node) => &mut node.tree_order,
                OrderedPaintItem::Context(context) => &mut context.tree_order,
            };
            *tree_order = flow_rank(*tree_order)?;
        }
    }
    Ok(())
}

fn paint_item_tree_order(item: &OrderedPaintItem) -> u64 {
    match item {
        OrderedPaintItem::Node(node) => node.tree_order,
        OrderedPaintItem::Context(context) => context.tree_order,
    }
}
