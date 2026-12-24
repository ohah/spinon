//! 흐름과 따로 그리는 요소를 쌓임 맥락마다 모읍니다.
//!
//! `position`을 정한 요소와, `z-index`가 정수인 Flex와 Grid의 항목은 층을 이룹니다. `z-index`가 정수이면
//! 새 쌓임 맥락을 만들고 자손의 층을 자기 안에 가둡니다. `auto`이면 층은 이루지만 자손의 층은 바깥
//! 맥락에 함께 놓습니다.

use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, NodeId};
use spinon_layout::LayoutOutput;
use spinon_style::{ComputedCssPosition, ComputedElementStyle};

use super::painted_children;
use crate::StyleRenderError;

/// `z-index`와 그 층을 이룬 요소입니다. `auto`는 0으로 놓습니다.
type Layer = (i32, HostNodeHandle);

pub(super) struct Layers {
    /// 쌓임 맥락을 만든 요소마다 아래에서 위로 놓은 층
    contexts: BTreeMap<NodeId, Vec<Layer>>,
    members: BTreeSet<NodeId>,
}

impl Layers {
    pub(super) fn collect(
        document: &HostDocumentSnapshot,
        root: HostNodeHandle,
        styles: &BTreeMap<NodeId, &ComputedElementStyle>,
        layout: &LayoutOutput,
    ) -> Result<Self, StyleRenderError> {
        let mut found = Self {
            contexts: BTreeMap::new(),
            members: BTreeSet::new(),
        };
        // 요소와 그 요소가 속한 쌓임 맥락, Flex나 Grid의 항목인지 여부
        let mut pending = vec![(root, root.id(), false)];
        while let Some((handle, context, is_item)) = pending.pop() {
            let id = handle.id();
            let node = document.node(handle).ok_or(StyleRenderError::InvalidRoot)?;
            let HostNodeKind::Element(element) = node.kind() else {
                continue;
            };
            let style = styles
                .get(&id)
                .ok_or(StyleRenderError::MissingComputedStyle(id))?;
            let display = style.properties.get("display").map(String::as_str);
            if display == Some("none") || element.is_html_line_break() {
                continue;
            }
            let is_positioned = style.layout_position != ComputedCssPosition::Static;
            let z_index = if is_positioned || is_item {
                z_index(style)?
            } else {
                None
            };
            if handle != root && (is_positioned || z_index.is_some()) {
                found.members.insert(id);
                let layers = found.contexts.entry(context).or_default();
                layers.push((z_index.unwrap_or(0), handle));
            }
            let context = if z_index.is_some() { id } else { context };
            let is_container = matches!(display, Some("flex" | "grid"));
            let children = painted_children(document, handle, display, layout);
            let children = children.into_iter().rev();
            pending.extend(children.map(|child| (child, context, is_container)));
        }
        // 같은 값이면 문서의 순서를 지킨다.
        for layers in found.contexts.values_mut() {
            layers.sort_by_key(|(z_index, _)| *z_index);
        }
        Ok(found)
    }

    /// 요소가 만든 쌓임 맥락에서 흐름의 아래와 위에 놓이는 층입니다.
    pub(super) fn of(&self, context: NodeId) -> [&[Layer]; 2] {
        let layers = self.contexts.get(&context).map_or(&[][..], Vec::as_slice);
        let (below, above) = layers.split_at(layers.partition_point(|(z_index, _)| *z_index < 0));
        [below, above]
    }

    pub(super) fn contains(&self, node: NodeId) -> bool {
        self.members.contains(&node)
    }
}

/// `auto`이면 `None`입니다.
fn z_index(style: &ComputedElementStyle) -> Result<Option<i32>, StyleRenderError> {
    let node = style.node_id;
    let property = "z-index";
    let Some(value) = style.properties.get(property) else {
        return Err(StyleRenderError::MissingComputedProperty { node, property });
    };
    if value == "auto" {
        return Ok(None);
    }
    let z_index = value
        .parse()
        .map_err(|_| StyleRenderError::UnsupportedComputedValue {
            node,
            property,
            value: value.clone(),
        });
    z_index.map(Some)
}
