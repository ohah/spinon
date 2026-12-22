use std::collections::BTreeMap;

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, NodeId};
use spinon_layout::LayoutFrame;
use spinon_render::CssRect;
use spinon_style::ComputedCssPosition;

use super::reserve::FallibleReserve;
use crate::StyleRenderError;

/// Flex 자식을 `order`를 반영한 문서 순서로 정렬한다. absolute·fixed 자식은 `order:0`으로 다룬다.
pub(super) fn ordered_children(
    document: &HostDocumentSnapshot,
    parent: NodeId,
    mut children: Vec<HostNodeHandle>,
    styles: &BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
    reserve: &mut impl FallibleReserve,
) -> Result<Vec<HostNodeHandle>, StyleRenderError> {
    if !root_display_is_flex(parent, styles)? {
        return Ok(children);
    }
    let mut ordered = Vec::new();
    reserve.reserve(&mut ordered, children.len(), "flex order")?;
    for (source_order, child) in children.iter().copied().enumerate() {
        let node = document.node(child).ok_or(StyleRenderError::InvalidRoot)?;
        let order = if matches!(node.kind(), HostNodeKind::Element(_)) {
            flex_paint_order(child.id(), styles)?
        } else {
            0
        };
        ordered.push((order, source_order, child));
    }
    ordered.sort_unstable_by_key(|(order, source_order, _)| (*order, *source_order));
    for (slot, (_, _, child)) in children.iter_mut().zip(ordered) {
        *slot = child;
    }
    Ok(children)
}

fn flex_paint_order(
    node: NodeId,
    styles: &BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
) -> Result<i32, StyleRenderError> {
    let style = styles
        .get(&node)
        .copied()
        .ok_or(StyleRenderError::MissingComputedStyle(node))?;
    let is_displayed = style.properties.get("display").map(String::as_str) != Some("none");
    let is_in_flow = !matches!(
        style.layout_position,
        ComputedCssPosition::Absolute | ComputedCssPosition::Fixed
    );
    if !is_displayed || !is_in_flow {
        return Ok(0);
    }
    let value = style
        .properties
        .get("order")
        .ok_or(StyleRenderError::MissingComputedProperty {
            node,
            property: "order",
        })?;
    value
        .parse::<i32>()
        .map_err(|_| StyleRenderError::UnsupportedComputedValue {
            node,
            property: "order",
            value: value.clone(),
        })
}

pub(super) fn child_handles(
    document: &HostDocumentSnapshot,
    parent: HostNodeHandle,
    reserve: &mut impl FallibleReserve,
) -> Result<Vec<HostNodeHandle>, StyleRenderError> {
    let mut children = Vec::new();
    if let Some(handles) = document.children(parent) {
        for handle in handles {
            reserve.reserve(&mut children, 1, "document children")?;
            children.push(handle);
        }
    }
    Ok(children)
}

fn computed_display<'a>(
    node: NodeId,
    styles: &'a BTreeMap<NodeId, &'a spinon_style::ComputedElementStyle>,
) -> Result<&'a str, StyleRenderError> {
    styles
        .get(&node)
        .ok_or(StyleRenderError::MissingComputedStyle(node))?
        .properties
        .get("display")
        .map(String::as_str)
        .ok_or(StyleRenderError::MissingComputedProperty {
            node,
            property: "display",
        })
}

pub(super) fn flex_direction_reverses_paint(
    node: NodeId,
    styles: &BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
) -> Result<bool, StyleRenderError> {
    let style = styles
        .get(&node)
        .ok_or(StyleRenderError::MissingComputedStyle(node))?;
    let value = style
        .properties
        .get("flex-direction")
        .map(String::as_str)
        .ok_or(StyleRenderError::MissingComputedProperty {
            node,
            property: "flex-direction",
        })?;
    match value {
        "row" | "column" => Ok(false),
        "row-reverse" | "column-reverse" => Ok(true),
        _ => Err(StyleRenderError::UnsupportedComputedValue {
            node,
            property: "flex-direction",
            value: value.to_owned(),
        }),
    }
}

pub(super) fn root_display_is_flex(
    node: NodeId,
    styles: &BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
) -> Result<bool, StyleRenderError> {
    Ok(computed_display(node, styles)? == "flex")
}

// display:none 하위의 요소는 일반 흐름과 최종 좌표 모두 배치에서 제외되어야 한다.
pub(super) fn validate_suppressed_frames(
    node: NodeId,
    layout: &spinon_layout::LayoutOutput,
) -> Result<(), StyleRenderError> {
    for frames in [&layout.frames, &layout.flow_frames] {
        let frame = frames
            .get(&node)
            .ok_or(StyleRenderError::MissingLayoutFrame(node))?;
        if [frame.x, frame.y, frame.width, frame.height] != [0.0; 4] {
            return Err(StyleRenderError::InvalidFrame(node));
        }
    }
    Ok(())
}

pub(super) fn validate_runtime_frame(
    node: NodeId,
    frame: LayoutFrame,
) -> Result<(), StyleRenderError> {
    CssRect::new(frame.x, frame.y, frame.width, frame.height)
        .map(|_| ())
        .map_err(|_| StyleRenderError::InvalidFrame(node))
}
