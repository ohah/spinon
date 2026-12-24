//! 이미지나 `inline-block` 상자가 글을 나누는 문단입니다. 상자는 앞의 글 위에, 뒤의 글은 상자 위에 그립니다.

use std::collections::BTreeMap;

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, NodeId};
use spinon_layout::LayoutOutput;
use spinon_style::ComputedElementStyle;

/// 문단의 첫 노드마다, 글 사이의 상자를 그리는 순서로 놓은 목록입니다.
pub(super) struct SplitParagraphs(BTreeMap<NodeId, Vec<HostNodeHandle>>);

impl SplitParagraphs {
    pub(super) fn collect(
        document: &HostDocumentSnapshot,
        root: HostNodeHandle,
        styles: &BTreeMap<NodeId, &ComputedElementStyle>,
        layout: &LayoutOutput,
    ) -> Self {
        let mut paragraphs = BTreeMap::new();
        if !styles.values().any(|style| style.is_atomic_inline) {
            return Self(paragraphs);
        }
        let mut handles = BTreeMap::new();
        let mut pending = vec![root];
        while let Some(handle) = pending.pop() {
            if is_atomic(handle.id(), styles) {
                handles.insert(handle.id(), handle);
            }
            pending.extend(document.children(handle).into_iter().flatten());
        }
        for segment in layout.text_flow_layouts.values().flatten() {
            let text = &segment.snapshot;
            let boxes = text.layout.placed_boxes.iter();
            let boxes = boxes.filter_map(|item| handles.get(&item.node).copied());
            let boxes: Vec<_> = boxes.collect();
            if let (Some(first), false) = (text.input.sources.first(), boxes.is_empty()) {
                paragraphs.insert(first.node, boxes);
            }
        }
        Self(paragraphs)
    }

    pub(super) fn starting_at(&self, node: NodeId) -> Option<&[HostNodeHandle]> {
        self.0.get(&node).map(Vec::as_slice)
    }
}

/// 글 사이에 한 글자처럼 놓은 상자인지 확인합니다. 이런 상자는 자손까지 한꺼번에 그립니다.
pub(super) fn is_atomic(node: NodeId, styles: &BTreeMap<NodeId, &ComputedElementStyle>) -> bool {
    styles
        .get(&node)
        .is_some_and(|style| style.is_atomic_inline)
}
