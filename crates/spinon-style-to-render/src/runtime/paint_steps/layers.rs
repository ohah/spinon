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
            // 반투명한 묶음과 변환한 상자, `isolation:isolate`는 `position`이 없어도 `z-index:0`인 층으로 그린다.
            if handle != root && (is_positioned || z_index.is_some() || is_isolated(style)) {
                found.members.insert(id);
                let layers = found.contexts.entry(context).or_default();
                layers.push((z_index.unwrap_or(0), handle));
            }
            let context = match forms_context(style, is_item)? {
                true => id,
                false => context,
            };
            let is_container = matches!(display, Some("flex" | "grid"));
            let mut children = painted_children(document, handle, display, layout);
            if is_container {
                // 층은 배치한 순서가 아니라 `order`를 적용한 문서의 순서로 놓는다.
                let source: Vec<_> = document.children(handle).into_iter().flatten().collect();
                let position = |child: &HostNodeHandle| source.iter().position(|it| it == child);
                children.sort_by_cached_key(|child| (order_of(child, styles), position(child)));
            }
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

/// 요소가 새 쌓임 맥락을 만드는지 여부입니다. `is_item`이면 Flex나 Grid의 항목입니다. 화면이나 창에 붙거나 따로 묶는
/// 요소는 `z-index`가 `auto`여도 만듭니다.
pub fn forms_context(
    style: &ComputedElementStyle,
    is_item: bool,
) -> Result<bool, StyleRenderError> {
    let position = style.layout_position;
    let is_stuck = matches!(
        position,
        ComputedCssPosition::Fixed | ComputedCssPosition::Sticky
    );
    let takes_index = position != ComputedCssPosition::Static || is_item;
    Ok(is_stuck || is_isolated(style) || takes_index && z_index(style)?.is_some())
}

/// 반투명하거나 필터나 변환을 적용했거나 `isolation:isolate`여서 자손까지 한 묶음으로 그리는 요소인지 여부입니다.
fn is_isolated(style: &ComputedElementStyle) -> bool {
    let is_translucent = style
        .stacking_opacity
        .is_some_and(|opacity| opacity.value() < 1.0);
    let is_transformed = style.transform.is_some();
    is_translucent
        || style.clip_path.is_some()
        || !style.color_filters.is_empty()
        || is_transformed
        || style.properties.get("isolation").map(String::as_str) == Some("isolate")
}

/// 줄 안의 다른 글과 따로 그리는 인라인 요소입니다. `position:relative`이거나 반투명하거나 `isolation:isolate`입니다.
pub fn is_inline_layer(style: &ComputedElementStyle) -> bool {
    let is = |name: &str, value: &str| style.properties.get(name).is_some_and(|v| v == value);
    is("display", "inline")
        && !style.is_atomic_inline
        && (style.layout_position != ComputedCssPosition::Static || is_isolated(style))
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

/// Flex와 Grid에서 자식의 `order`입니다. 절대 위치 자식은 0으로 봅니다.
fn order_of(child: &HostNodeHandle, styles: &BTreeMap<NodeId, &ComputedElementStyle>) -> i32 {
    let style = styles.get(&child.id()).filter(|style| {
        !matches!(
            style.layout_position,
            ComputedCssPosition::Absolute | ComputedCssPosition::Fixed
        )
    });
    let order = style.and_then(|style| style.properties.get("order"));
    order.and_then(|order| order.parse().ok()).unwrap_or(0)
}
