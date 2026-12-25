//! 문단에서 따로 그리는 인라인 요소입니다.

use std::collections::BTreeMap;

use spinon_core::NodeId;
use spinon_layout::LayoutTextSnapshot;

/// 한 문단에서 층을 이룬 인라인 요소입니다.
#[derive(Default)]
pub struct InlineLayers {
    /// 문서에 놓인 순서로 놓은 층
    layers: Vec<NodeId>,
    /// 층이거나 층 안에 든 인라인 요소마다, 가장 가까운 층
    around: BTreeMap<NodeId, NodeId>,
}

impl InlineLayers {
    pub fn collect(text: &LayoutTextSnapshot, is_layer: impl Fn(NodeId) -> bool) -> Self {
        let mut found = Self::default();
        for source in &text.input.sources {
            let mut layer = None;
            for &node in &source.inline_ancestors {
                if let Some(&known) = found.around.get(&node) {
                    layer = Some(known);
                    continue;
                }
                if is_layer(node) {
                    layer = Some(node);
                    found.layers.push(node);
                }
                found.around.extend(layer.map(|layer| (node, layer)));
            }
        }
        found
    }

    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.layers.iter().copied()
    }

    /// 인라인 요소를 그리는 층입니다. 문단과 함께 그리면 `None`입니다.
    pub fn of(&self, inline: NodeId) -> Option<NodeId> {
        self.around.get(&inline).copied()
    }

    /// 바깥에 `ancestors`가 차례로 놓인 글이나 상자를 그리는 층입니다.
    pub fn around(&self, ancestors: &[NodeId]) -> Option<NodeId> {
        ancestors.last().and_then(|node| self.of(*node))
    }
}
