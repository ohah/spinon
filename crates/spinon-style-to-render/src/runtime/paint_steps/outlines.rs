use std::collections::{BTreeMap, BTreeSet};

use spinon_core::NodeId;
use spinon_layout::{LayoutOutput, TextLayoutSnapshot};
use spinon_style::ComputedElementStyle;

use super::{InlineLayers, is_inline_layer};

/// 아우트라인이 있는 인라인 요소를 그리는 순서입니다. 한꺼번에 그리는 요소끼리 묶습니다.
pub(super) struct InlineOutlines {
    /// 문단마다, 그리고 문단에서 층을 이룬 요소마다 하나씩 놓은 묶음
    groups: Vec<Vec<NodeId>>,
    /// 요소가 든 묶음의 번호
    places: BTreeMap<NodeId, usize>,
}

impl InlineOutlines {
    pub(super) fn collect(
        styles: &BTreeMap<NodeId, &ComputedElementStyle>,
        layout: &LayoutOutput,
    ) -> Self {
        let is_outlined = |node: &NodeId| {
            let style = styles.get(node);
            style.is_some_and(|style| style.outline.is_some())
        };
        let flows = layout.text_flow_layouts.values().flatten();
        let flows = flows.map(|segment| &segment.snapshot);
        let is_layer = |node| {
            let style = styles.get(&node);
            style.is_some_and(|style| is_inline_layer(style))
        };
        let mut groups = Vec::new();
        let mut places = BTreeMap::new();
        for text in layout.text_layouts.values().chain(flows) {
            let inline_layers = InlineLayers::collect(text, is_layer);
            for layer in std::iter::once(None).chain(inline_layers.iter().map(Some)) {
                let is_here = |node: &NodeId| is_outlined(node) && inline_layers.of(*node) == layer;
                let order = paint_order(&text.layout, is_here);
                if !order.is_empty() {
                    places.extend(order.iter().map(|node| (*node, groups.len())));
                    groups.push(order);
                }
            }
        }
        Self { groups, places }
    }

    /// 안쪽 요소부터 놓은 순서에 요소를 더합니다. 인라인 요소는 같은 묶음의 요소를 한꺼번에 더합니다.
    pub(super) fn add(&mut self, order: &mut Vec<NodeId>, node: NodeId) {
        match self.places.get(&node) {
            Some(&place) => order.append(&mut self.groups[place]),
            None => order.push(node),
        }
    }
}

/// 선은 요소가 처음 놓인 줄의 차례에 그립니다. 앞줄에서 시작한 바깥 요소의 선은 뒷줄에서 시작한 안쪽 요소의 선보다
/// 아래에 놓입니다. 같은 줄에서는 눈에 보이는 순서로, 안쪽 요소를 바깥 요소보다 먼저 그립니다.
fn paint_order(layout: &TextLayoutSnapshot, is_outlined: impl Fn(&NodeId) -> bool) -> Vec<NodeId> {
    let mut ancestors = BTreeMap::new();
    for source in &layout.sources {
        for (depth, node) in source.inline_ancestors.iter().enumerate() {
            if is_outlined(node) {
                ancestors
                    .entry(*node)
                    .or_insert(&source.inline_ancestors[..depth]);
            }
        }
    }
    let mut seen = BTreeSet::new();
    let mut order = Vec::new();
    let mut open: Vec<(NodeId, usize)> = Vec::new();
    // 조각은 줄마다 바깥 요소부터 놓여 있다.
    for item in &layout.inline_boxes {
        let Some(outer) = ancestors.get(&item.node) else {
            continue;
        };
        if !seen.insert(item.node) {
            continue;
        }
        let is_closed =
            |(node, line): &(NodeId, usize)| *line != item.line_index || !outer.contains(node);
        while let Some((node, _)) = open.pop_if(|last| is_closed(last)) {
            order.push(node);
        }
        open.push((item.node, item.line_index));
    }
    order.extend(open.into_iter().rev().map(|(node, _)| node));
    order
}
