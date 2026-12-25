//! 여러 번에 나눠 그리는 문단입니다.
//!
//! 이미지나 `inline-block` 상자는 앞의 글 위에, 뒤의 글은 상자 위에 그립니다. `position:relative`나 `opacity`가 있는
//! 인라인 요소의 글과 상자는 문단의 나머지와 따로, 그 요소의 층에서 그립니다.

use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, NodeId};
use spinon_layout::{LayoutOutput, LayoutTextSnapshot};
use spinon_style::ComputedElementStyle;

use super::super::anonymous_block_node;
use super::{InlineLayers, is_inline_layer};

/// 문단에서 한 번에 그리는 조각입니다.
#[derive(Clone, Copy)]
pub(super) enum Piece {
    /// 앞에 놓인 상자의 개수가 같은 글자와 배경
    Text(usize),
    Box(HostNodeHandle),
}

/// 나눠 그리는 문단에서 층에 넣지 않는 부분입니다.
pub(super) struct SplitParagraph {
    /// 문단을 가리키는 첫 노드
    pub(super) first: NodeId,
    /// 문단을 감싼 이름 없는 상자를 대표하지만 층에 있는 노드. 상자는 층이 아니라 문단의 차례에 놓는다.
    pub(super) block: Option<NodeId>,
    pub(super) pieces: Vec<Piece>,
}

#[derive(Default)]
pub(super) struct SplitParagraphs {
    /// 문단을 그릴 차례를 정하는 노드마다 하나씩. 문단의 첫 노드이고, 그 노드가 층에 있으면 가장 바깥의 층이다.
    starts: BTreeMap<NodeId, SplitParagraph>,
    /// 이름 없는 상자를 대표하지만 층에 있는 노드
    blocks_in_layers: BTreeSet<NodeId>,
    /// 인라인 요소의 층마다 그릴 것
    layers: BTreeMap<NodeId, Vec<Piece>>,
}

impl SplitParagraphs {
    pub(super) fn collect(
        document: &HostDocumentSnapshot,
        root: HostNodeHandle,
        styles: &BTreeMap<NodeId, &ComputedElementStyle>,
        layout: &LayoutOutput,
    ) -> Self {
        let mut found = Self::default();
        let has_layers = styles.values().any(|style| is_inline_layer(style));
        if !has_layers && !styles.values().any(|style| style.is_atomic_inline) {
            return found;
        }
        let mut handles = BTreeMap::new();
        let mut pending = vec![root];
        while let Some(handle) = pending.pop() {
            if is_atomic(handle.id(), styles) {
                handles.insert(handle.id(), handle);
            }
            pending.extend(document.children(handle).into_iter().flatten());
        }
        let is_layer = |node| {
            let style = styles.get(&node).filter(|_| has_layers);
            style.is_some_and(|style| is_inline_layer(style))
        };
        for text in layout.text_layouts.values() {
            found.add_layers(text, &InlineLayers::collect(text, is_layer), &handles);
        }
        for segment in layout.text_flow_layouts.values().flatten() {
            let text = &segment.snapshot;
            let layers = InlineLayers::collect(text, is_layer);
            found.add_layers(text, &layers, &handles);
            found.add_rest(text, &layers, &handles);
        }
        found
    }

    /// 글자나 배경이 있는 부분만 모읍니다.
    fn add_layers(
        &mut self,
        text: &LayoutTextSnapshot,
        layers: &InlineLayers,
        handles: &BTreeMap<NodeId, HostNodeHandle>,
    ) {
        if layers.is_empty() {
            return;
        }
        let layout = &text.layout;
        let mut parts: BTreeMap<_, BTreeSet<_>> = layers
            .iter()
            .map(|layer| (layer, BTreeSet::new()))
            .collect();
        let mut add = |layer: Option<NodeId>, part| {
            let parts = layer.and_then(|layer| parts.get_mut(&layer));
            parts.is_some_and(|parts| parts.insert(part))
        };
        for (run, glyphs) in layout.runs.iter().enumerate() {
            for (index, glyph) in glyphs.glyphs.iter().enumerate() {
                let ancestors = glyph.sources.first().map(|source| &source.inline_ancestors);
                let layer = ancestors.and_then(|ancestors| layers.around(ancestors));
                let boxes = &layout.placed_boxes;
                add(
                    layer,
                    boxes.partition_point(|item| item.next_glyph <= (run, index)),
                );
            }
        }
        for item in &layout.inline_boxes {
            add(layers.of(item.node), item.placed_boxes_before);
        }
        let boxes = placed_boxes(text, layers, handles);
        for (layer, parts) in parts {
            let texts = parts
                .into_iter()
                .map(|part| (part, false, Piece::Text(part)));
            let boxes = boxes.iter().filter(|(_, around, _)| *around == Some(layer));
            let boxes = boxes.map(|&(index, _, handle)| (index, true, Piece::Box(handle)));
            let mut pieces: Vec<_> = texts.chain(boxes).collect();
            pieces.sort_by_key(|&(index, is_box, _)| (index, is_box));
            let pieces = pieces.into_iter().map(|(.., piece)| piece).collect();
            self.layers.insert(layer, pieces);
        }
    }

    fn add_rest(
        &mut self,
        text: &LayoutTextSnapshot,
        layers: &InlineLayers,
        handles: &BTreeMap<NodeId, HostNodeHandle>,
    ) {
        let boxes = placed_boxes(text, layers, handles);
        let Some(first) = text.input.sources.first() else {
            return;
        };
        if layers.is_empty() && boxes.is_empty() {
            return;
        }
        let mut pieces = vec![Piece::Text(0)];
        for (index, layer, handle) in boxes {
            pieces.extend(layer.is_none().then_some(Piece::Box(handle)));
            pieces.push(Piece::Text(index + 1));
        }
        let mut ancestors = first.inline_ancestors.iter();
        let outermost = ancestors.find(|node| layers.of(**node).is_some());
        let block = anonymous_block_node(&text.input);
        let block = block.filter(|block| {
            let mut sources = text.input.sources.iter();
            let source = sources.find(|source| source.node == *block);
            source.is_some_and(|source| layers.around(&source.inline_ancestors).is_some())
        });
        self.blocks_in_layers.extend(block);
        let start = outermost.copied().unwrap_or(first.node);
        let first = first.node;
        self.starts.insert(
            start,
            SplitParagraph {
                first,
                block,
                pieces,
            },
        );
    }

    pub(super) fn starting_at(&self, node: NodeId) -> Option<&SplitParagraph> {
        self.starts.get(&node)
    }

    /// 이름 없는 상자를 대표하지만 층에 있어서 상자의 차례를 정하지 않는 노드인지 여부입니다.
    pub(super) fn is_block_in_layer(&self, node: NodeId) -> bool {
        self.blocks_in_layers.contains(&node)
    }

    /// 인라인 요소의 층에서 그릴 것입니다. 다른 요소에는 없습니다.
    pub(super) fn layer(&self, node: NodeId) -> &[Piece] {
        self.layers.get(&node).map_or(&[], Vec::as_slice)
    }
}

/// 문단에 놓인 상자의 번호와, 상자를 그리는 층입니다.
fn placed_boxes(
    text: &LayoutTextSnapshot,
    layers: &InlineLayers,
    handles: &BTreeMap<NodeId, HostNodeHandle>,
) -> Vec<(usize, Option<NodeId>, HostNodeHandle)> {
    let sources = text.input.sources.iter();
    let around = sources.filter_map(|source| {
        let layer = layers.around(&source.inline_ancestors)?;
        Some((source.node, layer))
    });
    let around: BTreeMap<_, _> = around.collect();
    let boxes = text.layout.placed_boxes.iter().enumerate();
    let boxes = boxes.filter_map(|(index, item)| {
        let handle = *handles.get(&item.node)?;
        Some((index, around.get(&item.node).copied(), handle))
    });
    boxes.collect()
}

/// 글 사이에 한 글자처럼 놓은 상자인지 확인합니다. 이런 상자는 자손까지 한꺼번에 그립니다.
pub(super) fn is_atomic(node: NodeId, styles: &BTreeMap<NodeId, &ComputedElementStyle>) -> bool {
    styles
        .get(&node)
        .is_some_and(|style| style.is_atomic_inline)
}
