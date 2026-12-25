//! `::before`와 `::after`가 덧붙인 상자를 배치할 문서와 스타일에 넣습니다.

use std::{collections::BTreeMap, sync::Arc};

use spinon_core::{GeneratedBox, GeneratedPlace, HostDocumentSnapshot, NodeId};
use spinon_style::{ComputedElementStyle, ComputedStyleSnapshot};

/// 덧붙인 상자가 있으면 그것을 넣은 문서 사본을 돌려주고, `styles`에도 문서의 차례로 넣습니다.
pub(in crate::session::ua_cascade) fn insert(
    snapshot: &HostDocumentSnapshot,
    styles: &mut ComputedStyleSnapshot,
) -> Option<Arc<HostDocumentSnapshot>> {
    let boxes = styles.elements.iter().flat_map(|style| {
        let before = (GeneratedPlace::Before, &style.before);
        let after = (GeneratedPlace::After, &style.after);
        [before, after].into_iter().filter_map(|(place, item)| {
            let item = item.as_deref()?;
            let element = style.node_id;
            Some(GeneratedBox {
                element,
                place,
                text: &item.text,
                wraps_text: item.item.is_some(),
            })
        })
    });
    let mut boxes = boxes.peekable();
    boxes.peek()?;
    let snapshot = snapshot.with_generated_boxes(boxes);

    let mut by_node: BTreeMap<NodeId, ComputedElementStyle> = BTreeMap::new();
    for style in styles.elements.iter() {
        let mut style = style.clone();
        for item in [style.before.take(), style.after.take()]
            .into_iter()
            .flatten()
        {
            for style in item.item.into_iter().chain([item.style]) {
                by_node.insert(style.node_id, style);
            }
        }
        by_node.insert(style.node_id, style);
    }
    let mut elements = Vec::with_capacity(by_node.len());
    let mut pending: Vec<_> = snapshot.root_children().collect();
    pending.reverse();
    while let Some(node) = pending.pop() {
        elements.extend(by_node.remove(&node.id()));
        let children = snapshot.children(node).into_iter().flatten();
        let first = pending.len();
        pending.extend(children);
        pending[first..].reverse();
    }
    styles.elements = elements.into();
    Some(Arc::new(snapshot))
}
