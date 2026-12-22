use std::collections::BTreeMap;

use super::{HostDocumentSnapshot, HostNodeHandle, NodeId, StyleRenderError};
use spinon_style::ComputedElementStyle;

/// 일반 흐름과 따로 그리는 절대 위치 하위 트리에서 동일한 자식 순서를 쓴다.
pub(super) fn append(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    positioned_root: bool,
    output: &mut Vec<NodeId>,
) -> Result<(), StyleRenderError> {
    let mut pending = vec![root];
    while let Some(handle) = pending.pop() {
        let style = styles
            .get(&handle.id())
            .ok_or(StyleRenderError::MissingComputedStyle(handle.id()))?;
        let display = style.properties.get("display").map(String::as_str);
        if display == Some("none")
            || (!(positioned_root && handle == root)
                && style.properties.get("position").map(String::as_str) == Some("absolute"))
        {
            continue;
        }
        output.push(handle.id());
        let Some(children) = document.children(handle) else {
            continue;
        };
        let mut items = children
            .filter(|child| {
                document.node(*child).is_some_and(|node| {
                    matches!(node.kind(), spinon_core::HostNodeKind::Element(_))
                })
            })
            .collect::<Vec<_>>();
        if display == Some("flex") {
            items.retain(|child| {
                styles
                    .get(&child.id())
                    .and_then(|style| style.properties.get("position"))
                    .is_none_or(|position| position != "absolute")
            });
            items = order_flex_children(document, items, styles)?;
        }
        pending.extend(items.into_iter().rev());
    }
    Ok(())
}

fn order_flex_children(
    document: &HostDocumentSnapshot,
    children: Vec<HostNodeHandle>,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
) -> Result<Vec<HostNodeHandle>, StyleRenderError> {
    let mut ordered =
        children
            .into_iter()
            .map(|child| {
                let node = document.node(child).ok_or(StyleRenderError::InvalidRoot)?;
                let style = styles
                    .get(&node.id())
                    .ok_or(StyleRenderError::MissingComputedStyle(node.id()))?;
                let order_value = style.properties.get("order").ok_or(
                    StyleRenderError::MissingComputedProperty {
                        node: node.id(),
                        property: "order",
                    },
                )?;
                let order = order_value.parse::<i32>().map_err(|_| {
                    StyleRenderError::UnsupportedComputedValue {
                        node: node.id(),
                        property: "order",
                        value: order_value.clone(),
                    }
                })?;
                Ok((order, child))
            })
            .collect::<Result<Vec<_>, StyleRenderError>>()?;
    // 같은 order 값에서는 HostDocument source order를 유지합니다.
    ordered.sort_by_key(|(order, _)| *order);
    Ok(ordered.into_iter().map(|(_, child)| child).collect())
}
